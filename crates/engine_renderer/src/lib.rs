//! Engine-owned rendering facade backed by Raylib.
//!
//! Raylib types are private to this crate. [`Renderer`] owns the window and
//! must be created, used, and dropped on the main thread.

use engine_core::{EngineError, EngineResult};
use raylib::core::models::Model as RaylibModel;
use raylib::prelude::{
    Camera3D as RaylibCamera3D, Color, RaylibDraw, RaylibDraw3D, RaylibMode3DExt, Vector2, Vector3,
};
use raylib::{RaylibHandle, RaylibThread};
use std::collections::{BTreeMap, BTreeSet};

/// Window configuration for the renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

impl RendererConfig {
    /// Creates a window configuration after checking basic invalid input.
    pub fn new(title: impl Into<String>, width: u32, height: u32) -> EngineResult<Self> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(EngineError::new("renderer window title must not be empty"));
        }
        if width == 0 || height == 0 {
            return Err(EngineError::new(format!(
                "renderer window dimensions must be non-zero (received {width}x{height})"
            )));
        }
        Ok(Self {
            title,
            width,
            height,
        })
    }
}

/// Engine-owned 3D vector, independent of Raylib's math types.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const UP: Self = Self::new(0.0, 1.0, 0.0);

    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Euclidean distance to another renderer-space point in metres.
    #[must_use]
    pub fn distance(self, other: Self) -> f32 {
        let x = f64::from(self.x) - f64::from(other.x);
        let y = f64::from(self.y) - f64::from(other.y);
        let z = f64::from(self.z) - f64::from(other.z);
        (x.mul_add(x, y.mul_add(y, z * z))).sqrt() as f32
    }

    /// Convert a domain world position in metres to renderer coordinates.
    pub fn from_world_position(
        position: engine_core::spatial::WorldPosition,
    ) -> EngineResult<Self> {
        let [x, y, z] = position.to_f32_meters()?;
        Ok(Self::new(x, y, z))
    }

    /// Convert renderer coordinates back to domain world metres.
    #[must_use]
    pub fn to_world_position(self) -> engine_core::spatial::WorldPosition {
        engine_core::spatial::WorldPosition::from_f32_meters(self.x, self.y, self.z)
    }

    fn to_raylib(self) -> Vector3 {
        Vector3::new(self.x, self.y, self.z)
    }
}

/// Perspective camera submitted for one rendered frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3D {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub vertical_fov_degrees: f32,
}

impl Camera3D {
    /// Returns an engine-owned perspective camera after validating its projection.
    pub fn perspective(
        position: Vec3,
        target: Vec3,
        up: Vec3,
        vertical_fov_degrees: f32,
    ) -> EngineResult<Self> {
        if !vertical_fov_degrees.is_finite() || !(0.0..180.0).contains(&vertical_fov_degrees) {
            return Err(EngineError::new(format!(
                "camera vertical field of view must be finite and between 0 and 180 degrees (received {vertical_fov_degrees})"
            )));
        }
        let direction = Vec3::new(
            target.x - position.x,
            target.y - position.y,
            target.z - position.z,
        );
        let cross = Vec3::new(
            direction.y * up.z - direction.z * up.y,
            direction.z * up.x - direction.x * up.z,
            direction.x * up.y - direction.y * up.x,
        );
        let vectors = [
            position.x, position.y, position.z, target.x, target.y, target.z, up.x, up.y, up.z,
        ];
        if vectors.iter().any(|value| !value.is_finite())
            || direction.x * direction.x + direction.y * direction.y + direction.z * direction.z
                <= 1.0e-10
            || cross.x * cross.x + cross.y * cross.y + cross.z * cross.z <= 1.0e-10
        {
            return Err(EngineError::new(
                "camera position, target, and up vector must be finite and non-degenerate",
            ));
        }
        Ok(Self {
            position,
            target,
            up,
            vertical_fov_degrees,
        })
    }

    fn to_raylib(self) -> RaylibCamera3D {
        RaylibCamera3D::perspective(
            self.position.to_raylib(),
            self.target.to_raylib(),
            self.up.to_raylib(),
            self.vertical_fov_degrees,
        )
    }
}

/// Mouse input consumed by [`CameraController`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CameraInput {
    /// Pixel delta while the orbit button is held.
    pub orbit_delta: (f32, f32),
    /// Pixel delta while the pan button is held. Pan follows the camera's
    /// screen-right and screen-up directions.
    pub pan_delta: (f32, f32),
    /// Wheel delta; positive values zoom in.
    pub zoom_delta: f32,
}

/// Keyboard controls exposed by the bootstrap without leaking Raylib types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderKey {
    Pause,
    Faster,
    Slower,
}

/// Orbit camera state for blockout and editor testing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraController {
    target: Vec3,
    yaw_radians: f32,
    pitch_radians: f32,
    distance: f32,
    vertical_fov_degrees: f32,
}

impl CameraController {
    /// Create an orbit camera around `target` with a neutral elevated view.
    pub fn new(target: Vec3) -> Self {
        Self {
            target,
            yaw_radians: 0.72,
            pitch_radians: 0.52,
            distance: 14.0,
            vertical_fov_degrees: 45.0,
        }
    }

    /// Update the orbit, pan, and zoom state from engine-owned input values.
    pub fn update(&mut self, input: CameraInput) -> EngineResult<()> {
        let values = [
            input.orbit_delta.0,
            input.orbit_delta.1,
            input.pan_delta.0,
            input.pan_delta.1,
            input.zoom_delta,
        ];
        if values.iter().any(|value| !value.is_finite()) {
            return Err(EngineError::new(
                "camera input deltas must contain only finite values",
            ));
        }

        self.yaw_radians -= input.orbit_delta.0 * 0.006;
        self.pitch_radians = (self.pitch_radians - input.orbit_delta.1 * 0.006).clamp(-1.45, 1.45);
        let pan_scale = self.distance * 0.0015;
        let (sin_yaw, cos_yaw) = self.yaw_radians.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch_radians.sin_cos();
        let right = Vec3::new(cos_yaw, 0.0, -sin_yaw);
        let up = Vec3::new(-sin_yaw * sin_pitch, cos_pitch, -cos_yaw * sin_pitch);
        self.target.x += (-right.x * input.pan_delta.0 + up.x * input.pan_delta.1) * pan_scale;
        self.target.y += up.y * input.pan_delta.1 * pan_scale;
        self.target.z += (-right.z * input.pan_delta.0 + up.z * input.pan_delta.1) * pan_scale;
        self.distance = (self.distance * (-input.zoom_delta * 0.1).exp()).clamp(2.0, 200.0);
        Ok(())
    }

