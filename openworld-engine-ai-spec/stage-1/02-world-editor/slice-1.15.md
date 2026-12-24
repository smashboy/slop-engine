# Slice 1.15 — World Export and Validation

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Validate and cook the map-authored blockout world for runtime loading.

## Dependencies

1.10–1.14, 0.6, 0.7

## Scope and implementation tasks

1. Implement project/world validation for IDs, references, geometry, dimensions, templates, and slots.
2. Generate a runtime-ready representation or cooked cell data from source TOML.
3. Ensure source data remains authoritative and generated output is reproducible.
4. Add CLI validation command and error locations.
5. Create an example map project that can be loaded by the runtime.

## Acceptance criteria

- [ ] Valid world project passes validation and loads in runtime.
- [ ] Invalid references identify source file/entity/field.
- [ ] Cooked output can be regenerated from source.
- [ ] Runtime does not require the editor UI to load the world.

## Explicitly out of scope

- Full asset database, binary compression optimization, or streaming of complex imported scenes.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
