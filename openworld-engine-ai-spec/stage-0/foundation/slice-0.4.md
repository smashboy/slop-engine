# Slice 0.4 — ECS Integration

**Status:** Complete
**Stage:** Stage 0  
**Goal:** Integrate a standalone ECS and define a small engine scheduling convention.

## Dependencies

0.1

## Scope and implementation tasks

1. Prototype Bevy ECS as a standalone dependency without adopting the full Bevy engine.
2. Define entity/component ownership and a minimal schedule for startup, fixed update, and frame update.
3. Add a transform component or clearly document why transforms belong elsewhere.
4. Add a test that creates entities, queries components, and runs a system.
5. Document the rule that ECS entity IDs are transient runtime identity, not persistent domain IDs.

## Acceptance criteria

- [ ] ECS systems execute in a documented schedule.
- [ ] Unit/integration test creates and queries entities successfully.
- [ ] No renderer/physics backend types leak into foundational domain components.
- [ ] Persistent ID versus ECS ID distinction is documented.

## Explicitly out of scope

- Building the complete runtime scheduler or parallel simulation architecture.

## Completion record

### Implemented

- Added standalone `bevy_ecs` 0.17.3 with default features disabled and only `std` and `multi_threaded` enabled. This release supports the workspace's Rust 1.88 floor.
- Added `EngineSchedules` with startup, fixed-update, and frame-update schedules. The host owns the clock and invokes startup once, fixed update per simulation tick, and frame update per rendered frame.
- Added engine-owned `Transform` and `Vec3` components with no renderer or physics backend types.
- Documented component ownership and that ECS entities are transient runtime handles, distinct from persistent domain IDs.
- Added tests covering entity creation, component querying, system execution, and startup entity creation.

### Files changed

- `Cargo.toml` and `Cargo.lock`
- `crates/engine_ecs/Cargo.toml`
- `crates/engine_ecs/src/lib.rs`
- `crates/engine_ecs/README.md`
- This slice status record

### Verification

- `cargo fmt --all` — passed
- `cargo test -p engine_ecs` — passed; 2 unit tests and doc tests passed

### Acceptance criteria

- [x] ECS systems execute in the documented startup, fixed-update, and frame-update schedule convention.
- [x] Unit tests create and query entities successfully and run scheduled systems.
- [x] Foundational ECS components use engine-owned data and do not expose renderer or physics backend types.
- [x] Persistent domain IDs are documented as distinct from transient ECS entity IDs.

### Known limitations

- The host must call startup exactly once and choose the fixed timestep/catch-up policy. This slice does not implement a complete runtime scheduler.
- `Transform` is runtime state only; persistent world transforms remain the responsibility of domain records.

### Recommended next slice

- Slice 0.5 — Runtime Main Loop
