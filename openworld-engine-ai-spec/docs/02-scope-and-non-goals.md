# Scope and Non-Goals

## In scope

- Rust engine runtime.
- Raylib-backed window, input, and rendering foundation.
- Jolt-backed physics behind an engine-owned adapter.
- ECS-based runtime entity management.
- Stylized open-world rendering profile.
- World partitioning, streaming, LOD, and culling.
- 2D map-first world editor with 3D preview.
- Building templates, footprints, entrances, residential units, and workplace slots.
- Shared character definitions and assembly for player and NPCs.
- Persistent NPC identity and A-Life simulation.
- World clock and day/night cycle.
- Graph-based quest/story tools in a later stage.
- Player RPG systems in a later stage.
- SQLite save slots and autosaves in a later stage.
- TypeScript gameplay extension layer in a later stage.
- Performance, simulation, and content diagnostics.

## Explicit non-goals

- Multiplayer or network replication.
- General-purpose engine support for every genre.
- Photorealistic rendering or a high-end cinematic PBR pipeline.
- A complete DCC application or replacement for Blender.
- A general-purpose visual scripting language for all engine systems.
- LLM-driven NPC decision-making during normal runtime.
- Arbitrary user-provided native plugins in the first versions.
- A complete quest/cutscene editor during Stage 1.
- Production-quality character art or detailed interiors during Stage 1.

## Stage 1 boundaries

Stage 1 includes:

- Basic renderer, camera, world cells, streaming, mesh LOD, basic culling.
- Basic world time and ambient lighting approximation.
- A third-person player represented by a recognizable humanoid placeholder.
- A 2D map editor that creates a whitebox town.
- Whitebox buildings with footprint, height, entrance, floor/unit, and job-slot metadata.
- NPC generator foundations and simple placeholder character assembly.
- NPC identities, home/work assignment, simple schedules, activity states, waypoint navigation, simulation LOD, and inspection tools.

Stage 1 excludes:

- Final materials, production lighting, detailed environment art, final character models.
- Full facial customization, extensive clothing libraries, cloth simulation, advanced animation graphs.
- Advanced utility AI, complex needs, relationship simulation, faction warfare, traffic, or economy simulation.
- Full quest graph, dialogue graph, cutscene editor, inventory, combat, and production save management.

The interfaces should not block these future systems, but do not implement them merely to prepare for them.
