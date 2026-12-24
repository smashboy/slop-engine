# Slice 1.1 — Basic 3D Scene Renderer

**Status:** Complete
**Stage:** Stage 1  
**Goal:** Render meshes, basic materials, a camera, and debug primitives through the engine renderer API.

## Dependencies

Stage 0: 0.2, 0.4

## Scope and implementation tasks

1. Define minimal engine-owned mesh/material/transform/camera render descriptions.
2. Implement static mesh submission and a simple neutral material.
3. Add a basic camera controller for editor/runtime testing.
4. Add debug grid, axes, bounds, and primitive drawing.
5. Create a small scene with boxes and a ground plane.

## Acceptance criteria

- [ ] A test scene renders from a controllable 3D camera.
- [ ] World/domain code submits engine render descriptions rather than invoking Raylib directly.
- [ ] Mesh and material lifetime is explicit and documented.
- [ ] Basic renderer errors are visible in logs/diagnostics.

## Explicitly out of scope

- PBR material authoring, final style profile, advanced lighting, or streaming.

## Completion record

### Implemented

- Added engine-owned static mesh, neutral material, render transform, and camera input/controller descriptions.
- Added box and ground-plane submission plus grid, axes, bounds, and cube debug primitives behind `engine_renderer`.
- Updated the bootstrap example to render a ground plane and two whitebox structures from an orbit camera (right drag, middle drag, wheel zoom).
- Documented that scene descriptions are borrowed for a frame and the current backend retains no GPU mesh/material handles.
- Moved renderer API checks to `crates/engine_renderer/tests/renderer_api.rs` so tests exercise the public API separately from implementation.

### Files changed

- `crates/engine_renderer/src/lib.rs`
- `crates/engine_renderer/examples/bootstrap.rs`
- `crates/engine_renderer/tests/renderer_api.rs`
- `crates/engine_renderer/README.md`
- This slice status record

### Verification

- `cargo fmt --all -- --check` — passed.
- `cargo test -p engine_renderer` — passed; 5 renderer API integration tests passed.
- `cargo run -p engine_renderer --example bootstrap` — passed; Raylib opened an OpenGL 3.3 window and initialized successfully.
- Manual scene inspection — confirmed the ground plane, two whitebox structures, grid, axes, and bounds rendered. Mouse-wheel zoom visibly changed the camera distance; orbit/pan input behavior is covered by the camera controller API test.
- `git diff --check` — passed.

### Acceptance criteria

- [x] Controllable camera scene rendered and manually inspected.
- [x] Render descriptions and Raylib calls stay behind the engine renderer API.
- [x] Mesh/material lifetime is explicit: descriptions are borrowed for one call; no persistent GPU handles are created in this slice.
- [x] Invalid scene descriptions return actionable renderer errors.

### Known limitations

- Static geometry is currently a box or ground plane. Rotation, imported mesh resources, lighting, and cached GPU resource handles are deferred.
- Static geometry is currently a box or ground plane. Rotation, imported mesh resources, lighting, and cached GPU resource handles are deferred.

### Recommended next slice

- Slice 1.2 — World Coordinates and Domain Model.
