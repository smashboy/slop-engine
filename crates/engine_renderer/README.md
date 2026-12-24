# engine_renderer

`Renderer` owns Raylib's window, frame guards, camera conversion, static mesh submission, uploaded cell models, and debug drawing. Public camera, mesh, material, transform, handle, vector, color, and primitive descriptions are engine-owned; Raylib types do not cross this crate boundary.

## Blockout scene API

`StaticMesh` pairs a frame-owned `MeshDescription` (box or horizontal ground plane), a `RenderTransform` (translation and scale), and a neutral `MaterialDescription`. Pass these values to `Renderer::render_scene`; they are borrowed for the call. Cell models use `upload_cell_model` to load and upload source models on the renderer-owning thread. The returned opaque `RenderMeshHandle` remains active until `unload_cell_mesh` drops its Raylib model and GPU resources on that same thread.

The blockout example uses `CameraController`: right mouse drag orbits, middle drag pans parallel to the camera view, and wheel input zooms smoothly. `MeshLodConfig` describes pre-authored model paths, increasing transition distances, and an anti-flicker hysteresis width. A per-object `LodSelector` keeps its current level inside the hysteresis band. The bootstrap loads a roofed house and LOD variants, then draws only the selected handle and reports its level and distance in the overlay. Its distant cluster proxy uses two simplified boxes matching the center house and east tower. Missing model files return an upload error that includes the LOD level and source path.

`CameraFrustum` performs conservative six-plane tests against `RenderBounds` AABBs for frame meshes and uploaded models with explicit bounds. `render_culled_scene` returns visible, culled, and proxy submission counts. `RenderProxyGroup` substitutes one configured far model for its member models; when no proxy handle is supplied, visible members remain the fallback.

`DayNightLighting::from_hour` derives sky color, ambient tint, sun direction, and sun intensity from the shared `engine_core::time::WorldClock`. The bootstrap starts at 08:00; press `P` to pause/resume, `=` to double the time scale, and `-` to halve it. The renderer projects visible bounded objects away from the sun onto a ground plane. The overlay reports the number of projected casters. This is an AABB silhouette approximation without self-shadowing or a shadow map.

`RenderPrimitive` supports grid, RGB axes, wire bounds, and cubes. It also registers two sample `engine_world` cells and draws their bounds through renderer-neutral debug primitives. The streaming example prepares cell sources on a worker, uploads models on the renderer thread, removes distant handles, and shows state/failure diagnostics in a 2D overlay. The renderer validates scene dimensions and stale handles before issuing backend draws.

Run the scene with:

```text
cargo run -p engine_renderer --example bootstrap
```

For the larger Jolt integration scene, run:

```text
cargo run -p engine_renderer --example physics_playground
```

The physics playground has three raised catch platforms, perimeter rails, and
81 mixed box and sphere bodies dropped in layers. It renders directional
shadows on the floor and platform surfaces. Its overlay reports fixed ticks,
per-frame physics steps, frame time, FPS, body height, render submissions, and
shadow casters.

## Thread ownership

Create, use, and drop `Renderer` on the main thread. Raylib's `RaylibThread` token is thread-bound, and window/GPU work stays in this crate. The bootstrap can be run with `cargo run -p engine_renderer --example bootstrap` on a machine with the platform build prerequisites installed.

## Build constraints

This crate uses `raylib` 6.0. The binding requires Rust 1.88 or newer, builds its vendored C library with CMake, and runs bindgen against `libclang.dll`. Windows builds use the Visual Studio generator and require the MSVC C++ build tools. If LLVM's `bin` directory is not on `PATH`, set `LIBCLANG_PATH` to that directory. The binding's no-build mode is for externally supplied Raylib link libraries and is not enabled for this workspace.
