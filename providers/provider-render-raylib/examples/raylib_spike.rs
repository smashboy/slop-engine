//! Run the canonical scene. Pass `--frames 180` for a bounded verification run.

use engine_core::{AssetId, EntityId, MaterialId, Radians, Transform, Vec3};
use engine_platform_api::{Extent2D, WindowConfig};
use engine_render_api::{
    ColorRgba8, DebugLine, DirectionalLight, Fog, RenderAsset, RenderCamera, RenderEnvironment,
    RenderFrame, RenderGeometry, RenderItem, RenderMaterial, RendererBackend,
};
use provider_render_raylib::RaylibRenderer;
use std::{
    error::Error,
    path::PathBuf,
    time::{Duration, Instant},
};

const GROUND: AssetId = AssetId::from_u128(501);
const BOX: AssetId = AssetId::from_u128(502);
const SPHERE: AssetId = AssetId::from_u128(503);
const CYLINDER: AssetId = AssetId::from_u128(504);
const BUILDING: AssetId = AssetId::from_u128(505);
const GRASS: MaterialId = MaterialId::from_u128(601);
const ROAD: MaterialId = MaterialId::from_u128(602);
const CONCRETE: MaterialId = MaterialId::from_u128(603);
const LEAVES: MaterialId = MaterialId::from_u128(604);
const WOOD: MaterialId = MaterialId::from_u128(605);
const MARKING: MaterialId = MaterialId::from_u128(606);

fn assets() -> Vec<RenderAsset> {
    vec![
        RenderAsset {
            id: GROUND,
            geometry: RenderGeometry::Plane {
                width: 70.0,
                depth: 70.0,
            },
        },
        RenderAsset {
            id: BOX,
            geometry: RenderGeometry::Cube { size: Vec3::ONE },
        },
        RenderAsset {
            id: SPHERE,
            geometry: RenderGeometry::Sphere {
                radius: 1.0,
                rings: 8,
                slices: 12,
            },
        },
        RenderAsset {
            id: CYLINDER,
            geometry: RenderGeometry::Cylinder {
                radius: 1.0,
                height: 1.0,
                slices: 12,
            },
        },
        RenderAsset {
            id: BUILDING,
            geometry: RenderGeometry::Glb(include_bytes!("../assets/spike_building.glb").to_vec()),
        },
    ]
}

