use engine_renderer::{
    Camera3D, CameraController, CameraFrustum, CameraInput, LodRepresentation, LodSelector,
    MaterialDescription, MeshDescription, MeshGeometry, MeshLodConfig, RenderBounds,
    RenderPrimitive, RenderTransform, RendererConfig, Rgba8, StaticMesh, Vec3,
    select_proxy_for_distance, validate_render_scene,
};

#[test]
fn rejects_invalid_window_dimensions_and_titles() {
    assert!(RendererConfig::new("demo", 0, 480).is_err());
    assert!(RendererConfig::new("  ", 640, 480).is_err());
}

#[test]
fn rejects_invalid_camera_field_of_view() {
    assert!(Camera3D::perspective(Vec3::ZERO, Vec3::ZERO, Vec3::UP, 180.0).is_err());
    assert!(Camera3D::perspective(Vec3::ZERO, Vec3::ZERO, Vec3::UP, f32::NAN).is_err());
    assert!(
        Camera3D::perspective(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::ZERO,
            Vec3::new(0.0, 2.0, 0.0),
            45.0,
        )
        .is_err()
    );
}

#[test]
fn orbit_camera_responds_to_orbit_pan_and_zoom_input() {
    let mut controller = CameraController::new(Vec3::ZERO);
    let before = controller.camera().expect("valid initial camera");
    controller
        .update(CameraInput {
            orbit_delta: (50.0, -20.0),
            pan_delta: (10.0, 5.0),
            zoom_delta: 2.0,
        })
        .expect("finite input");
    let after = controller.camera().expect("valid updated camera");
    assert_ne!(before.position, after.position);
    assert_ne!(before.target, after.target);
}

#[test]
fn orbit_camera_pan_tracks_the_camera_screen_plane() {
    let mut controller = CameraController::new(Vec3::ZERO);
    controller
        .update(CameraInput {
            pan_delta: (100.0, 0.0),
            ..CameraInput::default()
        })
        .expect("finite input");
    let target = controller.camera().expect("valid camera").target;

    assert!(target.x < 0.0, "dragging right pans the scene to the right");
    assert!(target.z > 0.0, "screen-right follows the orbit yaw");
    assert_eq!(target.y, 0.0, "horizontal pan does not change elevation");
}

fn three_level_lod() -> MeshLodConfig {
    MeshLodConfig::new(
        vec![
            LodRepresentation::new("lod/detailed.obj"),
            LodRepresentation::new("lod/simple.obj"),
            LodRepresentation::new("lod/proxy.obj"),
        ],
        vec![12.0, 28.0],
        2.0,
    )
    .expect("valid three-level LOD")
}

#[test]
fn lod_selector_changes_between_three_levels_with_hysteresis() {
    let config = three_level_lod();
    let mut selector = LodSelector::default();

    assert_eq!(selector.select_for_distance(&config, 12.9).unwrap(), 0);
    assert_eq!(selector.select_for_distance(&config, 13.0).unwrap(), 1);
    assert_eq!(selector.select_for_distance(&config, 11.5).unwrap(), 1);
    assert_eq!(selector.select_for_distance(&config, 10.9).unwrap(), 0);
    assert_eq!(selector.select_for_distance(&config, 29.0).unwrap(), 2);
    assert_eq!(selector.select_for_distance(&config, 27.5).unwrap(), 2);
    assert_eq!(selector.select_for_distance(&config, 26.9).unwrap(), 1);
}

#[test]
fn lod_selector_state_is_per_object_and_independent_from_world_identity() {
    let config = three_level_lod();
    let mut near_object = LodSelector::default();
    let mut distant_object = LodSelector::default();

    assert_eq!(near_object.select_for_distance(&config, 5.0).unwrap(), 0);
    assert_eq!(
        distant_object.select_for_distance(&config, 40.0).unwrap(),
        2
    );
    assert_eq!(near_object.selected_level(), 0);
}

#[test]
fn lod_config_rejects_missing_references_and_invalid_thresholds() {
    assert!(
        MeshLodConfig::new(
            vec![
                LodRepresentation::new("lod/near.obj"),
                LodRepresentation::new(" ")
            ],
            vec![10.0],
            1.0,
        )
        .is_err()
    );
    assert!(
        MeshLodConfig::new(
            vec![
                LodRepresentation::new("lod/near.obj"),
                LodRepresentation::new("lod/mid.obj"),
                LodRepresentation::new("lod/far.obj"),
            ],
            vec![20.0, 10.0],
            1.0,
        )
        .is_err()
    );
    assert!(
        MeshLodConfig::new(
            vec![
                LodRepresentation::new("lod/near.obj"),
                LodRepresentation::new("lod/mid.obj"),
                LodRepresentation::new("lod/far.obj"),
            ],
            vec![10.0, 11.0],
            1.0,
        )
        .is_err()
    );
    assert!(
        LodSelector::default()
            .select_for_distance(&three_level_lod(), f32::NAN)
            .is_err()
    );
}