    /// Produce the engine-owned camera description for rendering.
    pub fn camera(self) -> EngineResult<Camera3D> {
        let horizontal = self.distance * self.pitch_radians.cos();
        let position = Vec3::new(
            self.target.x + horizontal * self.yaw_radians.sin(),
            self.target.y + self.distance * self.pitch_radians.sin(),
            self.target.z + horizontal * self.yaw_radians.cos(),
        );
        Camera3D::perspective(position, self.target, Vec3::UP, self.vertical_fov_degrees)
    }
}

/// Engine-owned color with 8-bit RGBA channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const WHITE: Self = Self::new(255, 255, 255, 255);
    pub const RED: Self = Self::new(230, 55, 50, 255);

    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    fn to_raylib(self) -> Color {
        Color::new(self.r, self.g, self.b, self.a)
    }
}

/// Simple sky, ambient tint, and sun values derived from an in-game hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayNightLighting {
    pub sky_color: Rgba8,
    pub ambient_color: Rgba8,
    /// Direction from the scene toward the sun.
    pub sun_direction: Vec3,
    pub sun_intensity: f32,
}

impl DayNightLighting {
    /// Approximate lighting parameters for an hour in `[0, 24)`.
    pub fn from_hour(hour: f64) -> EngineResult<Self> {
        if !hour.is_finite() || !(0.0..24.0).contains(&hour) {
            return Err(EngineError::new(
                "lighting hour must be finite and in [0, 24)",
            ));
        }
        let phase = (hour - 6.0) * std::f64::consts::PI / 12.0;
        let elevation = phase.sin() as f32;
        let daylight = elevation.max(0.0);
        let twilight = (1.0 - (elevation.abs() * 3.0).min(1.0)).max(0.0);
        let mix = |night: u8, day: u8, dusk: u8| -> u8 {
            let base = f32::from(night) + (f32::from(day) - f32::from(night)) * daylight;
            (base + (f32::from(dusk) - base) * twilight)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        let azimuth = (hour / 24.0 * std::f64::consts::TAU) as f32;
        let horizontal = (1.0 - elevation * elevation).max(0.0).sqrt();
        Ok(Self {
            sky_color: Rgba8::new(mix(12, 155, 205), mix(18, 205, 115), mix(42, 235, 105), 255),
            ambient_color: Rgba8::new(mix(45, 185, 150), mix(52, 190, 115), mix(85, 175, 105), 255),
            sun_direction: Vec3::new(
                azimuth.cos() * horizontal,
                elevation,
                azimuth.sin() * horizontal,
            ),
            sun_intensity: 0.18 + daylight * 0.82,
        })
    }
}

fn apply_lighting(color: Rgba8, lighting: DayNightLighting) -> Rgba8 {
    let tint = |channel: u8, ambient: u8| -> u8 {
        (f32::from(channel)
            * (0.36 + lighting.sun_intensity * 0.64)
            * (0.7 + f32::from(ambient) / 255.0 * 0.3))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Rgba8::new(
        tint(color.r, lighting.ambient_color.r),
        tint(color.g, lighting.ambient_color.g),
        tint(color.b, lighting.ambient_color.b),
        color.a,
    )
}

/// Minimal mesh geometry supported by the blockout renderer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MeshGeometry {
    /// Axis-aligned box described by its local-space dimensions.
    Box { size: Vec3 },
    /// Sphere described by its radius in metres.
    Sphere { radius: f32 },
    /// Horizontal XZ plane described by its width and depth.
    GroundPlane { size_x: f32, size_z: f32 },
}

/// Engine-owned static mesh description submitted for a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshDescription {
    /// Geometry for the current blockout renderer.
    pub geometry: MeshGeometry,
}

/// Position and scale for a submitted mesh. Rotation is deferred until the
/// renderer has a general mesh resource path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderTransform {
    /// World-space center/position.
    pub translation: Vec3,
    /// Per-axis scale multiplier.
    pub scale: Vec3,
}

impl RenderTransform {
    /// Identity transform at the origin.
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        scale: Vec3::new(1.0, 1.0, 1.0),
    };
}

/// Simple neutral color material for blockout meshes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialDescription {
    /// Diffuse/tint color.
    pub color: Rgba8,
}

impl MaterialDescription {
    /// Default whitebox material.
    pub const NEUTRAL: Self = Self {
        color: Rgba8::new(205, 205, 198, 255),
    };
}

/// One static mesh instance in the submitted scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StaticMesh {
    /// Frame-owned mesh description.
    pub mesh: MeshDescription,
    /// World placement and scale.
    pub transform: RenderTransform,
    /// Neutral or debug material.
    pub material: MaterialDescription,
}

/// One pre-authored representation in a mesh LOD set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LodRepresentation {
    /// Source model path. It is resolved by the renderer when the LOD set is loaded.
    pub asset_reference: String,
}

impl LodRepresentation {
    /// Describe one pre-authored LOD asset reference.
    #[must_use]
    pub fn new(asset_reference: impl Into<String>) -> Self {
        Self {
            asset_reference: asset_reference.into(),
        }
    }
}

/// Pre-authored mesh levels and adjacent distance thresholds.
///
/// For `n` representations, `n - 1` thresholds define near-to-far transitions.
/// Hysteresis is a symmetric band around every threshold: selection moves to a
/// farther level above `threshold + hysteresis/2` and returns to a nearer level
/// below `threshold - hysteresis/2`.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshLodConfig {
    representations: Vec<LodRepresentation>,
    transition_distances_m: Vec<f32>,
    hysteresis_m: f32,
}

