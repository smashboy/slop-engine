# SLICE-005 — Completion report

**Slice** SLICE-005  
**Status** complete  
**Commit/revision** No commit created. The workspace has no Git metadata.

## Files changed

- `engine/engine_render_api/` defines portable frame, asset, material, lighting, fog and renderer lifecycle types.
- `providers/provider-render-raylib/` implements the opt-in native spike, shaders, resource ownership and an interactive scene.
- `scripts/` contains the Windows build wrapper, native CMake settings and deterministic GLB fixture generator.
- `Cargo.toml`, `Cargo.lock`, the dependency inventory, README and contract documentation were updated.

## Providers and versions

The adapter uses `raylib` and `raylib-sys` 5.5.1. The vendored native library reports Raylib 5.6-dev. The run used Rust 1.100.1, Windows x64, MSVC, CMake 3.31.10, libclang 18.1.1 and Ninja 1.11.1.4. The local machine reported an Intel Core i5-6500 and NVIDIA GeForce RTX 3060. The Raylib log reports OpenGL 3.3 and NVIDIA driver 621.47.

## Commands run

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
python scripts/check_boundaries.py
python -m unittest discover -s scripts/tests -v
python scripts/update_dependency_inventory.py --offline --check
python scripts/generate_raylib_spike_fixture.py --check
.\scripts\raylib.cmd test -p provider-render-raylib --features native-raylib --all-targets --locked
.\scripts\raylib.cmd test -p provider-render-raylib --features native-raylib --doc --locked
.\scripts\raylib.cmd clippy -p provider-render-raylib --features native-raylib --all-targets --locked -- -D warnings
.\scripts\raylib.cmd build -p provider-render-raylib --features native-raylib --example raylib_spike --locked
.\target\raylib-msvc\debug\examples\raylib_spike.exe --frames 180
```

## Tests and outputs

The workspace ran 32 Rust tests and three Python boundary tests. Native target tests passed two adapter tests and one canonical-scene test. A compile-fail test checks that the renderer cannot be moved to another thread. The interactive window was visually inspected with the GLB building, repeated trees, road markings and fog visible.

The 180-frame debug run produced [metrics](SLICE-005-metrics.json) and a [native run log](SLICE-005-run.log). Workspace and temporary-file paths in the log were replaced with placeholders. The scene used 5 assets, 85 submitted instances, 90 logical draw calls and 11,822 triangles. Time to first frame was 744.50 ms, average CPU submission 6.73 ms, average presentation 0.12 ms, average frame 6.87 ms and maximum frame 8.83 ms. Peak process working set was 132,812,800 bytes. These timings are one local run and exclude GPU execution time and GPU memory.

## Acceptance criteria

- **Pass** — The canonical engine-owned frame rendered the imported GLB, primitives, lighting, fog and debug line. The [run log](SLICE-005-run.log) records model loading, shader compilation and GPU uploads. The scene was also inspected in the desktop window.
- **Pass** — The bounded run rejected duplicate uploads, stale resources and missing meshes. It requested a resize, rendered afterward, shut down twice, reopened the window and re-uploaded assets. The log records model and shader unloading and successful window closure. The resize request was exercised without a separate assertion of the final dimensions.
- **Pass** — The [metrics](SLICE-005-metrics.json) and [renderer notes](../RENDERER_SPIKE.md) record counts, timing, process memory, prerequisites and capability gaps.

## Known limitations and portability notes

The spike submits repeated models individually and does not implement GPU instancing. It accepts color-only, self-contained GLB data. Textures, skinned animation, shadows, render targets, GPU timing and GPU memory reporting remain unimplemented. The GLB is temporarily staged to a file for Raylib's loader. The native build was verified on Windows x64 only. Rust 1.85, Linux and macOS remain unverified. The Windows wrapper works around a local MSVC native PDB mismatch.

## Out-of-scope work intentionally not done

Production renderer behavior, instancing and a general asset import pipeline remain for their assigned slices.
