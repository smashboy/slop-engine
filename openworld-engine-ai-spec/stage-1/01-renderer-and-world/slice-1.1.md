# Slice 1.1 — Basic 3D Scene Renderer

**Status:** Not started  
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

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
