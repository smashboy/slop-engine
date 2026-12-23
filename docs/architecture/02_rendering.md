# 02 — Rendering Architecture (Raylib first)

## Decision

Use Raylib as the initial 3D renderer. Keep it inside `provider-render-raylib`; the rest of the engine submits an immutable engine-owned `RenderFrame`. The initial visual target is GTA: San Andreas-era complexity, not modern high-end realism.

## Render extraction

Simulation/world data is transformed into an immutable engine-owned `RenderFrame` snapshot. It includes cameras, render items, instance transforms, material/texture AssetIds, lights, environment values, debug primitives and per-item bounds/LOD hints. The renderer never queries ECS storage directly.

## Raylib adapter responsibilities

- Own Raylib window/render-thread lifecycle and all native handles.
- Maintain private mesh/material/texture caches keyed by AssetId + source hash.
- Upload imported GLB/image assets and recreate GPU resources after device/context loss.
- Implement mesh and skinned-mesh playback, basic materials, lighting, simple shadowing, fog and instancing.
- Implement frustum culling, LOD selection and draw batching where supported and measurable.
- Return normalized `RendererFrameStats` (visible objects, instances, batches, draws, triangles, upload bytes, CPU submit time and GPU timing where available).

Never expose `raylib::Model`, `Texture2D`, `Shader`, `RaylibHandle` or native GL types outside the adapter. Raylib's Rust handle is thread-affine; keep calls on its owning host thread.

## Future second renderer

`wgpu` is the planned second-provider candidate if we need more explicit GPU resource/batching control. It consumes the same RenderFrame and project assets. It is not part of the initial implementation milestone. Add it only after Raylib is working and the provider contract has conformance tests.

## Density strategy

60 FPS is not obtained by drawing every object individually. Use instancing for repeated props, compatible material batching, spatial partitions, frustum culling, render LOD, static geometry grouping and asynchronous asset streaming. Add occlusion strategies only after captures show value. Keep simulation density independent from render density.

## UI composition

The egui observer UI is rendered through `provider-ui-egui-raylib`, not inside game scene data. The bridge owns egui input/output conversion and overlay composition. This bridge can be replaced independently from the renderer's core scene submission API.

## Simplicity target

No ray tracing, photorealistic global illumination, complex render graph or mandatory high-end PBR. Implement the smallest feature set that supports the target game and measured city benchmark.
