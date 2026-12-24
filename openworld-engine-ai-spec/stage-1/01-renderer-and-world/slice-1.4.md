# Slice 1.4 — World Cell Streaming

**Status:** Complete
**Stage:** Stage 1  
**Goal:** Load and unload cell content around the player/camera using a documented cell state machine.

## Dependencies

1.3, 0.7

## Scope and implementation tasks

1. Define streaming states and legal transitions.
2. Implement load requests based on a configurable radius/priority.
3. Prepare CPU-side cell content off the render thread where practical.
4. Create/upload GPU resources on the renderer-owning thread.
5. Unload cell render resources safely and report failures/queue status.
6. Add debug overlay for loaded, requested, failed, and unloaded cells.

## Acceptance criteria

- [x] Moving the focus across registered cells requests nearby content and releases distant renderer-owned model resources.
- [x] Focus updates and the preparation worker deduplicate load requests by stable cell ID.
- [x] Preparation/upload failures retain diagnostics, appear in the overlay, and can be retried while desired.
- [x] Cell IDs and registry metadata remain after renderer resources unload.

## Explicitly out of scope

- NPC simulation streaming policy, sophisticated async asset streaming, or production memory budgets.

## Completion record

### Implemented

- Added `CellStreamer` with an explicit unloaded/requested/preparing/prepared/loaded/unloading/failed lifecycle, nearest-first radius requests, one-shot dispatch, failure diagnostics, retry, and unload reporting.
- Added `CellPreparationWorker<T>` in `engine_runtime`. CPU source checks run on a named background thread, stable cell IDs are deduplicated until collection, and results return to the host for renderer-thread activation.
- Added renderer-owned `RenderMeshHandle` resources. `upload_cell_model` loads a model on the renderer thread; `unload_cell_mesh` drops its Raylib model and GPU allocations there.
- Updated the bootstrap scene to stream two OBJ cell models around the camera focus, submit only loaded handles, release distant handles, render cell states, and show focus, states, and failure diagnostics in a 2D overlay.
- Updated orbit-camera panning to follow camera screen-right/up directions and made wheel zoom exponential for consistent feel at different distances; the overlay lists the controls.
- Added lifecycle and worker tests in separate integration test files.

### Files changed

- `crates/engine_world/src/lib.rs`
- `crates/engine_world/tests/streaming.rs`
- `crates/engine_world/README.md`
- `crates/engine_runtime/Cargo.toml`
- `crates/engine_runtime/src/lib.rs`
- `crates/engine_runtime/tests/cell_preparation.rs`
- `crates/engine_runtime/README.md`
- `crates/engine_renderer/src/lib.rs`
- `crates/engine_renderer/Cargo.toml`
- `crates/engine_renderer/examples/bootstrap.rs`
- `crates/engine_renderer/README.md`
- `assets/blockout/center.obj`
- `assets/blockout/east.obj`
- This slice status record

### Verification

- `cargo fmt --all -- --check` — passed.
- `cargo test -p engine_world -p engine_runtime -p engine_renderer` — passed; 26 tests passed (11 world, 8 runtime, 7 renderer).
- `cargo clippy -p engine_world -p engine_runtime -p engine_renderer --all-targets` — passed without Clippy warnings.
- `cargo run -p engine_renderer --example bootstrap` — passed; Raylib loaded the center OBJ and uploaded its mesh to GPU memory.
- Manually inspected the running scene: the overlay showed the center cell loaded and the east cell unloaded, with the loaded whitebox model visible. A prior pan across the two sample cells showed the east cell loaded and center cell unloaded.
- `git diff --check` — passed.

### Acceptance criteria

- [x] Moving the focus across registered cells requests nearby content and releases distant renderer-owned model resources; the streaming integration test covers the transition and the bootstrap scene submits only current handles.
- [x] Duplicate load requests do not create duplicate content; verified for both focus dispatch and the worker queue.
- [x] Failed loads remain visible, preserve diagnostics, and can be retried while in range.
- [x] Stable cell identity and registry data remain available after streamed renderer resources unload.

### Known limitations

- The sample world uses two OBJ model sources and code-defined transforms/materials. A versioned TOML cell-content schema and source resolution belong to the map authoring slice.
- The preparation worker is a single serial thread with no priority preemption or cancellation. Results that become distant are discarded before renderer upload.
- The renderer currently streams static model resources only; NPC simulation and physics streaming are not included.

### Recommended next slice

- Slice 1.5 — Basic Mesh LOD
