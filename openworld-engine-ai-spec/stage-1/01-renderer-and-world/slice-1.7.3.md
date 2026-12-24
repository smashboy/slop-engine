# Slice 1.7.3 — Runtime Physics Integration and Demo

**Status:** Complete
**Stage:** Stage 1
**Goal:** Connect the existing Jolt physics adapter to the runtime fixed-step loop and demonstrate physics-driven transforms in the renderer bootstrap.

## Scope and implementation tasks

1. Add an engine-runtime-owned physics simulation wrapper over `engine_physics::PhysicsWorld`.
2. Advance physics through the shared fixed-tick accumulator using an explicit fixed timestep.
3. Provide body create/destroy and transform-read APIs suitable for renderer or ECS synchronization.
4. Update the bootstrap with a static collision floor and several dynamic rigid-body boxes rendered from physics transforms.
5. Add separate runtime integration tests for fixed-step partitioning and a falling body collision.

## Acceptance criteria

- [x] Runtime owns and advances the physics world at fixed rate.
- [x] A dynamic body falls and collides with static ground in an integration test.
- [x] Different frame partitions with equal elapsed time produce the same fixed tick count.
- [x] Bootstrap visibly renders dynamic bodies at transforms read from physics.
- [x] Physics integration tests live outside implementation source files.

## Explicitly out of scope

- ECS component scheduling, character controllers, contact event plumbing, interpolation, and larger performance benchmarking.

## Completion record

### Completion record

- **Files:** `crates/engine_runtime/Cargo.toml`, `crates/engine_runtime/src/lib.rs`, `crates/engine_runtime/tests/physics_runtime.rs`, `crates/engine_runtime/tests/frame_diagnostics.rs`, `crates/engine_runtime/README.md`, `crates/engine_physics/src/lib.rs`, `crates/engine_physics/README.md`, `crates/engine_renderer/src/lib.rs`, `crates/engine_renderer/tests/renderer_api.rs`, `crates/engine_renderer/examples/bootstrap.rs`, `crates/engine_renderer/examples/physics_playground.rs`, `crates/engine_renderer/README.md`, and this record.
- **Verification:** `cargo test -p engine_physics -p engine_runtime -p engine_renderer`, checks for both renderer examples, `cargo clippy -p engine_runtime -p engine_physics -p engine_renderer --all-targets`, `cargo fmt --all -- --check`, and `git diff --check`. The live bootstrap showed three colored boxes falling and stacking. The expanded physics playground showed 81 mixed boxes and spheres interacting with three raised catch platforms and rails, along with visible shadows, FPS, and frame time.
- **Limitations:** Runtime currently exposes body creation, destruction, fixed stepping, and transform reads; it does not yet schedule physics through ECS components or interpolate render transforms. Box rotation is simulated by physics but the blockout renderer currently draws axis-aligned boxes.
