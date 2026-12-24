# Slice 1.3 — World Partition and Cell Registry

**Status:** Complete
**Stage:** Stage 1  
**Goal:** Represent the world as configurable spatial cells with stable IDs and content references.

## Dependencies

1.2

## Scope and implementation tasks

1. Define project-level cell dimensions, initially test around 128m × 128m.
2. Implement stable cell coordinate/ID mapping and world bounds.
3. Define cell source metadata and a basic registry of cells.
4. Expose cell information to debug rendering/CLI.
5. Add tests for positive/negative coordinates and boundary cases.

## Acceptance criteria

- [x] World positions map to expected cells.
- [x] Cell IDs are stable and do not depend on load order.
- [x] Cell bounds can be visualized in the 3D scene.
- [x] Cell size is configurable rather than hard-coded throughout the engine.

## Explicitly out of scope

- Background loading, HLOD, navigation partitions, or persistent NPC storage.

## Completion record

### Implemented

- Added validated, project-configurable `CellDimensions` with independent X width and Z depth in metres; 128m × 128m is supported without hard-coded assumptions.
- Added deterministic cell-coordinate mapping and half-open XZ bounds for configured dimensions, including negative coordinates and exact boundary behavior.
- Added `CellRegistry`, which stores source references beside cells in stable coordinate order and rejects duplicate coordinates and empty references.
- Added renderer-neutral cell debug-box conversion and updated the blockout example to register two cells and draw their bounds.
- Added `engine-cli world cell <world-id> <cell-x> <cell-z> <width-m> <depth-m>` to inspect stable cell identity, configured dimensions, bounds, and source count.

### Files changed

- `crates/engine_world/src/lib.rs`
- `crates/engine_world/tests/coordinates.rs`
- `crates/engine_world/README.md`
- `crates/engine_cli/Cargo.toml`
- `crates/engine_cli/src/main.rs`
- `crates/engine_cli/tests/cli.rs`
- `crates/engine_renderer/Cargo.toml`
- `crates/engine_renderer/examples/bootstrap.rs`
- `crates/engine_renderer/README.md`
- Root `README.md`
- This slice status record

### Verification

- `cargo fmt --all -- --check` — passed.
- `cargo test -p engine_world -p engine_cli` — passed; 12 tests passed.
- `cargo test -p engine_renderer` — passed; 6 tests passed, including the updated bootstrap example build.
- `cargo test -p engine_core -p engine_physics` — passed; 6 tests passed.
- `cargo clippy -p engine_core -p engine_world -p engine_renderer -p engine_physics -p engine_cli --all-targets` — passed with three pre-existing unnecessary-cast warnings in `engine_physics` and the non-fatal Windows `LNK4098` linker warning.
- `git diff --check` — passed.
- Manually launched the bootstrap example and confirmed both green cell bounds are visible in the 3D scene.

### Acceptance criteria

- [x] Positions map to cells with configurable dimensions and deterministic negative/boundary behavior.
- [x] Cell IDs are derived only from world ID and integer coordinate, independent of registration/load order.
- [x] Cell bounds are exposed to debug rendering and the CLI; the renderer example draws registry cell bounds.
- [x] Cell width and depth are configurable per registry.

### Known limitations

- Registry metadata is in-memory and source references are opaque strings; TOML serialization and source-file resolution are deferred.
- Cells do not load asynchronously or own ECS entities, meshes, physics bodies, or NPC records.

### Recommended next slice

- Slice 1.4 — World Cell Streaming
