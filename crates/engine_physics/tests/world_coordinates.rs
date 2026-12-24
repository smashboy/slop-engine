use engine_core::spatial::{WorldPosition, WorldRotation, WorldTransform};
use engine_physics::{Rotation, Transform, Vec3};

#[test]
fn physics_transform_conversion_preserves_position_and_yaw() {
    let world = WorldTransform::new(
        WorldPosition::new(12.25, 4.0, -30.5),
        WorldRotation::yaw(0.75),
    );
    let physics = Transform::from_world_transform(world).unwrap();
    assert_eq!(physics.position, Vec3::new(12.25, 4.0, -30.5));
    assert!((physics.rotation.y - (0.75_f32 / 2.0).sin()).abs() < 1.0e-6);
    let round_trip = physics.to_world_transform().unwrap();
    assert!((round_trip.position.x_m - world.position.x_m).abs() < 1.0e-4);
    assert!((round_trip.position.y_m - world.position.y_m).abs() < 1.0e-5);
    assert!((round_trip.position.z_m - world.position.z_m).abs() < 1.0e-4);
    assert!((round_trip.rotation.yaw_radians - 0.75).abs() < 1.0e-6);
}

#[test]
fn physics_rotation_rejects_unrepresentable_domain_values() {
    assert!(Rotation::from_world_rotation(WorldRotation::yaw(f64::NAN)).is_err());
    assert!(Vec3::from_world_position(WorldPosition::new(f64::MAX, 0.0, 0.0)).is_err());
}
