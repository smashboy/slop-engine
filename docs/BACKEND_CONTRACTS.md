# Provider Contracts and Portability Rules

## 1. Crate layout

```text
engine/
  engine_core/            # IDs, math/value types, errors, events, capability model
  engine_conformance/     # reusable provider test probes and fixtures
  engine_project/         # project/scene/prefab schemas and migrations
  engine_runtime/         # lifecycle, fixed-step loop, state machine evaluator
  engine_world_api/       # WorldBackend contract and stable ID mapping
  engine_render_api/      # RenderBackend contract + neutral RenderFrame types
  engine_physics_api/     # PhysicsBackend contract + neutral body/query types
  engine_audio_api/       # AudioBackend contract + audio commands/events
  engine_platform_api/    # window/input/clock/surface contracts
  engine_asset_api/       # AssetId, importer contract, metadata
  engine_ai_protocol/     # JSON-RPC methods and schemas
  engine_diagnostics/     # tracing, counters, capture/replay formats
  engine_observer/        # tiny viewport + inspection + profiling shell
providers/
  provider-render-raylib/
  provider-render-wgpu/       # future alternate
  provider-ui-egui-raylib/    # egui host/draw/input bridge
  provider-render-three-d/       # optional future
  provider-physics-jolt/
  provider-physics-rapier/    # future alternate
  provider-audio-kira/
  provider-platform-raylib/
  provider-window-winit/       # optional host for non-Raylib providers
  provider-world-hecs/
  provider-asset-gltf/
```

No provider crate may be imported by `engine_core`, `engine_project`, `engine_ai_protocol`, or `engine_diagnostics`.

## 2. Provider descriptor

Every provider reports:

- stable provider ID and semantic version;
- supported engine contract version range;
- category (renderer, physics, audio, platform, world, importer, ui bridge);
- required host services;
- capability flags and optional feature names;
- portability notes and unsupported project feature list;
- diagnostic counters it can emit.

The project profile may request a provider by ID and required capabilities. The registry fails early if the provider is missing or cannot meet project requirements.

## 3. Renderer contract sketch

The implemented contract lives in `engine/engine_render_api`. Its `initialize` accepts a `WindowConfig` for the bundled Raylib window, and it also exposes `destroy_asset`, `should_close` and `recreate`. See the [Raylib renderer](RENDERER.md) for lifecycle checks. The sketch below describes the broader host model.

```rust
pub trait RendererBackend {
    fn descriptor(&self) -> ProviderDescriptor;
    fn initialize(&mut self, window: &WindowConfig) -> Result<(), ProviderError>;
    fn upload_asset(&mut self, asset: &RenderAsset) -> Result<RenderResourceId, ProviderError>;
    fn destroy_asset(&mut self, resource: RenderResourceId) -> Result<(), ProviderError>;
    fn resize(&mut self, size: Extent2D) -> Result<(), ProviderError>;
    fn render(&mut self, frame: &RenderFrame) -> Result<RendererFrameStats, ProviderError>;
    fn should_close(&self) -> bool;
    fn shutdown(&mut self);
}
```

`RenderFrame` contains an engine-owned camera, render items, lighting, environment data and debug lines. A render item points to `AssetId`/`MaterialId` and has an engine transform. The adapter resolves those IDs to native resources in a private cache. Bounds and LOD hints remain future work.

The renderer does not own persistent project identity. It may maintain a cache keyed by IDs and source hashes. GPU handles are disposable and reconstructed after renderer switches or device loss.

## 4. Physics contract sketch

```rust
pub trait PhysicsBackend {
    fn descriptor(&self) -> ProviderDescriptor;
    fn create_body(&mut self, desc: BodyDesc) -> Result<PhysicsBodyId, ProviderError>;
    fn update_body(&mut self, id: PhysicsBodyId, update: BodyUpdate) -> Result<(), ProviderError>;
    fn step(&mut self, fixed_dt: f32, substeps: u32) -> Result<PhysicsStepOutput, ProviderError>;
    fn raycast(&self, query: RayQuery) -> Result<Option<RayHit>, ProviderError>;
    fn overlap(&self, query: ShapeQuery) -> Result<Vec<OverlapHit>, ProviderError>;
    fn snapshot(&self) -> Result<PhysicsSnapshot, ProviderError>;
    fn restore(&mut self, snapshot: &PhysicsSnapshot) -> Result<RestoreReport, ProviderError>;
}
```

