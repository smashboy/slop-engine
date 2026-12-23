# AI-Native Game Engine — Architecture Specification

**Version 0.4 | 22 December 2026 | Rust**

## 1. Product definition

Build a Rust game engine whose primary authoring client is an external AI agent. It targets readable, low-to-mid complexity 3D visuals comparable to the GTA: San Andreas era, with a denser urban scene target and an initial 60 FPS goal on a defined modest PC. It is a composition/runtime platform, not an AI model host and not a 3D content creation suite.

## 2. Accepted initial technology choices

- **3D:** Raylib, isolated behind `RendererBackend` and its platform/window adapter.
- **Physics:** Jolt Physics, initially accessed through the Rust `oxijolt` wrapper inside `provider-physics-jolt`.
- **Engine UI:** egui, used only for a compact inspect-first workspace. The UI bridge to Raylib is an adapter, not a dependency of engine core.
- **Audio:** Kira, unchanged from v0.3.
- **ECS/world storage:** hecs remains the first measurement candidate, unchanged from v0.3.
- **Assets:** import external glTF/GLB and image/audio assets; do not create them in the engine.
- **Serialization, AI protocol and diagnostics:** unchanged from v0.3 and engine-owned.

The Rust binding crates are replaceable implementation details. We select Raylib and Jolt as the initial native libraries, not a single engine framework. Exact versions are pinned only after a compiling prototype and compatibility checks.

## 3. Non-negotiable ownership boundaries

The engine owns: stable IDs; project/scene/prefab formats; component schemas; AI protocol; state-machine definition format; normalized render/physics/audio descriptors; provider registry and capability checks; diagnostics event schema; capture/replay format; build/validation pipeline; observer snapshots and commands.

Third-party providers implement: rendering; physics; audio; platform/window/input; ECS storage or runtime-world storage; asset import/decoding; optional navigation; and the UI rendering/input bridge.

External tools create: meshes, textures, rigs, animation clips and authored audio. The engine imports and composes them. Runtime playback/blending of imported animation clips is allowed; animation authoring is not.

## 4. System architecture

```text
External AI client (any model/vendor)
        | versioned local JSON-RPC; MCP adapter optional
        v
AI authoring service ---- project queries / validation / patch journal
        |                                  |
        v                                  v
Engine-owned project model            Asset database + import pipeline
        |                                  |
        +-------------- Engine Core -------+
                       |
        +---------------+-----------------------------+
        |               |             |               |
    World API       Render API    Physics API      Audio API
        |               |             |               |
    hecs adapter    Raylib adapter  Jolt adapter   Kira adapter
                        |
                  Platform/window host
                        |
                 Observer snapshot API
                        |
              egui observer workspace
              viewport / inspector / profiler
```

The architecture has two kinds of modules: (1) engine-owned contracts and services, independent from providers; (2) thin provider adapters translating between engine-owned values and third-party types/handles.

## 5. Provider model

Every provider declares `ProviderId`, semantic version, API compatibility range, supported capabilities, required host services and portability notes. A project chooses providers through a runtime profile, for example:

```toml
[providers]
renderer = "raylib"
physics = "jolt"
audio = "kira"
world = "hecs"
platform = "raylib"

[observer]
ui_framework = "egui" # engine-tool config, not part of a game project

[requirements]
renderer = ["mesh_rendering", "instancing", "skinned_playback"]
physics = ["rigid_bodies", "ray_queries", "character_controller"]
```

The registry validates requested game-runtime providers and their capabilities. The observer UI framework is an engine-tool configuration choice, not a per-game runtime provider. MVP provider packaging is static Rust linking plus Cargo features/workspace crates. Do not start with unsafe dynamic Rust ABI loading.

### Required boundaries

- `RendererBackend`: accepts engine-owned `RenderFrame`/`RenderPacket`, returns normalized frame statistics and resource errors.
- `PhysicsBackend`: accepts engine-owned body/collider/joint descriptions, advances fixed steps, returns transforms and collision/query events.
- `AudioBackend`: accepts audio asset IDs and normalized play/stop/mix/spatial commands.
- `PlatformBackend`: owns or adapts window, event loop, input devices, clock and presentation surface.
- `WorldBackend`: stores runtime entity/component data behind stable engine IDs.
- `AssetImporter`: converts source files into validated engine-owned metadata and provider-neutral source/cooked references.
- `ObserverUi`: renders engine-owned observer snapshots and emits observer commands. It cannot mutate world state directly or import renderer/physics providers.
- `UiRenderBridge`: maps egui input/output to the active host/render surface. It is provider-specific and replaceable; it is not the UI framework itself.

