//! Engine-owned rigid-body physics facade backed by Jolt through `oxijolt`.
//!
//! The public API uses metres, seconds, and a Y-up world. Jolt body IDs and math
//! types stay private to this crate. A world is mutated from one thread at a
//! time; this wrapper exposes mutation through `&mut self`.

use std::collections::HashMap;

use engine_core::{EngineError, EngineResult};
use oxijolt::prelude::math::{Quat as JoltQuat, RVec3, Vec3 as JoltVec3};
use oxijolt::prelude::{
    BodyId as JoltBodyId, BodySettings, ObjectLayer, PhysicsWorld as JoltWorld, Shape as JoltShape,
    WorldSettings,
};

/// Stable handle owned by the engine. It is distinct from Jolt's reusable body ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyHandle(u64);

impl BodyHandle {
    /// Returns this handle's engine-local numeric value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Engine-owned vector in world units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const UP: Self = Self::new(0.0, 1.0, 0.0);

    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Convert a domain world position in metres to physics coordinates.
    pub fn from_world_position(
        position: engine_core::spatial::WorldPosition,
    ) -> EngineResult<Self> {
        let [x, y, z] = position.to_f32_meters()?;
        Ok(Self::new(x, y, z))
    }

    /// Convert physics coordinates back to domain world metres.
    #[must_use]
    pub fn to_world_position(self) -> engine_core::spatial::WorldPosition {
        engine_core::spatial::WorldPosition::from_f32_meters(self.x, self.y, self.z)
    }

    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    fn to_jolt(self) -> JoltVec3 {
        JoltVec3::new(self.x, self.y, self.z)
    }

    fn to_jolt_position(self) -> RVec3 {
        RVec3::new(self.x, self.y, self.z)
    }

    fn from_jolt_position(value: RVec3) -> Self {
        Self::new(value.x as f32, value.y as f32, value.z as f32)
    }
}

/// Engine-owned unit quaternion in `(x, y, z, w)` order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotation {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Rotation {
    pub const IDENTITY: Self = Self::new(0.0, 0.0, 0.0, 1.0);

    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Convert the domain's Y-yaw rotation to a physics unit quaternion.
    pub fn from_world_rotation(
        rotation: engine_core::spatial::WorldRotation,
    ) -> EngineResult<Self> {
        let [x, y, z, w] = rotation.to_quaternion_xyzw()?;
        Ok(Self::new(x, y, z, w))
    }

    /// Read the Y-yaw component of a physics quaternion into domain space.
    pub fn to_world_rotation(self) -> EngineResult<engine_core::spatial::WorldRotation> {
        engine_core::spatial::WorldRotation::from_quaternion_xyzw([self.x, self.y, self.z, self.w])
    }

    fn is_valid(self) -> bool {
        let is_finite =
            self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite();
        let length_squared = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;
        is_finite && (length_squared - 1.0).abs() <= 1.0e-5
    }

    fn to_jolt(self) -> JoltQuat {
        JoltQuat::from_xyzw(self.x, self.y, self.z, self.w)
    }

    fn from_jolt(value: JoltQuat) -> Self {
        Self::new(value.x, value.y, value.z, value.w)
    }
}

/// Engine-owned rigid transform of a body's shape origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Rotation,
}

impl Transform {
    /// Convert a backend-independent world transform into physics coordinates.
    pub fn from_world_transform(
        transform: engine_core::spatial::WorldTransform,
    ) -> EngineResult<Self> {
        Ok(Self {
            position: Vec3::from_world_position(transform.position)?,
            rotation: Rotation::from_world_rotation(transform.rotation)?,
        })
    }

    /// Convert a physics transform into the backend-independent world form.
    pub fn to_world_transform(self) -> EngineResult<engine_core::spatial::WorldTransform> {
        Ok(engine_core::spatial::WorldTransform::new(
            self.position.to_world_position(),
            self.rotation.to_world_rotation()?,
        ))
    }
}

/// Supported collision shapes for the initial rigid-body adapter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShapeDescription {
    /// Box half extents in metres.
    Box { half_extents: Vec3 },
    /// Sphere radius in metres.
    Sphere { radius: f32 },
}

/// Rigid-body motion category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionType {
    Static,
    Dynamic,
}

