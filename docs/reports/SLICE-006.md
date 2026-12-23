# SLICE-006 — Completion report

**Slice** SLICE-006  
**Status** complete  
**Commit/revision** No commit created. The workspace has no Git metadata.

## Files changed

- `engine/engine_render_api/` adds indexed triangle assets, instanced submission statistics and resource recreation.
- `providers/provider-render-raylib/` implements GPU instancing, base-color textures, material tint, alpha modes, resource ownership and the native renderer.
- The city example exercises instancing, resize, resource loss recovery and re-upload. The conformance example delegates the shared renderer suite to the native backend.
- `host/engine_host/` enables the native provider through its optional renderer feature. The host remains headless pending runtime composition.
- The boundary checker now rejects direct and transitive dependencies on Raylib from engine crates. Documentation, lockfile and fixtures were updated.

## Provider and environment

Raylib binding and `raylib-sys` 5.5.1 use vendored native Raylib 5.6-dev. The local run used Rust 1.100.1, Windows x64, MSVC, CMake 3.31.10, libclang 18.1.1 and Ninja 1.11.1.4. The machine reported an Intel Core i5-6500 and NVIDIA GeForce RTX 3060. The native log reports OpenGL 3.3 and NVIDIA driver 621.47.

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
.\scripts\raylib.cmd check -p engine_host --all-features --locked
.\scripts\raylib.cmd test -p provider-render-raylib --features native-raylib --all-targets --locked
.\scripts\raylib.cmd test -p provider-render-raylib --features native-raylib --doc --locked
.\scripts\raylib.cmd clippy -p provider-render-raylib --features native-raylib --all-targets --locked -- -D warnings
.\scripts\raylib.cmd run -p provider-render-raylib --features native-raylib --example renderer_conformance --locked
.\scripts\raylib.cmd build -p provider-render-raylib --features native-raylib --example city_instancing --release --locked
.\target\raylib-msvc\release\examples\city_instancing.exe --frames 60
.\target\raylib-msvc\release\examples\city_instancing.exe --frames 60 --individual
python scripts/check_raylib_city_benchmark.py target/raylib-city-instanced.json target/raylib-city-individual.json
```

## Tests and evidence

The workspace passed 32 Rust tests and four Python boundary tests. Native target tests passed six tests and one compile-fail thread-ownership test. The [shared conformance report](SLICE-006-conformance.json) passed both renderer cases. The city viewport was visually inspected with textured buildings, roads, trees and fog.

The release comparison used 10 warmup frames and 60 measured frames per mode. Both modes submitted 2,049 instances and 216,066 triangles. The [instanced capture](SLICE-006-instanced.json), [individual capture](SLICE-006-individual.json) and [native run log](SLICE-006-run.log) preserve the results. Workspace and temporary-file paths in the log were replaced with placeholders.

| Measurement | Individual | Instanced |
|---|---:|---:|
| Draw submissions | 3,074 | 11 |
| Instanced mesh submissions | 0 | 9 |
| Mean CPU submission | 37.77 ms | 6.14 ms |
| Mean frame time | 38.57 ms | 6.84 ms |
| Mean presentation | 0.60 ms | 0.43 ms |

The scene and camera path are identical in both modes. Draw submissions include the debug line. Timings are wall-clock measurements from one local run and exclude GPU execution time.

## Acceptance criteria

- **Pass** — The visible city renders through `RendererBackend`, including an embedded textured GLB, primitive meshes, lighting, fog and debug drawing.
- **Pass** — Engine dependency checks reject Raylib dependencies, including renamed optional target dependencies.
- **Pass** — The city benchmark reports matching scene counts, timing and a 99.64% reduction in draw submissions. The [comparison script](../../scripts/check_raylib_city_benchmark.py) checks the captures.
- **Pass** — Native runs verify resize dimensions, stale handles, missing assets, failed recreation cleanup, successful re-upload and repeated shutdown. The [run log](SLICE-006-run.log) records texture, model and shader unloading.

## Known limitations and portability

The adapter renders base-color textures. Other imported PBR maps are released but are not shaded. Transparency sorting uses object positions and does not resolve intersecting meshes. The renderer submits all frame items, so the benchmark includes off-screen geometry. Automatic device-loss detection, skinned playback, shadows, render targets and GPU timing remain unimplemented. Windows x64 was verified. Linux, macOS and Rust 1.85 remain unverified.

## Out-of-scope work

The second renderer and portability proof remain for SLICE-007. General asset import and runtime scene composition remain for their assigned slices.