## 6. Provider swap semantics

| Subsystem | Switch | Preserved | Limitation |
|---|---|---|---|
| Renderer | stop, recreate provider, reload GPU resources | project, scenes, stable asset IDs | shader/material extensions may be provider-specific |
| Physics | fixed-step checkpoint, reconstruct world | common bodies, poses, velocities, stable entity IDs | contacts, warm-start caches and custom constraints may not transfer exactly |
| Audio | recreate graph and buses | sound IDs and logical events | active voices/effect state may restart |
| Platform/window | recreate host | project/runtime data | event-loop and surface ownership differ |
| ECS/world | migration copies stable records | persistent project data | runtime systems may need adapter work |
| UI framework/bridge | rebuild observer UI against same snapshots | observer data and actions | presentation state may need migration; UI is not part of game project data |

Swappable means no project-format or AI-protocol rewrite and a passing conformance suite. It does not promise zero-cost live mid-frame migration.

## 7. Backend-neutral data rules

- No external crate types in serialized project data or stable engine contracts.
- No native provider handles escape an adapter crate; use opaque engine handles and persistent IDs.
- Use engine-owned math/value types at boundaries. Convert to `glam`, Raylib math or Jolt math inside adapters.
- Asset references point to canonical source identity, not GPU handles.
- Scene renderables describe mesh/material IDs and transforms, not `raylib::Model` or native GPU objects.
- Physics components express portable body/collider/joint intent. Provider extensions are namespaced and capability checked.
- egui widget state is transient workspace state; never serialize it into game scenes or expose it through the AI project schema.

## 8. Minimal human workspace

Only the following surfaces are required: actual game viewport; selection/read-only inspector; imported asset preview; runtime log/event stream; performance timeline/captures/comparison; AI activity/diff/approval. egui is used as a compact immediate-mode toolkit. There is no need for a docking framework in the first release.

No mesh editor, texture painter, rigging/animation timeline, visual scripting graph, node graph, terrain editor, elaborate material editor or broad scene-authoring workflow.

## 9. AI authoring model

AI communicates through a versioned local JSON-RPC API; MCP can be an adapter, not the only interface. High-level operations include `project.inspect`, `scene.query`, `scene.apply_patch`, `asset.inspect`, `behavior.upsert_state_machine`, `runtime.launch`, `runtime.snapshot`, `runtime.run_test`, `diagnostics.capture` and `diagnostics.compare`. Mutations follow prepare → validate → diff → commit → revision. AI uses semantic operations such as `populate_block` or `place_prefab`, not simulated clicks or hundreds of low-level GUI calls.

## 10. Runtime/component model

Use a hybrid component model: built-in hot-path components are native typed Rust data; AI-defined project components use schema-driven validated storage without recompilation; transient components are not serialized. Persistent `ProjectId` is separate from runtime handles. ECS selection remains private to `WorldBackend`; hecs remains the initial candidate to measure.

Gameplay behaviour starts as declarative state machines and event actions. The runtime validates and interprets them with instruction/time budgets at fixed-update or event boundaries. Do not execute arbitrary generated Rust in the game process.

## 11. Performance contract

60 FPS means 16.67 ms total frame budget on a documented modest-PC profile. The city benchmark separately reports loaded entities, active simulated entities, visible instances, draw submissions, material batches, triangles, active rigid bodies, collision pairs, asset streaming bytes, system timings, CPU/GPU frame time and p50/p95/p99.

Density is achieved using instancing, batching, spatial partitioning, frustum/occlusion culling where measured valuable, render LOD, collision simplification and simulation LOD. Thousands of decorative objects must not each run an expensive gameplay update.

## 12. Initial implementation order

Build engine-owned IDs and provider contracts first; then the Raylib host/renderer and Jolt provider; then world/project persistence and AI inspection/authoring; then egui observer shell and diagnostics; then dense city benchmark and provider-swap regression. The slice index is authoritative for dependencies.

## 13. Explicit non-goals

No AI model inference inside the engine; no 3D model/texture/animation authoring; no Blender replacement; no large human-facing editor; no visual scripting; no arbitrary generated Rust execution; no permanent dependency on Bevy/Fyrox or any single framework; no provider-specific types in project schemas.