/// Object collision layer in the initial two-layer setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionLayer {
    /// Static world geometry. This layer collides with moving bodies.
    Static,
    /// Dynamic bodies. This layer collides with static and moving bodies.
    Moving,
}

/// Engine-owned description used to create a body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyDescription {
    pub shape: ShapeDescription,
    pub motion: MotionType,
    pub collision_layer: CollisionLayer,
    pub transform: Transform,
    pub linear_velocity: Vec3,
}

impl BodyDescription {
    /// Creates a static body at the given position, on the static collision layer.
    #[must_use]
    pub const fn new_static(shape: ShapeDescription, position: Vec3) -> Self {
        Self {
            shape,
            motion: MotionType::Static,
            collision_layer: CollisionLayer::Static,
            transform: Transform {
                position,
                rotation: Rotation::IDENTITY,
            },
            linear_velocity: Vec3::ZERO,
        }
    }

    /// Creates a dynamic body at the given position, on the moving collision layer.
    #[must_use]
    pub const fn new_dynamic(shape: ShapeDescription, position: Vec3) -> Self {
        Self {
            shape,
            motion: MotionType::Dynamic,
            collision_layer: CollisionLayer::Moving,
            transform: Transform {
                position,
                rotation: Rotation::IDENTITY,
            },
            linear_velocity: Vec3::ZERO,
        }
    }
}

/// One Jolt world with an engine-owned handle map.
pub struct PhysicsWorld {
    jolt: JoltWorld,
    bodies: HashMap<BodyHandle, JoltBodyId>,
    next_handle: u64,
}

impl PhysicsWorld {
    /// Creates a world with Jolt's default gravity and static/moving layer rules.
    pub fn new() -> EngineResult<Self> {
        let jolt = JoltWorld::new(WorldSettings::default())
            .map_err(|error| EngineError::new(format!("could not create Jolt world: {error:?}")))?;
        Ok(Self {
            jolt,
            bodies: HashMap::new(),
            next_handle: 1,
        })
    }

    /// Creates a body and returns its engine-owned handle.
    pub fn create_body(&mut self, description: BodyDescription) -> EngineResult<BodyHandle> {
        validate_description(description)?;
        let handle = BodyHandle(self.next_handle);
        let next_handle = self
            .next_handle
            .checked_add(1)
            .ok_or_else(|| EngineError::new("physics body handle space is exhausted"))?;

        let shape = match description.shape {
            ShapeDescription::Box { half_extents } => JoltShape::new_box(half_extents.to_jolt()),
            ShapeDescription::Sphere { radius } => JoltShape::new_sphere(radius),
        }
        .map_err(|error| EngineError::new(format!("could not create body shape: {error:?}")))?;

        let settings = match description.motion {
            MotionType::Static => BodySettings::new_static(),
            MotionType::Dynamic => BodySettings::new_dynamic(),
        }
        .object_layer(match description.collision_layer {
            CollisionLayer::Static => ObjectLayer::NON_MOVING,
            CollisionLayer::Moving => ObjectLayer::MOVING,
        })
        .position(description.transform.position.to_jolt_position())
        .rotation(description.transform.rotation.to_jolt())
        .linear_velocity(description.linear_velocity.to_jolt())
        .user_data(handle.value());

        let jolt_id = self.jolt.create_body(&shape, &settings).map_err(|error| {
            EngineError::new(format!("could not create physics body: {error:?}"))
        })?;
        self.bodies.insert(handle, jolt_id);
        self.next_handle = next_handle;
        Ok(handle)
    }

    /// Removes and destroys a body. Returns an error if the handle is unknown.
    pub fn destroy_body(&mut self, handle: BodyHandle) -> EngineResult<()> {
        let jolt_id = self
            .bodies
            .get(&handle)
            .copied()
            .ok_or_else(|| unknown_handle(handle))?;
        self.jolt.remove_body(jolt_id).map_err(|error| {
            EngineError::new(format!(
                "could not destroy physics body {}: {error:?}",
                handle.0
            ))
        })?;
        self.bodies.remove(&handle);
        Ok(())
    }

