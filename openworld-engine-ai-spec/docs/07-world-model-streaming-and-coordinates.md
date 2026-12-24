# World Model, Coordinates, Partitioning, and Streaming

## Coordinate convention

Use a single engine-wide coordinate convention:

- Y is up.
- XZ is the horizontal ground plane.
- Distances are in metres.
- Angles and handedness must be documented and tested at backend boundaries.
- Physics, world editor, navigation, and renderer conversions must use shared helpers.

Do not allow different modules to silently assume different up axes or units.

## World hierarchy

```text
World
  Region
    District
      Zone
        Plot
          Building Instance
            Entrances
            Residential Units
            Workplace Slots
            Story/Interaction Points
  Road Network
  Pedestrian Network
  Terrain/Natural Areas
  Points of Interest
```

The hierarchy is a domain organization. A world does not need to instantiate every hierarchy node as an ECS entity.

## World cells

Use a configurable regular grid for the initial implementation. Begin testing with approximately 128m × 128m cells, but make the size a project setting and avoid assumptions that prevent later tuning.

Each cell has:

- Stable cell ID derived from world coordinates or explicit project data.
- World bounds.
- Source references for static geometry and placed objects.
- Cooked runtime package reference.
- Streaming state.
- LOD/HLOD metadata.
- Optional navigation data reference.

Do not use loaded mesh or ECS entity identity as cell identity.

## Streaming state model

At minimum, represent states such as:

- Unloaded.
- Requested.
- Loading/preparing.
- Ready for main-thread resource creation.
- Loaded/active.
- Unloading.
- Failed (with actionable error).

The state machine should prevent duplicate concurrent loads and unsafe unloads.

## Separate residency policies

Rendering, physics, navigation, and NPC simulation may need different activation distances and policies. Do not assume that unloading a render cell means deleting the persistent world records or NPC state associated with it.

A building can be visually unloaded but still provide an NPC home/work destination in the world model.

## LOD levels

Initial concept:

- LOD0: near, detailed mesh and full relevant collision.
- LOD1: medium, reduced mesh/collision as appropriate.
- LOD2: far, low-detail or proxy mesh.
- HLOD: grouped distant geometry for clusters where it is beneficial.

Stage 1 only needs a basic working LOD selection and proxy pipeline. It does not require automatic mesh simplification tools.

## Cell boundaries and floating point

Start with a single world origin for the POC. Keep world coordinates in a well-defined type and avoid scattering raw floating-point coordinate math. If large-world precision becomes a demonstrated issue, introduce origin rebasing or another precision strategy as a separate ADR.
