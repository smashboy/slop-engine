# Open World Engine

Focused Rust engine for single-player, third-person open-world RPGs. Product and architecture requirements live in [`openworld-engine-ai-spec`](openworld-engine-ai-spec/README.md).

## Workspace

- `engine_core`: backend-independent foundational contracts.
- `engine_assets`: source project manifest loading and stable content identity.
- `engine_world`: backend-independent world identity, coordinates, bounds, and cell coordinates; depends on core.
- `engine_ecs`: standalone ECS and scheduling integration; may use core contracts as they are introduced.
- `engine_renderer`: engine-owned rendering boundary; depends on core.
- `engine_physics`: engine-owned Jolt physics boundary; depends on core.
- `engine_runtime`: composition root; depends on the foundation crates.
- `engine_cli`: developer commands for project validation and performance reporting.

`engine_core` owns backend-independent time values and typed event/command
queues. `engine_runtime` owns the fixed-tick accumulator and host scheduling.

Dependency direction is one way: subsystem crates may use `engine_core`; `engine_runtime` composes them. Core has no crate dependencies. Do not add a crate until a slice needs its ownership boundary.

## Development commands

- `cargo fmt --all -- --check` checks formatting.
- `cargo check --workspace` compiles all workspace crates.
- `cargo test --workspace` runs workspace tests.
- `cargo clippy --workspace --all-targets` runs workspace lint checks.
- `cargo run -p engine_cli -- --help` lists developer commands.
- `cargo run -p engine_cli -- project validate examples/minimal-project/project.toml` validates the example project.
- `cargo run -p engine_cli -- world cell world.blockout 0 0 128 128` inspects a stable cell identity and its bounds.

Rust formatting uses `rustfmt` defaults. Shared lint configuration is in the root `Cargo.toml`.

The renderer uses Raylib 6.0, which requires Rust 1.88+, CMake, MSVC C++ build tools on Windows, and LLVM's `libclang.dll` for binding generation. See [`engine_renderer`](crates/engine_renderer/README.md) for platform notes.

The physics adapter uses `oxijolt` 2.x over Jolt Physics 5.7. Its verified prebuilt Windows MSVC library avoids a local C++ build on the primary target. See [`engine_physics`](crates/engine_physics/README.md) for coordinate and unit conventions.
