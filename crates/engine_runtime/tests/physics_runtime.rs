use std::time::Duration;

use engine_runtime::{BodyDescription, PhysicsRuntime, PhysicsVec3, ShapeDescription};

#[test]
fn runtime_steps_physics_at_fixed_rate_and_reads_body_transform() {
    let step = Duration::from_millis(10);
    let mut runtime = PhysicsRuntime::new(step).unwrap();
    runtime
        .create_body(BodyDescription::new_static(
            ShapeDescription::Box {
                half_extents: PhysicsVec3::new(10.0, 0.5, 10.0),
            },
            PhysicsVec3::new(0.0, -0.5, 0.0),
        ))
        .unwrap();
    let body = runtime
        .create_body(BodyDescription::new_dynamic(
            ShapeDescription::Box {
                half_extents: PhysicsVec3::new(0.5, 0.5, 0.5),
            },
            PhysicsVec3::new(0.0, 3.0, 0.0),
        ))
        .unwrap();

    let steps = runtime.advance(Duration::from_secs(1)).unwrap();
    assert_eq!(steps, 100);
    assert_eq!(runtime.time().tick(), 100);
    let transform = runtime.transform(body).unwrap();
    assert!(transform.position.y < 3.0);
    assert!(transform.position.y > 0.45);
}

#[test]
fn frame_partitioning_produces_the_same_fixed_physics_ticks() {
    let mut partitioned = PhysicsRuntime::new(Duration::from_millis(10)).unwrap();
    let mut combined = PhysicsRuntime::new(Duration::from_millis(10)).unwrap();
    for delta in [
        Duration::from_millis(3),
        Duration::from_millis(17),
        Duration::from_millis(20),
    ] {
        partitioned.advance(delta).unwrap();
    }
    combined.advance(Duration::from_millis(40)).unwrap();
    assert_eq!(partitioned.time().tick(), 4);
    assert_eq!(combined.time().tick(), 4);
    assert_eq!(partitioned.time(), combined.time());
}
