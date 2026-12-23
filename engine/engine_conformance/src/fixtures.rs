use crate::{BodyFixture, BodyKind, BodyState, MeshFixture, RenderItem, RenderScene, SoundFixture};
use engine_core::{AssetId, EntityId, Meters, Quat, Radians, Transform, Vec3};

/// Absolute and relative tolerances for normalized floating-point observations.
#[derive(Debug, Clone, Copy)]
pub struct Tolerance {
    pub absolute: f32,
    pub relative: f32,
}

impl Tolerance {
    pub fn matches(self, expected: f32, actual: f32) -> bool {
        if !expected.is_finite() || !actual.is_finite() {
            return false;
        }
        let expected = f64::from(expected);
        let actual = f64::from(actual);
        (expected - actual).abs()
            <= f64::from(self.absolute)
                .max(f64::from(self.relative) * expected.abs().max(actual.abs()))
    }
}

pub const FLOAT_TOLERANCE: Tolerance = Tolerance {
    absolute: 1e-5,
    relative: 1e-5,
};

/// A visible square with two triangles and two instances.
pub fn render_fixture() -> (MeshFixture, RenderScene) {
    let mesh = MeshFixture {
        asset: AssetId::from_u128(101),
        vertices: vec![
            Vec3::new(-0.5, -0.5, 0.0),
            Vec3::new(0.5, -0.5, 0.0),
            Vec3::new(0.5, 0.5, 0.0),
            Vec3::new(-0.5, 0.5, 0.0),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
    };
    let items = [(-0.75, 201), (0.75, 202)]
        .into_iter()
        .map(|(x, id)| RenderItem {
            entity: EntityId::from_u128(id),
            mesh: mesh.asset,
            transform: Transform {
                translation: Vec3::new(x, 0.0, -3.0),
                ..Transform::IDENTITY
            },
        })
        .collect();
    (
        mesh,
        RenderScene {
            camera: Transform::IDENTITY,
            vertical_fov: Radians::from_degrees(60.0),
            items,
        },
    )
}

/// A unit sphere moving along positive X in zero gravity.
pub fn physics_fixture() -> BodyFixture {
    BodyFixture {
        entity: EntityId::from_u128(301),
        kind: BodyKind::Dynamic,
        sphere_radius: Meters(1.0),
        state: BodyState {
            transform: Transform {
                translation: Vec3::new(0.0, 0.0, -5.0),
                rotation: Quat::IDENTITY,
                ..Transform::IDENTITY
            },
            linear_velocity: Vec3::new(1.0, 0.0, 0.0),
        },
    }
}

/// A short mono PCM sound. Tests use looping playback to avoid wall-clock timing.
pub fn audio_fixture() -> SoundFixture {
    SoundFixture {
        asset: AssetId::from_u128(401),
        sample_rate: 48_000,
        channels: 1,
        samples: vec![0.0; 480],
    }
}