impl MeshLodConfig {
    /// Validate pre-authored references, increasing thresholds, and a
    /// non-overlapping anti-flicker band.
    pub fn new(
        representations: Vec<LodRepresentation>,
        transition_distances_m: Vec<f32>,
        hysteresis_m: f32,
    ) -> EngineResult<Self> {
        if representations.len() < 2 {
            return Err(EngineError::new(
                "mesh LOD config requires at least two representations",
            ));
        }
        if representations
            .iter()
            .any(|representation| representation.asset_reference.trim().is_empty())
        {
            return Err(EngineError::new(
                "mesh LOD asset references must not be empty",
            ));
        }
        if transition_distances_m.len() + 1 != representations.len() {
            return Err(EngineError::new(format!(
                "mesh LOD config has {} representations but {} transition distances",
                representations.len(),
                transition_distances_m.len()
            )));
        }
        if transition_distances_m
            .iter()
            .any(|distance| !distance.is_finite() || *distance <= 0.0)
            || transition_distances_m
                .windows(2)
                .any(|pair| pair[0] >= pair[1])
        {
            return Err(EngineError::new(
                "mesh LOD transition distances must be positive, finite, and strictly increasing",
            ));
        }
        if !hysteresis_m.is_finite() || hysteresis_m < 0.0 {
            return Err(EngineError::new(
                "mesh LOD hysteresis must be finite and non-negative",
            ));
        }
        if transition_distances_m
            .windows(2)
            .any(|pair| hysteresis_m >= pair[1] - pair[0])
        {
            return Err(EngineError::new(
                "mesh LOD hysteresis must be smaller than the gap between adjacent transitions",
            ));
        }
        let half_hysteresis = hysteresis_m * 0.5;
        if transition_distances_m.iter().any(|distance| {
            *distance <= half_hysteresis || !(*distance + half_hysteresis).is_finite()
        }) {
            return Err(EngineError::new(
                "mesh LOD hysteresis must leave a positive finite transition band",
            ));
        }
        Ok(Self {
            representations,
            transition_distances_m,
            hysteresis_m,
        })
    }

    /// Pre-authored mesh representations ordered from near to far.
    #[must_use]
    pub fn representations(&self) -> &[LodRepresentation] {
        &self.representations
    }

    /// Distance thresholds from one level to the next, in metres.
    #[must_use]
    pub fn transition_distances_m(&self) -> &[f32] {
        &self.transition_distances_m
    }

    /// Symmetric hysteresis width applied around each transition threshold.
    #[must_use]
    pub const fn hysteresis_m(&self) -> f32 {
        self.hysteresis_m
    }
}

/// Per-renderable LOD selection state. Keep one selector with the rendered
/// object; it does not depend on world or ECS identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LodSelector {
    selected_level: usize,
}

impl LodSelector {
    /// Current level index, with zero being the nearest representation.
    #[must_use]
    pub const fn selected_level(self) -> usize {
        self.selected_level
    }

    /// Select a representation for the distance in metres while retaining the
    /// current level inside threshold hysteresis bands.
    pub fn select_for_distance(
        &mut self,
        config: &MeshLodConfig,
        distance_m: f32,
    ) -> EngineResult<usize> {
        if !distance_m.is_finite() || distance_m < 0.0 {
            return Err(EngineError::new(
                "mesh LOD camera distance must be finite and non-negative",
            ));
        }
        if self.selected_level >= config.representations.len() {
            return Err(EngineError::new(
                "mesh LOD selector level is not valid for this configuration",
            ));
        }
        let half_hysteresis = config.hysteresis_m * 0.5;
        while self.selected_level < config.transition_distances_m.len()
            && distance_m >= config.transition_distances_m[self.selected_level] + half_hysteresis
        {
            self.selected_level += 1;
        }
        while self.selected_level > 0
            && distance_m < config.transition_distances_m[self.selected_level - 1] - half_hysteresis
        {
            self.selected_level -= 1;
        }
        Ok(self.selected_level)
    }
}

/// Opaque renderer-owned resource identity for an uploaded cell mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderMeshHandle(u64);

/// Axis-aligned world-space bounds represented by a center and half extents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderBounds {
    /// World-space center in metres.
    pub center: Vec3,
    /// Non-negative half-widths along world X, Y, and Z in metres.
    pub half_extents: Vec3,
}

