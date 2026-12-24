# Slice 1.30 — NPC Lifecycle and Streaming Persistence

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Ensure NPC identity and lifecycle survive world-cell unload/reload and that dead NPCs do not respawn.

## Dependencies

1.24, 1.28, 1.4

## Scope and implementation tasks

1. Connect persistent NPC registry to world/cell activation queries.
2. Create runtime entities only for eligible NPCs and selected simulation levels.
3. On deactivation, write required durable simulation state back to the persistent record.
4. On cell reload, consult persistent state before creating NPC entities.
5. Implement a test where an NPC dies, its cell unloads, then reloads.

## Acceptance criteria

- [ ] Alive NPC can deactivate/reactivate without changing stable identity.
- [ ] Dead NPC does not respawn after cell unload/reload.
- [ ] NPC home/work/schedule references remain intact.
- [ ] Cell unloading does not delete persistent NPC records.

## Explicitly out of scope

- Full save-game database, quest reactions, resurrection mechanics, or advanced NPC migration between regions.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
