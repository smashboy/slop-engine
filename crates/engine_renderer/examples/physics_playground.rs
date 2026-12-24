use std::time::{Duration, Instant};

use engine_core::EngineResult;
use engine_renderer::{
    CameraController, CameraInput, DayNightLighting, MaterialDescription, MeshDescription,
    MeshGeometry, RenderPrimitive, RenderSceneSubmission, RenderStats, RenderTransform, Renderer,
    RendererConfig, Rgba8, StaticMesh, Vec3,
};
use engine_runtime::{
    BodyDescription, FrameDiagnostics, PhysicsRuntime, PhysicsVec3, ShapeDescription,
};

#[derive(Clone, Copy)]
enum VisualShape {
    Box { half_extents: PhysicsVec3 },
    Sphere { radius: f32 },
}

#[derive(Clone, Copy)]
struct BodyVisual {
    handle: engine_runtime::BodyHandle,
    shape: VisualShape,
    color: Rgba8,
}

fn main() -> EngineResult<()> {
    let mut renderer = Renderer::new(RendererConfig::new(
        "Physics Playground - Stacked Drop Course",
        1440,
        900,
    )?)?;
    let mut camera = CameraController::new(Vec3::ZERO);
    camera.update(CameraInput {
        zoom_delta: -8.0,
        ..CameraInput::default()
    })?;

    let mut physics = PhysicsRuntime::new(Duration::from_secs_f64(1.0 / 60.0))?;
    let floor_half = PhysicsVec3::new(22.0, 0.25, 12.0);
    physics.create_body(BodyDescription::new_static(
        ShapeDescription::Box {
            half_extents: floor_half,
        },
        PhysicsVec3::new(0.0, -0.25, 0.0),
    ))?;

    let mut static_meshes = vec![StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::GroundPlane {
                size_x: 44.0,
                size_z: 24.0,
            },
        },
        transform: RenderTransform {
            translation: Vec3::ZERO,
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
        material: MaterialDescription {
            color: Rgba8::new(89, 105, 86, 255),
        },
    }];
    let lane_centers = [(-8.0_f32, 1.25_f32), (0.0, 2.75), (8.0, 4.25)];
    let lane_colors = [
        Rgba8::new(95, 120, 155, 255),
        Rgba8::new(112, 132, 102, 255),
        Rgba8::new(150, 112, 90, 255),
    ];
    let lighting = DayNightLighting::from_hour(9.0)?;

    for (lane, (x, platform_y)) in lane_centers.iter().copied().enumerate() {
        add_static_box(
            &mut physics,
            &mut static_meshes,
            PhysicsVec3::new(x, platform_y, 0.0),
            PhysicsVec3::new(3.0, 0.25, 3.0),
            lane_colors[lane],
        )?;
        static_meshes.push(StaticMesh {
            mesh: MeshDescription {
                geometry: MeshGeometry::GroundPlane {
                    size_x: 6.0,
                    size_z: 6.0,
                },
            },
            transform: RenderTransform {
                translation: Vec3::new(x, platform_y + 0.27, 0.0),
                scale: Vec3::new(1.0, 1.0, 1.0),
            },
            material: MaterialDescription {
                color: lane_colors[lane],
            },
        });
        let rail_color = Rgba8::new(115, 120, 128, 255);
        for z_sign in [-1.0_f32, 1.0] {
            add_static_box(
                &mut physics,
                &mut static_meshes,
                PhysicsVec3::new(x, platform_y + 0.75, z_sign * 2.85),
                PhysicsVec3::new(3.0, 0.5, 0.15),
                rail_color,
            )?;
        }
        for x_sign in [-1.0_f32, 1.0] {
            add_static_box(
                &mut physics,
                &mut static_meshes,
                PhysicsVec3::new(x + x_sign * 2.85, platform_y + 0.75, 0.0),
                PhysicsVec3::new(0.15, 0.5, 2.7),
                rail_color,
            )?;
        }
    }

    let dynamic_bodies = spawn_drop_grid(&mut physics, &lane_centers)?;
    let mut frame_diagnostics = FrameDiagnostics::default();
    let mut previous_frame = Instant::now();
    let mut previous_stats = RenderStats::default();
    let debug = [
        RenderPrimitive::Grid {
            slices: 44,
            spacing: 1.0,
        },
        RenderPrimitive::Axes {
            origin: Vec3::ZERO,
            length: 3.0,
        },
    ];

    while !renderer.should_close() {
        let now = Instant::now();
        let frame_delta = now.saturating_duration_since(previous_frame);
        previous_frame = now;
        frame_diagnostics.observe(frame_delta);
        let steps = physics.advance(frame_delta)?;
        camera.update(renderer.camera_input())?;
        let camera_state = camera.camera()?;

        let mut meshes = static_meshes.clone();
        let mut lowest_y = f32::INFINITY;
        let mut settled_near_floor = 0;
        for body in &dynamic_bodies {
            let position = physics.transform(body.handle)?.position;
            lowest_y = lowest_y.min(position.y);
            if position.y < 1.5 {
                settled_near_floor += 1;
            }
            let geometry = match body.shape {
                VisualShape::Box { half_extents } => MeshGeometry::Box {
                    size: Vec3::new(
                        half_extents.x * 2.0,
                        half_extents.y * 2.0,
                        half_extents.z * 2.0,
                    ),
                },
                VisualShape::Sphere { radius } => MeshGeometry::Sphere { radius },
            };
            meshes.push(StaticMesh {
                mesh: MeshDescription { geometry },
                transform: RenderTransform {
                    translation: Vec3::new(position.x, position.y, position.z),
                    scale: Vec3::new(1.0, 1.0, 1.0),
                },
                material: MaterialDescription { color: body.color },
            });
        }

        let mut overlay = vec![
            "Physics playground: three raised catch platforms".to_owned(),
            "RMB orbit | MMB pan | Mouse wheel zoom".to_owned(),
            format!(
                "Fixed physics: tick {} | {} steps this frame",
                physics.time().tick(),
                steps
            ),
            format!(
                "Frame time: {:.2} ms | FPS: {:.1}",
                frame_diagnostics.frame_time_ms(),
                frame_diagnostics.frames_per_second()
            ),
            format!(
                "Render: {} visible | {} culled | {} shadow casters",
                previous_stats.visible_objects,
                previous_stats.culled_objects,
                previous_stats.shadow_casters
            ),
            format!(
                "Dynamic bodies: {} boxes/spheres | lowest center y: {:.2} m | near floor: {}",
                dynamic_bodies.len(),
                lowest_y,
                settled_near_floor
            ),
        ];
        if physics.time().tick() == 0 {
            overlay.push("Waiting for the first fixed physics step".to_owned());
        }
        previous_stats = renderer.render_culled_scene_with_lighting(
            camera_state,
            Rgba8::new(182, 208, 229, 255),
            RenderSceneSubmission {
                meshes: &meshes,
                primitives: &debug,
                uploaded_models: &[],
                proxy_groups: &[],
                overlay: &overlay,
            },
            lighting,
        )?;
    }
    Ok(())
}

