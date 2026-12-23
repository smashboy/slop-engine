//! Raylib renderer with material-aware GPU instancing.
//!
//! Native resources and the thread-affine window remain private to this adapter.

use engine_core::{ProviderCapability, ProviderCategory, ProviderDescriptor, ProviderExtension};
use engine_platform_api::platform_provider_descriptor;

pub fn descriptor() -> ProviderDescriptor {
    let mut descriptor = platform_provider_descriptor(
        "raylib",
        &[
            ProviderCapability::MeshRendering,
            ProviderCapability::Instancing,
        ],
        &[
            "Raylib owns the window and presentation surface on the initializing thread.",
            "Instancing groups opaque assets by material and transform handedness.",
            "GLB textures must be embedded; base-color textures are rendered.",
        ],
    );
    descriptor.category = ProviderCategory::Renderer;
    descriptor.unsupported_features.extend([
        ProviderCapability::SkinnedPlayback,
        ProviderCapability::ShadowMaps,
        ProviderCapability::RenderToTexture,
    ]);
    descriptor
        .capabilities
        .non_portable_extensions
        .insert(ProviderExtension::new(&descriptor.id, "bundled_window").expect("valid extension"));
    descriptor
}

#[cfg(feature = "native-raylib")]
mod native;

#[cfg(feature = "native-raylib")]
pub use native::RaylibRenderer;
