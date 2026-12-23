//! Optional desktop window host using winit.
//!
//! Create and poll the host on the main thread. The host owns its window and
//! event loop. Rendering integration is intentionally separate.

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
mod desktop;

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
pub use desktop::WinitPlatform;

#[cfg(all(
    feature = "visual-demo",
    any(target_os = "windows", target_os = "linux", target_os = "macos")
))]
mod demo;

#[cfg(all(
    feature = "visual-demo",
    any(target_os = "windows", target_os = "linux", target_os = "macos")
))]
pub use demo::run_visual_demo;
