# engine_renderer

`Renderer` owns Raylib's window, frame guards, camera conversion, static mesh submission, and debug primitive drawing. Public camera, mesh, material, transform, vector, color, and primitive descriptions are engine-owned; Raylib types do not cross this crate boundary.

## Blockout scene API

`StaticMesh` pairs a frame-owned `MeshDescription` (box or horizontal ground
plane), a `RenderTransform` (translation and scale), and a neutral
`MaterialDescription`. Pass these values to `Renderer::render_scene`; they are
borrowed for the call and the initial backend retains no GPU resource handles.
If a later renderer adds cached/uploaded meshes or materials, that API must
introduce explicit owned handles and release semantics.

The blockout example uses `CameraController`: right mouse drag orbits, middle
drag pans, and wheel input zooms. `RenderPrimitive` supports grid, RGB axes,
wire bounds, and cubes. It also registers two sample `engine_world` cells and
draws their bounds through renderer-neutral debug primitives. The renderer
validates scene dimensions and returns actionable `EngineError` values before
issuing backend draws.

Run the scene with:

```text
cargo run -p engine_renderer --example bootstrap
```

## Thread ownership

Create, use, and drop `Renderer` on the main thread. Raylib's `RaylibThread` token is thread-bound, and window/GPU work stays in this crate. The bootstrap can be run with `cargo run -p engine_renderer --example bootstrap` on a machine with the platform build prerequisites installed.

## Build constraints

This crate uses `raylib` 6.0. The binding requires Rust 1.88 or newer, builds its vendored C library with CMake, and runs bindgen against `libclang.dll`. Windows builds use the Visual Studio generator and require the MSVC C++ build tools. If LLVM's `bin` directory is not on `PATH`, set `LIBCLANG_PATH` to that directory. The binding's no-build mode is for externally supplied Raylib link libraries and is not enabled for this workspace.
