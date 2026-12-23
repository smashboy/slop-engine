# Raylib renderer capability spike

This document records SLICE-005. The current implementation and commands are in [Raylib renderer](RENDERER.md).

SLICE-005 renders a small street scene through the engine-owned `RenderFrame` and `RendererBackend` contract. The scene contains a self-contained, color-only GLB building, repeated trees and road markings, four generated primitive types, a directional light, distance fog and a debug line. Raylib types stay in `provider-render-raylib`.

## Run on Windows

Install the Rust MSVC toolchain, Visual Studio 2022 C++ Build Tools and Windows SDK. The wrapper defaults to the Build Tools location. Set `RAYLIB_VCVARS` to the path of your `vcvars64.bat` if Visual Studio is installed elsewhere.

Create the isolated build-tools environment from the repository root. It already exists in this workspace.

```powershell
python -m venv .tools/raylib
.\.tools\raylib\Scripts\python.exe -m pip install cmake==3.31.10 libclang==18.1.1 ninja==1.11.1.4
```

Open the scene and keep it running until Escape or window close.

```powershell
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example raylib_spike --locked
```

Run the bounded lifecycle and timing check with a real desktop available.

```powershell
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example raylib_spike --locked -- --frames 180
```

The wrapper configures MSVC, CMake, libclang and Ninja for that command. The workspace-local tools and build outputs are ignored by Git. Native compilation is opt-in through `native-raylib`, so ordinary workspace checks do not require the C toolchain. The wrapper strips native debug PDB flags to work around the local MSVC `C1902` mismatch. Rust debug information remains enabled.

## Contract and lifecycle

`RenderAsset` describes a primitive or contains self-contained GLB bytes. `RenderFrame` carries a camera, environment, material tints, transformed items and debug lines. The adapter validates input, caches uploaded models by `AssetId` and returns opaque resource handles. It owns the Raylib window, shader and models on the initializing thread. Models and shader are released before the window closes.

The bounded run exercises duplicate upload rejection, stale handles, missing mesh rejection, a resize request followed by rendering, repeated shutdown, window reinitialization and asset re-upload. The interactive run writes `target/raylib-spike-interactive.json` on exit. The bounded run writes `target/raylib-spike-run.json`.

## Measurements and limits

Time to first frame runs from example startup through the first completed presentation. CPU submission includes frame validation, resource lookup, shader setup and drawing commands. Presentation measures the end-of-drawing scope, including swap and event polling. Frame time also includes scene construction. These are wall-clock timings and do not measure GPU execution. Draw calls count logical mesh and debug-line submissions, which can differ from driver calls. Peak memory is process working set on Windows and excludes GPU memory.

At the end of SLICE-005 the spike drew repeated models individually and accepted color-only GLB files. SLICE-006 adds GPU instancing, embedded base-color textures and texture ownership. The preview uses a smooth distance fog curve. Native support has been exercised on Windows x64 only. See the [completion report](reports/SLICE-005.md) for evidence and results.

The checked-in building can be regenerated with `python scripts/generate_raylib_spike_fixture.py` and checked with the same command plus `--check`.
