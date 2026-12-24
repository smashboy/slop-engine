# Slice 0.3 — Jolt Physics Adapter

**Status:** Complete
**Stage:** Stage 0  
**Goal:** Integrate Jolt behind an engine-owned physics API and prove basic rigid-body simulation.

## Dependencies

0.1

## Scope and implementation tasks

1. Evaluate available Rust Jolt bindings with a minimal build and simulation prototype.
2. Choose a binding based on maintenance, platform support, API coverage, and build complexity; record the decision in an ADR.
3. Define engine-owned physics types for handles, body descriptions, transforms, collision layers, and query results.
4. Implement create/destroy body, fixed-step update, transform retrieval, and a simple ground/collision test.
5. Document coordinate system, units, ownership, and thread constraints.

## Acceptance criteria

- [ ] A dynamic body falls and collides with a static ground body.
- [ ] Gameplay/world domain code does not use raw Jolt binding types.
- [ ] Physics updates using an explicit timestep.
- [ ] Coordinate and unit conventions are tested.

## Explicitly out of scope

- Full character controller, vehicles, ragdolls, or advanced physics materials.

## Completion record

### Implemented

- Selected `oxijolt` 2.0.1 over Jolt 5.7 and recorded the decision in ADR-004.
- Added an engine-owned physics facade with private Jolt types, engine-local body handles, box/sphere shapes, static/dynamic motion, static/moving collision layers, transforms, body creation/destruction, and explicit timestep stepping.
- Added input validation and actionable errors for body descriptions, steps, backend failures, and stale handles.
- Documented right-handed +Y-up coordinates, metres, seconds, world ownership, thread access, determinism limits, and native build behavior.
- Added a test where a dynamic sphere falls onto and remains supported by a static ground box.

### Files changed

- `Cargo.toml` and `Cargo.lock`
- `crates/engine_physics/Cargo.toml`
- `crates/engine_physics/src/lib.rs`
- `crates/engine_physics/README.md`
- `openworld-engine-ai-spec/decisions/ADR-004-jolt-rust-binding.md`
- This slice status record

### Verification

- `cargo fmt --all` — passed
- `cargo fmt --all -- --check` — passed
- `cargo check -p engine_physics --all-targets` — passed
- `cargo test -p engine_physics -- --test-threads=1` — passed; 3 tests passed
- The ground/body simulation uses an explicit 1/60 second step for 180 ticks and verified the sphere settled above the ground while falling along -Y.

### Acceptance criteria

- [x] A dynamic body falls and collides with a static ground body.
- [x] Gameplay/world domain code does not use raw Jolt binding types; the binding is a private implementation detail of `engine_physics`.
- [x] Physics updates using an explicit timestep in seconds.
- [x] Coordinate and unit conventions are tested: initial x/y/z transform round-trip, +Y-up gravity behavior, and metre-scale shapes/positions.

### Known limitations

- The initial engine API exposes boxes and spheres, with static and dynamic bodies and two default collision layers. Kinematic bodies, queries, character controllers, and advanced settings are deferred to their own slices.
- Physics is not promised bitwise deterministic across platforms.

### Recommended next slice

- Slice 0.4 — ECS Integration.
