//! Backend-independent world identity, coordinates, and spatial bounds.
//!
//! World positions use metres, +Y up, and the XZ ground plane. Map east maps
//! to +X and map north maps to -Z. World and cell IDs remain stable values and
//! do not depend on ECS entity allocation or renderer mesh handles.

use engine_core::{EngineError, EngineResult};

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
        if !position.is_finite() {
            return Err(EngineError::new("cell lookup position must be finite"));
        }
        if !cell_size_m.is_finite() || cell_size_m <= 0.0 {
            return Err(EngineError::new(
                "world cell size must be finite and greater than zero metres",
            ));
        }
        let x = (position.x_m / cell_size_m).floor();
        let z = (position.z_m / cell_size_m).floor();
        let lower = i64::MIN as f64;
        let upper_exclusive = -(i64::MIN as f64);
        if x < lower || x >= upper_exclusive || z < lower || z >= upper_exclusive {
            return Err(EngineError::new(
                "world position exceeds the supported cell coordinate range",
            ));
        }
        Ok(Self {
            x: x as i64,
            z: z as i64,
        })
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
