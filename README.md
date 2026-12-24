# Open World Engine

Focused Rust engine for single-player, third-person open-world RPGs. Product and architecture requirements live in [`openworld-engine-ai-spec`](openworld-engine-ai-spec/README.md).

## Workspace

- `engine_core`: backend-independent foundational contracts.
- `engine_ecs`: ECS and scheduling integration; depends on core.
- `engine_renderer`: engine-owned rendering boundary; depends on core.
- `engine_physics`: engine-owned physics boundary; depends on core.
- `engine_runtime`: composition root; depends on the foundation crates.

Dependency direction is one way: subsystem crates may use `engine_core`; `engine_runtime` composes them. Core has no crate dependencies. Do not add a crate until a slice needs its ownership boundary.

## Development commands

- `cargo fmt --all -- --check` checks formatting.
- `cargo check --workspace` compiles all workspace crates.
- `cargo test --workspace` runs workspace tests.
- `cargo clippy --workspace --all-targets` runs workspace lint checks.

Rust formatting uses `rustfmt` defaults. Shared lint configuration is in the root `Cargo.toml`.
