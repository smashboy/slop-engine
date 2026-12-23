# SLICE-008 — Completion report

**Slice** SLICE-008  
**Status** complete  
**Commit/revision** No commit created. The workspace has no Git metadata.

## Files changed

- `engine/engine_asset_api/` defines the importer contract, project-relative paths, persistent catalog, metadata and previews.
- `providers/provider-asset-gltf/` imports glTF/GLB, images and audio metadata, packages external resources and reports unsupported data.
- `engine/engine_render_api/` adds a disposable, source-hash-based model upload cache.
- The asset preview example renders imported models with Raylib. Deterministic fixtures and integration tests cover reloading, relocation, resource hashing, metadata and errors.
- The workspace lockfile, dependency inventory, slice index and [asset import guide](../ASSET_IMPORT.md) were updated.

## Providers and versions

The importer uses gltf 1.4.1, image 0.25.9, sha2 0.10.9, base64 0.22.1, hound 3.5.1 and lewton 0.10.2. The preview uses the existing Raylib 5.5.1 binding and native Raylib 5.6-dev. Windows x64 was verified locally. Other platforms remain unverified.

## Commands run

```powershell
cargo fmt --all -- --check
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
python scripts/check_boundaries.py
python -m unittest discover -s scripts/tests -v
python scripts/generate_asset_import_fixtures.py --check
python scripts/update_dependency_inventory.py --offline --check
.\scripts\raylib.cmd clippy -p provider-asset-gltf --features raylib-preview --all-targets --locked --offline -- -D warnings
.\scripts\raylib.cmd build -p provider-asset-gltf --features raylib-preview --example asset_preview --locked --offline
.\target\raylib-msvc\debug\examples\asset_preview.exe --frames 5
.\target\raylib-msvc\debug\examples\asset_preview.exe --project . --source providers/provider-asset-gltf/fixtures/city.gltf --frames 5
```

## Tests and outputs

Workspace tests, Clippy, formatting, dependency boundaries, four Python tests and fixture and inventory checks passed. Seven importer integration tests cover supplied GLB, external resources, multiple embedded buffers, catalog relocation, rig metadata, image/audio previews and failed imports. The renderer cache test covers reuse, replacement, clearing and re-upload after shutdown.

The supplied GLB was inspected in the native preview window. Both it and the external glTF rendered five frames successfully. The [native run log](SLICE-008-native.log) records loading and cleanup.

## Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| Supplied GLB loads and previews | Pass | Native preview visually inspected and bounded run completed. |
| Stable IDs across reload and relocation | Pass | Catalog round-trip and source move integration test. |
| Unsupported material and animation data reported | Pass | Normal-map, skinning and animation warnings checked by integration tests. |

## Known limitations and portability notes

The renderer displays static models with its supported material features. Skinning, animation playback and several PBR maps produce import warnings. WAV metadata and PNG thumbnails were tested with generated fixtures. Ogg Vorbis and JPEG support were compiled and remain without dedicated fixtures. The catalog requires an explicit relocation call after a source moves.

## Out-of-scope work

Mesh, texture, rig and animation authoring, runtime animation playback, audio playback and world persistence remain outside this slice. SLICE-007 and SLICE-014 remain skipped.
