# Later Gameplay, Story, and Persistence Systems

These systems are not Stage 1 implementation targets. Their future interfaces should be considered where stable IDs, events, and persistent state are designed.

## Player and RPG systems

The player should reuse the shared character system. Player control is separate from NPC decision-making.

Planned modules:

- Third-person controller and camera.
- Locomotion and animation state.
- Interaction system.
- Inventory primitives.
- Equipment slots.
- Item definitions and stacks.
- Container inventories.
- Optional grid/weight/capacity rules configured by a game.
- Attributes such as health, stamina, strength, and intelligence.
- Ability and progression systems.
- Combat and damage.
- Dialogue and relationship hooks.

The engine should provide reusable primitives rather than hardcode one RPG's inventory or progression rules.

## Story/quest system

Provide two graph levels:

1. Global story graph: quests, story events, and large narrative sections.
2. Quest graph: steps, conditions, branches, actions, event waits, dialogue, subquests, and completion/failure.

The editor should validate unreachable nodes, missing references, invalid branches, and cycles where cycles are not supported.

The runtime should interpret validated quest definitions and interact with the world through typed commands and events. NPC systems should not directly own quest logic.

Planned node types:

- Start.
- Objective/step.
- Condition.
- Branch.
- Wait for event.
- Action.
- Dialogue.
- Cutscene.
- Start subquest.
- End/complete/fail.

Quest triggers may include game start, world entry, interaction, NPC lifecycle events, item acquisition, time, other quest completion, and script-defined events.

## Dialogue and cutscenes

Dialogue should support nodes, conditions, choices, effects, localization keys, and actor references.

Cutscenes should eventually use a timeline with camera, actor, animation, dialogue/subtitle, audio, and environment tracks. Do not build the cinematic editor during Stage 1.

## Save system

Use SQLite for runtime saves, initially one SQLite database per save slot. Keep authored content out of the save database.

Persist snapshots of durable state:

- Save metadata and version.
- Player identity/state/transform.
- Inventory/equipment/progression.
- World clock and changed world state.
- NPC persistent records and important location/activity state.
- Quest progress and branching decisions.
- Relationships and discoveries as needed.

Do not serialize every transient ECS component. Reconstruct transient animation, pathfinding, render, and physics state when loading.

Support create, load, overwrite, delete, autosave rotation, metadata display, validation, migrations, and recovery. Use transactions and a safe write strategy.

The save system should accept explicit serializable snapshots from domain systems rather than reaching into arbitrary ECS storage.
