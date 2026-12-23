# AI-Native Game Engine

A Rust game engine built around engine-owned data and replaceable providers. The design and implementation order are in [docs/README.md](docs/README.md).

## Workspace

- `engine/` contains engine-owned crates and subsystem contracts.
- `providers/` reserves separate crates for provider adapters.
- `host/engine_host/` is the headless composition root.
- `test_support/` contains deterministic mock providers used by the conformance tests.
- `scripts/` contains the workspace dependency-boundary check.

SLICE-000 through SLICE-006 establish the workspace, [engine-owned values](docs/ENGINE_VALUES.md), [provider registration](docs/PROVIDER_REGISTRY.md), [conformance tests](docs/PROVIDER_CONFORMANCE.md), [platform host contract](docs/PLATFORM_HOST.md) and [Raylib renderer](docs/RENDERER.md). The platform host runs headlessly and includes an optional winit desktop spike.

## Local checks

Install Rust 1.85 or later with `rustfmt` and `clippy`, and Python 3.9 or later. Run these commands from the repository root.

On Windows with the MSVC Rust toolchain, install the C++ build tools and Windows SDK. The [rustup MSVC guide](https://rust-lang.github.io/rustup/installation/windows-msvc.html) covers the required components.

```text
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p engine_host --no-default-features --locked
python scripts/check_boundaries.py
python -m unittest discover -s scripts/tests
```

Run the headless host with `cargo run -p engine_host --locked`. Runtime composition remains for a later slice. The desktop window smoke test runs with `cargo run -p provider-window-winit --example window_smoke --locked`.

To see the interactive winit input monitor, run `cargo run -p provider-window-winit --features visual-demo --example window_demo --locked`. It stays open until you press Escape or close the window.

To see the Raylib city on Windows, follow the [workspace-local tool setup](docs/RENDERER_SPIKE.md#run-on-windows), then run the following command. The scene stays open until you press Escape or close the window.

```powershell
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example city_instancing --locked
```

