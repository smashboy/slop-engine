//! Single-threaded typed ECS workload comparison. Run with --release.
use engine_core::{AssetId, EntityId, Transform, Vec3};
use engine_world_api::{
    ComponentValue, RENDERABLE, Renderable, TRANSFORM, VELOCITY, Velocity, WorldBackend,
};
use provider_world_hecs::HecsWorld;
use shipyard::{IntoIter, View, ViewMut};
use std::{hint::black_box, time::Instant};

#[derive(Clone, Copy, shipyard::Component)]
struct Stable(u64);
#[derive(Clone, Copy, shipyard::Component)]
struct Position(Transform);
#[derive(Clone, Copy, shipyard::Component)]
struct Motion(Velocity);
#[derive(Clone, Copy, shipyard::Component)]
struct Mesh(Renderable);

fn components(i: usize) -> (Stable, Position, Motion, Mesh) {
    let mut transform = Transform::IDENTITY;
    transform.translation.x = (i % 100) as f32;
    (
        Stable(i as u64),
        Position(transform),
        Motion(Velocity {
            linear: Vec3::new(1.0, 0.0, 0.0),
            angular: Vec3::ZERO,
        }),
        Mesh(Renderable {
            mesh: AssetId::from_u128(1),
            material: None,
        }),
    )
}

fn hecs_run(count: usize, frames: usize) -> (f64, f64, f64) {
    let mut world = hecs::World::new();
    let start = Instant::now();
    for i in 0..count {
        let (id, position, motion, mesh) = components(i);
        match i % 4 {
            0 => {
                world.spawn((id, position, motion, mesh));
            }
            1 => {
                world.spawn((id, position, motion));
            }
            2 => {
                world.spawn((id, position, mesh));
            }
            _ => {
                world.spawn((id, position));
            }
        }
    }
    let spawn_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let mut checksum = 0.0f64;
    for _ in 0..frames {
        for (_, (id, position, motion)) in world.query_mut::<(&Stable, &mut Position, &Motion)>() {
            position.0.translation = position.0.translation + motion.0.linear;
            black_box(id.0);
        }
        for (_, (position, mesh)) in world.query::<(&Position, &Mesh)>().iter() {
            black_box(mesh.0);
            checksum += f64::from(position.0.translation.x);
        }
    }
    (
        spawn_ms,
        start.elapsed().as_secs_f64() * 1000.0,
        black_box(checksum),
    )
}

fn shipyard_run(count: usize, frames: usize) -> (f64, f64, f64) {
    let mut world = shipyard::World::new();
    let start = Instant::now();
    for i in 0..count {
        let (id, position, motion, mesh) = components(i);
        match i % 4 {
            0 => {
                world.add_entity((id, position, motion, mesh));
            }
            1 => {
                world.add_entity((id, position, motion));
            }
            2 => {
                world.add_entity((id, position, mesh));
            }
            _ => {
                world.add_entity((id, position));
            }
        }
    }
    let spawn_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let mut checksum = 0.0f64;
    for _ in 0..frames {
        {
            let (ids, mut positions, motions) = world
                .borrow::<(View<Stable>, ViewMut<Position>, View<Motion>)>()
                .unwrap();
            for (id, position, motion) in (&ids, &mut positions, &motions).iter() {
                position.0.translation = position.0.translation + motion.0.linear;
                black_box(id.0);
            }
        }
        let (positions, meshes) = world.borrow::<(View<Position>, View<Mesh>)>().unwrap();
        for (position, mesh) in (&positions, &meshes).iter() {
            black_box(mesh.0);
            checksum += f64::from(position.0.translation.x);
        }
    }
    (
        spawn_ms,
        start.elapsed().as_secs_f64() * 1000.0,
        black_box(checksum),
    )
}

fn provider_run(count: usize, frames: usize) -> (f64, f64, f64) {
    let mut world = HecsWorld::default();
    let start = Instant::now();
    for i in 0..count {
        let (_, position, motion, mesh) = components(i);
        let id = EntityId::from_u128(i as u128 + 1);
        world.spawn(id, None).unwrap();
        world
            .set_component(id, TRANSFORM, ComponentValue::Transform(position.0))
            .unwrap();
        if i % 4 < 2 {
            world
                .set_component(id, VELOCITY, ComponentValue::Velocity(motion.0))
                .unwrap();
        }
        if i % 2 == 0 {
            world
                .set_component(id, RENDERABLE, ComponentValue::Renderable(mesh.0))
                .unwrap();
        }
    }
    let spawn_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let mut checksum = 0.0f64;
    for _ in 0..frames {
        world
            .visit_transforms_with_velocity(&mut |id, position, motion| {
                position.translation = position.translation + motion.linear;
                black_box(id);
            })
            .unwrap();
        world.visit_renderables(&mut |_, position, mesh| {
            black_box(mesh);
            checksum += f64::from(position.translation.x);
        });
    }
    (
        spawn_ms,
        start.elapsed().as_secs_f64() * 1000.0,
        black_box(checksum),
    )
}

fn main() {
    let mut args = std::env::args().skip(1);
    let count: usize = args
        .next()
        .map_or(50_000, |s| s.parse().expect("entity count"));
    let frames: usize = args.next().map_or(30, |s| s.parse().expect("frame count"));
    let repeats: usize = args.next().map_or(3, |s| s.parse().expect("repeat count"));
    assert!(count > 0 && frames > 0 && repeats > 0);
    black_box(hecs_run(2_000, 2));
    black_box(shipyard_run(2_000, 2));
    black_box(provider_run(2_000, 2));
    let mut samples = Vec::new();
    for repeat in 0..repeats {
        let (hecs, shipyard) = if repeat % 2 == 0 {
            (hecs_run(count, frames), shipyard_run(count, frames))
        } else {
            let shipyard = shipyard_run(count, frames);
            (hecs_run(count, frames), shipyard)
        };
        assert_eq!(
            hecs.2, shipyard.2,
            "workloads must produce the same checksum"
        );
        let provider = provider_run(count, frames);
        assert_eq!(
            hecs.2, provider.2,
            "provider workload must produce the same checksum"
        );
        samples.push(serde_json::json!({
            "repeat": repeat, "hecs": {"spawn_ms": hecs.0, "frames_ms": hecs.1},
            "shipyard": {"spawn_ms": shipyard.0, "frames_ms": shipyard.1},
            "hecs_provider": {"spawn_ms": provider.0, "frames_ms": provider.1}, "checksum": hecs.2
        }));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "workload": "typed_transform_velocity_renderable_v1", "entities": count,
            "frames": frames, "repeats": repeats, "os": std::env::consts::OS,
            "architecture": std::env::consts::ARCH, "samples": samples
        }))
        .unwrap()
    );
}
