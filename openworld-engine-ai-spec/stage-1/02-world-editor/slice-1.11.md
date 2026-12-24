# Slice 1.11 — Districts and Zone Polygons

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Create district boundaries and editable polygon zones for land-use categories.

## Dependencies

1.9

## Scope and implementation tasks

1. Define district and zone source data with stable IDs.
2. Implement polygon drawing, vertex selection, vertex editing, and category assignment.
3. Provide built-in zone types: residential, commercial, industrial, office, public, custom, story.
4. Allow project metadata/tags without hardcoding game-specific economic rules.
5. Add overlap and invalid-polygon validation appropriate to the supported geometry.

## Acceptance criteria

- [ ] User can create and edit district/zone polygons.
- [ ] Zone categories are visible and saved to TOML.
- [ ] Invalid polygons and duplicate IDs produce actionable diagnostics.
- [ ] Zone boundaries can be shown in the 3D preview or map overlay.

## Explicitly out of scope

- Procedural zoning simulation, economy, or automatic city generation.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
