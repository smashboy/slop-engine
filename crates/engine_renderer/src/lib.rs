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
use std::collections::BTreeMap;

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

/// Minimal mesh geometry supported by the blockout renderer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MeshGeometry {
    /// Axis-aligned box described by its local-space dimensions.
    Box { size: Vec3 },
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

struct UploadedRenderMesh {
    model: RaylibModel,
    translation: Vec3,
    scale: Vec3,
    color: Rgba8,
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
        validate_render_scene(meshes, primitives)?;
        for handle in uploaded_cells {
            if !self.uploaded_meshes.contains_key(handle) {
                return Err(EngineError::new(format!(
                    "renderer mesh handle {} is not loaded",
                    handle.0
                )));
            }
        }
        let mut drawing = self.raylib.begin_drawing(&self.thread);
        drawing.clear_background(background.to_raylib());
        let uploaded_meshes = &self.uploaded_meshes;
        drawing.draw_mode3D(camera.to_raylib(), |mut scene| {
            for handle in uploaded_cells {
                if let Some(uploaded) = uploaded_meshes.get(handle) {
                    scene.draw_model_ex(
                        &uploaded.model,
                        uploaded.translation.to_raylib(),
                        Vector3::Y,
                        0.0,
                        uploaded.scale.to_raylib(),
                        uploaded.color.to_raylib(),
                    );
                }
            }
            for instance in meshes {
                match instance.mesh.geometry {
                    MeshGeometry::Box { size } => scene.draw_cube_v(
                        instance.transform.translation.to_raylib(),
                        Vec3::new(
                            size.x * instance.transform.scale.x,
                            size.y * instance.transform.scale.y,
                            size.z * instance.transform.scale.z,
                        )
                        .to_raylib(),
                        instance.material.color.to_raylib(),
                    ),
                    MeshGeometry::GroundPlane { size_x, size_z } => scene.draw_plane(
                        instance.transform.translation.to_raylib(),
                        Vector2::new(
                            size_x * instance.transform.scale.x,
                            size_z * instance.transform.scale.z,
                        ),
                        instance.material.color.to_raylib(),
                    ),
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
        Ok(())
    }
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