fn add_static_box(
    physics: &mut PhysicsRuntime,
    render_meshes: &mut Vec<StaticMesh>,
    center: PhysicsVec3,
    half_extents: PhysicsVec3,
    color: Rgba8,
) -> EngineResult<()> {
    physics.create_body(BodyDescription::new_static(
        ShapeDescription::Box { half_extents },
        center,
    ))?;
    render_meshes.push(StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::Box {
                size: Vec3::new(
                    half_extents.x * 2.0,
                    half_extents.y * 2.0,
                    half_extents.z * 2.0,
                ),
            },
        },
        transform: RenderTransform {
            translation: Vec3::new(center.x, center.y, center.z),
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
        material: MaterialDescription { color },
    });
    Ok(())
}

fn spawn_drop_grid(
    physics: &mut PhysicsRuntime,
    lanes: &[(f32, f32); 3],
) -> EngineResult<Vec<BodyVisual>> {
    let mut bodies = Vec::with_capacity(81);
    let colors = [
        Rgba8::new(220, 100, 70, 255),
        Rgba8::new(230, 175, 65, 255),
        Rgba8::new(80, 145, 215, 255),
        Rgba8::new(130, 195, 125, 255),
        Rgba8::new(190, 115, 195, 255),
    ];
    for (lane_index, (lane_x, platform_center_y)) in lanes.iter().copied().enumerate() {
        let platform_top = platform_center_y + 0.25;
        for layer in 0..3 {
            for row in 0..3 {
                for column in 0..3 {
                    let index = layer * 9 + row * 3 + column;
                    let x = lane_x + (column as f32 - 1.0) * 1.25;
                    let z = (row as f32 - 1.0) * 1.25;
                    let y = platform_top + 3.0 + layer as f32 * 1.25;
                    let shape = if (index + lane_index) % 3 == 0 {
                        VisualShape::Sphere { radius: 0.42 }
                    } else {
                        VisualShape::Box {
                            half_extents: PhysicsVec3::new(0.46, 0.46, 0.46),
                        }
                    };
                    let description_shape = match shape {
                        VisualShape::Sphere { radius } => ShapeDescription::Sphere { radius },
                        VisualShape::Box { half_extents } => ShapeDescription::Box { half_extents },
                    };
                    let mut description =
                        BodyDescription::new_dynamic(description_shape, PhysicsVec3::new(x, y, z));
                    description.linear_velocity = PhysicsVec3::new(
                        (column as f32 - 1.0) * 0.3,
                        0.0,
                        (row as f32 - 1.0) * 0.25,
                    );
                    let handle = physics.create_body(description)?;
                    bodies.push(BodyVisual {
                        handle,
                        shape,
                        color: colors[(index + lane_index) % colors.len()],
                    });
                }
            }
        }
    }
    Ok(bodies)
}
