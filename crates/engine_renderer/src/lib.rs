//! Engine-owned rendering facade backed by Raylib.
//!
//! Raylib types are private to this crate. [`Renderer`] owns the window and
//! must be created, used, and dropped on the main thread.

use engine_core::{EngineError, EngineResult};
use raylib::prelude::{
    Camera3D as RaylibCamera3D, Color, RaylibDraw, RaylibDraw3D, RaylibMode3DExt, Vector3,
};
use raylib::{RaylibHandle, RaylibThread};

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
}

/// Owns Raylib's window and translates engine render descriptions to Raylib.
///
/// Keep this value on the main thread: Raylib's window, GPU, and thread token
/// are all main-thread owned. Dropping this value drops Raylib's RAII handles
/// and closes the window.
pub struct Renderer {
    raylib: RaylibHandle,
    thread: RaylibThread,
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
        Ok(Self { raylib, thread })
    }

    /// Returns whether the user has requested that the window close.
    #[must_use]
    pub fn should_close(&self) -> bool {
        self.raylib.window_should_close()
    }

    /// Begins and ends one frame, submitting the camera and engine primitives.
    pub fn render_frame(
        &mut self,
        camera: Camera3D,
        background: Rgba8,
        primitives: &[RenderPrimitive],
    ) -> EngineResult<()> {
        let mut drawing = self.raylib.begin_drawing(&self.thread);
        drawing.clear_background(background.to_raylib());
        drawing.draw_mode3D(camera.to_raylib(), |mut scene| {
            for primitive in primitives {
                match *primitive {
                    RenderPrimitive::Cube {
                        center,
                        size,
                        color,
                    } => scene.draw_cube_v(center.to_raylib(), size.to_raylib(), color.to_raylib()),
                    RenderPrimitive::Grid { slices, spacing } => scene.draw_grid(slices, spacing),
                }
            }
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Camera3D, RendererConfig, Vec3};

    #[test]
    fn rejects_invalid_window_dimensions_and_titles() {
        assert!(RendererConfig::new("demo", 0, 480).is_err());
        assert!(RendererConfig::new("  ", 640, 480).is_err());
    }

    #[test]
    fn rejects_invalid_camera_field_of_view() {
        assert!(Camera3D::perspective(Vec3::ZERO, Vec3::ZERO, Vec3::UP, 180.0).is_err());
        assert!(Camera3D::perspective(Vec3::ZERO, Vec3::ZERO, Vec3::UP, f32::NAN).is_err());
    }
}
