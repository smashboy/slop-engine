# Slice 1.23 — NPC Archetype Export and Runtime Use

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Export generated characters as NPC archetypes and instantiate them in the runtime.

## Dependencies

1.22, 1.15

## Scope and implementation tasks

1. Define NPC archetype data that references a shared character definition.
2. Export/save archetypes in source TOML with stable IDs.
3. Allow world content to reference an archetype by ID.
4. Load and assemble the character in runtime.
5. Ensure runtime character visuals do not own persistent NPC identity.

## Acceptance criteria

- [ ] An archetype created in the editor can be loaded in runtime.
- [ ] Runtime can instantiate a human-shaped character from the archetype.
- [ ] NPC persistent ID and character archetype ID remain distinct concepts.
- [ ] Missing archetype/character references are diagnosed.

## Explicitly out of scope

- Full NPC population authoring, schedules, or complex runtime AI.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
