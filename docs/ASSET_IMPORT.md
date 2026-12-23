# Asset import

SLICE-008 adds the engine-owned asset catalog and the glTF importer. The catalog stores persistent IDs, project-relative source paths, hashes, metadata, previews and import warnings. Cooked content and renderer handles can be regenerated.

## Import and move sources

Create a `SourcePath` relative to the project root and pass it to `AssetCatalog::import` with a `GltfImporter`. Save the result of `to_json` with the project and restore it with `from_json`. Reimporting the same path preserves its ID. After moving a source and its referenced files, call `relocate` with the existing ID and the new path. A failed import leaves the catalog unchanged.

The source hash includes the source bytes and any external glTF resources. Relative references are resolved from the glTF file. The importer also accepts base64 data URIs and packages buffers and images into a self-contained GLB.

## Preview a model

On Windows, with the [Raylib build tools](RENDERER_SPIKE.md#run-on-windows) installed, run

```powershell
.\scripts\raylib.cmd run -p provider-asset-gltf --features raylib-preview --example asset_preview --locked
```

The window shows the supplied city GLB. To preview another project-relative model, pass `--project ROOT --source path/to/model.gltf` after `--`. Add `--frames 5` for a bounded run. Close the window to exit interactive mode.

The example uploads through `RenderAssetCache`. Unchanged source hashes reuse the existing resource. Changed assets release the old resource before uploading a replacement. Clear the cache before renderer shutdown, or call `forget_after_shutdown` after the renderer has released its resources.

## Supported data

- GLB and glTF 2.0 models with PNG or JPEG images. Bounds use the selected scene's transformed positions.
- Material metadata includes base color, texture index, metallic and roughness factors, alpha mode and double-sided state.
- Skeletons and animation clips expose joint counts, inverse-bind presence, clip duration, channel counts and interpolation.
- PNG and JPEG images produce RGBA8 content and a thumbnail. WAV and Ogg Vorbis files provide audio metadata and duration.

Import warnings identify data the current renderer cannot fully display, including normal and emissive maps, metallic/roughness data, skinning and animation playback. Unsupported required glTF extensions or image formats fail import. Standalone audio playback and animation playback remain outside this slice.

## Verification

```powershell
python scripts/generate_asset_import_fixtures.py --check
cargo test -p provider-asset-gltf -p engine_render_api --locked
.\scripts\raylib.cmd run -p provider-asset-gltf --features raylib-preview --example asset_preview --locked -- --project . --source providers/provider-asset-gltf/fixtures/city.gltf --frames 5
```