impl RenderBounds {
    /// Construct finite bounds with non-negative half extents.
    pub fn new(center: Vec3, half_extents: Vec3) -> EngineResult<Self> {
        if ![
            center.x,
            center.y,
            center.z,
            half_extents.x,
            half_extents.y,
            half_extents.z,
        ]
        .iter()
        .all(|value| value.is_finite())
            || half_extents.x < 0.0
            || half_extents.y < 0.0
            || half_extents.z < 0.0
        {
            return Err(EngineError::new(
                "render bounds require a finite center and finite non-negative half extents",
            ));
        }
        Ok(Self {
            center,
            half_extents,
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct FrustumPlane {
    normal: Vec3,
    distance: f32,
}

/// Six-plane perspective camera frustum used for conservative AABB culling.
#[derive(Clone, Copy, Debug)]
pub struct CameraFrustum {
    planes: [FrustumPlane; 6],
}

impl CameraFrustum {
    /// Build a perspective frustum from a camera, viewport aspect ratio, and
    /// near/far clipping distances.
    pub fn new(
        camera: Camera3D,
        aspect_ratio: f32,
        near_distance_m: f32,
        far_distance_m: f32,
    ) -> EngineResult<Self> {
        Camera3D::perspective(
            camera.position,
            camera.target,
            camera.up,
            camera.vertical_fov_degrees,
        )?;
        if !aspect_ratio.is_finite()
            || aspect_ratio <= 0.0
            || !near_distance_m.is_finite()
            || near_distance_m <= 0.0
            || !far_distance_m.is_finite()
            || far_distance_m <= near_distance_m
        {
            return Err(EngineError::new(
                "camera frustum requires a positive aspect ratio and finite ordered clip distances",
            ));
        }

        let forward = normalize(subtract(camera.target, camera.position))?;
        let right = normalize(cross(forward, camera.up))?;
        let up = normalize(cross(right, forward))?;
        let half_vertical_fov = (camera.vertical_fov_degrees.to_radians() * 0.5).tan();
        let half_horizontal_fov = half_vertical_fov * aspect_ratio;
        let mut planes = [
            plane(forward, camera.position, -near_distance_m)?,
            plane(scale(forward, -1.0), camera.position, far_distance_m)?,
            plane(
                add(scale(forward, half_horizontal_fov), right),
                camera.position,
                0.0,
            )?,
            plane(
                subtract(scale(forward, half_horizontal_fov), right),
                camera.position,
                0.0,
            )?,
            plane(
                add(scale(forward, half_vertical_fov), up),
                camera.position,
                0.0,
            )?,
            plane(
                subtract(scale(forward, half_vertical_fov), up),
                camera.position,
                0.0,
            )?,
        ];
        for item in &mut planes[2..] {
            let normalized = normalize(item.normal)?;
            item.distance /= length(item.normal);
            item.normal = normalized;
        }
        Ok(Self { planes })
    }

    /// Whether an AABB intersects or is inside all six frustum planes.
    #[must_use]
    pub fn intersects(self, bounds: RenderBounds) -> bool {
        self.planes.iter().all(|item| {
            let projected_radius = item.normal.x.abs() * bounds.half_extents.x
                + item.normal.y.abs() * bounds.half_extents.y
                + item.normal.z.abs() * bounds.half_extents.z;
            // Keep bounds slightly conservative to prevent edge-on objects
            // popping during small camera motion or float rounding.
            dot(item.normal, bounds.center) + item.distance + projected_radius >= -0.25
        })
    }
}

/// A distant cluster can substitute one proxy model for its member models.
#[derive(Clone, Debug)]
pub struct RenderProxyGroup {
    /// Fine representations used while the cluster is near.
    pub members: Vec<RenderMeshHandle>,
    /// Optional far representation. When absent, visible members are retained.
    pub proxy: Option<RenderMeshHandle>,
    /// Conservative bounds enclosing the members and proxy.
    pub bounds: RenderBounds,
    /// Camera distance at or beyond which the proxy is selected.
    pub proxy_distance_m: f32,
}

impl RenderProxyGroup {
    /// Whether this group should submit its proxy at the supplied camera
    /// position. A group without a proxy always falls back to its members.
    pub fn should_use_proxy(&self, camera_position: Vec3) -> EngineResult<bool> {
        if !self.proxy_distance_m.is_finite() || self.proxy_distance_m < 0.0 {
            return Err(EngineError::new(
                "render proxy distance must be finite and non-negative",
            ));
        }
        RenderBounds::new(self.bounds.center, self.bounds.half_extents)?;
        if ![camera_position.x, camera_position.y, camera_position.z]
            .iter()
            .all(|value| value.is_finite())
        {
            return Err(EngineError::new(
                "render proxy camera position must be finite",
            ));
        }
        select_proxy_for_distance(
            camera_position.distance(self.bounds.center),
            self.proxy_distance_m,
            self.proxy.is_some(),
        )
    }
}

/// Select a distant proxy only when one exists and its distance threshold is
/// reached. Missing proxy data returns `false`, preserving member rendering.
pub fn select_proxy_for_distance(
    camera_distance_m: f32,
    proxy_distance_m: f32,
    has_proxy: bool,
) -> EngineResult<bool> {
    if !camera_distance_m.is_finite()
        || camera_distance_m < 0.0
        || !proxy_distance_m.is_finite()
        || proxy_distance_m < 0.0
    {
        return Err(EngineError::new(
            "proxy selection distances must be finite and non-negative",
        ));
    }
    Ok(has_proxy && camera_distance_m >= proxy_distance_m)
}

/// Counts from the most recent renderer submission after culling and proxy
/// selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    /// Models or frame meshes actually submitted for drawing.
    pub visible_objects: usize,
    /// Fine objects rejected by the view frustum or replaced by a proxy.
    pub culled_objects: usize,
    /// Proxy representations submitted instead of their member objects.
    pub proxy_objects: usize,
    /// Visible bounds projected onto the ground as simple directional shadows.
    pub shadow_casters: usize,
}

/// Project a conservative AABB silhouette onto a horizontal ground plane.
///
/// The returned polygon is a flat, convex approximation. It does not perform
/// per-triangle occlusion or self-shadowing. An empty polygon means the object
/// is below the ground plane or the sun is below the horizon.
pub fn project_shadow_bounds(
    bounds: RenderBounds,
    ground_y: f32,
    lighting: DayNightLighting,
) -> EngineResult<Vec<Vec3>> {
    RenderBounds::new(bounds.center, bounds.half_extents)?;
    if !ground_y.is_finite() {
        return Err(EngineError::new("shadow ground height must be finite"));
    }
    if ![
        lighting.sun_direction.x,
        lighting.sun_direction.y,
        lighting.sun_direction.z,
        lighting.sun_intensity,
    ]
    .iter()
    .all(|value| value.is_finite())
    {
        return Err(EngineError::new("shadow lighting values must be finite"));
    }
    let sun_y = lighting.sun_direction.y;
    let top_y = bounds.center.y + bounds.half_extents.y;
    let height = top_y - ground_y;
    if sun_y <= 0.05 || height <= 0.0 || lighting.sun_intensity <= 0.05 {
        return Ok(Vec::new());
    }
    let ray_distance = (height / sun_y).min(24.0);
    let shift_x = -lighting.sun_direction.x * ray_distance;
    let shift_z = -lighting.sun_direction.z * ray_distance;
    let y = ground_y + 0.025;
    let mut points = Vec::with_capacity(8);
    for x_sign in [-1.0, 1.0] {
        for z_sign in [-1.0, 1.0] {
            let x = bounds.center.x + x_sign * bounds.half_extents.x;
            let z = bounds.center.z + z_sign * bounds.half_extents.z;
            points.push((x, z));
            points.push((x + shift_x, z + shift_z));
        }
    }
    let hull = convex_hull_xz(points);
    Ok(hull.into_iter().map(|(x, z)| Vec3::new(x, y, z)).collect())
}

fn convex_hull_xz(mut points: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    points.sort_by(|left, right| {
        left.0
            .total_cmp(&right.0)
            .then_with(|| left.1.total_cmp(&right.1))
    });
    points.dedup_by(|left, right| left.0 == right.0 && left.1 == right.1);
    if points.len() <= 2 {
        return points;
    }
    let cross = |origin: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - origin.0) * (b.1 - origin.1) - (a.1 - origin.1) * (b.0 - origin.0)
    };
    let mut lower = Vec::new();
    for point in points.iter().copied() {
        while lower.len() >= 2
            && cross(lower[lower.len() - 2], lower[lower.len() - 1], point) <= 0.0
        {
            lower.pop();
        }
        lower.push(point);
    }
    let mut upper = Vec::new();
    for point in points.iter().rev().copied() {
        while upper.len() >= 2
            && cross(upper[upper.len() - 2], upper[upper.len() - 1], point) <= 0.0
        {
            upper.pop();
        }
        upper.push(point);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Borrowed inputs for one culling-aware scene submission.
pub struct RenderSceneSubmission<'a> {
    /// Frame-owned static meshes.
    pub meshes: &'a [StaticMesh],
    /// Frame-owned debug primitives.
    pub primitives: &'a [RenderPrimitive],
    /// Uploaded models not managed by a proxy group.
    pub uploaded_models: &'a [RenderMeshHandle],
    /// Optional member/proxy substitutions for distant clusters.
    pub proxy_groups: &'a [RenderProxyGroup],
    /// 2D diagnostic lines drawn after the 3D pass.
    pub overlay: &'a [String],
}

struct UploadedRenderMesh {
    model: RaylibModel,
    translation: Vec3,
    scale: Vec3,
    color: Rgba8,
    bounds: Option<RenderBounds>,
}

/// Small set of engine-owned debug primitives for the renderer bootstrap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderPrimitive {
    Cube {
        center: Vec3,
        size: Vec3,
        color: Rgba8,
    },
    Grid {
        slices: i32,
        spacing: f32,
    },
    Axes {
        origin: Vec3,
        length: f32,
    },
    Bounds {
        center: Vec3,
        size: Vec3,
        color: Rgba8,
    },
}

/// Owns Raylib's window and translates engine render descriptions to Raylib.
///
/// Keep this value on the main thread: Raylib's window, GPU, and thread token
/// are all main-thread owned. Dropping this value drops Raylib's RAII handles
/// and closes the window.
pub struct Renderer {
    raylib: RaylibHandle,
    thread: RaylibThread,
    aspect_ratio: f32,
    uploaded_meshes: BTreeMap<RenderMeshHandle, UploadedRenderMesh>,
    next_mesh_handle: u64,
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // Models release GPU resources and must be dropped before Raylib's
        // context owner. Renderer itself is created and dropped on one thread.
        self.uploaded_meshes.clear();
    }
}

