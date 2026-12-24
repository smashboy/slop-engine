# Slice 1.24 — Persistent NPC Identity and Records

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Create persistent NPC domain records separate from active ECS entities.

## Dependencies

0.6, 0.4, 1.23

## Scope and implementation tasks

1. Define stable NPC IDs and versioned NPC record schema.
2. Reference character archetype, home, workplace, schedule, initial location, and lifecycle status.
3. Create an NPC registry that can exist independently of instantiated character entities.
4. Implement alive/dead lifecycle state for the POC.
5. Add query/inspection functions for persistent records.

## Acceptance criteria

- [ ] NPC records load/validate from TOML.
- [ ] NPC stable identity is not an ECS entity ID.
- [ ] An NPC record can exist without an active rendered entity.
- [ ] Dead/alive state is represented persistently in the domain record.

## Explicitly out of scope

- SQLite persistence, quest bindings, relationships, factions, or advanced lifecycle states.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
