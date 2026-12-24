# Slice 0.2 — Raylib Window and Renderer Bootstrap

**Status:** Not started  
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

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
