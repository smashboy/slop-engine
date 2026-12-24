# Slice 0.1 — Rust Workspace and Crate Boundaries

**Status:** Not started  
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

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