Common descriptors cover static/dynamic/kinematic bodies, primitive/mesh colliders, mass/damping/material, basic joints, collision layers, CCD request, and event flags. Optional capabilities include vehicles, soft bodies, custom joints, deterministic mode, rollback, and advanced character controllers. If a requested feature is absent, the project validator returns a clear unsupported-capability error.

`PhysicsSnapshot` stores stable entity IDs, common body type, pose, velocities, activation and portable constraint descriptors. It does not promise to serialize solver caches or backend-private joint state.


## 5. Observer UI contract

```rust
pub trait ObserverUi {
    fn draw(&mut self, snapshot: &ObserverSnapshot) -> Vec<ObserverCommand>;
}
```

The selected UI framework is egui, but egui types are private to `engine_observer`. The Raylib bridge handles input translation, clipped mesh/texture output, DPI scale and presentation. It consumes `egui::FullOutput` internally and draws using the active host; engine APIs expose only `ObserverSnapshot` and `ObserverCommand`. The UI cannot directly access the ECS world, renderer caches or Jolt world. If a new renderer is added, its own UI bridge can present the same egui output without changing inspector/profiler UI code.

## 6. Audio contract sketch

Audio commands reference engine `AssetId` and normalized settings: play, stop, pause, set gain/pitch/pan, attach to entity, set listener, bus/effect configuration. Backend returns opaque `VoiceId` and normalized events. DSP/effect chains that only exist in one provider are tagged as provider extensions.

## 7. Host and window ownership

Not all renderers have the same window model. `PlatformBackend` can either create an external surface for the renderer (winit + wgpu), or be bundled with a renderer provider that owns its window/event loop (raylib). A provider descriptor declares which model it requires. This prevents the core from assuming that every renderer accepts a winit window.

The platform-specific descriptor records window and surface ownership alongside the common provider descriptor. See [Platform host contract](PLATFORM_HOST.md) for lifecycle, input normalization and the current spike's limits.

## 8. Capability model

Capabilities are feature-level, not only booleans such as "supports 3D". Examples:

- renderer: instancing, texture arrays, shadow maps, skeletal playback, render-to-texture, custom pass injection, GPU timestamp queries;
- physics: rigid bodies, joints, vehicle controller, character controller, CCD, deterministic stepping, snapshots, soft bodies;
- audio: spatial playback, streaming, buses, effects, sample-accurate clock;
- platform: window embedding, raw-window-handle support, gamepads, headless mode.

The core defines required portable features. Provider-specific extension fields must be namespaced (e.g. `provider.jolt.*`) and surfaced in portability reports.

## 9. Conformance tests

The reusable probes and report format are described in [Provider conformance](PROVIDER_CONFORMANCE.md). Mock implementations live under `test_support/`.

Every provider must pass the common contract suite:

- same input descriptors produce equivalent normalized outputs within documented tolerances;
- stable IDs resolve correctly through create/update/destroy;
- missing capabilities fail before runtime launch;
- resource cleanup and shutdown work after normal exit and error paths;
- diagnostics expose normalized counts/timings;
- provider-specific extensions round-trip and are not silently discarded;
- backend switch test loads the same project file without editing it.

## 10. Swap semantics

Renderer: stop rendering, dispose native resources, initialize new provider, re-upload assets from canonical asset sources, rebuild frame caches, resume. Project files are unchanged.

Physics: stop at a fixed-step boundary, export portable snapshot, initialize new provider, recreate bodies/constraints, restore pose/velocity, emit a migration report listing approximations or dropped unsupported constraints, resume only after explicit acceptance if data loss is possible.

Audio: stop voices, recreate buses and portable settings, optionally restart looping sounds from offsets; report lost provider-specific effects.

Backend changes are restart/checkpoint operations in MVP, not live hot swaps.
