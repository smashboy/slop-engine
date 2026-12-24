# Slice 1.9 — 2D Map Canvas

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Create the main map-first editor canvas with navigation, coordinates, grid, selection, and layers.

## Dependencies

0.2, 0.6, 1.2, 1.3

## Scope and implementation tasks

1. Prototype the editor UI toolkit integration with the current window/renderer setup.
2. Implement pan, zoom, grid, coordinate display, selection, and basic layer visibility.
3. Define the map canvas coordinate transform to the shared world coordinate system.
4. Add selection/inspector plumbing for a simple map object.
5. Persist a minimal map document as versioned TOML.

## Acceptance criteria

- [ ] User can pan and zoom a 2D map canvas.
- [ ] Cursor/world coordinate mapping is correct and tested.
- [ ] Grid and world-cell overlays can be displayed.
- [ ] Map document saves and reloads without losing supported data.

## Explicitly out of scope

- Road authoring, zoning, plot generation, or polished editor UX.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
