# Slice 1.10 — Road and River Authoring

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Draw connected road and river paths with width and stable node/segment identities.

## Dependencies

1.9, 1.2

## Scope and implementation tasks

1. Define road/river path data as nodes and segments or another explicitly documented graph representation.
2. Implement draw, select, move, connect, and width-edit operations.
3. Validate broken endpoints and duplicate IDs.
4. Generate simple preview geometry in 2D and 3D.
5. Keep pedestrian navigation details extensible for a later slice.

## Acceptance criteria

- [ ] User can author a connected road network on the 2D map.
- [ ] Road width and path geometry persist in source data.
- [ ] 3D preview displays simple road surfaces.
- [ ] Invalid/disconnected graph conditions are diagnosable.

## Explicitly out of scope

- Traffic simulation, lane logic, vehicle navigation, or complex road procedural generation.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
