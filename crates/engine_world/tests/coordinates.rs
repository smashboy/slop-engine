use engine_core::spatial::{WorldPosition, WorldRotation, WorldTransform};
use engine_world::{
    CellCoord, CellDimensions, CellRegistry, CellSourceMetadata, MapHeading, MapPosition,
    WorldBounds, WorldCellId, WorldId,
};

#[test]
fn map_east_north_and_elevation_convert_to_y_up_world_axes() {
    let map = MapPosition {
        east_m: 12.25,
        north_m: 30.5,
        elevation_m: 4.0,
    };
    let world = map.to_world().expect("finite map coordinates");
    assert_eq!(world, WorldPosition::new(12.25, 4.0, -30.5));
    assert_eq!(MapPosition::from_world(world).unwrap(), map);
}

#[test]
fn map_heading_and_yaw_quaternion_preserve_cardinal_orientation() {
    let north = MapHeading { radians: 0.0 }
        .to_world_rotation()
        .expect("finite heading");
    let east = MapHeading {
        radians: std::f64::consts::FRAC_PI_2,
    }
    .to_world_rotation()
    .expect("finite heading");
    assert!((north.yaw_radians - std::f64::consts::PI).abs() < 1.0e-12);
    assert!((east.yaw_radians - 3.0 * std::f64::consts::FRAC_PI_2).abs() < 1.0e-12);

    let rotation = WorldRotation::yaw(0.75);
    let quaternion = rotation.to_quaternion_xyzw().expect("valid yaw");
    let round_trip = WorldRotation::from_quaternion_xyzw(quaternion).expect("unit quaternion");
    assert!((round_trip.yaw_radians - 0.75).abs() < 1.0e-6);
}

#[test]
fn backend_f32_coordinate_conversion_preserves_metres_within_tolerance() {
    let world = WorldPosition::new(128.125, 2.75, -64.5);
    let backend = world.to_f32_meters().expect("f32-representable position");
    let round_trip = WorldPosition::from_f32_meters(backend[0], backend[1], backend[2]);
    assert!((round_trip.x_m - world.x_m).abs() < 1.0e-4);
    assert!((round_trip.y_m - world.y_m).abs() < 1.0e-5);
    assert!((round_trip.z_m - world.z_m).abs() < 1.0e-4);
    assert!(
        WorldPosition::new(f64::MAX, 0.0, 0.0)
            .to_f32_meters()
            .is_err()
    );

    let transform = WorldTransform::new(world, WorldRotation::yaw(0.75));
    assert_eq!(transform.position, world);
    assert_eq!(transform.rotation, WorldRotation::yaw(0.75));
}

#[test]
fn cell_coordinates_use_floor_for_negative_values_and_stable_world_identity() {
    let size = 128.0;
    assert_eq!(
        CellCoord::from_position(WorldPosition::new(0.0, 0.0, 0.0), size).unwrap(),
        CellCoord { x: 0, z: 0 }
    );
    assert_eq!(
        CellCoord::from_position(WorldPosition::new(128.0, 0.0, -0.1), size).unwrap(),
        CellCoord { x: 1, z: -1 }
    );
    assert_eq!(
        CellCoord::from_position(WorldPosition::new(-0.1, 0.0, -128.0), size).unwrap(),
        CellCoord { x: -1, z: -1 }
    );

    let world = WorldId::new("world.river_town").unwrap();
    let cell = WorldCellId::new(world.clone(), CellCoord { x: -1, z: 2 });
    assert_eq!(cell.world, world);
    assert_eq!(cell.coord, CellCoord { x: -1, z: 2 });
}

#[test]
fn bounds_validate_order_and_include_edges() {
    let bounds = WorldBounds::new(
        WorldPosition::new(-10.0, 0.0, -20.0),
        WorldPosition::new(10.0, 5.0, 20.0),
    )
    .unwrap();
    assert!(bounds.contains(WorldPosition::new(-10.0, 5.0, 20.0)));
    assert!(!bounds.contains(WorldPosition::new(10.01, 2.0, 0.0)));
    assert!(
        WorldBounds::new(
            WorldPosition::new(1.0, 0.0, 0.0),
            WorldPosition::new(-1.0, 0.0, 0.0)
        )
        .is_err()
    );
}

#[test]
fn configurable_cell_dimensions_map_rectangular_cells_across_boundaries() {
    let dimensions = CellDimensions::new(128.0, 96.0).unwrap();
    assert_eq!(dimensions.width_x_m(), 128.0);
    assert_eq!(dimensions.depth_z_m(), 96.0);
    assert_eq!(
        dimensions
            .coord_for_position(WorldPosition::new(128.0, 10.0, -0.1))
            .unwrap(),
        CellCoord { x: 1, z: -1 }
    );
    assert_eq!(
        dimensions.bounds(CellCoord { x: -1, z: 1 }).unwrap(),
        engine_world::CellBounds {
            min_x_m: -128.0,
            max_x_m: 0.0,
            min_z_m: 96.0,
            max_z_m: 192.0,
        }
    );
    assert!(CellDimensions::new(0.0, 96.0).is_err());
}

#[test]
fn cell_registry_has_stable_order_independent_ids_and_source_metadata() {
    let world = WorldId::new("world.river_town").unwrap();
    let dimensions = CellDimensions::new(128.0, 128.0).unwrap();
    let mut first = CellRegistry::new(world.clone(), dimensions);
    let mut second = CellRegistry::new(world, dimensions);
    let left = CellCoord { x: -1, z: 2 };
    let right = CellCoord { x: 0, z: 2 };

    first
        .register(
            right,
            CellSourceMetadata {
                references: vec!["asset.district_east".to_owned()],
            },
        )
        .unwrap();
    first.register(left, CellSourceMetadata::default()).unwrap();
    second
        .register(left, CellSourceMetadata::default())
        .unwrap();
    second
        .register(
            right,
            CellSourceMetadata {
                references: vec!["asset.district_east".to_owned()],
            },
        )
        .unwrap();

    assert_eq!(first.get(left).unwrap().id, second.get(left).unwrap().id);
    assert_eq!(
        first.iter().map(|cell| cell.id.coord).collect::<Vec<_>>(),
        vec![left, right]
    );
    assert_eq!(
        first.get(right).unwrap().source.references,
        ["asset.district_east"]
    );
    assert!(first.register(left, CellSourceMetadata::default()).is_err());
    assert!(
        first
            .register(
                CellCoord { x: 3, z: 4 },
                CellSourceMetadata {
                    references: vec!["  ".to_owned()],
                }
            )
            .is_err()
    );
}

#[test]
fn cell_bounds_convert_to_renderer_neutral_vertical_debug_box() {
    let dimensions = CellDimensions::new(128.0, 96.0).unwrap();
    let bounds = dimensions.bounds(CellCoord { x: -1, z: 1 }).unwrap();
    let (center, size) = bounds.debug_box(0.0, 12.0).unwrap();
    assert_eq!(center, WorldPosition::new(-64.0, 6.0, 144.0));
    assert_eq!(size, WorldPosition::new(128.0, 12.0, 96.0));
}
