# 01 — Provider Architecture and Replacement Boundaries

## Principle

The engine defines stable contracts and canonical data. A provider implements one subsystem using a third-party library or custom code. Provider code translates engine-owned descriptors to/from native library types. Providers never own project identity or persistent schemas.

## Initial providers

- Renderer: Raylib (`provider-render-raylib`).
- Physics: Jolt via `oxijolt` (`provider-physics-jolt`).
- Audio: Kira (`provider-audio-kira`).
- World/ECS: hecs initial candidate (`provider-world-hecs`).
- Platform/window: Raylib host initially (`provider-platform-raylib`).
- Observer UI: egui (`engine_observer`) plus Raylib UI bridge (`provider-ui-egui-raylib`).
- Asset import: glTF/image providers.

## Selection

```toml
[providers]
renderer = "raylib"
physics = "jolt"
audio = "kira"
world = "hecs"
ui = "egui"
platform = "raylib"

[requirements]
renderer = ["mesh_rendering", "instancing", "skinned_playback"]
physics = ["rigid_bodies", "ray_queries", "character_controller"]
ui = ["viewport_overlay", "inspector", "plots"]
```

Build-time Cargo features control which provider crates are linked; project config selects among linked providers. A custom provider is a Rust crate implementing an engine-owned trait. No dynamic Rust ABI hot-loading in MVP.

## UI is not a game subsystem

The observer UI is a development/runtime tool, not a part of player-facing game content. `ObserverUi` reads an immutable engine-owned snapshot and emits narrow commands. It cannot mutate game state or access native world/render/physics handles. egui is selected as the UI framework; the Raylib bridge is a provider-specific presentation/input layer. Do not make egui types appear in project files or AI protocol. Do not add a full UI-provider plugin API unless a second UI framework is genuinely needed.

## Avoid fake abstraction

Do not create a giant `Renderer` trait that copies every method of every renderer. Renderer accepts a normalized frame packet and resource commands. Physics exposes focused simulation/query APIs. UI consumes observer snapshots. Vendor-specific extensions are namespaced and capability-gated.

## Portability is tested

Same project files run with two renderer providers. Same physics scenario runs under two physics providers within documented tolerances. UI framework/renderer bridge changes do not alter project data or AI operations. Conformance tests are the proof; a trait alone does not establish compatibility.
