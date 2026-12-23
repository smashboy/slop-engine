//! Ownership declaration for the Raylib platform adapter.
//!
//! Native Raylib initialization belongs to the renderer adapter.

use engine_core::ProviderDescriptor;
use engine_platform_api::{
    PlatformDescriptor, SurfaceOwnership, WindowOwnership, platform_provider_descriptor,
};

/// Raylib creates and controls its own window and event loop.
pub const WINDOW_OWNERSHIP: WindowOwnership = WindowOwnership::RendererOwned;
pub const SURFACE_OWNERSHIP: SurfaceOwnership = SurfaceOwnership::RendererOwned;

pub fn descriptor() -> ProviderDescriptor {
    platform_provider_descriptor(
        "raylib",
        &[],
        &[
            "Bundled window and event loop owned by the Raylib renderer.",
            "The renderer adapter initializes and owns the native window.",
        ],
    )
}

/// Ownership metadata available before native Raylib initialization.
pub fn platform_descriptor() -> PlatformDescriptor {
    PlatformDescriptor {
        provider: descriptor(),
        window_ownership: WINDOW_OWNERSHIP,
        surface_ownership: SURFACE_OWNERSHIP,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_renderer_owned_window() {
        assert_eq!(WINDOW_OWNERSHIP, WindowOwnership::RendererOwned);
        assert_eq!(SURFACE_OWNERSHIP, SurfaceOwnership::RendererOwned);
        assert_eq!(descriptor().id.as_str(), "raylib");
        assert_eq!(
            platform_descriptor().window_ownership,
            WindowOwnership::RendererOwned
        );
    }
}