    /// Advances the simulation by one explicit timestep in seconds.
    pub fn step(&mut self, delta_seconds: f32) -> EngineResult<()> {
        if !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return Err(EngineError::new(format!(
                "physics timestep must be finite and positive (received {delta_seconds})"
            )));
        }
        let report = self
            .jolt
            .step(delta_seconds)
            .map_err(|error| EngineError::new(format!("Jolt step failed: {error:?}")))?;
        if !report.is_complete() {
            return Err(EngineError::new(
                "Jolt step completed with dropped work; increase world capacity",
            ));
        }
        Ok(())
    }

    /// Reads a body's shape-origin transform.
    pub fn transform(&self, handle: BodyHandle) -> EngineResult<Transform> {
        let jolt_id = self
            .bodies
            .get(&handle)
            .copied()
            .ok_or_else(|| unknown_handle(handle))?;
        let body = self.jolt.body(jolt_id).map_err(|error| {
            EngineError::new(format!(
                "could not read physics body {}: {error:?}",
                handle.0
            ))
        })?;
        Ok(Transform {
            position: Vec3::from_jolt_position(body.position()),
            rotation: Rotation::from_jolt(body.rotation()),
        })
    }
}

fn unknown_handle(handle: BodyHandle) -> EngineError {
    EngineError::new(format!("physics body handle {} does not exist", handle.0))
}

fn validate_description(description: BodyDescription) -> EngineResult<()> {
    if !description.transform.position.is_finite() {
        return Err(EngineError::new("physics body position must be finite"));
    }
    if !description.transform.rotation.is_valid() {
        return Err(EngineError::new(
            "physics body rotation must be a finite unit quaternion",
        ));
    }
    if !description.linear_velocity.is_finite() {
        return Err(EngineError::new("physics body velocity must be finite"));
    }
    match description.shape {
        ShapeDescription::Box { half_extents } => {
            if !half_extents.is_finite()
                || half_extents.x <= 0.0
                || half_extents.y <= 0.0
                || half_extents.z <= 0.0
            {
                return Err(EngineError::new(
                    "box half extents must be finite and positive on every axis",
                ));
            }
        }
        ShapeDescription::Sphere { radius } => {
            if !radius.is_finite() || radius <= 0.0 {
                return Err(EngineError::new(
                    "sphere radius must be finite and positive",
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{BodyDescription, PhysicsWorld, ShapeDescription, Vec3};

    const FIXED_STEP_SECONDS: f32 = 1.0 / 60.0;

    #[test]
    fn dynamic_sphere_falls_and_collides_with_static_ground() {
        let mut world = PhysicsWorld::new().expect("world should initialize");
        world
            .create_body(BodyDescription::new_static(
                ShapeDescription::Box {
                    half_extents: Vec3::new(10.0, 0.5, 10.0),
                },
                Vec3::new(0.0, -0.5, 0.0),
            ))
            .expect("ground should be created");
        let ball = world
            .create_body(BodyDescription::new_dynamic(
                ShapeDescription::Sphere { radius: 0.5 },
                Vec3::new(0.0, 3.0, 0.0),
            ))
            .expect("dynamic sphere should be created");

        for _ in 0..180 {
            world
                .step(FIXED_STEP_SECONDS)
                .expect("fixed step should succeed");
        }

        let transform = world.transform(ball).expect("body should remain valid");
        assert!(
            transform.position.y < 0.8,
            "body should have fallen: {transform:?}"
        );
        assert!(
            transform.position.y > 0.35,
            "body should rest on ground: {transform:?}"
        );
    }

    #[test]
    fn timestep_and_body_descriptions_reject_invalid_values() {
        let mut world = PhysicsWorld::new().expect("world should initialize");
        assert!(world.step(0.0).is_err());
        assert!(world.step(f32::NAN).is_err());
        assert!(
            world
                .create_body(BodyDescription::new_dynamic(
                    ShapeDescription::Sphere { radius: 0.0 },
                    Vec3::ZERO,
                ))
                .is_err()
        );
    }

    #[test]
    fn destroyed_engine_handle_cannot_be_used_again() {
        let mut world = PhysicsWorld::new().expect("world should initialize");
        let body = world
            .create_body(BodyDescription::new_dynamic(
                ShapeDescription::Box {
                    half_extents: Vec3::new(0.5, 0.5, 0.5),
                },
                Vec3::new(1.0, 2.0, 3.0),
            ))
            .expect("body should be created");
        assert_eq!(
            world.transform(body).unwrap().position,
            Vec3::new(1.0, 2.0, 3.0)
        );
        assert_eq!(world.destroy_body(body), Ok(()));
        assert!(world.transform(body).is_err());
    }
}
