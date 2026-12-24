# engine_renderer

`Renderer` owns Raylib's window, frame guards, camera conversion, and debug primitive submission. The public camera, vector, color, and primitive types are engine-owned; Raylib types do not cross this crate boundary.

## Thread ownership

Create, use, and drop `Renderer` on the main thread. Raylib's `RaylibThread` token is thread-bound, and window/GPU work stays in this crate. The bootstrap can be run with `cargo run -p engine_renderer --example bootstrap` on a machine with the platform build prerequisites installed.

## Build constraints

This crate uses `raylib` 6.0. The binding requires Rust 1.88 or newer, builds its vendored C library with CMake, and runs bindgen against `libclang.dll`. Windows builds use the Visual Studio generator and require the MSVC C++ build tools. If LLVM's `bin` directory is not on `PATH`, set `LIBCLANG_PATH` to that directory. The binding's no-build mode is for externally supplied Raylib link libraries and is not enabled for this workspace.
