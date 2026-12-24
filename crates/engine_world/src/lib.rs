//! Backend-independent world identity, coordinates, and spatial bounds.
//!
//! World positions use metres, +Y up, and the XZ ground plane. Map east maps
//! to +X and map north maps to -Z. World and cell IDs remain stable values and
//! do not depend on ECS entity allocation or renderer mesh handles.

use engine_core::{EngineError, EngineResult};
use std::collections::BTreeMap;

pub use engine_core::spatial::{WorldPosition, WorldRotation, WorldTransform};

/// Stable identity for one authored world.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorldId(String);

impl WorldId {
    /// Construct a stable world ID such as `world.river_town`.
    pub fn new(value: impl Into<String>) -> EngineResult<Self> {
        let value = value.into();
        if !valid_stable_id(&value) {
            return Err(EngineError::new(format!(
                "world ID '{value}' must use lowercase dot-separated stable ID segments"
            )));
        }
        Ok(Self(value))
    }

    /// Stable string form used by authored references and diagnostics.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Map-plane coordinates: east/north in metres and optional elevation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapPosition {
    /// Metres east of the map origin.
    pub east_m: f64,
    /// Metres north of the map origin.
    pub north_m: f64,
    /// Metres above the map origin.
    pub elevation_m: f64,
}

impl MapPosition {
    /// Convert map east/north/elevation to world X/Y/Z metres.
    pub fn to_world(self) -> EngineResult<WorldPosition> {
        if !self.east_m.is_finite() || !self.north_m.is_finite() || !self.elevation_m.is_finite() {
            return Err(EngineError::new("map coordinates must be finite"));
        }
        Ok(WorldPosition::new(
            self.east_m,
            self.elevation_m,
            -self.north_m,
        ))
    }

    /// Convert a world position back to map east/north/elevation metres.
    pub fn from_world(position: WorldPosition) -> EngineResult<Self> {
        if !position.is_finite() {
            return Err(EngineError::new("world position must be finite"));
        }
        Ok(Self {
            east_m: position.x_m,
            north_m: -position.z_m,
            elevation_m: position.y_m,
        })
    }
}

/// Heading on a 2D map: zero faces north and positive angles turn clockwise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapHeading {
    /// Clockwise angle from map north in radians.
    pub radians: f64,
}

impl MapHeading {
    /// Convert to a +Y world yaw (zero yaw faces +Z) in radians.
    pub fn to_world_rotation(self) -> EngineResult<WorldRotation> {
        if !self.radians.is_finite() {
            return Err(EngineError::new("map heading must be finite"));
        }
        Ok(WorldRotation::yaw(std::f64::consts::PI + self.radians))
    }
}

/// Inclusive axis-aligned world bounds in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldBounds {
    /// Minimum X/Y/Z position.
    pub min: WorldPosition,
    /// Maximum X/Y/Z position.
    pub max: WorldPosition,
}

impl WorldBounds {
    /// Create bounds with finite endpoints and ordered minimum/maximum values.
    pub fn new(min: WorldPosition, max: WorldPosition) -> EngineResult<Self> {
        if !min.is_finite() || !max.is_finite() {
            return Err(EngineError::new("world bounds must have finite endpoints"));
        }
        if min.x_m > max.x_m || min.y_m > max.y_m || min.z_m > max.z_m {
            return Err(EngineError::new(
                "world bounds minimum must not exceed maximum on any axis",
            ));
        }
        Ok(Self { min, max })
    }

    /// Whether the position is inside the bounds, including boundary faces.
    #[must_use]
    pub fn contains(self, position: WorldPosition) -> bool {
        position.is_finite()
            && position.x_m >= self.min.x_m
            && position.x_m <= self.max.x_m
            && position.y_m >= self.min.y_m
            && position.y_m <= self.max.y_m
            && position.z_m >= self.min.z_m
            && position.z_m <= self.max.z_m
    }
}

/// Integer coordinate of a regular world cell on the XZ ground plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellCoord {
    /// Cell coordinate along world +X.
    pub x: i64,
    /// Cell coordinate along world +Z.
    pub z: i64,
}

