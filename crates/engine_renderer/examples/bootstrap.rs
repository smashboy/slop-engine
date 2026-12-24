use engine_core::{
    EngineResult,
    time::{WorldClock, WorldClockConfig},
};
use engine_renderer::{
    CameraController, DayNightLighting, LodRepresentation, LodSelector, MaterialDescription,
    MeshDescription, MeshGeometry, MeshLodConfig, RenderBounds, RenderKey, RenderMeshHandle,
    RenderPrimitive, RenderProxyGroup, RenderSceneSubmission, RenderStats, RenderTransform,
    Renderer, RendererConfig, Rgba8, StaticMesh, Vec3,
};
use engine_runtime::{
    BodyDescription, CellPreparationWorker, FrameDiagnostics, PhysicsRuntime, PhysicsVec3,
    ShapeDescription,
};
use engine_world::{
    CellCoord, CellDimensions, CellRegistry, CellSourceMetadata, CellStreamState, CellStreamer,
    WorldId,
};
use std::time::{Duration, Instant};

#[derive(Debug)]
struct PreparedCellModel {
    source_path: String,
    translation: Vec3,
    color: Rgba8,
    bounds: RenderBounds,
}

#[derive(Clone, Copy)]
struct PhysicsBox {
    handle: engine_runtime::BodyHandle,
    half_extents: PhysicsVec3,
    color: Rgba8,
}