impl Renderer {
    /// Opens a window using the configured Raylib backend.
    pub fn new(config: RendererConfig) -> EngineResult<Self> {
        let width = i32::try_from(config.width).map_err(|_| {
            EngineError::new(format!(
                "renderer window width {} exceeds Raylib's supported range",
                config.width
            ))
        })?;
        let height = i32::try_from(config.height).map_err(|_| {
            EngineError::new(format!(
                "renderer window height {} exceeds Raylib's supported range",
                config.height
            ))
        })?;
        let (raylib, thread) = raylib::init()
            .size(width, height)
            .title(&config.title)
            .build();
        Ok(Self {
            raylib,
            thread,
            aspect_ratio: width as f32 / height as f32,
            uploaded_meshes: BTreeMap::new(),
            next_mesh_handle: 1,
        })
    }

    /// Load a cell model and upload its GPU resources on the renderer-owning
    /// thread. Source decoding can be checked/prepared on a worker first.
    pub fn upload_cell_model(
        &mut self,
        source_path: &str,
        translation: Vec3,
        scale: Vec3,
        color: Rgba8,
    ) -> EngineResult<RenderMeshHandle> {
        self.upload_cell_model_inner(source_path, translation, scale, color, None)
    }

    /// Load and upload a model with world-space bounds for frustum culling.
    pub fn upload_cell_model_with_bounds(
        &mut self,
        source_path: &str,
        translation: Vec3,
        scale: Vec3,
        color: Rgba8,
        bounds: RenderBounds,
    ) -> EngineResult<RenderMeshHandle> {
        self.upload_cell_model_inner(source_path, translation, scale, color, Some(bounds))
    }

    fn upload_cell_model_inner(
        &mut self,
        source_path: &str,
        translation: Vec3,
        scale: Vec3,
        color: Rgba8,
        bounds: Option<RenderBounds>,
    ) -> EngineResult<RenderMeshHandle> {
        if let Some(bounds) = bounds {
            RenderBounds::new(bounds.center, bounds.half_extents)?;
        }
        if source_path.trim().is_empty()
            || ![
                translation.x,
                translation.y,
                translation.z,
                scale.x,
                scale.y,
                scale.z,
            ]
            .iter()
            .all(|value| value.is_finite())
            || scale.x <= 0.0
            || scale.y <= 0.0
            || scale.z <= 0.0
        {
            return Err(EngineError::new(
                "cell model upload requires a source path, finite translation, and positive finite scale",
            ));
        }
        let model = self
            .raylib
            .load_model(&self.thread, source_path)
            .map_err(|error| {
                EngineError::new(format!(
                    "cell model '{source_path}' GPU upload failed: {error}"
                ))
            })?;
        let handle = RenderMeshHandle(self.next_mesh_handle);
        self.next_mesh_handle = self
            .next_mesh_handle
            .checked_add(1)
            .ok_or_else(|| EngineError::new("renderer mesh handle space is exhausted"))?;
        self.uploaded_meshes.insert(
            handle,
            UploadedRenderMesh {
                model,
                translation,
                scale,
                color,
                bounds,
            },
        );
        Ok(handle)
    }