fn scene(time: f32) -> RenderFrame {
    let materials = [
        (GRASS, ColorRgba8(104, 148, 94, 255)),
        (ROAD, ColorRgba8(64, 72, 78, 255)),
        (CONCRETE, ColorRgba8(178, 179, 164, 255)),
        (LEAVES, ColorRgba8(63, 139, 78, 255)),
        (WOOD, ColorRgba8(114, 77, 47, 255)),
        (MARKING, ColorRgba8(239, 212, 145, 255)),
    ]
    .into_iter()
    .map(|(id, tint)| RenderMaterial { id, tint })
    .collect();
    let mut items = Vec::new();
    let mut add = |mesh, material, position, scale| {
        let entity = EntityId::from_u128(1000 + items.len() as u128);
        items.push(RenderItem {
            entity,
            mesh,
            material,
            transform: Transform {
                translation: position,
                scale,
                ..Transform::IDENTITY
            },
        });
    };
    add(GROUND, Some(GRASS), Vec3::ZERO, Vec3::ONE);
    add(
        BOX,
        Some(ROAD),
        Vec3::new(0.0, 0.02, 10.0),
        Vec3::new(65.0, 0.04, 5.0),
    );
    add(
        BOX,
        Some(ROAD),
        Vec3::new(10.0, 0.025, 0.0),
        Vec3::new(5.0, 0.04, 65.0),
    );
    add(
        BOX,
        Some(CONCRETE),
        Vec3::new(0.0, 0.10, 0.0),
        Vec3::new(6.0, 0.2, 6.0),
    );
    add(BUILDING, None, Vec3::new(0.0, 0.2, 0.0), Vec3::ONE);
    for n in -7..=7 {
        let p = n as f32 * 4.0;
        if (p - 10.0).abs() > 3.5 {
            add(
                BOX,
                Some(MARKING),
                Vec3::new(p, 0.055, 10.0),
                Vec3::new(1.6, 0.025, 0.10),
            );
            add(
                BOX,
                Some(MARKING),
                Vec3::new(10.0, 0.06, p),
                Vec3::new(0.10, 0.025, 1.6),
            );
        }
    }
    for n in -5..=5 {
        let p = n as f32 * 4.5;
        for x in [-6.0, 5.0] {
            if (p - 10.0).abs() < 4.0 {
                continue;
            }
            add(
                CYLINDER,
                Some(CONCRETE),
                Vec3::new(x, 0.08, p),
                Vec3::new(0.75, 0.16, 0.75),
            );
            add(
                CYLINDER,
                Some(WOOD),
                Vec3::new(x, 0.85, p),
                Vec3::new(0.15, 1.5, 0.15),
            );
            add(
                SPHERE,
                Some(LEAVES),
                Vec3::new(x, 2.1, p),
                Vec3::new(0.85, 1.1, 0.85),
            );
        }
    }
    RenderFrame {
        camera: RenderCamera {
            position: Vec3::new(12.0 + (time * 0.25).sin() * 1.5, 9.0, 15.0),
            target: Vec3::new(0.0, 1.4, 0.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            vertical_fov: Radians::from_degrees(50.0),
        },
        environment: RenderEnvironment {
            background: ColorRgba8(174, 207, 221, 255),
            ambient: ColorRgba8(112, 119, 125, 255),
            light: Some(DirectionalLight {
                direction: Vec3::new(-0.6, -1.0, -0.4),
                color: ColorRgba8(255, 233, 196, 255),
                intensity: 0.78,
            }),
            fog: Some(Fog {
                color: ColorRgba8(174, 207, 221, 255),
                start: 19.0,
                end: 45.0,
            }),
        },
        materials,
        items,
        debug_lines: vec![DebugLine {
            from: Vec3::new(-3.0, 0.23, 3.0),
            to: Vec3::new(3.0, 0.23, 3.0),
            color: ColorRgba8(255, 188, 83, 255),
        }],
    }
}

fn peak_working_set() -> Option<u64> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::{
            ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
            Threading::GetCurrentProcess,
        };
        let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        let mut counters = PROCESS_MEMORY_COUNTERS {
            cb: size,
            ..Default::default()
        };
        // The pseudo-handle is valid for the current process and needs no close.
        let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) };
        (ok != 0).then_some(counters.PeakWorkingSetSize as u64)
    }
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let kib = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))?
            .split_whitespace()
            .nth(1)?
            .parse::<u64>()
            .ok()?;
        Some(kib * 1024)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

#[derive(Default)]
struct Measurements {
    count: u64,
    cpu: Duration,
    present: Duration,
    frame: Duration,
    max_frame: Duration,
}

impl Measurements {
    fn add(&mut self, cpu: Duration, present: Duration, frame: Duration) {
        self.count += 1;
        self.cpu = self.cpu.saturating_add(cpu);
        self.present = self.present.saturating_add(present);
        self.frame = self.frame.saturating_add(frame);
        self.max_frame = self.max_frame.max(frame);
    }
    fn average_ms(&self, duration: Duration) -> f64 {
        duration.as_secs_f64() * 1000.0 / self.count.max(1) as f64
    }
}

