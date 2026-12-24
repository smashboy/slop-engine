# Slice 1.12 — Plots and Whitebox Building Placement

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Place building plots and whitebox buildings from footprints, heights, and simple templates.

## Dependencies

1.11, 1.1, 1.2

## Scope and implementation tasks

1. Define building template and placed building instance data.
2. Implement plot creation/subdivision at a basic level.
3. Allow footprint, transform, height, and floor count editing.
4. Generate simple whitebox building meshes by extruding footprints or using supported primitive footprints.
5. Add optional roof blockout and entrance marker support.
6. Use neutral white/gray materials; avoid final facade art.

## Acceptance criteria

- [ ] User can place and edit building footprints on the map.
- [ ] 3D viewport displays corresponding whitebox building masses.
- [ ] Building dimensions and IDs persist through save/reload.
- [ ] Entrance markers are represented in world data and preview.
- [ ] Buildings are clearly blockout geometry, not production assets.

## Explicitly out of scope

- Final architectural assets, detailed facade materials, complete interiors, or procedural building art.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