    /// Release one renderer-owned cell mesh on the renderer-owning thread.
    pub fn unload_cell_mesh(&mut self, handle: RenderMeshHandle) -> EngineResult<()> {
        self.uploaded_meshes.remove(&handle).ok_or_else(|| {
            EngineError::new(format!("renderer mesh handle {} is not loaded", handle.0))
        })?;
        Ok(())
    }

    /// Returns whether the user has requested that the window close.
    #[must_use]
    pub fn should_close(&self) -> bool {
        self.raylib.window_should_close()
    }

    /// Read renderer input for the blockout orbit camera. Right drag orbits,
    /// middle drag pans, and the mouse wheel zooms. Raylib input remains private
    /// to this crate.
    #[must_use]
    pub fn camera_input(&self) -> CameraInput {
        use raylib::consts::MouseButton;
        let delta = self.raylib.get_mouse_delta();
        let orbiting = self
            .raylib
            .is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT);
        let panning = self
            .raylib
            .is_mouse_button_down(MouseButton::MOUSE_BUTTON_MIDDLE);
        CameraInput {
            orbit_delta: if orbiting {
                (delta.x, delta.y)
            } else {
                (0.0, 0.0)
            },
            pan_delta: if panning {
                (delta.x, delta.y)
            } else {
                (0.0, 0.0)
            },
            zoom_delta: self.raylib.get_mouse_wheel_move(),
        }
    }

    /// Read a pressed key edge for the bootstrap's clock controls.
    #[must_use]
    pub fn key_pressed(&self, key: RenderKey) -> bool {
        use raylib::consts::KeyboardKey;
        let key = match key {
            RenderKey::Pause => KeyboardKey::KEY_P,
            RenderKey::Faster => KeyboardKey::KEY_EQUAL,
            RenderKey::Slower => KeyboardKey::KEY_MINUS,
        };
        self.raylib.is_key_pressed(key)
    }

    /// Begins and ends one frame, submitting the camera and engine primitives.
    pub fn render_frame(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        primitives: &[RenderPrimitive],
    ) -> EngineResult<()> {
        self.render_scene(camera, background, &[], primitives)
    }

    /// Submit frame-owned static meshes and debug primitives through the
    /// engine renderer API. Mesh/material descriptions live through this call;
    /// this backend does not retain GPU handles after the frame.
    pub fn render_scene(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        meshes: &[StaticMesh],
        primitives: &[RenderPrimitive],
    ) -> EngineResult<()> {
        self.render_scene_with_overlay(camera, background, meshes, primitives, &[])
    }

    /// Submit a scene and draw a small engine-owned diagnostic overlay after
    /// the 3D pass. Overlay strings are frame-owned and are not retained.
    pub fn render_scene_with_overlay(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        meshes: &[StaticMesh],
        primitives: &[RenderPrimitive],
        overlay: &[String],
    ) -> EngineResult<()> {
        self.render_streamed_scene(camera, background, meshes, primitives, &[], overlay)
    }

    /// Submit frame-owned scene descriptions, retained cell resources, and a
    /// diagnostic overlay. Retained handles remain live until explicitly
    /// removed with [`Renderer::unload_cell_mesh`].
    pub fn render_streamed_scene(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        meshes: &[StaticMesh],
        primitives: &[RenderPrimitive],
        uploaded_cells: &[RenderMeshHandle],
        overlay: &[String],
    ) -> EngineResult<()> {
        self.render_culled_scene(
            camera,
            background,
            RenderSceneSubmission {
                meshes,
                primitives,
                uploaded_models: uploaded_cells,
                proxy_groups: &[],
                overlay,
            },
        )?;
        Ok(())
    }

    /// Cull frame meshes and uploaded models against the camera frustum,
    /// substitute configured far proxies, then render and return draw counts.
    pub fn render_culled_scene(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        submission: RenderSceneSubmission<'_>,
    ) -> EngineResult<RenderStats> {
        self.render_culled_scene_inner(camera, background, submission, None)
    }

    /// Cull and submit a scene with world-time-driven sky and material tint.
    pub fn render_culled_scene_with_lighting(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        submission: RenderSceneSubmission<'_>,
        lighting: DayNightLighting,
    ) -> EngineResult<RenderStats> {
        self.render_culled_scene_inner(camera, background, submission, Some(lighting))
    }

    fn render_culled_scene_inner(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        submission: RenderSceneSubmission<'_>,
        lighting: Option<DayNightLighting>,
    ) -> EngineResult<RenderStats> {
        let RenderSceneSubmission {
            meshes,
            primitives,
            uploaded_models,
            proxy_groups,
            overlay,
        } = submission;
        validate_render_scene(meshes, primitives)?;
        let frustum = CameraFrustum::new(camera, self.aspect_ratio, 0.1, 1000.0)?;
        let mut grouped_handles = BTreeSet::new();
        for group in proxy_groups {
            if group.members.is_empty() && group.proxy.is_none() {
                return Err(EngineError::new(
                    "render proxy group requires member models or a proxy model",
                ));
            }
            group.should_use_proxy(camera.position)?;
            for handle in group.members.iter().chain(group.proxy.iter()) {
                if !grouped_handles.insert(*handle) {
                    return Err(EngineError::new(format!(
                        "renderer mesh handle {} appears in more than one proxy group",
                        handle.0
                    )));
                }
            }
        }
        for handle in uploaded_models.iter().chain(grouped_handles.iter()) {
            if !self.uploaded_meshes.contains_key(handle) {
                return Err(EngineError::new(format!(
                    "renderer mesh handle {} is not loaded",
                    handle.0
                )));
            }
        }

        let mut stats = RenderStats::default();
        let mut visible_meshes = Vec::with_capacity(meshes.len());
        for mesh in meshes {
            if frustum.intersects(bounds_for_static_mesh(*mesh)?) {
                visible_meshes.push(*mesh);
                stats.visible_objects += 1;
            } else {
                stats.culled_objects += 1;
            }
        }

        let mut visible_handles = Vec::with_capacity(uploaded_models.len());
        for group in proxy_groups {
            if !frustum.intersects(group.bounds) {
                stats.culled_objects += group.members.len();
                continue;
            }
            let use_proxy = group.should_use_proxy(camera.position)?;
            if use_proxy {
                if let Some(proxy) = group.proxy {
                    visible_handles.push(proxy);
                    stats.visible_objects += 1;
                    stats.culled_objects += group.members.len();
                    stats.proxy_objects += 1;
                }
            } else {
                for handle in &group.members {
                    let uploaded = &self.uploaded_meshes[handle];
                    if uploaded
                        .bounds
                        .is_none_or(|bounds| frustum.intersects(bounds))
                    {
                        visible_handles.push(*handle);
                        stats.visible_objects += 1;
                    } else {
                        stats.culled_objects += 1;
                    }
                }
            }
        }

        for handle in uploaded_models {
            if grouped_handles.contains(handle) {
                continue;
            }
            let uploaded = &self.uploaded_meshes[handle];
            if uploaded
                .bounds
                .is_none_or(|bounds| frustum.intersects(bounds))
            {
                visible_handles.push(*handle);
                stats.visible_objects += 1;
            } else {
                stats.culled_objects += 1;
            }
        }

        let ground_levels = visible_meshes
            .iter()
            .filter_map(|mesh| {
                matches!(mesh.mesh.geometry, MeshGeometry::GroundPlane { .. })
                    .then_some(mesh.transform.translation.y)
            })
            .collect::<Vec<_>>();
        let shadow_polygons = match lighting {
            Some(lighting) if !ground_levels.is_empty() => {
                let mut casters = Vec::new();
                for mesh in &visible_meshes {
                    if matches!(
                        mesh.mesh.geometry,
                        MeshGeometry::Box { .. } | MeshGeometry::Sphere { .. }
                    ) {
                        casters.push(bounds_for_static_mesh(*mesh)?);
                    }
                }
                for handle in &visible_handles {
                    if let Some(bounds) = self.uploaded_meshes[handle].bounds {
                        casters.push(bounds);
                    }
                }
                let polygons = casters
                    .into_iter()
                    .filter_map(|bounds| {
                        let object_bottom = bounds.center.y - bounds.half_extents.y;
                        ground_levels
                            .iter()
                            .copied()
                            .filter(|ground_y| *ground_y <= object_bottom + 0.03)
                            .max_by(f32::total_cmp)
                            .map(|ground_y| (bounds, ground_y))
                    })
                    .map(|(bounds, ground_y)| project_shadow_bounds(bounds, ground_y, lighting))
                    .collect::<EngineResult<Vec<_>>>()?
                    .into_iter()
                    .filter(|polygon| polygon.len() >= 3)
                    .collect::<Vec<_>>();
                stats.shadow_casters = polygons.len();
                polygons
            }
            _ => Vec::new(),
        };

        let mut drawing = self.raylib.begin_drawing(&self.thread);
        drawing.clear_background(
            lighting
                .map_or(background, |state| state.sky_color)
                .to_raylib(),
        );
        let uploaded_meshes = &self.uploaded_meshes;
        drawing.draw_mode3D(camera.to_raylib(), |mut scene| {
            for instance in &visible_meshes {
                if let MeshGeometry::GroundPlane { size_x, size_z } = instance.mesh.geometry {
                    scene.draw_plane(
                        instance.transform.translation.to_raylib(),
                        Vector2::new(
                            size_x * instance.transform.scale.x,
                            size_z * instance.transform.scale.z,
                        ),
                        lighting
                            .map_or(instance.material.color, |state| {
                                apply_lighting(instance.material.color, state)
                            })
                            .to_raylib(),
                    );
                }
            }
            let shadow_color = Color::new(16, 19, 28, 92);
            for polygon in &shadow_polygons {
                for index in 1..polygon.len() - 1 {
                    scene.draw_triangle3D(
                        polygon[0].to_raylib(),
                        polygon[index + 1].to_raylib(),
                        polygon[index].to_raylib(),
                        shadow_color,
                    );
                }
            }
            for handle in &visible_handles {
                if let Some(uploaded) = uploaded_meshes.get(handle) {
                    scene.draw_model_ex(
                        &uploaded.model,
                        uploaded.translation.to_raylib(),
                        Vector3::Y,
                        0.0,
                        uploaded.scale.to_raylib(),
                        lighting
                            .map_or(uploaded.color, |state| {
                                apply_lighting(uploaded.color, state)
                            })
                            .to_raylib(),
                    );
                }
            }
            for instance in &visible_meshes {
                if let MeshGeometry::Box { size } = instance.mesh.geometry {
                    scene.draw_cube_v(
                        instance.transform.translation.to_raylib(),
                        Vec3::new(
                            size.x * instance.transform.scale.x,
                            size.y * instance.transform.scale.y,
                            size.z * instance.transform.scale.z,
                        )
                        .to_raylib(),
                        lighting
                            .map_or(instance.material.color, |state| {
                                apply_lighting(instance.material.color, state)
                            })
                            .to_raylib(),
                    );
                } else if let MeshGeometry::Sphere { radius } = instance.mesh.geometry {
                    scene.draw_sphere(
                        instance.transform.translation.to_raylib(),
                        radius * instance.transform.scale.x,
                        lighting
                            .map_or(instance.material.color, |state| {
                                apply_lighting(instance.material.color, state)
                            })
                            .to_raylib(),
                    );
                }
            }
            for primitive in primitives {
                match *primitive {
                    RenderPrimitive::Cube {
                        center,
                        size,
                        color,
                    } => scene.draw_cube_v(center.to_raylib(), size.to_raylib(), color.to_raylib()),
                    RenderPrimitive::Grid { slices, spacing } => scene.draw_grid(slices, spacing),
                    RenderPrimitive::Axes { origin, length } => {
                        let start = origin.to_raylib();
                        scene.draw_line3D(
                            start,
                            Vec3::new(origin.x + length, origin.y, origin.z).to_raylib(),
                            Color::RED,
                        );
                        scene.draw_line3D(
                            start,
                            Vec3::new(origin.x, origin.y + length, origin.z).to_raylib(),
                            Color::GREEN,
                        );
                        scene.draw_line3D(
                            start,
                            Vec3::new(origin.x, origin.y, origin.z + length).to_raylib(),
                            Color::BLUE,
                        );
                    }
                    RenderPrimitive::Bounds {
                        center,
                        size,
                        color,
                    } => scene.draw_cube_wires_v(
                        center.to_raylib(),
                        size.to_raylib(),
                        color.to_raylib(),
                    ),
                }
            }
        });
        for (line, text) in overlay.iter().enumerate() {
            let y = 12 + i32::try_from(line).unwrap_or(i32::MAX / 20) * 20;
            drawing.draw_text(text, 12, y, 18, Color::new(25, 30, 38, 240));
        }
        Ok(stats)
    }
}

