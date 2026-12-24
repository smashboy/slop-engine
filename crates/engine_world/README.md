# `engine_world`

Backend-independent spatial identity and world-coordinate conventions.

- Distances use metres; world +Y is up and the horizontal ground plane is XZ.
- Map east maps to world +X; map north maps to world -Z; elevation maps to +Y.
- Map headings start at north and increase clockwise. World yaw is radians
  about +Y with zero facing +Z.
- `WorldId` and `WorldCellId` are stable domain identities. A cell is derived
  from its world ID and integer XZ cell coordinate, never from a loaded ECS
  entity or renderer mesh handle.
- `WorldPosition` and `WorldRotation` live in `engine_core::spatial` so
  renderer and physics adapters can convert them without making this domain
  crate depend on backend crates. Adapters share f32 metre conversion and
  quaternion order `(x, y, z, w)`.

Cell size is a project setting. The coordinate helper uses mathematical floor,
so negative coordinates and exact boundaries have deterministic cell results.
`CellDimensions` permits distinct X width and Z depth. `CellRegistry` stores
cells in coordinate order, rejects duplicate cell coordinates, and keeps source
references beside stable IDs. `CellBounds::debug_box` provides renderer-neutral
center/size values for a caller to turn into debug bounds. The CLI can inspect a
cell with `engine-cli world cell <world-id> <x> <z> <width-m> <depth-m>`.

`CellStreamer` computes a square cell radius around a world focus position and
dispatches each newly needed cell once, nearest first. Its lifecycle is
`Unloaded → Requested → Preparing → Prepared → Loaded`; cells leaving range
move through `Unloading → Unloaded`. Preparation failures retain a diagnostic
in `Failed` and can be retried while the cell remains in range. The streamer
tracks transient content only; `CellRegistry` keeps stable cell identities and
source references after render resources unload.

Origin rebasing and geospatial references are not part of the initial model.
