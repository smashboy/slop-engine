# Slice 1.2 — World Coordinates and Domain Model

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Create a world-domain coordinate model with Y-up, XZ ground plane, metre units, and stable spatial identities.

## Dependencies

Stage 0: 0.6; Stage 1: 1.1

## Scope and implementation tasks

1. Define world position, bounds, transform, and cell-coordinate types or conventions.
2. Add conversion helpers for map coordinates and renderer/physics coordinates.
3. Document Y-up, XZ ground plane, metre units, handedness, and angle conventions.
4. Add tests for coordinate conversion and cell coordinate calculations.
5. Keep domain coordinates separate from backend-specific types.

## Acceptance criteria

- [ ] Coordinate/unit conventions are written and tested.
- [ ] Conversions preserve expected positions/orientations within defined tolerances.
- [ ] World IDs are independent from loaded ECS entities and mesh handles.

## Explicitly out of scope

- Origin rebasing, geospatial coordinates, or a streaming system.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
