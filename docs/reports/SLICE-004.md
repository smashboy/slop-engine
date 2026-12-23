# SLICE-004 — Completion report

**Slice** SLICE-004  
**Status** complete  
**Commit/revision** No commit created. The workspace has no Git metadata.

## Files changed

- `engine/engine_platform_api/` adds the platform lifecycle, ownership descriptors, normalized input, event buffering and a deterministic headless host.
- `providers/provider-window-winit/` adds the desktop window spike, input translation tests and a window smoke example.
- `providers/provider-platform-raylib/` declares bundled window and surface ownership.
- `host/engine_host/` runs the headless host and tests its output.
- Workspace manifests, lockfile, dependency inventory, documentation and slice index were updated. The inventory can be regenerated with `scripts/update_dependency_inventory.py`.

## Providers and versions

The headless host and ownership declarations are workspace version 0.1.0. The optional desktop adapter uses winit 0.30.13. Raylib is a declaration only in this slice and has no native dependency yet.

## Commands run

```text
cargo fmt --all -- --check
python scripts/check_boundaries.py
python -m unittest discover -s scripts/tests -v
python scripts/update_dependency_inventory.py --offline --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p engine_host --no-default-features --locked
cargo check -p engine_host --all-features --locked
cargo run -p engine_host --locked
cargo run -p provider-window-winit --example window_smoke --locked
```

## Tests and outputs

All commands passed on Windows x64 with Rust 1.100.1. The workspace ran 30 Rust tests and the boundary checker ran three Python tests. The headless executable reported a deterministic 16 ms step. The desktop smoke opened a real window, forwarded the confirmed resize and closed the window.

## Acceptance criteria

- **Pass** — Headless lifecycle, clock, input state, focus releases, gamepad validation and resize tests run without creating a window.
- **Pass** — The winit smoke opened and closed a window and observed the resized dimensions through the platform event stream. Input translation tests passed.
- **Pass** — The Raylib platform descriptor declares renderer-owned window and surface resources without modifying the engine core contract.

## Known limitations and portability notes

The desktop smoke was verified on Windows x64. Linux, macOS and Rust 1.85 remain unverified locally. Winit does not supply gamepad input in this spike. Its event loop is main-thread only and can be created once per process. GPU surface integration is pending a renderer adapter.

## Out-of-scope work intentionally not done

Native Raylib initialization, rendering and gamepad device integration remain outside this slice.