fn bounds_for_static_mesh(mesh: StaticMesh) -> EngineResult<RenderBounds> {
    let half_extents = match mesh.mesh.geometry {
        MeshGeometry::Box { size } => Vec3::new(
            size.x * mesh.transform.scale.x * 0.5,
            size.y * mesh.transform.scale.y * 0.5,
            size.z * mesh.transform.scale.z * 0.5,
        ),
        MeshGeometry::Sphere { radius } => Vec3::new(
            radius * mesh.transform.scale.x,
            radius * mesh.transform.scale.y,
            radius * mesh.transform.scale.z,
        ),
        MeshGeometry::GroundPlane { size_x, size_z } => Vec3::new(
            size_x * mesh.transform.scale.x * 0.5,
            0.05 * mesh.transform.scale.y,
            size_z * mesh.transform.scale.z * 0.5,
        ),
    };
    RenderBounds::new(mesh.transform.translation, half_extents)
}

fn plane(normal: Vec3, point: Vec3, offset: f32) -> EngineResult<FrustumPlane> {
    if !offset.is_finite() {
        return Err(EngineError::new("camera frustum plane is not finite"));
    }
    Ok(FrustumPlane {
        normal,
        distance: -dot(normal, point) + offset,
    })
}

fn normalize(value: Vec3) -> EngineResult<Vec3> {
    let magnitude = length(value);
    if !magnitude.is_finite() || magnitude <= f32::EPSILON {
        return Err(EngineError::new(
            "camera frustum basis contains a degenerate vector",
        ));
    }
    Ok(scale(value, 1.0 / magnitude))
}

