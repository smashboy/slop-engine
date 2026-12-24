//! Standalone Bevy ECS integration and the engine's initial schedule convention.
//!
//! [`EngineSchedules`] provides three explicit phases: startup runs once after
//! world setup, fixed update runs once per simulation tick, and frame update
//! runs once per rendered frame. The host runtime owns the clock and decides
//! when to run fixed updates; this crate does not implement a main loop.
//!
//! Components belong to the subsystem that owns their meaning. This crate owns
//! only ECS mechanics and foundational runtime data such as [`Transform`].
//! Renderer and physics backend types must not be stored in foundational
//! components. ECS [`Entity`] values are transient allocation handles and must
//! never be persisted as domain identity; durable records use stable IDs owned
//! by their domain subsystem (see ADR-003 for NPC records).

pub use bevy_ecs::{
    component::Component,
    entity::Entity,
    schedule::{IntoScheduleConfigs, Schedule},
    world::World,
};

/// Three distinct schedules that the runtime invokes at the corresponding
/// lifecycle points. Systems are added with Bevy ECS's `Schedule::add_systems`.
#[derive(Default)]
pub struct EngineSchedules {
    /// Runs once after the runtime has created its initial world/resources.
    pub startup: Schedule,
    /// Runs at the runtime's fixed simulation cadence.
    pub fixed_update: Schedule,
    /// Runs once per frame, after zero or more fixed updates.
    pub frame_update: Schedule,
}

impl EngineSchedules {
    /// Run the startup phase. The host is responsible for calling this once.
    pub fn run_startup(&mut self, world: &mut World) {
        self.startup.run(world);
    }

    /// Run one fixed simulation tick.
    pub fn run_fixed_update(&mut self, world: &mut World) {
        self.fixed_update.run(world);
    }

    /// Run one rendered-frame update.
    pub fn run_frame_update(&mut self, world: &mut World) {
        self.frame_update.run(world);
    }
}

/// Small engine-owned three-dimensional vector used by foundational components.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// X coordinate.
    pub x: f32,
    /// Y coordinate.
    pub y: f32,
    /// Z coordinate.
    pub z: f32,
}

impl Vec3 {
    /// Construct a vector from its three coordinates.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// Runtime spatial state, expressed in engine-owned coordinates.
///
/// Rotation uses Euler angles in radians. This component contains no renderer
/// or physics backend representation and is not itself a persistent record.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// World-space position.
    pub translation: Vec3,
    /// Euler rotation in radians, in X/Y/Z order.
    pub rotation: Vec3,
    /// Per-axis scale.
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: Vec3::default(),
            rotation: Vec3::default(),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Component, EngineSchedules, Transform, Vec3, World};
    use bevy_ecs::resource::Resource;

    #[derive(Component)]
    struct VerticalSpeed(f32);

    #[derive(Resource, Default)]
    struct FrameCount(u32);

    fn move_entities(mut query: bevy_ecs::prelude::Query<(&mut Transform, &VerticalSpeed)>) {
        for (mut transform, speed) in &mut query {
            transform.translation.y += speed.0;
        }
    }

    fn count_frame(mut frame_count: bevy_ecs::prelude::ResMut<FrameCount>) {
        frame_count.0 += 1;
    }

    #[test]
    fn entities_are_queryable_and_schedules_run_systems() {
        let mut world = World::new();
        world.insert_resource(FrameCount::default());
        let entity = world.spawn((Transform::default(), VerticalSpeed(2.5))).id();
        let mut schedules = EngineSchedules::default();
        schedules.fixed_update.add_systems(move_entities);
        schedules.frame_update.add_systems(count_frame);

        schedules.run_fixed_update(&mut world);
        schedules.run_frame_update(&mut world);

        let transform = world
            .get::<Transform>(entity)
            .expect("entity has transform");
        assert_eq!(transform.translation, Vec3::new(0.0, 2.5, 0.0));
        assert_eq!(world.resource::<FrameCount>().0, 1);
    }

    #[test]
    fn startup_schedule_can_create_runtime_entities() {
        let mut world = World::new();
        let mut schedules = EngineSchedules::default();
        schedules
            .startup
            .add_systems(|mut commands: bevy_ecs::prelude::Commands| {
                commands.spawn(Transform::default());
            });

        schedules.run_startup(&mut world);

        assert_eq!(world.query::<&Transform>().iter(&world).count(), 1);
    }
}
