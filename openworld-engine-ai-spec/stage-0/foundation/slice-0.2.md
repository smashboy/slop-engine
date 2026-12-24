# Slice 0.2 — Raylib Window and Renderer Bootstrap

**Status:** Complete
**Stage:** Stage 0  
**Goal:** Open a window and render a minimal 3D scene through an engine-owned renderer boundary.

## Dependencies

0.1

## Scope and implementation tasks

1. Prototype the selected Rust Raylib binding and record build/platform constraints.
2. Create an engine-owned renderer facade for initialization, frame begin/end, camera submission, and basic mesh/material drawing.
3. Keep Raylib handles and calls inside engine_renderer or its backend module.
4. Add a minimal 3D camera and debug primitive drawing.
5. Document main-thread ownership requirements for window and GPU operations.

## Acceptance criteria

- [ ] Application opens a window and renders a 3D test scene.
- [ ] Engine gameplay/domain crates do not import Raylib types.
- [ ] Renderer shutdown is clean.
- [ ] Basic errors are returned/reported rather than hidden behind panics.

## Explicitly out of scope

- Material editor, lighting pipeline, asset streaming, or production renderer features.

## Completion record

### Implemented

- Added `engine_renderer::Renderer`, an engine-owned facade for window lifetime, frame begin/end, camera submission, and cube/grid debug primitives.
- Added engine-owned camera, vector, color, and render primitive types. Raylib handles and types remain private to `engine_renderer`.
- Added a bootstrap example that opens a window and draws a grid and two cubes.
- Documented main-thread ownership and Raylib build constraints.

### Files changed

- `Cargo.toml` — raised workspace MSRV to Rust 1.88, required by Raylib 6.0
- `Cargo.lock` — pinned resolved Raylib and native build dependencies
- `crates/engine_renderer/Cargo.toml`
- `crates/engine_renderer/README.md`
- `crates/engine_renderer/src/lib.rs`
- `crates/engine_renderer/examples/bootstrap.rs`
- This slice status record

### Verification

- `cargo fmt --all` — passed
- `cargo fmt --all -- --check` — passed
- `cargo check --workspace --all-targets` — passed with Raylib 6.0 and its native library built using MSVC
- `cargo test --workspace` — passed; all 3 unit tests passed
- `cargo run -p engine_renderer --example bootstrap` — passed; window opened and Raylib initialized OpenGL 3.3
- Manual window verification — grid and two colored cubes rendered; closing the window completed cleanly and Raylib logged resource release and `Window closed successfully`

### Acceptance criteria

- [x] Application opens a window and renders a 3D test scene
- [x] Engine gameplay/domain crates do not import Raylib types — Raylib is only a dependency of `engine_renderer`
- [x] Renderer shutdown is clean — verified by closing the example window and observing Raylib unload resources and close successfully
- [x] Basic errors are returned/reported rather than hidden behind panics — invalid configuration and camera projection inputs return `EngineError`; Raylib 6.0's `build()` itself is infallible at the Rust API level

### Known limitations

- MSVC emitted non-fatal linker warning LNK4098 about conflicting default runtime libraries while linking the test and example binaries.
- Raylib 6.0's builder API does not return initialization errors; backend-level window creation failures are outside the facade's current error path. Invalid engine-side window and camera inputs return `EngineError`.

### Recommended next slice

- Slice 0.3 — Jolt Physics Adapter.
