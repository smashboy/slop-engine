//! Headless composition root.

use engine_platform_api::{HeadlessPlatform, PlatformBackend, WindowConfig};
use std::time::Duration;

// Link selected providers when their features are enabled.
#[cfg(feature = "asset-gltf")]
use provider_asset_gltf as _;
#[cfg(feature = "audio-kira")]
use provider_audio_kira as _;
#[cfg(feature = "physics-jolt")]
use provider_physics_jolt as _;
#[cfg(feature = "platform-raylib")]
use provider_platform_raylib as _;
#[cfg(feature = "renderer-raylib")]
use provider_render_raylib as _;
#[cfg(feature = "ui-egui-raylib")]
use provider_ui_egui_raylib as _;
#[cfg(feature = "world-hecs")]
use provider_world_hecs as _;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut platform = HeadlessPlatform::default();
    platform.initialize(&WindowConfig::default())?;
    platform.advance_clock(Duration::from_millis(16))?;
    let frame = platform.poll_events()?;
    println!(
        "Engine headless host advanced {} ms",
        frame.elapsed.as_millis()
    );
    platform.request_close()?;
    platform.shutdown();
    Ok(())
}
