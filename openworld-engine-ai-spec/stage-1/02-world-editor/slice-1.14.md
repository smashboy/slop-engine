# Slice 1.14 — 3D Viewport Integration

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Show map-authored roads, zones, plots, buildings, and location markers in a 3D viewport.

## Dependencies

1.9–1.13, 1.1

## Scope and implementation tasks

1. Connect map document changes to derived 3D preview data.
2. Provide selection synchronization between 2D map objects and 3D preview objects.
3. Display building entrances, units, workplace slots, roads, and world-cell boundaries as debug/preview markers.
4. Allow time-of-day preview using the world clock/lighting interface.
5. Clearly distinguish source objects from generated preview geometry.

## Acceptance criteria

- [ ] 2D map edits update the 3D preview.
- [ ] Selecting an object in either view identifies the same stable source ID.
- [ ] Whitebox buildings and roads align with map coordinates.
- [ ] Preview markers can be toggled by layer.

## Explicitly out of scope

- Full 3D world sculpting, arbitrary independent 3D level authoring, or production terrain editing.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
