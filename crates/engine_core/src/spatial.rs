//! Backend-independent spatial values using metres and a Y-up world.

use crate::{EngineError, EngineResult};

/// World-space position in metres: +X east, +Y up, and -Z north.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldPosition {
    /// East/west coordinate in metres.
    pub x_m: f64,
    /// Elevation in metres.
    pub y_m: f64,
    /// North/south coordinate in metres; north is negative Z.
    pub z_m: f64,
}

impl WorldPosition {
    /// Create a position in metres.
    #[must_use]
    pub const fn new(x_m: f64, y_m: f64, z_m: f64) -> Self {
        Self { x_m, y_m, z_m }
    }

    /// Convert to backend-friendly f32 metre coordinates, rejecting values
    /// that are non-finite or outside the representable f32 range.
    pub fn to_f32_meters(self) -> EngineResult<[f32; 3]> {
        let values = [self.x_m, self.y_m, self.z_m];
        if values
            .iter()
            .any(|value| !value.is_finite() || value.abs() > f32::MAX as f64)
        {
            return Err(EngineError::new(
                "world position must be finite and within the f32 metre range for renderer/physics conversion",
            ));
        }
        Ok([self.x_m as f32, self.y_m as f32, self.z_m as f32])
    }

    /// Build a world position from backend-friendly f32 metre coordinates.
    #[must_use]
    pub fn from_f32_meters(x_m: f32, y_m: f32, z_m: f32) -> Self {
        Self::new(f64::from(x_m), f64::from(y_m), f64::from(z_m))
    }

    /// Whether all coordinates are finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x_m.is_finite() && self.y_m.is_finite() && self.z_m.is_finite()
    }
}

/// Y-axis rotation in radians. Zero faces +Z; positive yaw rotates +Z toward +X.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldRotation {
    /// Rotation about the +Y axis in radians.
    pub yaw_radians: f64,
}

impl WorldRotation {
    /// Construct a world yaw in radians.
    #[must_use]
    pub const fn yaw(yaw_radians: f64) -> Self {
        Self { yaw_radians }
    }

    /// Convert yaw to an `(x, y, z, w)` unit quaternion for backend adapters.
    pub fn to_quaternion_xyzw(self) -> EngineResult<[f32; 4]> {
        if !self.yaw_radians.is_finite() {
            return Err(EngineError::new("world yaw must be finite"));
        }
        let half_yaw = self.yaw_radians * 0.5;
        Ok([0.0, half_yaw.sin() as f32, 0.0, half_yaw.cos() as f32])
    }

    /// Recover the yaw component from a finite, normalized `(x, y, z, w)`
    /// quaternion. Pitch and roll are outside this initial world convention.
    pub fn from_quaternion_xyzw(quaternion: [f32; 4]) -> EngineResult<Self> {
        if quaternion.iter().any(|value| !value.is_finite()) {
            return Err(EngineError::new("rotation quaternion must be finite"));
        }
        let [x, y, z, w] = quaternion;
        let norm_squared = x * x + y * y + z * z + w * w;
        if (norm_squared - 1.0).abs() > 1.0e-4 {
            return Err(EngineError::new(
                "rotation quaternion must have unit length",
            ));
        }
        let yaw = (2.0 * (w * y + x * z)).atan2(1.0 - 2.0 * (y * y + z * z));
        Ok(Self::yaw(f64::from(yaw)))
    }
}

/// Backend-independent world pose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldTransform {
    /// Position in metres.
    pub position: WorldPosition,
    /// Y-axis yaw in radians.
    pub rotation: WorldRotation,
}

impl WorldTransform {
    /// Create a world pose from position and yaw.
    #[must_use]
    pub const fn new(position: WorldPosition, rotation: WorldRotation) -> Self {
        Self { position, rotation }
    }
}