impl CellCoord {
    /// Find the containing cell for an XZ world position and positive cell size.
    /// Cell boundaries belong to the cell on their positive side; negative
    /// coordinates use mathematical floor (`-0.1m` maps to cell `-1`).
    pub fn from_position(position: WorldPosition, cell_size_m: f64) -> EngineResult<Self> {
        if !cell_size_m.is_finite() || cell_size_m <= 0.0 {
            return Err(EngineError::new(
                "world cell size must be finite and greater than zero metres",
            ));
        }
        let x = (position.x_m / cell_size_m).floor();
        let z = (position.z_m / cell_size_m).floor();
        cell_coord_from_indices(position, x, z)
    }
}

/// Stable cell identity derived from authored world identity and grid position.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorldCellId {
    /// Parent world identity.
    pub world: WorldId,
    /// Stable integer grid location.
    pub coord: CellCoord,
}

impl WorldCellId {
    /// Create a stable cell identity.
    #[must_use]
    pub const fn new(world: WorldId, coord: CellCoord) -> Self {
        Self { world, coord }
    }
}

/// Configurable regular-grid cell width/depth in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellDimensions {
    /// Cell width along world X.
    width_x_m: f64,
    /// Cell depth along world Z.
    depth_z_m: f64,
}

impl CellDimensions {
    /// Create positive finite horizontal cell dimensions.
    pub fn new(width_x_m: f64, depth_z_m: f64) -> EngineResult<Self> {
        if !width_x_m.is_finite() || !depth_z_m.is_finite() || width_x_m <= 0.0 || depth_z_m <= 0.0
        {
            return Err(EngineError::new(
                "world cell width and depth must be finite and greater than zero metres",
            ));
        }
        Ok(Self {
            width_x_m,
            depth_z_m,
        })
    }

    /// Configured width along world X in metres.
    #[must_use]
    pub const fn width_x_m(self) -> f64 {
        self.width_x_m
    }

    /// Configured depth along world Z in metres.
    #[must_use]
    pub const fn depth_z_m(self) -> f64 {
        self.depth_z_m
    }

    /// Find the cell containing a world position using mathematical floor.
    pub fn coord_for_position(self, position: WorldPosition) -> EngineResult<CellCoord> {
        let x = (position.x_m / self.width_x_m).floor();
        let z = (position.z_m / self.depth_z_m).floor();
        cell_coord_from_indices(position, x, z)
    }

    /// Calculate inclusive minimum and exclusive maximum XZ boundaries for a
    /// cell coordinate.
    pub fn bounds(self, coord: CellCoord) -> EngineResult<CellBounds> {
        let min_x_m = coord.x as f64 * self.width_x_m;
        let min_z_m = coord.z as f64 * self.depth_z_m;
        let max_x_m = (coord.x as f64 + 1.0) * self.width_x_m;
        let max_z_m = (coord.z as f64 + 1.0) * self.depth_z_m;
        if ![min_x_m, min_z_m, max_x_m, max_z_m]
            .iter()
            .all(|value| value.is_finite())
        {
            return Err(EngineError::new(
                "cell bounds exceed the finite world coordinate range",
            ));
        }
        Ok(CellBounds {
            min_x_m,
            max_x_m,
            min_z_m,
            max_z_m,
        })
    }
}

/// Horizontal extent of one cell, with a half-open max boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellBounds {
    /// Minimum world X in metres, inclusive.
    pub min_x_m: f64,
    /// Maximum world X in metres, exclusive.
    pub max_x_m: f64,
    /// Minimum world Z in metres, inclusive.
    pub min_z_m: f64,
    /// Maximum world Z in metres, exclusive.
    pub max_z_m: f64,
}

impl CellBounds {
    /// Center point for rendering a vertical wire box from `min_y_m` to
    /// `max_y_m`, along with its width/height/depth in metres.
    pub fn debug_box(
        self,
        min_y_m: f64,
        max_y_m: f64,
    ) -> EngineResult<(WorldPosition, WorldPosition)> {
        if !min_y_m.is_finite() || !max_y_m.is_finite() || min_y_m >= max_y_m {
            return Err(EngineError::new(
                "cell debug box requires finite, increasing vertical bounds",
            ));
        }
        let center = WorldPosition::new(
            (self.min_x_m + self.max_x_m) * 0.5,
            (min_y_m + max_y_m) * 0.5,
            (self.min_z_m + self.max_z_m) * 0.5,
        );
        let size = WorldPosition::new(
            self.max_x_m - self.min_x_m,
            max_y_m - min_y_m,
            self.max_z_m - self.min_z_m,
        );
        if !center.is_finite() || !size.is_finite() {
            return Err(EngineError::new(
                "cell debug box exceeds the finite world coordinate range",
            ));
        }
        Ok((center, size))
    }
}

