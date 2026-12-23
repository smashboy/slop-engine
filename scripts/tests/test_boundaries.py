"""Exercise the boundary check against real Cargo workspace metadata."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


CHECKER = Path(__file__).resolve().parents[1] / "check_boundaries.py"
FIXTURE_PARENT = CHECKER.parents[1] / "target" / "boundary-tests"


class BoundaryCheckTests(unittest.TestCase):
    def run_fixture(self, forbidden: bool, custom: bool = False, native_library: bool = False) -> subprocess.CompletedProcess:
        FIXTURE_PARENT.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=FIXTURE_PARENT) as directory:
            root = Path(directory)
            provider = "raylib" if native_library else "custom_renderer" if custom else "provider-test"
            provider_path = f"providers/{provider}" if custom else provider
            (root / "Cargo.toml").write_text(
                f'[workspace]\nmembers = ["engine_core", "bridge", "{provider_path}"]\n'
                'resolver = "3"\n',
                encoding="utf-8",
            )
            for name in ("engine_core", "bridge", provider):
                crate = root / provider_path if name == provider else root / name
                (crate / "src").mkdir(parents=True)
                (crate / "src" / "lib.rs").write_text("", encoding="utf-8")
                manifest = f'[package]\nname = "{name}"\nversion = "0.1.0"\n'
                if name == "engine_core":
                    manifest += '[dependencies]\nbridge = { path = "../bridge" }\n'
                if name == "bridge" and forbidden:
                    manifest += (
                        "[target.'cfg(windows)'.dependencies]\n"
                        f'native = {{ package = "{provider}", '
                        f'path = "../{provider_path}", optional = true }}\n'
                    )
                (crate / "Cargo.toml").write_text(manifest, encoding="utf-8")
            subprocess.run(
                ["cargo", "generate-lockfile", "--offline"],
                cwd=root, check=True, capture_output=True, text=True,
            )
            return subprocess.run(
                [sys.executable, str(CHECKER), "--manifest-path", str(root / "Cargo.toml")],
                capture_output=True, text=True, check=False,
            )

    def test_allowed_workspace_passes(self):
        result = self.run_fixture(False)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_transitive_renamed_optional_target_dependency_fails(self):
        result = self.run_fixture(True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("engine_core -> bridge -> provider-test", result.stderr)

    def test_custom_provider_directory_is_checked(self):
        result = self.run_fixture(True, custom=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("engine_core -> bridge -> custom_renderer", result.stderr)

    def test_native_renderer_dependency_is_checked(self):
        result = self.run_fixture(True, native_library=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("engine_core -> bridge -> raylib", result.stderr)


if __name__ == "__main__":
    unittest.main()