fn report_path(bounded: bool) -> PathBuf {
    let name = if bounded {
        "../../target/raylib-spike-run.json"
    } else {
        "../../target/raylib-spike-interactive.json"
    };
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let limit = match args.as_slice() {
        [] => None,
        [flag, count] if flag == "--frames" => {
            let count: u64 = count.parse()?;
            if count == 0 {
                return Err("--frames must be positive".into());
            }
            Some(count)
        }
        _ => return Err("usage: raylib_spike [--frames N]".into()),
    };
    let started = Instant::now();
    let config = WindowConfig {
        title: "Engine - Raylib Capability Spike".into(),
        size: Extent2D {
            width: 1000,
            height: 650,
        },
    };
    let assets = assets();
    let mut renderer = RaylibRenderer::default();
    renderer.initialize(&config)?;
    let mut resources = Vec::new();
    for asset in &assets {
        resources.push(renderer.upload_asset(asset)?);
    }

    // Bounded runs exercise error paths, resize, and resource replacement.
    if limit.is_some() {
        if renderer.upload_asset(&assets[0]).is_ok() {
            return Err("duplicate upload accepted".into());
        }
        renderer.destroy_asset(resources[1])?;
        if renderer.destroy_asset(resources[1]).is_ok() {
            return Err("stale resource accepted".into());
        }
        resources[1] = renderer.upload_asset(&assets[1])?;
        renderer.resize(Extent2D {
            width: 1040,
            height: 680,
        })?;
        let mut invalid = scene(0.0);
        invalid.items[0].mesh = AssetId::from_u128(99999);
        if renderer.render(&invalid).is_ok() {
            return Err("missing mesh accepted".into());
        }
    }

    let mut measurements = Measurements::default();
    let mut first_frame = None;
    let mut counts = (0, 0, 0, 0);
    while !renderer.should_close() && limit.is_none_or(|n| measurements.count < n) {
        let frame_start = Instant::now();
        let frame = scene(started.elapsed().as_secs_f32());
        let stats = renderer.render(&frame)?;
        if first_frame.is_none() {
            first_frame = Some(started.elapsed());
        }
        counts = (
            stats.submitted_instances,
            stats.draw_calls,
            stats.triangles,
            stats.instanced_draw_calls,
        );
        measurements.add(stats.cpu_submission, stats.present, frame_start.elapsed());
    }
    let completed = limit.is_none_or(|n| measurements.count == n);
    let peak = peak_working_set();
    renderer.shutdown();
    renderer.shutdown();
    if !completed || measurements.count == 0 {
        return Err("window closed before verification completed".into());
    }

    if limit.is_some() {
        renderer.initialize(&config)?;
        for asset in &assets {
            renderer.upload_asset(asset)?;
        }
        if renderer.destroy_asset(resources[0]).is_ok() {
            return Err("old resource survived restart".into());
        }
        renderer.render(&scene(0.0))?;
        renderer.shutdown();
    }
    let report = serde_json::json!({
        "provider": "raylib", "binding_version": "5.5.1", "native_version": "5.6-dev",
        "os": std::env::consts::OS, "architecture": std::env::consts::ARCH,
        "frames": measurements.count, "assets": assets.len(),
        "submitted_instances": counts.0, "draw_calls": counts.1, "triangles": counts.2,
        "instanced_draw_calls": counts.3,
        "time_to_first_frame_ms": first_frame.unwrap_or_default().as_secs_f64() * 1000.0,
        "average_cpu_submission_ms": measurements.average_ms(measurements.cpu),
        "average_present_ms": measurements.average_ms(measurements.present),
        "average_frame_ms": measurements.average_ms(measurements.frame),
        "max_frame_ms": measurements.max_frame.as_secs_f64() * 1000.0,
        "peak_process_working_set_bytes": peak,
        "lifecycle_checks": limit.is_some(),
        "gpu_instancing": counts.3 > 0
    });
    let path = report_path(limit.is_some());
    std::fs::create_dir_all(path.parent().ok_or("missing report directory")?)?;
    std::fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    println!("Report: {}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_scene_is_valid_and_reuses_assets() {
        let frame = scene(0.0);
        frame.validate().unwrap();
        assert!(frame.items.len() > 50);
        for asset in assets() {
            asset.validate().unwrap();
        }
        assert!(frame.items.iter().any(|item| item.mesh == BUILDING));
    }
}
