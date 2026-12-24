# Crate Architecture

The following is a proposed Cargo workspace. Keep crate count pragmatic: split major ownership boundaries, not every small utility.

```text
crates/
  engine_core/        # IDs, time primitives, math conventions, errors, events, diagnostics
  engine_ecs/         # ECS integration and engine scheduling adapters
  engine_assets/      # Asset IDs, registry, importer interfaces, validation, cooking, streaming handles
  engine_renderer/    # Renderer API and Raylib backend
  engine_physics/     # Physics API and Jolt backend
  engine_world/       # World model, cells, districts, roads, buildings, zones
  engine_navigation/  # Waypoint graph first; navmesh/avoidance later
  engine_character/  # Character definitions, assembly, skeleton conventions, animation interfaces
  engine_npc/         # Persistent NPC records, schedules, activities, simulation levels
  engine_gameplay/    # Player controller, inventory, progression, interaction, combat (later)
  engine_story/       # Events, quests, dialogue, cutscenes (later)
  engine_save/        # Save snapshots, SQLite persistence, migrations (later)
  engine_scripting/   # TypeScript transpilation/runtime integration (later)
  engine_settings/    # Input/display/audio/gameplay settings
  engine_audio/       # Audio abstraction and backend (later)
  engine_runtime/     # Application/game composition and main loop
  engine_editor/      # Editor shell, 2D map, viewport, inspectors, debug panels
  engine_cli/         # Validation, inspection, profiling, simulation commands
```

## Initial dependency constraints

- `engine_core` depends on no domain crate and no platform backend.
- `engine_world` owns map/world domain data and must not depend on renderer implementation details.
- `engine_character` owns character definitions and assembly metadata; it does not own NPC schedules or player input.
- `engine_npc` references character/world records through stable IDs and interfaces; it does not render characters.
- `engine_renderer` can render engine-owned render descriptions; it must not decide gameplay state.
- `engine_physics` exposes engine-owned body/controller handles and query results; gameplay must not use raw Jolt types.
- `engine_story` depends on event and domain interfaces, not private implementation types in every system.
- `engine_save` serializes defined persistent snapshots, not the entire ECS world indiscriminately.
- `engine_editor` composes domain crates and UI; domain crates must not depend on editor UI.
- `engine_runtime` is the composition root and may depend on the major modules.

## Third-party integrations

Initial candidates:

- Raylib Rust bindings for window, input, rendering support, and low-level graphics access.
- Jolt Rust bindings for physics.
- Bevy ECS as a standalone ECS/scheduler component, without adopting the full Bevy engine.
- egui for editor UI, subject to a small integration prototype with the chosen renderer/window setup.
- `serde` plus TOML support for source data.
- SQLite through a Rust binding such as `rusqlite` for save data.
- `tracing` for structured telemetry and profiling integration such as Tracy where practical.
- QuickJS-based embedded JavaScript runtime for TypeScript-transpiled scripts, subject to a prototype.

Treat the exact crate versions and binding choice as implementation-time decisions. Verify maintenance, platform support, licensing, API suitability, and build complexity before locking them. Keep backend adapters replaceable.