/// Authored source references associated with a cell.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellSourceMetadata {
    /// Stable asset IDs or source-relative paths for this cell's content.
    pub references: Vec<String>,
}

/// A registered world cell and its authored source metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldCell {
    /// Stable identity derived from world ID and coordinates.
    pub id: WorldCellId,
    /// Source references used to build this cell's static data.
    pub source: CellSourceMetadata,
}

/// Deterministically ordered registry of authored cells for one world.
#[derive(Clone, Debug)]
pub struct CellRegistry {
    world: WorldId,
    dimensions: CellDimensions,
    cells: BTreeMap<CellCoord, WorldCell>,
}

/// Lifecycle state for one registered cell's transient streamed content.
///
/// A cell's [`WorldCellId`] lives in [`CellRegistry`] independently of this
/// state, so unloading content never changes domain identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellStreamState {
    /// No prepared or renderer-facing content is retained.
    #[default]
    Unloaded,
    /// The cell is inside the desired radius and awaits preparation.
    Requested,
    /// A caller is preparing CPU-side cell data.
    Preparing,
    /// CPU-side data is ready for the renderer-owning thread.
    Prepared,
    /// Cell content is active in the frame submission set.
    Loaded,
    /// The cell is outside the desired radius and is being released.
    Unloading,
    /// Preparation or activation failed; a diagnostic is retained for retry.
    Failed,
}

/// Read-only lifecycle and priority information for a registered cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellStreamStatus {
    /// Current lifecycle state.
    pub state: CellStreamState,
    /// Squared grid distance from the latest focus cell, when in range.
    pub distance_squared: Option<u128>,
    /// Most recent failure, retained until a retry begins.
    pub failure: Option<String>,
}

#[derive(Clone, Debug)]
struct StreamEntry {
    status: CellStreamStatus,
    desired: bool,
    dispatch_needed: bool,
}

/// Radius-based cell request planner and lifecycle state machine.
///
/// This type does not load files or call the renderer. A host consumes the
/// requested coordinates, performs CPU preparation on its worker side, then
/// reports preparation and main-thread activation/unload results here.
#[derive(Clone, Debug, Default)]
pub struct CellStreamer {
    entries: BTreeMap<CellCoord, StreamEntry>,
    focus: Option<CellCoord>,
    radius_cells: u32,
}

impl CellStreamer {
    /// Recompute desired cells around `focus_position` and return deduplicated
    /// load requests in nearest-first, stable-coordinate order.
    pub fn update_focus(
        &mut self,
        registry: &CellRegistry,
        focus_position: WorldPosition,
        radius_cells: u32,
    ) -> EngineResult<Vec<CellCoord>> {
        let focus = registry.dimensions.coord_for_position(focus_position)?;
        self.focus = Some(focus);
        self.radius_cells = radius_cells;

        for cell in registry.iter() {
            let coord = cell.id.coord;
            let dx = i128::from(coord.x) - i128::from(focus.x);
            let dz = i128::from(coord.z) - i128::from(focus.z);
            let radius = i128::from(radius_cells);
            let desired = dx.abs() <= radius && dz.abs() <= radius;
            let entry = self.entries.entry(coord).or_insert_with(|| StreamEntry {
                status: CellStreamStatus {
                    state: CellStreamState::Unloaded,
                    distance_squared: None,
                    failure: None,
                },
                desired: false,
                dispatch_needed: false,
            });
            entry.desired = desired;
            entry.status.distance_squared = desired.then(|| {
                (dx.unsigned_abs() * dx.unsigned_abs()) + (dz.unsigned_abs() * dz.unsigned_abs())
            });

            match (desired, entry.status.state) {
                (true, CellStreamState::Unloaded) => {
                    entry.status.state = CellStreamState::Requested;
                    entry.status.failure = None;
                    entry.dispatch_needed = true;
                }
                (false, CellStreamState::Requested | CellStreamState::Prepared) => {
                    entry.status.state = CellStreamState::Unloaded;
                    entry.dispatch_needed = false;
                }
                (false, CellStreamState::Preparing | CellStreamState::Loaded) => {
                    entry.status.state = CellStreamState::Unloading;
                }
                _ => {}
            }
        }

        let mut requests: Vec<_> = self
            .entries
            .iter()
            .filter_map(|(coord, entry)| {
                (entry.desired
                    && entry.dispatch_needed
                    && entry.status.state == CellStreamState::Requested)
                    .then_some((entry.status.distance_squared.unwrap_or(u128::MAX), *coord))
            })
            .collect();
        requests.sort_unstable();
        for (_, coord) in &requests {
            if let Some(entry) = self.entries.get_mut(coord) {
                entry.dispatch_needed = false;
            }
        }
        Ok(requests.into_iter().map(|(_, coord)| coord).collect())
    }

