# Slice 1.3 — World Partition and Cell Registry

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Represent the world as configurable spatial cells with stable IDs and content references.

## Dependencies

1.2

## Scope and implementation tasks

1. Define project-level cell dimensions, initially test around 128m × 128m.
2. Implement stable cell coordinate/ID mapping and world bounds.
3. Define cell source metadata and a basic registry of cells.
4. Expose cell information to debug rendering/CLI.
5. Add tests for positive/negative coordinates and boundary cases.

## Acceptance criteria

- [ ] World positions map to expected cells.
- [ ] Cell IDs are stable and do not depend on load order.
- [ ] Cell bounds can be visualized in the 3D scene.
- [ ] Cell size is configurable rather than hard-coded throughout the engine.

## Explicitly out of scope

- Background loading, HLOD, navigation partitions, or persistent NPC storage.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