fn main() -> EngineResult<()> {
    let config = RendererConfig::new("Open World Engine - Blockout Scene", 1280, 720)?;
    let mut renderer = Renderer::new(config)?;
    let mut camera = CameraController::new(Vec3::new(0.0, 0.0, 0.0));
    let mut world_clock = WorldClock::new(WorldClockConfig {
        real_day_length: Duration::from_secs(240),
        start_hour: 8.0,
    })?;
    let mut previous_frame = Instant::now();
    let mut frame_diagnostics = FrameDiagnostics::default();
    let mut physics = PhysicsRuntime::new(Duration::from_secs_f64(1.0 / 60.0))?;
    physics.create_body(BodyDescription::new_static(
        ShapeDescription::Box {
            half_extents: PhysicsVec3::new(20.0, 0.08, 20.0),
        },
        PhysicsVec3::new(0.0, -0.08, 0.0),
    ))?;
    let physics_boxes = [
        (2.0, Rgba8::new(220, 105, 65, 255)),
        (4.0, Rgba8::new(220, 175, 70, 255)),
        (6.0, Rgba8::new(90, 145, 210, 255)),
    ]
    .into_iter()
    .map(|(height, color)| {
        let half_extents = PhysicsVec3::new(0.7, 0.7, 0.7);
        physics
            .create_body(BodyDescription::new_dynamic(
                ShapeDescription::Box { half_extents },
                PhysicsVec3::new(5.0, height, 2.0),
            ))
            .map(|handle| PhysicsBox {
                handle,
                half_extents,
                color,
            })
    })
    .collect::<EngineResult<Vec<_>>>()?;
    let lod_object_position = Vec3::new(-8.0, 2.0, 0.0);
    let lod_config = MeshLodConfig::new(
        vec![
            LodRepresentation::new("assets/blockout/lod0_detailed_house.obj"),
            LodRepresentation::new("assets/blockout/center.obj"),
            LodRepresentation::new("assets/blockout/lod2_low_poly_proxy.obj"),
        ],
        vec![15.0, 30.0],
        2.0,
    )?;
    let lod_handles = lod_config
        .representations()
        .iter()
        .enumerate()
        .map(|(level, representation)| {
            renderer
                .upload_cell_model_with_bounds(
                    &representation.asset_reference,
                    lod_object_position,
                    Vec3::new(1.0, 1.0, 1.0),
                    MaterialDescription::NEUTRAL.color,
                    RenderBounds::new(lod_object_position, Vec3::new(3.0, 4.0, 3.0))?,
                )
                .map_err(|error| {
                    engine_core::EngineError::new(format!(
                        "LOD level {level} source '{}' could not be loaded: {error}",
                        representation.asset_reference
                    ))
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut lod_selector = LodSelector::default();
    let proxy_position = Vec3::new(11.0, 3.5, 1.0);
    let cluster_proxy = renderer.upload_cell_model_with_bounds(
        "assets/blockout/cluster_proxy.obj",
        proxy_position,
        Vec3::new(1.0, 1.0, 1.0),
        Rgba8::new(140, 155, 170, 255),
        RenderBounds::new(proxy_position, Vec3::new(14.0, 4.5, 5.0))?,
    )?;

    let ground = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::GroundPlane {
                size_x: 40.0,
                size_z: 40.0,
            },
        },
        transform: RenderTransform {
            translation: Vec3::new(0.0, -0.08, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
        material: MaterialDescription {
            color: Rgba8::new(105, 120, 98, 255),
        },
    };
    let mut world_cells = CellRegistry::new(
        WorldId::new("world.blockout")?,
        CellDimensions::new(16.0, 16.0)?,
    );
    world_cells.register(
        CellCoord { x: 0, z: 0 },
        CellSourceMetadata {
            references: vec!["assets/blockout/center.obj".to_owned()],
        },
    )?;
    world_cells.register(
        CellCoord { x: 1, z: 0 },
        CellSourceMetadata {
            references: vec!["assets/blockout/east.obj".to_owned()],
        },
    )?;

    let mut streamer = CellStreamer::default();
    let mut loaded_cell_meshes =
        std::collections::BTreeMap::<CellCoord, Vec<RenderMeshHandle>>::new();
    let mut preparation = CellPreparationWorker::spawn(|id, source| {
        let source_path = source.references.first().ok_or_else(|| {
            format!(
                "cell ({}, {}) has no source reference",
                id.coord.x, id.coord.z
            )
        })?;
        let contents = std::fs::read_to_string(source_path)
            .map_err(|error| format!("cell model '{source_path}' could not be read: {error}"))?;
        if !contents.lines().any(|line| line.starts_with("f ")) {
            return Err(format!(
                "cell model '{source_path}' has no face definitions"
            ));
        }
        let (translation, color, bounds) = match source_path.as_str() {
            "assets/blockout/center.obj" => {
                let center = Vec3::new(0.0, 2.0, 0.0);
                (
                    center,
                    MaterialDescription::NEUTRAL.color,
                    RenderBounds::new(center, Vec3::new(2.5, 2.0, 3.0))
                        .map_err(|error| error.to_string())?,
                )
            }
            "assets/blockout/east.obj" => {
                let center = Vec3::new(23.0, 3.5, 2.0);
                (
                    center,
                    Rgba8::new(180, 175, 160, 255),
                    RenderBounds::new(center, Vec3::new(1.5, 3.5, 1.5))
                        .map_err(|error| error.to_string())?,
                )
            }
            other => return Err(format!("unsupported blockout cell source '{other}'")),
        };
        Ok(vec![PreparedCellModel {
            source_path: source_path.clone(),
            translation,
            color,
            bounds,
        }])
    })?;

    let mut previous_stats = RenderStats::default();
    while !renderer.should_close() {
        let now = Instant::now();
        let frame_delta = now.saturating_duration_since(previous_frame);
        frame_diagnostics.observe(frame_delta);
        world_clock.advance(frame_delta);
        let previous_physics_steps = physics.advance(frame_delta)?;
        previous_frame = now;
        if renderer.key_pressed(RenderKey::Pause) {
            world_clock.set_time_scale(if world_clock.time_scale() == 0.0 {
                1.0
            } else {
                0.0
            })?;
        }
        if renderer.key_pressed(RenderKey::Faster) {
            world_clock.set_time_scale(if world_clock.time_scale() == 0.0 {
                1.0
            } else {
                (world_clock.time_scale() * 2.0).min(256.0)
            })?;
        }
        if renderer.key_pressed(RenderKey::Slower) {
            world_clock.set_time_scale((world_clock.time_scale() * 0.5).max(0.0))?;
        }
        let lighting = DayNightLighting::from_hour(world_clock.hour())?;
        camera.update(renderer.camera_input())?;
        let camera_state = camera.camera()?;
        let lod_distance_m = camera_state.position.distance(lod_object_position);
        let selected_lod = lod_selector.select_for_distance(&lod_config, lod_distance_m)?;
        let requests =
            streamer.update_focus(&world_cells, camera_state.target.to_world_position(), 1)?;
        for coord in requests {
            streamer.begin_prepare(coord)?;
            let cell = world_cells.get(coord).ok_or_else(|| {
                engine_core::EngineError::new(format!(
                    "requested cell ({}, {}) is missing from the registry",
                    coord.x, coord.z
                ))
            })?;
            preparation.request(cell.id.clone(), cell.source.clone())?;
        }
        while let Some(prepared) = preparation.try_take_ready()? {
            let coord = prepared.id.coord;
            if streamer.status(coord).map(|status| status.state) != Some(CellStreamState::Preparing)
            {
                if streamer.status(coord).map(|status| status.state)
                    == Some(CellStreamState::Unloading)
                {
                    streamer.mark_unloaded(coord)?;
                }
                continue;
            }
            match prepared.result {
                Err(error) => streamer.mark_failed(coord, error)?,
                Ok(models) => {
                    streamer.mark_prepared(coord)?;
                    if models.is_empty() {
                        streamer
                            .mark_failed(coord, "cell preparation produced no model resources")?;
                        continue;
                    }
                    let mut handles = Vec::with_capacity(models.len());
                    let upload_result = models.into_iter().try_for_each(|model| {
                        renderer
                            .upload_cell_model_with_bounds(
                                &model.source_path,
                                model.translation,
                                Vec3::new(1.0, 1.0, 1.0),
                                model.color,
                                model.bounds,
                            )
                            .map(|handle| handles.push(handle))
                    });
                    if let Err(error) = upload_result {
                        for handle in handles {
                            renderer.unload_cell_mesh(handle)?;
                        }
                        streamer.mark_failed(coord, error.to_string())?;
                    } else {
                        loaded_cell_meshes.insert(coord, handles);
                        streamer.mark_loaded(coord)?;
                    }
                }
            }
        }
        for coord in streamer.pending_unloads().collect::<Vec<_>>() {
            if let Some(handle) = loaded_cell_meshes.remove(&coord) {
                for handle in handle {
                    renderer.unload_cell_mesh(handle)?;
                }
            }
            streamer.mark_unloaded(coord)?;
        }

        let mut meshes = vec![ground];
        let mut lowest_physics_box = f32::INFINITY;
        for body in &physics_boxes {
            let transform = physics.transform(body.handle)?;
            lowest_physics_box = lowest_physics_box.min(transform.position.y);
            meshes.push(StaticMesh {
                mesh: MeshDescription {
                    geometry: MeshGeometry::Box {
                        size: Vec3::new(
                            body.half_extents.x * 2.0,
                            body.half_extents.y * 2.0,
                            body.half_extents.z * 2.0,
                        ),
                    },
                },
                transform: RenderTransform {
                    translation: Vec3::new(
                        transform.position.x,
                        transform.position.y,
                        transform.position.z,
                    ),
                    scale: Vec3::new(1.0, 1.0, 1.0),
                },
                material: MaterialDescription { color: body.color },
            });
        }
        let handles = loaded_cell_meshes
            .values()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        let regular_handles = [lod_handles[selected_lod]];
        let proxy_groups = [RenderProxyGroup {
            members: handles,
            proxy: Some(cluster_proxy),
            bounds: RenderBounds::new(Vec3::new(11.0, 3.5, 1.0), Vec3::new(14.0, 4.5, 5.0))?,
            proxy_distance_m: 35.0,
        }];
        let mut debug = vec![
            RenderPrimitive::Grid {
                slices: 40,
                spacing: 1.0,
            },
            RenderPrimitive::Axes {
                origin: Vec3::ZERO,
                length: 4.0,
            },
        ];
        let mut overlay = Vec::new();
        let focus = streamer.focus().map(|(coord, radius)| {
            format!(
                "Focus cell ({}, {}), load radius: {radius}",
                coord.x, coord.z
            )
        });
        if let Some(focus) = focus {
            overlay.push(focus);
        }
        overlay.push("RMB orbit | MMB pan | Mouse wheel zoom".to_owned());
        overlay.push(format!(
            "Frame time: {:.2} ms | FPS: {:.1}",
            frame_diagnostics.frame_time_ms(),
            frame_diagnostics.frames_per_second()
        ));
        let minutes = (world_clock.hour() * 60.0).floor() as u32;
        overlay.push(format!(
            "World time: {:02}:{:02} | scale: {:.2}x | P pause, = faster, - slower",
            minutes / 60,
            minutes % 60,
            world_clock.time_scale()
        ));
        overlay.push(format!(
            "Sun intensity: {:.2} | direction: ({:.2}, {:.2}, {:.2})",
            lighting.sun_intensity,
            lighting.sun_direction.x,
            lighting.sun_direction.y,
            lighting.sun_direction.z
        ));
        overlay.push(format!(
            "Physics: tick {} (+{} this frame) | {} dynamic boxes | lowest y {:.2} m",
            physics.time().tick(),
            previous_physics_steps,
            physics_boxes.len(),
            lowest_physics_box
        ));
        overlay.push(format!(
            "LOD object: level {}/{} at {:.1} m (thresholds: 15 / 30 m)",
            selected_lod,
            lod_config.representations().len() - 1,
            lod_distance_m
        ));
        overlay.push(format!(
            "Render: {} visible, {} culled, {} proxy, {} shadows",
            previous_stats.visible_objects,
            previous_stats.culled_objects,
            previous_stats.proxy_objects,
            previous_stats.shadow_casters
        ));
        for cell in world_cells.iter() {
            let state = streamer
                .status(cell.id.coord)
                .map_or(CellStreamState::Unloaded, |status| status.state);
            let color = match state {
                CellStreamState::Loaded => Rgba8::new(70, 190, 110, 255),
                CellStreamState::Requested
                | CellStreamState::Preparing
                | CellStreamState::Prepared => Rgba8::new(225, 190, 60, 255),
                CellStreamState::Unloading => Rgba8::new(235, 125, 50, 255),
                CellStreamState::Failed => Rgba8::RED,
                CellStreamState::Unloaded => Rgba8::new(120, 130, 140, 255),
            };
            let (center, size) = world_cells.bounds(cell.id.coord)?.debug_box(0.0, 8.0)?;
            debug.push(RenderPrimitive::Bounds {
                center: Vec3::from_world_position(center)?,
                size: Vec3::from_world_position(size)?,
                color,
            });
            let failure = streamer
                .status(cell.id.coord)
                .and_then(|status| status.failure.as_deref());
            overlay.push(match failure {
                Some(error) => format!(
                    "Cell ({}, {}): {state:?} — {error}",
                    cell.id.coord.x, cell.id.coord.z
                ),
                None => format!("Cell ({}, {}): {state:?}", cell.id.coord.x, cell.id.coord.z),
            });
        }
        previous_stats = renderer.render_culled_scene_with_lighting(
            camera_state,
            Rgba8::new(190, 215, 235, 255),
            RenderSceneSubmission {
                meshes: &meshes,
                primitives: &debug,
                uploaded_models: &regular_handles,
                proxy_groups: &proxy_groups,
                overlay: &overlay,
            },
            lighting,
        )?;
    }

    Ok(())
}