    /// Move one deduplicated request into CPU preparation.
    pub fn begin_prepare(&mut self, coord: CellCoord) -> EngineResult<()> {
        self.transition(
            coord,
            CellStreamState::Requested,
            CellStreamState::Preparing,
        )
    }

    /// Report successful CPU preparation. A cell that left the desired radius
    /// while preparing moves directly to `Unloading` for cleanup.
    pub fn mark_prepared(&mut self, coord: CellCoord) -> EngineResult<()> {
        let entry = self.entry_mut(coord)?;
        if entry.status.state != CellStreamState::Preparing {
            return Err(invalid_stream_transition(
                coord,
                entry.status.state,
                CellStreamState::Prepared,
            ));
        }
        entry.status.state = if entry.desired {
            CellStreamState::Prepared
        } else {
            CellStreamState::Unloading
        };
        Ok(())
    }

    /// Report renderer-thread activation of prepared content. If the cell
    /// became distant before activation, it instead enters cleanup.
    pub fn mark_loaded(&mut self, coord: CellCoord) -> EngineResult<()> {
        let entry = self.entry_mut(coord)?;
        if entry.status.state != CellStreamState::Prepared {
            return Err(invalid_stream_transition(
                coord,
                entry.status.state,
                CellStreamState::Loaded,
            ));
        }
        entry.status.state = if entry.desired {
            CellStreamState::Loaded
        } else {
            CellStreamState::Unloading
        };
        Ok(())
    }

    /// Report that transient CPU/render-facing content has been released.
    pub fn mark_unloaded(&mut self, coord: CellCoord) -> EngineResult<()> {
        self.transition(coord, CellStreamState::Unloading, CellStreamState::Unloaded)
    }

    /// Retain an actionable error and make the cell visible as failed.
    pub fn mark_failed(&mut self, coord: CellCoord, error: impl Into<String>) -> EngineResult<()> {
        let entry = self.entry_mut(coord)?;
        if !matches!(
            entry.status.state,
            CellStreamState::Requested | CellStreamState::Preparing | CellStreamState::Prepared
        ) {
            return Err(invalid_stream_transition(
                coord,
                entry.status.state,
                CellStreamState::Failed,
            ));
        }
        entry.status.state = CellStreamState::Failed;
        entry.status.failure = Some(error.into());
        Ok(())
    }

    /// Retry a failed cell that is still inside the current desired radius.
    pub fn retry(&mut self, coord: CellCoord) -> EngineResult<()> {
        let entry = self.entry_mut(coord)?;
        if entry.status.state != CellStreamState::Failed || !entry.desired {
            return Err(invalid_stream_transition(
                coord,
                entry.status.state,
                CellStreamState::Requested,
            ));
        }
        entry.status.state = CellStreamState::Requested;
        entry.status.failure = None;
        entry.dispatch_needed = true;
        Ok(())
    }

    /// Current state and diagnostics for a registered streaming coordinate.
    #[must_use]
    pub fn status(&self, coord: CellCoord) -> Option<&CellStreamStatus> {
        self.entries.get(&coord).map(|entry| &entry.status)
    }