#[test]
fn camera_frustum_intersects_visible_bounds_and_rejects_outside_bounds() {
    let camera =
        Camera3D::perspective(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), Vec3::UP, 90.0).unwrap();
    let frustum = CameraFrustum::new(camera, 1.0, 1.0, 10.0).unwrap();
    let bounds = |center| RenderBounds::new(center, Vec3::new(0.5, 0.5, 0.5)).unwrap();

    assert!(frustum.intersects(bounds(Vec3::new(0.0, 0.0, 5.0))));
    assert!(frustum.intersects(bounds(Vec3::new(4.8, 0.0, 5.0))));
    assert!(frustum.intersects(bounds(Vec3::new(5.1, 0.0, 5.0))));
    assert!(!frustum.intersects(bounds(Vec3::new(8.0, 0.0, 5.0))));
    assert!(!frustum.intersects(bounds(Vec3::new(0.0, 0.0, -2.0))));
    assert!(!frustum.intersects(bounds(Vec3::new(0.0, 0.0, 11.0))));
}

#[test]
fn distant_proxy_selection_falls_back_to_members_without_proxy_data() {
    assert!(!select_proxy_for_distance(10.0, 20.0, true).unwrap());
    assert!(select_proxy_for_distance(20.0, 20.0, true).unwrap());
    assert!(!select_proxy_for_distance(40.0, 20.0, false).unwrap());
    assert!(select_proxy_for_distance(f32::NAN, 20.0, true).is_err());
}

#[test]
fn rejects_non_finite_camera_input_and_invalid_mesh_dimensions() {
    let mut controller = CameraController::new(Vec3::ZERO);
    assert!(
        controller
            .update(CameraInput {
                orbit_delta: (f32::NAN, 0.0),
                ..CameraInput::default()
            })
            .is_err()
    );

    let invalid_box = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::Box {
                size: Vec3::new(1.0, 0.0, 1.0),
            },
        },
        transform: RenderTransform::IDENTITY,
        material: MaterialDescription::NEUTRAL,
    };
    assert!(validate_render_scene(&[invalid_box], &[]).is_err());
}

#[test]
fn accepts_neutral_mesh_and_debug_blockout_scene() {
    let box_mesh = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::Box {
                size: Vec3::new(4.0, 3.0, 5.0),
            },
        },
        transform: RenderTransform {
            translation: Vec3::new(2.0, 1.5, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
        material: MaterialDescription::NEUTRAL,
    };
    let plane = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::GroundPlane {
                size_x: 40.0,
                size_z: 40.0,
            },
        },
        transform: RenderTransform::IDENTITY,
        material: MaterialDescription {
            color: Rgba8::new(95, 115, 90, 255),
        },
    };
    let debug = [
        RenderPrimitive::Grid {
            slices: 20,
            spacing: 1.0,
        },
        RenderPrimitive::Axes {
            origin: Vec3::ZERO,
            length: 3.0,
        },
        RenderPrimitive::Bounds {
            center: Vec3::new(2.0, 1.5, 0.0),
            size: Vec3::new(4.0, 3.0, 5.0),
            color: Rgba8::RED,
        },
    ];
    assert!(validate_render_scene(&[box_mesh, plane], &debug).is_ok());
}

#[test]
fn accepts_sphere_geometry_for_physics_visuals() {
    let sphere = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::Sphere { radius: 0.5 },
        },
        transform: RenderTransform::IDENTITY,
        material: MaterialDescription::NEUTRAL,
    };
    assert!(validate_render_scene(&[sphere], &[]).is_ok());
}

#[test]
fn renderer_position_conversion_uses_the_shared_world_basis() {
    let world = engine_core::spatial::WorldPosition::new(12.25, 4.0, -30.5);
    let renderer = engine_renderer::Vec3::from_world_position(world).unwrap();
    assert_eq!(renderer, Vec3::new(12.25, 4.0, -30.5));
    assert_eq!(renderer.to_world_position(), world);
}

#[test]
fn day_night_lighting_changes_sky_ambient_and_sun_over_the_day() {
    let night = engine_renderer::DayNightLighting::from_hour(0.0).unwrap();
    let morning = engine_renderer::DayNightLighting::from_hour(8.0).unwrap();
    let noon = engine_renderer::DayNightLighting::from_hour(12.0).unwrap();
    let evening = engine_renderer::DayNightLighting::from_hour(19.0).unwrap();
    assert_ne!(night.sky_color, noon.sky_color);
    assert_ne!(morning.sky_color, evening.sky_color);
    assert_ne!(night.ambient_color, noon.ambient_color);
    assert!(noon.sun_intensity > night.sun_intensity);
    assert_ne!(morning.sun_direction, evening.sun_direction);
    assert!(noon.sun_direction.y > 0.99);
    let sun_length = (noon.sun_direction.x.powi(2)
        + noon.sun_direction.y.powi(2)
        + noon.sun_direction.z.powi(2))
    .sqrt();
    assert!((sun_length - 1.0).abs() < 1.0e-5);
    assert!(engine_renderer::DayNightLighting::from_hour(24.0).is_err());
}

#[test]
fn projected_shadow_bounds_extend_away_from_sun_and_skip_night() {
    let bounds = RenderBounds::new(Vec3::ZERO, Vec3::new(1.0, 2.0, 1.0)).unwrap();
    let morning = engine_renderer::DayNightLighting::from_hour(9.0).unwrap();
    let polygon = engine_renderer::project_shadow_bounds(bounds, 0.0, morning).unwrap();
    assert!(polygon.len() >= 4);
    assert!(polygon.iter().all(|point| (point.y - 0.025).abs() < 1.0e-6));
    assert!(polygon.iter().any(|point| point.x > 1.9));

    let night = engine_renderer::DayNightLighting::from_hour(0.0).unwrap();
    assert!(
        engine_renderer::project_shadow_bounds(bounds, 0.0, night)
            .unwrap()
            .is_empty()
    );
}
