# Raylib renderer

SLICE-006 implements the first `RendererBackend` in `provider-render-raylib`. The native adapter owns the window, shaders, meshes and textures on the initializing thread. Engine code supplies portable assets and `RenderFrame` values.

## View the city

The [Windows tool setup](RENDERER_SPIKE.md#run-on-windows) is already installed in this workspace. Run the following from the repository root.

```powershell
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example city_instancing --locked
```

The scene stays open until Escape or window close. It contains 256 buildings with embedded base-color textures, trees and road markings.

## Renderer behavior

- Uploads support indexed triangles with generated flat normals, primitives and self-contained GLB files with embedded images.
- Opaque items are batched by asset, material and transform handedness. Each mesh uses GPU instancing, with batches capped at 16,384 transforms.
- The shader applies base-color textures, material tint, ambient and directional lighting, fog and glTF alpha modes. Blended objects are drawn individually in distance order with depth writes disabled.
- `RendererFrameStats` counts submitted instances, triangles, mesh batches, instanced mesh batches and debug-line submissions. Timings cover CPU submission and presentation.
- `recreate` shuts down the old window and resources, initializes a new window and uploads the supplied canonical assets. Failure leaves the renderer shut down. Old handles remain invalid.

The adapter owns loaded textures and releases them before closing the window. It supports base-color rendering for embedded images. Metallic, roughness, normal and occlusion maps are loaded by Raylib when present and released with the model, but the current shader does not use them. Transparent sorting uses object positions and does not resolve intersecting transparent meshes. Skinned playback, shadows, render targets, GPU timing and automatic device-loss detection remain outside this slice.

## Verify

The shared conformance runner opens native windows on the main thread. The city runs additionally check resize, failed recreation cleanup, successful re-upload and stale handles.

```powershell
.\scripts\raylib.cmd test -p provider-render-raylib --features native-raylib --all-targets --locked
.\scripts\raylib.cmd test -p provider-render-raylib --features native-raylib --doc --locked
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example renderer_conformance --locked
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example city_instancing --release --locked -- --frames 60
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example city_instancing --release --locked -- --frames 60 --individual
python scripts/check_raylib_city_benchmark.py target/raylib-city-instanced.json target/raylib-city-individual.json
```

The bounded runs use ten warmup frames and an identical camera path. The individual mode submits one instance per mesh call for comparison. Frame time includes scene construction. CPU submission includes validation, grouping and draw submission. These wall-clock measurements do not include GPU execution time. Results depend on hardware, driver, window presentation and system load.

The [completion report](reports/SLICE-006.md) contains the recorded captures and native evidence. The [earlier spike](RENDERER_SPIKE.md) remains available for historical context.