fn length(value: Vec3) -> f32 {
    (value
        .x
        .mul_add(value.x, value.y.mul_add(value.y, value.z * value.z)))
    .sqrt()
}

fn dot(left: Vec3, right: Vec3) -> f32 {
    left.x
        .mul_add(right.x, left.y.mul_add(right.y, left.z * right.z))
}

fn cross(left: Vec3, right: Vec3) -> Vec3 {
    Vec3::new(
        left.y * right.z - left.z * right.y,
        left.z * right.x - left.x * right.z,
        left.x * right.y - left.y * right.x,
    )
}

fn add(left: Vec3, right: Vec3) -> Vec3 {
    Vec3::new(left.x + right.x, left.y + right.y, left.z + right.z)
}

fn subtract(left: Vec3, right: Vec3) -> Vec3 {
    Vec3::new(left.x - right.x, left.y - right.y, left.z - right.z)
}

fn scale(value: Vec3, amount: f32) -> Vec3 {
    Vec3::new(value.x * amount, value.y * amount, value.z * amount)
}

/// Validate engine-owned scene descriptions before passing them to the backend.
pub fn validate_render_scene(
    meshes: &[StaticMesh],
    primitives: &[RenderPrimitive],
) -> EngineResult<()> {
    for (index, mesh) in meshes.iter().enumerate() {
        let scale = mesh.transform.scale;
        let position = mesh.transform.translation;
        let fields = [
            position.x, position.y, position.z, scale.x, scale.y, scale.z,
        ];
        if fields.iter().any(|value| !value.is_finite())
            || scale.x <= 0.0
            || scale.y <= 0.0
            || scale.z <= 0.0
        {
            return Err(EngineError::new(format!(
                "static mesh at index {index} has non-finite position or non-positive/non-finite scale"
            )));
        }
        let valid_geometry = match mesh.mesh.geometry {
            MeshGeometry::Box { size } => {
                size.x.is_finite()
                    && size.y.is_finite()
                    && size.z.is_finite()
                    && size.x > 0.0
                    && size.y > 0.0
                    && size.z > 0.0
            }
            MeshGeometry::Sphere { radius } => radius.is_finite() && radius > 0.0,
            MeshGeometry::GroundPlane { size_x, size_z } => {
                size_x.is_finite() && size_z.is_finite() && size_x > 0.0 && size_z > 0.0
            }
        };
        if !valid_geometry {
            return Err(EngineError::new(format!(
                "static mesh at index {index} has invalid dimensions"
            )));
        }
    }
    for (index, primitive) in primitives.iter().enumerate() {
        match *primitive {
            RenderPrimitive::Grid { slices, spacing } => {
                if slices <= 0 || !spacing.is_finite() || spacing <= 0.0 {
                    return Err(EngineError::new(format!(
                        "debug grid at index {index} requires positive slices and finite positive spacing"
                    )));
                }
            }
            RenderPrimitive::Axes { origin, length } => {
                if ![origin.x, origin.y, origin.z, length]
                    .iter()
                    .all(|value| value.is_finite())
                    || length <= 0.0
                {
                    return Err(EngineError::new(format!(
                        "debug axes at index {index} require a finite origin and positive finite length"
                    )));
                }
            }
            RenderPrimitive::Bounds { center, size, .. }
            | RenderPrimitive::Cube { center, size, .. } => {
                if ![center.x, center.y, center.z, size.x, size.y, size.z]
                    .iter()
                    .all(|value| value.is_finite())
                    || size.x <= 0.0
                    || size.y <= 0.0
                    || size.z <= 0.0
                {
                    return Err(EngineError::new(format!(
                        "debug primitive at index {index} requires a finite center and positive finite size"
                    )));
                }
            }
        }
    }
    Ok(())
}
