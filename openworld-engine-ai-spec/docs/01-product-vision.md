# Product Vision

## One-sentence definition

A focused Rust engine for building single-player, third-person open-world RPGs with a stylized early-2000s 3D visual direction, persistent NPC simulation, branching narrative, modular characters, and a map-first world-authoring workflow.

## Intended games

The engine targets games with:

- Seamless or mostly seamless explorable outdoor worlds.
- Districts, settlements, roads, natural areas, and buildings.
- Third-person human characters.
- NPCs that have identities, homes, workplaces, schedules, activities, and persistent outcomes.
- Character customization and modular appearance assets.
- RPG-like attributes, inventory, abilities, dialogue, and progression.
- Branching quests and storylines that react to player actions and world events.
- Optional vehicles and enterable interiors.
- Single-player simulation and persistence.

## Visual direction

The visual direction is inspired by early-2000s open-world 3D games, especially their readable silhouettes, stylized architecture, controlled material complexity, strong environmental color, and performance-conscious world construction.

The goal is not to reproduce the technical limits of old hardware. The engine may use modern CPU/GPU techniques, but its default art direction should remain coherent and deliberately stylized.

## Core differentiators

1. **World authoring is map-first.** Developers plan districts, roads, zones, plots, buildings, and NPC assignments on a 2D map, then inspect the result in a 3D viewport.
2. **NPCs have persistent existence.** An NPC's identity and world state survive cell unloading and changes in rendering/simulation detail.
3. **Simulation detail is scalable.** NPCs near the player receive full character simulation; distant NPCs use simplified or abstract simulation.
4. **Story is a connected system.** Quests, events, NPC lifecycle, player state, and saves share stable IDs and typed events.
5. **The engine is inspectable.** Developers and AI agents can query world state, NPC decisions, quest progress, streaming, and performance through editor panels and CLI tools.
6. **The visual pipeline is opinionated.** New projects begin with a curated stylized profile rather than a blank general-purpose renderer.

## Stage 1 result

Stage 1 is a blockout proof of concept. It should prove that the engine can create and run a small town, not that it can ship final art.

The visible player and NPCs must be human-shaped placeholders with recognizable human proportions. Buildings should use whitebox level-design geometry. The proof focuses on world partitioning, streaming, 2D world authoring, character assembly foundations, schedules, navigation, and A-Life simulation.
