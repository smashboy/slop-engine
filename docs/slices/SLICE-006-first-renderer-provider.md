# SLICE-006 — First renderer provider: Raylib

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md`
- `SLICES_INDEX.md`

## Dependencies

005

## Goal

Implement the first production `RendererBackend` using Raylib.

## Non-goals

- No second renderer in this slice.
- No advanced post-processing or photorealistic rendering.
- No mesh or material authoring tools.

## Tasks

1. Create `provider-render-raylib` with Raylib native types private to the crate.
2. Implement asset upload, mesh/material path, cameras, basic lighting, fog, debug lines and instancing.
3. Implement normalized `RendererFrameStats` and resource-error reporting.
4. Keep Raylib window/thread ownership in the platform/render host adapter.
5. Add restart/resource-loss cleanup and asset re-upload tests.

## Acceptance criteria

- [ ] Baseline 3D scene renders through `RendererBackend`.
- [ ] Core/project/AI crates do not import Raylib crates.
- [ ] The city-prop instancing test reports measurable counts and timings.
- [ ] Shutdown and failure paths release native resources.
