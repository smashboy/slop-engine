# Slice 1.19 — Clothing Slots and Compatibility

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Add placeholder upper/lower clothing slots and compatibility metadata.

## Dependencies

1.16, 1.17

## Scope and implementation tasks

1. Define upper clothing, lower clothing, and optional shoes/accessory slots.
2. Define compatibility metadata for skeleton and body type/category.
3. Implement asset selection and validation before assembly.
4. Use a small number of simple placeholder clothing meshes/materials.
5. Expose missing/incompatible asset diagnostics.

## Acceptance criteria

- [ ] Character can select compatible upper/lower clothing placeholders.
- [ ] Incompatible assets are filtered or rejected with an explanation.
- [ ] Clothing data is independent of NPC behavior/player control.
- [ ] Adding a new compatible asset does not require engine code changes.

## Explicitly out of scope

- Large clothing catalog, advanced cloth physics, automatic fit correction, or detailed materials.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
