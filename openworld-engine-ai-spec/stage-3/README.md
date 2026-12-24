# Stage 3 — Narrative and Persistence

## Slices

| Slice | Scope | Expected result |
|---|---|---|
| 3.1 | Story event/condition registry | Typed events and condition definitions available to quests |
| 3.2 | Global story graph editor | Map-level graph of quests and story events |
| 3.3 | Quest graph editor | Individual quest nodes, edges, branches, and validation |
| 3.4 | Quest runtime | Execute validated quest graphs and persist quest state snapshots |
| 3.5 | Quest triggers | Start quests from world entry, interaction, NPC events, time, items, or other quests |
| 3.6 | Dialogue editor/runtime | Branching conversations, choices, conditions, effects |
| 3.7 | Cutscene timeline | Camera, actor, animation, dialogue, audio, and environment tracks |
| 3.8 | SQLite save architecture | Per-slot database, schema, transaction-safe persistence |
| 3.9 | Save slots and autosave | Create/load/overwrite/delete and autosave rotation |
| 3.10 | Save migration/recovery | Versioning, migration tests, interrupted-write recovery strategy |
| 3.11 | System persistence integration | Player, NPC, world, story, inventory, and relationship snapshots |

## Quest editor model

Use two graph levels: global story graph and individual quest graph. Quest runtime interprets validated graph data; editor graph data is not executed directly from UI state.

## Save boundary

Persist domain snapshots, not arbitrary ECS memory. NPC stable IDs, player state, world changes, quest branches, and important progression must survive load. Reconstruct transient animation, physics, rendering, and pathfinding state.

## Exit criteria

A developer can author a branching quest, trigger it from the world, react to NPC/world events, complete different branches, save, reload, and observe the same persistent outcome.
