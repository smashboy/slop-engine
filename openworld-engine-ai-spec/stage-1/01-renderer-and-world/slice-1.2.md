# Slice 1.2 — World Coordinates and Domain Model

**Status:** Complete
**Stage:** Stage 1  
**Goal:** Create a world-domain coordinate model with Y-up, XZ ground plane, metre units, and stable spatial identities.

## Dependencies

Stage 0: 0.6; Stage 1: 1.1

## Scope and implementation tasks

1. Define world position, bounds, transform, and cell-coordinate types or conventions.
2. Add conversion helpers for map coordinates and renderer/physics coordinates.
3. Document Y-up, XZ ground plane, metre units, handedness, and angle conventions.
4. Add tests for coordinate conversion and cell coordinate calculations.
5. Keep domain coordinates separate from backend-specific types.

## Acceptance criteria

- [ ] Coordinate/unit conventions are written and tested.
- [ ] Conversions preserve expected positions/orientations within defined tolerances.
- [ ] World IDs are independent from loaded ECS entities and mesh handles.

## Explicitly out of scope

- Origin rebasing, geospatial coordinates, or a streaming system.

## Completion record

### Implemented

- Added shared backend-independent `WorldPosition`, `WorldRotation`, and `WorldTransform` values with metre units, +Y-up coordinates, and f32/quaternion conversion helpers.
- Added `engine_world` with map coordinates/headings, validated world bounds, stable world IDs, regular-grid cell coordinates, and stable `WorldCellId` values.
- Added renderer and physics adapter conversions using the shared position basis; physics transforms also convert Y-yaw to/from `(x, y, z, w)` quaternions.
- Documented map east to +X, north to -Z, elevation to +Y, map heading direction, world yaw radians, metres, and floor-based cell boundaries.
- Added integration tests in the affected crates for map conversion, orientation, backend coordinate round trips, bounds, and stable cell calculations.

### Files changed

- `Cargo.toml`
- `crates/engine_core/src/lib.rs`
- `crates/engine_core/src/spatial.rs`
- `crates/engine_world/Cargo.toml`
- `crates/engine_world/src/lib.rs`
- `crates/engine_world/tests/coordinates.rs`
- `crates/engine_world/README.md`
- `crates/engine_renderer/src/lib.rs`
- `crates/engine_renderer/tests/renderer_api.rs`
- `crates/engine_physics/src/lib.rs`
- `crates/engine_physics/tests/world_coordinates.rs`
- This slice status record

### Verification

- `cargo test -p engine_core -p engine_world -p engine_renderer -p engine_physics` — passed; 17 tests passed across these packages, including all coordinate adapter tests.
- `cargo clippy -p engine_core -p engine_world -p engine_renderer -p engine_physics --all-targets` — completed; existing warnings remain for three unnecessary Jolt position casts in `engine_physics`.
- `cargo fmt --all -- --check` and `git diff --check` — passed.

### Acceptance criteria

- [x] Coordinate and unit conventions are written down and covered by tests.
- [x] Map, renderer, and physics position conversion helpers are implemented; position and physics yaw round trips are tested within tolerance.
- [x] World and world-cell IDs are independent from ECS entities and renderer mesh handles.

### Known limitations

- World rotation currently stores yaw only; pitch and roll are outside this slice's open-world ground-plane convention.
- Large-world origin rebasing and geospatial coordinates are deferred.
- Renderer descriptions do not yet apply world yaw to static blockout boxes; orientation conversion is available at the domain/physics boundary and renderer rotation support is deferred.

### Recommended next slice

- Slice 1.3 — World Cells and Static Blockout Data
