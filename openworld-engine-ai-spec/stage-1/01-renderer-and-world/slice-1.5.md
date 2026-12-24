# Slice 1.5 — Basic Mesh LOD

**Status:** Complete
**Stage:** Stage 1  
**Goal:** Select among pre-authored mesh representations according to camera distance and configured thresholds.

## Dependencies

1.1, 1.4

## Scope and implementation tasks

1. Define mesh LOD asset references and per-object distance thresholds.
2. Implement LOD selection with hysteresis or another documented anti-flicker policy.
3. Add debug visualization of selected LOD.
4. Use simple test meshes with visibly different complexity.
5. Keep LOD selection independent from persistent world identity.

## Acceptance criteria

- [ ] Objects switch between at least three configured representations as camera distance changes.
- [ ] LOD transitions do not flicker excessively around thresholds.
- [ ] Debug view identifies selected LOD.
- [ ] Missing LOD references produce validation errors or documented fallback behavior.

## Explicitly out of scope

- Automatic mesh simplification, complex HLOD generation, texture streaming, or impostors.

## Completion record

### Implemented

- Added `MeshLodConfig` and `LodRepresentation` for pre-authored model references, near-to-far transition distances, and validated hysteresis bands.
- Added per-object `LodSelector` state. It switches across levels on outward/inward thresholds with a symmetric hysteresis band and does not use world or ECS identity.
- Integrated a three-model LOD object into the bootstrap scene. It loads detailed house, box, and low-poly proxy assets; the renderer submits only the selected handle and the overlay reports level, distance, and thresholds.
- Missing and empty model references fail with an LOD level and asset-path diagnostic; no fallback silently hides asset errors.
- Added separate renderer API tests for all three levels, hysteresis behavior, independent selectors, invalid config, and invalid camera distance.

### Files changed

- `crates/engine_renderer/src/lib.rs`
- `crates/engine_renderer/tests/renderer_api.rs`
- `crates/engine_renderer/examples/bootstrap.rs`
- `crates/engine_renderer/README.md`
- `assets/blockout/lod0_detailed_house.obj`
- `assets/blockout/lod2_low_poly_proxy.obj`
- This slice status record

### Verification

- `cargo test -p engine_renderer` — passed; 10 tests passed.
- `cargo clippy -p engine_renderer --all-targets` — passed without Clippy warnings.
- `cargo check -p engine_renderer --example bootstrap` — passed.
- `cargo fmt --all -- --check` — passed.
- `cargo run -p engine_renderer --example bootstrap` — passed; Raylib loaded and uploaded all three LOD models.
- Manually inspected the demo: at 27m it displayed level 1, and after zooming farther it displayed level 2 and the low-poly proxy. The overlay identified the selected level and distance.
- `git diff --check` — passed.

### Acceptance criteria

- [x] The demo selects among three pre-authored representations as camera distance changes; the selector tests cover each level and the live demo showed the level 1 to level 2 transition.
- [x] Hysteresis retains a level inside the transition band and switches only after crossing its outer edge.
- [x] The debug overlay identifies selected LOD and camera distance.
- [x] Empty references and invalid thresholds are rejected; model-load failures report the level and source path.

### Known limitations

- The sample LOD sources are local OBJ model paths. Authored TOML metadata for LOD sets is deferred to the map authoring data slice.
- The demo uploads all representations when it starts and submits one selected handle; it does not stream individual LOD resources or generate simplified meshes automatically.
- One sample object demonstrates the per-object selector API; callers can store a separate `LodSelector` for every renderable.

### Recommended next slice

- Slice 1.6 — Basic Culling and Distant Proxies
