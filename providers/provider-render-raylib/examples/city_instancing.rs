//! Interactive city scene and reproducible renderer comparison.

use engine_core::{AssetId, EntityId, MaterialId, Quat, Radians, Transform, Vec3};
use engine_platform_api::{Extent2D, WindowConfig};
use engine_render_api::{
    ColorRgba8, DebugLine, DirectionalLight, Fog, RenderAsset, RenderCamera, RenderEnvironment,
    RenderFrame, RenderGeometry, RenderItem, RenderMaterial, RendererBackend, RendererFrameStats,
};
use provider_render_raylib::RaylibRenderer;
use std::{error::Error, path::PathBuf, time::Duration};

const GROUND: AssetId = AssetId::from_u128(1);
const BOX: AssetId = AssetId::from_u128(2);
const TREE: AssetId = AssetId::from_u128(3);
const TRUNK: AssetId = AssetId::from_u128(4);
const BUILDING: AssetId = AssetId::from_u128(5);
const SIDEWALK: MaterialId = MaterialId::from_u128(11);
const LEAVES: MaterialId = MaterialId::from_u128(12);
const WOOD: MaterialId = MaterialId::from_u128(13);
const PAINT: MaterialId = MaterialId::from_u128(14);
const ASPHALT: MaterialId = MaterialId::from_u128(15);

fn assets() -> Vec<RenderAsset> {
    [
        (
            GROUND,
            RenderGeometry::Plane {
                width: 180.0,
                depth: 180.0,
            },
        ),
        (BOX, RenderGeometry::Cube { size: Vec3::ONE }),
        (
            TREE,
            RenderGeometry::Sphere {
                radius: 1.0,
                rings: 7,
                slices: 10,
            },
        ),
        (
            TRUNK,
            RenderGeometry::Cylinder {
                radius: 1.0,
                height: 1.0,
                slices: 8,
            },
        ),
        (
            BUILDING,
            RenderGeometry::Glb(include_bytes!("../assets/city_building.glb").to_vec()),
        ),
    ]
    .into_iter()
    .map(|(id, geometry)| RenderAsset { id, geometry })
    .collect()
}

fn scene(time: f32) -> RenderFrame {
    let materials = [
        (SIDEWALK, ColorRgba8(157, 160, 151, 255)),
        (LEAVES, ColorRgba8(60, 135, 75, 255)),
        (WOOD, ColorRgba8(104, 70, 45, 255)),
        (PAINT, ColorRgba8(231, 202, 135, 255)),
        (ASPHALT, ColorRgba8(62, 69, 74, 255)),
    ]
    .into_iter()
    .map(|(id, tint)| RenderMaterial { id, tint })
    .collect();
    let mut items = Vec::new();
    let mut add = |mesh, material, translation, scale, rotation| {
        items.push(RenderItem {
            entity: EntityId::from_u128(100 + items.len() as u128),
            mesh,
            material,
            transform: Transform {
                translation,
                rotation,
                scale,
            },
        });
    };
    add(GROUND, Some(ASPHALT), Vec3::ZERO, Vec3::ONE, Quat::IDENTITY);
    for x in 0..16 {
        for z in 0..16 {
            let px = (x as f32 - 7.5) * 10.0;
            let pz = (z as f32 - 7.5) * 10.0;
            let variation = ((x * 17 + z * 31) % 11) as f32 / 10.0;
            add(
                BOX,
                Some(SIDEWALK),
                Vec3::new(px, 0.08, pz),
                Vec3::new(7.7, 0.16, 7.7),
                Quat::IDENTITY,
            );
            let rotation = if (x + z) % 3 == 0 {
                Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), Radians::from_degrees(90.0))
                    .unwrap()
            } else {
                Quat::IDENTITY
            };
            add(
                BUILDING,
                None,
                Vec3::new(px - 0.55, 0.17, pz - 0.55),
                Vec3::new(0.92, 0.8 + variation * 1.8, 0.92),
                rotation,
            );
            for side in [-1.0, 1.0] {
                let tx = px + side * 2.8;
                let tz = pz + 2.8;
                add(
                    TRUNK,
                    Some(WOOD),
                    Vec3::new(tx, 0.88, tz),
                    Vec3::new(0.14, 1.5, 0.14),
                    Quat::IDENTITY,
                );
                add(
                    TREE,
                    Some(LEAVES),
                    Vec3::new(tx, 2.05, tz),
                    Vec3::new(0.72, 1.0, 0.72),
                    Quat::IDENTITY,
                );
            }
            add(
                BOX,
                Some(PAINT),
                Vec3::new(px, 0.025, pz + 5.0),
                Vec3::new(2.0, 0.02, 0.11),
                Quat::IDENTITY,
            );
            add(
                BOX,
                Some(PAINT),
                Vec3::new(px + 5.0, 0.025, pz),
                Vec3::new(0.11, 0.02, 2.0),
                Quat::IDENTITY,
            );
        }
    }
    RenderFrame {
        camera: RenderCamera {
            position: Vec3::new(24.0 + time.sin() * 5.0, 29.0, 34.0),
            target: Vec3::new(0.0, 1.5, 0.0),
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
                start: 35.0,
                end: 95.0,
            }),
        },
        materials,
        items,
        debug_lines: vec![DebugLine {
            from: Vec3::new(-2.0, 0.2, 4.0),
            to: Vec3::new(2.0, 0.2, 4.0),
            color: ColorRgba8(255, 188, 83, 255),
        }],
    }
}

