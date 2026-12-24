# Slice 0.1 — Rust Workspace and Crate Boundaries

**Status:** Complete  
**Stage:** Stage 0  
**Goal:** Create a compiling Cargo workspace with the initial crate skeleton and documented dependency direction.

## Dependencies

None. This is the first implementation slice.

## Scope and implementation tasks

1. Inspect repository state and preserve existing code. Create a Cargo workspace and only the initial crates needed by the foundation.
2. Create a minimal engine_core crate with a crate-level README/module map and a basic error/result convention.
3. Create empty or minimal engine_runtime, engine_renderer, engine_physics, engine_world, engine_ecs, engine_editor, and engine_cli crates only if needed by the planned first stages.
4. Centralize shared dependencies in the workspace manifest where useful. Avoid adding all future dependencies immediately.
5. Add a workspace-level formatting/lint/test command convention and document the build entry point.

## Acceptance criteria

- [ ] `cargo check --workspace` succeeds.
- [ ] Crate ownership and dependency direction are documented.
- [ ] No circular dependencies exist.
- [ ] No unused placeholder crates or dependencies are added without a clear reason.

## Explicitly out of scope

- Implementing renderer, physics, NPC, or editor features.
- Adding a plugin architecture or generalized module loader.

## Completion record

Implemented the root Cargo workspace and five foundation crates. The workspace has no third-party dependencies yet. Crates stay dependency-free until a slice adds a real contract; the documented direction is core -> subsystems -> runtime composition, with no reverse dependencies.

### Files changed

- `Cargo.toml`, `Cargo.lock`, `.gitignore`, and root `README.md`
- `crates/engine_core/{Cargo.toml,README.md,src/lib.rs,src/error.rs}`
- `crates/engine_ecs/{Cargo.toml,src/lib.rs}`
- `crates/engine_physics/{Cargo.toml,src/lib.rs}`
- `crates/engine_renderer/{Cargo.toml,src/lib.rs}`
- `crates/engine_runtime/{Cargo.toml,src/lib.rs}`
- This slice status record

### Verification

- `cargo fmt --all` — passed
- `cargo fmt --all -- --check` — passed
- `cargo check --workspace` — passed without warnings after removing unused dependency edges
- `cargo test --workspace` — passed; 1 unit test passed

### Acceptance criteria

- [x] `cargo check --workspace` succeeds.
- [x] Crate ownership and dependency direction are documented.
- [x] No circular dependencies exist; current crates have no dependency edges.
- [x] No unused placeholder crates or dependencies are added without a clear reason. The five crates correspond to Slice 0.2 renderer, Slice 0.3 physics, Slice 0.4 ECS, and their runtime composition root.

### Known limitations

- Crates other than `engine_core` are boundary skeletons. Renderer, physics, ECS, runtime APIs, and third-party integrations belong to their later foundation slices.

### Recommended next slice

- Slice 0.2 — Raylib Window and Renderer Bootstrap.
