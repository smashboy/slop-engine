# Map-First World Editor

## Core decision

The 2D map is the authoritative editing surface for planned world structure. The 3D viewport visualizes the map-generated world and supports inspection/refinement. Do not create separate, conflicting 2D and 3D level data stores.

## Editor layout concept

- Central 2D map canvas.
- Layer/scene hierarchy.
- Tool palette for roads, rivers, zones, plots, and placement.
- Inspector for selected map/world object.
- Optional 3D viewport tab or split view.
- Diagnostics panel for validation warnings.

## Map operations

Initial tools:

- Pan and zoom.
- Grid and coordinate display.
- Selection and multi-selection.
- Polygon drawing/editing.
- Road centerline drawing and width configuration.
- River drawing and width configuration.
- District boundaries.
- Zone painting/creation.
- Plot subdivision.
- Building template placement, rotation, and transform editing.
- Entrance and slot markers.
- NPC home/work assignment visualization.
- World cell boundaries.
- Layers and visibility toggles.
- Undo/redo for supported edit operations.

## Zone types

Provide built-in zone categories but allow project-defined extensions:

- Residential.
- Commercial.
- Industrial.
- Office.
- Public.
- Custom.
- Story/reserved.

Zone type is metadata used by tools and validation. It should not hardcode a specific game's economy or narrative rules.

## Building templates and instances

A building template describes reusable building structure and available slots. A placed building instance references a template and supplies transforms/overrides.

A whitebox template may define:

- Footprint or footprint-generation parameters.
- Height/floors.
- Entrance positions.
- Residential unit IDs.
- Workplace/job slots.
- Tags/category.
- Optional story points.

Buildings may be decorative/dummy with no assigned NPCs. A residence may have empty units. A workplace may have empty employee slots.

## 3D preview

Generate whitebox meshes from the 2D data:

- Footprint extrusion for building masses.
- Optional roof blockout.
- Simple road and river surfaces.
- Markers for entrances, units, job slots, and POIs.
- Debug colors or overlays for zone categories.

A map edit should update the preview predictably. Use derived/cache data where needed, but preserve the 2D source as authoritative.

## Validation

Check duplicate IDs, invalid polygons, missing templates, invalid references, zero/negative dimensions, inaccessible entrances, invalid slot assignments, road graph issues, and broken references to NPCs/buildings.

Validation should distinguish errors (must be fixed to cook/run) from warnings (may be intentional).