fn verify_recovery(
    renderer: &mut RaylibRenderer,
    window: &WindowConfig,
    assets: &[RenderAsset],
    old_handle: engine_render_api::RenderResourceId,
) -> Result<(), Box<dyn Error>> {
    let size = Extent2D {
        width: 1040,
        height: 680,
    };
    renderer.resize(size)?;
    renderer.render(&scene(0.0))?;
    if renderer.window_size()? != size {
        return Err("resize did not reach the requested dimensions".into());
    }
    let duplicate = [assets[0].clone(), assets[0].clone()];
    if renderer.recreate(window, &duplicate).is_ok() || !renderer.should_close() {
        return Err("failed recreation did not clean up".into());
    }
    renderer.recreate(window, assets)?;
    if renderer.destroy_asset(old_handle).is_ok() {
        return Err("old resource survived recreation".into());
    }
    let mut missing = scene(0.0);
    missing.items[0].mesh = AssetId::from_u128(99999);
    if renderer.render(&missing).is_ok() {
        return Err("missing asset was accepted".into());
    }
    let mut mixed = scene(0.0);
    mixed.items.truncate(4);
    let mut mirrored = mixed.items[1];
    mirrored.entity = EntityId::from_u128(99999);
    mirrored.transform.scale.x *= -1.0;
    mixed.items.push(mirrored);
    mixed.materials.push(RenderMaterial {
        id: MaterialId::from_u128(99),
        tint: ColorRgba8(255, 255, 255, 128),
    });
    mixed.items[2].material = Some(MaterialId::from_u128(99));
    let stats = renderer.render(&mixed)?;
    if stats.submitted_instances != 5 || stats.triangles == 0 {
        return Err("mixed material recovery frame failed".into());
    }
    renderer.shutdown();
    renderer.shutdown();
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut frames = None;
    let mut individual = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--individual" => individual = true,
            "--frames" => {
                let count: u64 = args.next().ok_or("missing frame count")?.parse()?;
                if count == 0 {
                    return Err("frame count must be positive".into());
                }
                frames = Some(count);
            }
            _ => return Err("usage: city_instancing [--frames N] [--individual]".into()),
        }
    }
    let window = WindowConfig {
        title: "Engine - City Instancing".into(),
        size: Extent2D {
            width: 1100,
            height: 720,
        },
    };
    let assets = assets();
    let mut renderer = RaylibRenderer::default();
    renderer.set_instancing_enabled(!individual);
    renderer.initialize(&window)?;
    let handles: Vec<_> = assets
        .iter()
        .map(|asset| renderer.upload_asset(asset))
        .collect::<Result<_, _>>()?;
    let warmup = if frames.is_some() { 10 } else { 0 };
    let mut tick = 0;
    let mut measured = 0;
    let mut cpu = Duration::ZERO;
    let mut present = Duration::ZERO;
    let mut frame_time = Duration::ZERO;
    let mut max_frame = Duration::ZERO;
    let mut last = RendererFrameStats::default();
    while !renderer.should_close() && frames.is_none_or(|n| measured < n) {
        let started = std::time::Instant::now();
        let frame = scene(tick as f32 / 60.0);
        last = renderer.render(&frame)?;
        let elapsed = started.elapsed();
        if tick >= warmup {
            measured += 1;
            cpu += last.cpu_submission;
            present += last.present;
            frame_time += elapsed;
            max_frame = max_frame.max(elapsed);
        }
        tick += 1;
    }
    if frames.is_some_and(|n| measured != n) || measured == 0 {
        return Err("window closed before measurement completed".into());
    }
    if frames.is_some()
        && ((!individual
            && (last.instanced_draw_calls == 0 || last.draw_calls >= last.submitted_instances))
            || (individual && last.instanced_draw_calls != 0))
    {
        return Err("unexpected instancing statistics".into());
    }
    if frames.is_some() {
        verify_recovery(&mut renderer, &window, &assets, handles[0])?;
    } else {
        renderer.shutdown();
    }
    let ms = |duration: Duration| duration.as_secs_f64() * 1000.0 / measured as f64;
    let report = serde_json::json!({
        "scene": "city_instancing_v1", "provider": "raylib", "binding_version": "5.5.1",
        "native_version": "5.6-dev", "os": std::env::consts::OS,
        "architecture": std::env::consts::ARCH,
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "mode": if individual { "individual" } else { "instanced" },
        "frames": measured, "warmup_frames": warmup, "buildings": 256,
        "assets": assets.len(), "submitted_instances": last.submitted_instances,
        "draw_calls": last.draw_calls, "instanced_draw_calls": last.instanced_draw_calls,
        "triangles": last.triangles, "average_cpu_submission_ms": ms(cpu),
        "average_present_ms": ms(present), "average_frame_ms": ms(frame_time),
        "max_frame_ms": max_frame.as_secs_f64() * 1000.0,
        "recovery_checks": frames.is_some()
    });
    let name = if frames.is_none() {
        "raylib-city-interactive.json"
    } else if individual {
        "raylib-city-individual.json"
    } else {
        "raylib-city-instanced.json"
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(name);
    std::fs::create_dir_all(path.parent().ok_or("missing report directory")?)?;
    std::fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn city_is_valid_and_repeats_assets() {
        let frame = scene(0.0);
        frame.validate().unwrap();
        assert_eq!(
            frame
                .items
                .iter()
                .filter(|item| item.mesh == BUILDING)
                .count(),
            256
        );
        assert_eq!(frame.items.len(), 2049);
        for asset in assets() {
            asset.validate().unwrap();
        }
    }
}
