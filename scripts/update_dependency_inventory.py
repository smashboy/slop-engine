"""Regenerate the locked Rust dependency inventory."""

import argparse
import json
from pathlib import Path
import subprocess
import sys


def render_inventory(metadata):
    members = set(metadata["workspace_members"])
    targets = {}
    for node in metadata["resolve"]["nodes"]:
        for dependency in node["deps"]:
            conditions = targets.setdefault(dependency["pkg"], set())
            for kind in dependency["dep_kinds"]:
                conditions.add(kind["target"] or "unconditional")

    lines = [
        "# Rust dependency inventory",
        "",
        "Generated with `python scripts/update_dependency_inventory.py` from "
        "`cargo metadata --locked --all-features`. Refresh when `Cargo.lock` changes.",
        "",
        "Target conditions describe incoming Cargo edges and may be further restricted "
        "by their parents. A native link name denotes Cargo's `links` metadata. "
        "Windows x64 was tested locally. Other targets require their own verification.",
        "",
        "| Package release | License | Rust minimum | Build script | Native link | Incoming target conditions |",
        "|---|---|---|---|---|---|",
    ]
    packages = sorted(
        (package for package in metadata["packages"] if package["id"] not in members),
        key=lambda package: (package["name"], package["version"]),
    )
    for package in packages:
        name, version = package["name"], package["version"]
        conditions = ", ".join(sorted(targets.get(package["id"], set()))) or "none"
        license_name = package["license"] or "unspecified"
        rust_version = package["rust_version"] or "unspecified"
        build = "Yes" if any("custom-build" in target["kind"] for target in package["targets"]) else "No"
        link = package["links"] or "—"
        cells = [f"[{name} {version}](https://crates.io/crates/{name}/{version})",
                 license_name, rust_version, build, link, conditions]
        lines.append("| " + " | ".join(cell.replace("|", "\\|") for cell in cells) + " |")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    command = ["cargo", "metadata", "--locked", "--all-features", "--format-version", "1"]
    if args.offline:
        command.append("--offline")
    try:
        result = subprocess.run(command, cwd=root, check=True, capture_output=True, text=True, encoding="utf-8")
        content = render_inventory(json.loads(result.stdout))
        output = root / "docs" / "DEPENDENCY_INVENTORY.md"
        if args.check:
            if output.read_text(encoding="utf-8") != content:
                print("Dependency inventory is out of date.", file=sys.stderr)
                return 1
        else:
            output.write_text(content, encoding="utf-8")
        return 0
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError) as error:
        print(f"Could not generate dependency inventory: {error}", file=sys.stderr)
        if isinstance(error, subprocess.CalledProcessError):
            print(error.stderr, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
