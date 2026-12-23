"""Check that engine crates have no dependency path to provider crates."""

import argparse
import json
from pathlib import Path
import subprocess
import sys


def is_provider(name: str) -> bool:
    return name.startswith(("provider-", "provider_"))


NATIVE_RENDERER_PACKAGES = {"raylib", "raylib-sys"}


def forbidden_paths(metadata: dict) -> list[list[str]]:
    """Inspect all workspace dependency kinds, including optional and target edges."""
    members = set(metadata["workspace_members"])
    packages = [package for package in metadata["packages"] if package["id"] in members]
    by_directory = {
        Path(package["manifest_path"]).resolve().parent: package for package in packages
    }
    workspace_root = Path(metadata["workspace_root"]).resolve()
    engine_directory = workspace_root / "engine"
    provider_directory = workspace_root / "providers"
    violations = []
    for root in packages:
        name = root["name"]
        directory = Path(root["manifest_path"]).resolve().parent
        if not (name.startswith("engine_") or directory.is_relative_to(engine_directory)):
            continue
        if name == "engine_host" and not directory.is_relative_to(engine_directory):
            continue
        pending = [(root, [name])]
        visited = set()
        while pending:
            package, path = pending.pop()
            if package["id"] in visited:
                continue
            visited.add(package["id"])
            for dependency in package["dependencies"]:
                dependency_name = dependency["name"]
                if is_provider(dependency_name) or dependency_name in NATIVE_RENDERER_PACKAGES:
                    violations.append([*path, dependency_name])
                    continue
                dependency_path = dependency.get("path")
                if dependency_path:
                    child_directory = Path(dependency_path).resolve()
                    if child_directory.is_relative_to(provider_directory):
                        violations.append([*path, dependency_name])
                        continue
                    child = by_directory.get(child_directory)
                    if child is not None:
                        pending.append((child, [*path, child["name"]]))
    return sorted(violations)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--manifest-path",
        type=Path,
        default=Path(__file__).resolve().parents[1] / "Cargo.toml",
    )
    args = parser.parse_args()
    try:
        result = subprocess.run(
            [
                "cargo", "metadata", "--format-version", "1", "--no-deps",
                "--locked", "--manifest-path", str(args.manifest_path),
            ],
            check=True,
            capture_output=True,
            text=True,
        )
        violations = forbidden_paths(json.loads(result.stdout))
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError) as error:
        print(f"Could not inspect workspace dependencies: {error}", file=sys.stderr)
        if isinstance(error, subprocess.CalledProcessError) and error.stderr:
            print(error.stderr, file=sys.stderr)
        return 1
    if violations:
        for path in violations:
            print(f"Forbidden dependency path: {' -> '.join(path)}", file=sys.stderr)
        return 1
    print("Dependency boundaries passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