    /// Cells whose loaded content must be released by the host.
    pub fn pending_unloads(&self) -> impl Iterator<Item = CellCoord> + '_ {
        self.entries.iter().filter_map(|(coord, entry)| {
            (entry.status.state == CellStreamState::Unloading).then_some(*coord)
        })
    }

    /// Current focus cell and configured radius, for debug overlays.
    #[must_use]
    pub fn focus(&self) -> Option<(CellCoord, u32)> {
        self.focus.map(|focus| (focus, self.radius_cells))
    }

    fn entry_mut(&mut self, coord: CellCoord) -> EngineResult<&mut StreamEntry> {
        self.entries.get_mut(&coord).ok_or_else(|| {
            EngineError::new(format!(
                "cell ({}, {}) has no streaming state; update the focus against its registry first",
                coord.x, coord.z
            ))
        })
    }

    fn transition(
        &mut self,
        coord: CellCoord,
        expected: CellStreamState,
        next: CellStreamState,
    ) -> EngineResult<()> {
        let entry = self.entry_mut(coord)?;
        if entry.status.state != expected {
            return Err(invalid_stream_transition(coord, entry.status.state, next));
        }
        entry.status.state = next;
        Ok(())
    }
}

fn invalid_stream_transition(
    coord: CellCoord,
    current: CellStreamState,
    next: CellStreamState,
) -> EngineError {
    EngineError::new(format!(
        "cell ({}, {}) cannot transition from {current:?} to {next:?}",
        coord.x, coord.z
    ))
}

impl CellRegistry {
    /// Create an empty registry with project-configured cell dimensions.
    #[must_use]
    pub fn new(world: WorldId, dimensions: CellDimensions) -> Self {
        Self {
            world,
            dimensions,
            cells: BTreeMap::new(),
        }
    }

    /// The configured horizontal dimensions used for mapping and bounds.
    #[must_use]
    pub const fn dimensions(&self) -> CellDimensions {
        self.dimensions
    }

    /// Map a position to this registry's stable cell ID.
    pub fn cell_id_for_position(&self, position: WorldPosition) -> EngineResult<WorldCellId> {
        Ok(WorldCellId::new(
            self.world.clone(),
            self.dimensions.coord_for_position(position)?,
        ))
    }

    /// Register a cell by coordinate. Re-registering a coordinate is an error
    /// so authored duplicates are visible instead of silently replacing data.
    pub fn register(
        &mut self,
        coord: CellCoord,
        source: CellSourceMetadata,
    ) -> EngineResult<&WorldCell> {
        if source
            .references
            .iter()
            .any(|reference| reference.trim().is_empty())
        {
            return Err(EngineError::new(format!(
                "cell ({}, {}) has an empty source reference",
                coord.x, coord.z
            )));
        }
        let cell = WorldCell {
            id: WorldCellId::new(self.world.clone(), coord),
            source,
        };
        match self.cells.entry(coord) {
            std::collections::btree_map::Entry::Vacant(entry) => Ok(entry.insert(cell)),
            std::collections::btree_map::Entry::Occupied(_) => Err(EngineError::new(format!(
                "world '{}' already has cell ({}, {})",
                self.world.as_str(),
                coord.x,
                coord.z
            ))),
        }
    }

    /// Get a registered cell by stable grid coordinate.
    #[must_use]
    pub fn get(&self, coord: CellCoord) -> Option<&WorldCell> {
        self.cells.get(&coord)
    }

    /// Get a cell's horizontal bounds using the registry's configured size.
    pub fn bounds(&self, coord: CellCoord) -> EngineResult<CellBounds> {
        self.dimensions.bounds(coord)
    }

    /// Iterate registered cells in stable X-then-Z coordinate order.
    pub fn iter(&self) -> impl Iterator<Item = &WorldCell> {
        self.cells.values()
    }

    /// Number of registered cells.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether no cells are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}

fn cell_coord_from_indices(position: WorldPosition, x: f64, z: f64) -> EngineResult<CellCoord> {
    if !position.is_finite() {
        return Err(EngineError::new("cell lookup position must be finite"));
    }
    let lower = i64::MIN as f64;
    let upper_exclusive = -(i64::MIN as f64);
    if !x.is_finite()
        || !z.is_finite()
        || x < lower
        || x >= upper_exclusive
        || z < lower
        || z >= upper_exclusive
    {
        return Err(EngineError::new(
            "world position exceeds the supported cell coordinate range",
        ));
    }
    Ok(CellCoord {
        x: x as i64,
        z: z as i64,
    })
}

fn valid_stable_id(value: &str) -> bool {
    value.contains('.')
        && value.split('.').all(|segment| {
            let mut chars = segment.chars();
            matches!(chars.next(), Some(first) if first.is_ascii_lowercase())
                && chars.all(|ch| {
                    ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-'
                })
        })
}
