# SLICE-005 — Raylib renderer capability spike

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md`
- `SLICES_INDEX.md`

## Dependencies

003, 004

## Goal

Prove that the selected Raylib library and Rust binding can implement the engine's initial rendering workload through the engine-owned `RenderFrame` contract.

## Non-goals

- Do not compare or implement wgpu as the first renderer in this slice.
- Do not add a complete renderer or advanced graphics effects.
- Do not expose Raylib types outside the adapter.

## Tasks

1. Build a small `provider-render-raylib` spike using the selected `raylib` Rust binding.
2. Create the canonical test scene: one camera, imported GLB, repeated props, a small set of unique meshes, basic materials, fog and a simple light.
3. Verify render-thread ownership, shutdown, resize, asset upload and resource cleanup.
4. Record time-to-first-frame, CPU submission time, frame time, counts, memory and integration friction.
5. Record exact Rust/Raylib versions and platform/build prerequisites.

## Acceptance criteria

- [ ] The canonical `RenderFrame` is rendered without native Raylib types escaping the adapter.
- [ ] Window lifecycle and error-path cleanup pass.
- [ ] Baseline metrics and known capability gaps are documented.

## Deliverables

Working spike, tests and a short report. Do not mark the slice complete without a run log and evidence.
