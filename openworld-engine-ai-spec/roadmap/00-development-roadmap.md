# Development Roadmap

## Stage overview

| Stage | Goal | Main result |
|---|---|---|
| 0 | Technical foundation | Compiling Rust workspace, Raylib/Jolt adapters, ECS, events, data validation, CLI/profile skeleton |
| 1 | Integrated engine POC | Walkable whitebox town, human-shaped placeholder player/NPCs, map editor, schedules, A-Life simulation |
| 2 | Gameplay foundation | Full player controller, character customization, inventory, attributes, interactions, combat, vehicles/interiors foundations |
| 3 | Narrative and persistence | Quest/story graphs, dialogue, cutscenes, SQLite saves, autosaves, story and NPC persistence |
| 4 | Advanced A-Life | Dynamic activities, relationships, factions, advanced navigation, world events, richer offscreen simulation |
| 5 | Production world/tooling | Mature stylized renderer, terrain, vegetation, weather, audio, localization, packaging, advanced tools |

## Development approach

- Complete Stage 0 before broad Stage 1 implementation.
- Stage 1 is an integrated functional blockout, not four disconnected demos.
- Keep the human placeholder character and whitebox building assets deliberately simple.
- Do not build later-stage systems early just because their eventual features are known.
- Establish stable IDs, data schemas, event boundaries, and diagnostics early.
- Maintain one example town project that exercises the integrated engine.

## Stage 1 target

Initial test world: approximately 500 × 500 metres, with 20–40 whitebox buildings and 30–50 NPCs. These are adjustable test targets, not hard-coded limits.

The player can walk through the town. NPCs have homes and workplaces, follow a world-time schedule, move between destinations, switch simulation levels based on relevance/distance, and retain identity/state as world cells stream.

## Exit criteria

Stage 1 is complete only when the integration scenario in `docs/15-testing-and-quality-gates.md` can be demonstrated and verified. Stage 2 should not begin by replacing the Stage 1 architecture; it should extend it.
