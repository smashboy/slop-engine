use crate::{
    AudioProbe, BodyKind, Extent2D, FLOAT_TOLERANCE, Key, PhysicsProbe, PlatformEvent,
    PlatformProbe, ProbeResult, ProviderProbe, RayQuery, RendererProbe, VoiceSettings,
    audio_fixture, physics_fixture, render_fixture,
};
use engine_core::{
    AssetId, CONTRACT_VERSION, Meters, ProviderCapability, ProviderCategory, ProviderDescriptor,
    ProviderErrorKind, ProviderRegistry, Seconds, Vec3,
};
use serde::{Deserialize, Serialize};
use std::{fmt, fmt::Debug};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckFailure {
    pub step: String,
    pub expected: String,
    pub actual: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseReport {
    pub name: String,
    pub descriptor: ProviderDescriptor,
    pub failure: Option<CheckFailure>,
    pub skipped: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConformanceReport {
    pub cases: Vec<CaseReport>,
}

impl ConformanceReport {
    pub fn passed(&self) -> bool {
        !self.cases.is_empty() && self.cases.iter().all(|case| case.failure.is_none())
    }

    pub fn fully_exercised(&self) -> bool {
        self.passed() && self.cases.iter().all(|case| case.skipped.is_none())
    }

    pub fn assert_passed(&self) {
        assert!(self.passed(), "{self}");
    }
}

impl fmt::Display for ConformanceReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for case in &self.cases {
            write!(formatter, "{} [{}]", case.name, case.descriptor.id)?;
            if let Some(failure) = &case.failure {
                writeln!(
                    formatter,
                    " failed at {}. Expected {}, got {}",
                    failure.step, failure.expected, failure.actual
                )?;
            } else if let Some(reason) = &case.skipped {
                writeln!(formatter, " skipped. {reason}")?;
            } else {
                writeln!(formatter, " passed")?;
            }
        }
        Ok(())
    }
}

type Check = Result<(), CheckFailure>;

struct WorldHarness<P>(P);
impl<P: engine_world_api::WorldBackend> ProviderProbe for WorldHarness<P> {
    fn descriptor(&self) -> ProviderDescriptor {
        self.0.descriptor()
    }
    fn shutdown(&mut self) {
        self.0.clear();
    }
}

fn world_ok<T>(
    step: &str,
    result: Result<T, engine_world_api::WorldError>,
) -> Result<T, CheckFailure> {
    result.map_err(|error| failure(step, "success", error))
}

fn world_error<T: Debug>(
    step: &str,
    kind: engine_world_api::WorldErrorKind,
    result: Result<T, engine_world_api::WorldError>,
) -> Check {
    match result {
        Err(error) => equal(step, kind, error.kind),
        Ok(value) => Err(failure(step, kind, value)),
    }
}

/// Exercise the production world contract through a fresh provider for each case.
pub fn run_world_suite<P: engine_world_api::WorldBackend>(
    mut factory: impl FnMut() -> P,
) -> ConformanceReport {
    use engine_core::{AssetId, ComponentTypeId, EntityId, Transform, Vec3};
    use engine_world_api::*;
    use std::collections::BTreeMap;

    let mut wrapped = || WorldHarness(factory());
    let mut cases = Vec::new();
    cases.push(case(
        &mut wrapped,
        "world.hierarchy",
        ProviderCategory::World,
        &[ProviderCapability::WorldStorage],
        None,
        |provider| {
            let world = &mut provider.0;
            let a = EntityId::from_u128(10);
            let b = EntityId::from_u128(11);
            world_ok("spawn.root", world.spawn(a, None))?;
            world_ok("spawn.child", world.spawn(b, Some(a)))?;
            world_error(
                "spawn.duplicate",
                WorldErrorKind::DuplicateEntity,
                world.spawn(a, None),
            )?;
            world_error(
                "parent.cycle",
                WorldErrorKind::HierarchyCycle,
                world.set_parent(a, Some(b)),
            )?;
            world_error(
                "despawn.parent",
                WorldErrorKind::HasChildren,
                world.despawn(a),
            )?;
            world_ok(
                "transform.set",
                world.set_component(b, TRANSFORM, ComponentValue::Transform(Transform::IDENTITY)),
            )?;
            let mut count = 0;
            world.visit_transforms(&mut |id, _| {
                if id == b {
                    count += 1;
                }
            });
            equal("transform.visit", 1, count)?;
            world_ok(
                "transform.update",
                world.visit_transforms_mut(&mut |_, t| t.translation.x += 2.0),
            )?;
            let transform = world_ok("transform.get", world.component(b, TRANSFORM))?;
            let mut expected = Transform::IDENTITY;
            expected.translation.x = 2.0;
            equal(
                "transform.value",
                Some(ComponentValue::Transform(expected)),
                transform,
            )?;
            let renderable = Renderable {
                mesh: AssetId::from_u128(1),
                material: None,
            };
            let velocity = Velocity {
                linear: Vec3::new(1.0, 0.0, 0.0),
                angular: Vec3::ZERO,
            };
            world_ok(
                "renderable.set",
                world.set_component(b, RENDERABLE, ComponentValue::Renderable(renderable)),
            )?;
            world_ok(
                "velocity.set",
                world.set_component(b, VELOCITY, ComponentValue::Velocity(velocity)),
            )?;
            let mut draws = Vec::new();
            world.visit_renderables(&mut |id, _, mesh| draws.push((id, *mesh)));
            equal("renderable.visit", vec![(b, renderable)], draws)?;
            world_ok(
                "velocity.visit",
                world.visit_transforms_with_velocity(&mut |_, transform, velocity| {
                    transform.translation = transform.translation + velocity.linear;
                }),
            )?;
            expected.translation.x = 3.0;
            equal(
                "velocity.transform",
                Some(ComponentValue::Transform(expected)),
                world_ok("velocity.get", world.component(b, TRANSFORM))?,
            )?;
            world_ok("parent.detach", world.set_parent(b, None))?;
            world_ok("despawn.root", world.despawn(a))?;
            equal("entities.remaining", vec![b], world.entities())
        },
    ));
    cases.push(case(
        &mut wrapped,
        "world.dynamic_schema",
        ProviderCategory::World,
        &[ProviderCapability::WorldStorage],
        None,
        |provider| {
            let world = &mut provider.0;
            let entity = EntityId::from_u128(20);
            let id = ComponentTypeId::from_u128(100);
            let transient = ComponentTypeId::from_u128(101);
            let schema = ComponentSchema {
                id,
                name: "Health".into(),
                version: 1,
                storage: ComponentStorage::Dynamic,
                persistence: Persistence::Persistent,
                fields: BTreeMap::from([(
                    "value".into(),
                    FieldSchema {
                        kind: FieldKind::Integer,
                        required: true,
                        default: Some(serde_json::json!(100)),
                    },
                )]),
            };
            world_ok("schema.register", world.register_schema(schema.clone()))?;
            let mut temporary = schema.clone();
            temporary.id = transient;
            temporary.name = "Selection".into();
            temporary.persistence = Persistence::Transient;
            world_ok("schema.transient", world.register_schema(temporary))?;
            world_ok("spawn", world.spawn(entity, None))?;
            world_ok(
                "component.default",
                world.set_component(entity, id, ComponentValue::Dynamic(serde_json::json!({}))),
            )?;
            world_error(
                "component.invalid",
                WorldErrorKind::InvalidComponent,
                world.set_component(
                    entity,
                    id,
                    ComponentValue::Dynamic(serde_json::json!({"value": "bad"})),
                ),
            )?;
            world_ok(
                "component.transient",
                world.set_component(
                    entity,
                    transient,
                    ComponentValue::Dynamic(serde_json::json!({})),
                ),
            )?;
            equal(
                "component.normalized",
                Some(ComponentValue::Dynamic(serde_json::json!({"value": 100}))),
                world_ok("component.get", world.component(entity, id))?,
            )?;
            let snapshot = world_ok("snapshot", world.snapshot())?;
            equal("snapshot.schemas", vec![schema], snapshot.schemas)?;
            equal(
                "snapshot.transient",
                false,
                snapshot.entities[0].components.contains_key(&transient),
            )
        },
    ));
    cases.push(case(
        &mut wrapped,
        "world.replace",
        ProviderCategory::World,
        &[ProviderCapability::WorldStorage],
        None,
        |provider| {
            let world = &mut provider.0;
            let a = EntityId::from_u128(30);
            let b = EntityId::from_u128(31);
            world_ok("spawn.root", world.spawn(a, None))?;
            world_ok("spawn.child", world.spawn(b, Some(a)))?;
            world_ok("name", world.set_name(b, Some("child".into())))?;
            world_ok(
                "transform",
                world.set_component(b, TRANSFORM, ComponentValue::Transform(Transform::IDENTITY)),
            )?;
            let snapshot = world_ok("snapshot", world.snapshot())?;
            let mut invalid = snapshot.clone();
            invalid.entities[0].info.parent = Some(b);
            world_error(
                "replace.invalid",
                WorldErrorKind::InvalidSnapshot,
                world.replace(&invalid),
            )?;
            equal(
                "replace.atomic",
                snapshot.clone(),
                world_ok("snapshot.unchanged", world.snapshot())?,
            )?;
            world.clear();
            world_ok("replace", world.replace(&snapshot))?;
            equal(
                "replace.roundtrip",
                snapshot,
                world_ok("snapshot.restored", world.snapshot())?,
            )
        },
    ));
    ConformanceReport { cases }
}

fn failure(step: &str, expected: impl Debug, actual: impl Debug) -> CheckFailure {
    CheckFailure {
        step: step.into(),
        expected: format!("{expected:?}"),
        actual: format!("{actual:?}"),
    }
}

fn equal<T: Debug + PartialEq>(step: &str, expected: T, actual: T) -> Check {
    if expected == actual {
        Ok(())
    } else {
        Err(failure(step, expected, actual))
    }
}

fn near(step: &str, expected: f32, actual: f32) -> Check {
    if FLOAT_TOLERANCE.matches(expected, actual) {
        Ok(())
    } else {
        Err(failure(step, expected, actual))
    }
}

fn vector(step: &str, expected: Vec3, actual: Vec3) -> Check {
    near(&format!("{step}.x"), expected.x, actual.x)?;
    near(&format!("{step}.y"), expected.y, actual.y)?;
    near(&format!("{step}.z"), expected.z, actual.z)
}

fn ok<T>(step: &str, result: ProbeResult<T>) -> Result<T, CheckFailure> {
    result.map_err(|error| failure(step, "success", error))
}

fn error<T: Debug>(step: &str, kind: ProviderErrorKind, result: ProbeResult<T>) -> Check {
    match result {
        Err(error) => equal(step, kind, error.kind),
        Ok(value) => Err(failure(step, kind, value)),
    }
}

fn case<P: ProviderProbe>(
    factory: &mut impl FnMut() -> P,
    name: &str,
    category: ProviderCategory,
    required: &[ProviderCapability],
    optional: Option<ProviderCapability>,
    check: impl FnOnce(&mut P) -> Check,
) -> CaseReport {
    let mut provider = factory();
    let descriptor = provider.descriptor();
    let mut report = CaseReport {
        name: name.into(),
        descriptor: descriptor.clone(),
        failure: None,
        skipped: None,
    };
    let validate = || -> Check {
        equal("descriptor.category", category, descriptor.category)?;
        equal(
            "descriptor.contract_version",
            true,
            descriptor.contract_versions.contains(CONTRACT_VERSION),
        )?;
        let mut registry = ProviderRegistry::new();
        registry
            .register(descriptor.clone(), ())
            .map_err(|err| failure("descriptor.registration", "valid descriptor", err))?;
        for &capability in required {
            equal(
                &format!("descriptor.{}", capability.as_str()),
                true,
                descriptor.capabilities.supports(capability),
            )?;
        }
        Ok(())
    };
    match validate() {
        Err(error) => report.failure = Some(error),
        Ok(()) => {
            if let Some(capability) = optional.filter(|cap| !descriptor.capabilities.supports(*cap))
            {
                report.skipped = Some(format!(
                    "Capability {} is not declared",
                    capability.as_str()
                ));
            } else if let Err(error) = check(&mut provider) {
                report.failure = Some(error);
            }
        }
    }
    provider.shutdown();
    report
}

pub fn run_renderer_suite<P: RendererProbe>(mut factory: impl FnMut() -> P) -> ConformanceReport {
    let mut cases = Vec::new();
    cases.push(case(
        &mut factory,
        "renderer.lifecycle",
        ProviderCategory::Renderer,
        &[ProviderCapability::MeshRendering],
        None,
        |provider| {
            let (mesh, mut scene) = render_fixture();
            ok(
                "initialize",
                provider.initialize(Extent2D {
                    width: 640,
                    height: 480,
                }),
            )?;
            let handle = ok("upload_mesh", provider.upload_mesh(&mesh))?;
            ok(
                "resize",
                provider.resize(Extent2D {
                    width: 800,
                    height: 600,
                }),
            )?;
            let frame = ok("render", provider.render(&scene))?;
            equal("render.visible_instances", 2, frame.visible_instances)?;
            equal("render.triangles", 4, frame.triangles)?;
            scene.items.pop();
            let frame = ok("render.updated", provider.render(&scene))?;
            equal(
                "render.updated.visible_instances",
                1,
                frame.visible_instances,
            )?;
            equal("render.updated.triangles", 2, frame.triangles)?;
            ok("destroy_mesh", provider.destroy_mesh(handle))?;
            error(
                "render.destroyed_mesh",
                ProviderErrorKind::Resource,
                provider.render(&scene),
            )?;
            error(
                "destroy_mesh.stale",
                ProviderErrorKind::Resource,
                provider.destroy_mesh(handle),
            )?;
            provider.shutdown();
            provider.shutdown();
            error(
                "render.after_shutdown",
                ProviderErrorKind::Runtime,
                provider.render(&scene),
            )
        },
    ));
    cases.push(case(
        &mut factory,
        "renderer.errors",
        ProviderCategory::Renderer,
        &[ProviderCapability::MeshRendering],
        None,
        |provider| {
            let (mesh, scene) = render_fixture();
            error(
                "render.before_initialize",
                ProviderErrorKind::Runtime,
                provider.render(&scene),
            )?;
            ok(
                "initialize",
                provider.initialize(Extent2D {
                    width: 640,
                    height: 480,
                }),
            )?;
            let mut invalid = mesh.clone();
            invalid.indices = vec![0, 1, u32::MAX];
            error(
                "upload.invalid_indices",
                ProviderErrorKind::InvalidInput,
                provider.upload_mesh(&invalid),
            )?;
            let handle = ok("upload.after_error", provider.upload_mesh(&mesh))?;
            provider.shutdown();
            ok(
                "reinitialize",
                provider.initialize(Extent2D {
                    width: 640,
                    height: 480,
                }),
            )?;
            error(
                "destroy.after_restart",
                ProviderErrorKind::Resource,
                provider.destroy_mesh(handle),
            )?;
            error(
                "render.after_restart",
                ProviderErrorKind::Resource,
                provider.render(&scene),
            )
        },
    ));
    ConformanceReport { cases }
}

pub fn run_physics_suite<P: PhysicsProbe>(mut factory: impl FnMut() -> P) -> ConformanceReport {
    let mut cases = Vec::new();
    cases.push(case(
        &mut factory,
        "physics.lifecycle",
        ProviderCategory::Physics,
        &[ProviderCapability::RigidBodies],
        None,
        |provider| {
            let body = physics_fixture();
            ok("initialize", provider.initialize(Vec3::ZERO))?;
            let handle = ok("create_body", provider.create_body(body))?;
            ok("step", provider.step(Seconds(0.5), 2))?;
            let state = ok("body_state", provider.body_state(handle))?;
            vector(
                "body.position",
                Vec3::new(0.5, 0.0, -5.0),
                state.transform.translation,
            )?;
            vector(
                "body.velocity",
                body.state.linear_velocity,
                state.linear_velocity,
            )?;
            let mut updated = state;
            updated.transform.translation = Vec3::new(2.0, 0.0, -5.0);
            ok("update_body", provider.update_body(handle, updated))?;
            let state = ok("body_state.updated", provider.body_state(handle))?;
            vector(
                "body.updated.position",
                updated.transform.translation,
                state.transform.translation,
            )?;
            ok("destroy_body", provider.destroy_body(handle))?;
            error(
                "body_state.stale",
                ProviderErrorKind::Resource,
                provider.body_state(handle),
            )?;
            error(
                "destroy_body.stale",
                ProviderErrorKind::Resource,
                provider.destroy_body(handle),
            )?;
            provider.shutdown();
            error(
                "step.after_shutdown",
                ProviderErrorKind::Runtime,
                provider.step(Seconds(0.1), 1),
            )
        },
    ));
    cases.push(case(
        &mut factory,
        "physics.errors",
        ProviderCategory::Physics,
        &[ProviderCapability::RigidBodies],
        None,
        |provider| {
            error(
                "step.before_initialize",
                ProviderErrorKind::Runtime,
                provider.step(Seconds(0.1), 1),
            )?;
            ok("initialize", provider.initialize(Vec3::ZERO))?;
            let body = physics_fixture();
            let mut invalid = body;
            invalid.sphere_radius = Meters(-1.0);
            error(
                "create.invalid_radius",
                ProviderErrorKind::InvalidInput,
                provider.create_body(invalid),
            )?;
            let handle = ok("create.after_error", provider.create_body(body))?;
            error(
                "step.invalid_dt",
                ProviderErrorKind::InvalidInput,
                provider.step(Seconds(-1.0), 1),
            )?;
            error(
                "step.zero_substeps",
                ProviderErrorKind::InvalidInput,
                provider.step(Seconds(0.1), 0),
            )?;
            let state = ok("state.after_error", provider.body_state(handle))?;
            vector(
                "state.unchanged",
                body.state.transform.translation,
                state.transform.translation,
            )?;
            provider.shutdown();
            ok("reinitialize", provider.initialize(Vec3::ZERO))?;
            error(
                "state.after_restart",
                ProviderErrorKind::Resource,
                provider.body_state(handle),
            )
        },
    ));
    cases.push(case(
        &mut factory,
        "physics.raycast",
        ProviderCategory::Physics,
        &[ProviderCapability::RigidBodies],
        Some(ProviderCapability::RayQueries),
        |provider| {
            ok("initialize", provider.initialize(Vec3::ZERO))?;
            let body = physics_fixture();
            let handle = ok("create_body", provider.create_body(body))?;
            let query = RayQuery {
                origin: Vec3::ZERO,
                direction: Vec3::new(0.0, 0.0, -1.0),
                max_distance: Meters(10.0),
            };
            let hit = ok("raycast", provider.raycast(query))?
                .ok_or_else(|| failure("raycast.hit", "hit", "none"))?;
            equal("raycast.entity", body.entity, hit.entity)?;
            near("raycast.distance", 4.0, hit.distance.0)?;
            ok("destroy_body", provider.destroy_body(handle))?;
            equal(
                "raycast.after_destroy",
                None,
                ok("raycast.empty", provider.raycast(query))?,
            )
        },
    ));
    cases.push(case(
        &mut factory,
        "physics.snapshot",
        ProviderCategory::Physics,
        &[ProviderCapability::RigidBodies],
        Some(ProviderCapability::Snapshots),
        |provider| {
            ok("initialize", provider.initialize(Vec3::ZERO))?;
            let body = physics_fixture();
            let handle = ok("create_body", provider.create_body(body))?;
            ok("step", provider.step(Seconds(0.5), 1))?;
            let snapshot = ok("snapshot", provider.snapshot())?;
            equal("snapshot.count", 1, snapshot.len())?;
            equal("snapshot.entity", body.entity, snapshot[0].entity)?;
            equal("snapshot.kind", BodyKind::Dynamic, snapshot[0].kind)?;
            ok("destroy_body", provider.destroy_body(handle))?;
            let bindings = ok("restore", provider.restore(&snapshot))?;
            equal("restore.count", 1, bindings.len())?;
            equal("restore.entity", body.entity, bindings[0].entity)?;
            let state = ok("restore.state", provider.body_state(bindings[0].handle))?;
            vector(
                "restore.position",
                Vec3::new(0.5, 0.0, -5.0),
                state.transform.translation,
            )?;
            vector(
                "restore.velocity",
                body.state.linear_velocity,
                state.linear_velocity,
            )
        },
    ));
    ConformanceReport { cases }
}

pub fn run_audio_suite<P: AudioProbe>(mut factory: impl FnMut() -> P) -> ConformanceReport {
    let mut cases = Vec::new();
    cases.push(case(
        &mut factory,
        "audio.lifecycle",
        ProviderCategory::Audio,
        &[],
        None,
        |provider| {
            let sound = audio_fixture();
            let settings = VoiceSettings {
                gain: 1.0,
                pitch: 1.0,
                position: None,
                looping: true,
            };
            ok("initialize", provider.initialize())?;
            ok("load_sound", provider.load_sound(&sound))?;
            let voice = ok("play", provider.play(sound.asset, settings))?;
            let mut updated = settings;
            updated.gain = 0.5;
            updated.pitch = 1.25;
            ok("set_voice", provider.set_voice(voice, updated))?;
            ok("pause", provider.set_paused(voice, true))?;
            let state = ok("voice_state", provider.voice_state(voice))?;
            equal("voice.asset", sound.asset, state.asset)?;
            near("voice.gain", updated.gain, state.settings.gain)?;
            near("voice.pitch", updated.pitch, state.settings.pitch)?;
            equal("voice.paused", true, state.paused)?;
            ok("resume", provider.set_paused(voice, false))?;
            equal(
                "voice.resumed",
                false,
                ok("voice_state.resumed", provider.voice_state(voice))?.paused,
            )?;
            ok("stop", provider.stop(voice))?;
            error(
                "voice_state.stale",
                ProviderErrorKind::Resource,
                provider.voice_state(voice),
            )?;
            ok("unload_sound", provider.unload_sound(sound.asset))
        },
    ));
    cases.push(case(
        &mut factory,
        "audio.errors",
        ProviderCategory::Audio,
        &[],
        None,
        |provider| {
            let sound = audio_fixture();
            let settings = VoiceSettings {
                gain: 1.0,
                pitch: 1.0,
                position: None,
                looping: true,
            };
            error(
                "load.before_initialize",
                ProviderErrorKind::Runtime,
                provider.load_sound(&sound),
            )?;
            ok("initialize", provider.initialize())?;
            let mut invalid = sound.clone();
            invalid.samples.clear();
            error(
                "load.invalid",
                ProviderErrorKind::InvalidInput,
                provider.load_sound(&invalid),
            )?;
            error(
                "play.missing_asset",
                ProviderErrorKind::Resource,
                provider.play(AssetId::from_u128(999), settings),
            )?;
            ok("load.after_error", provider.load_sound(&sound))?;
            let voice = ok("play", provider.play(sound.asset, settings))?;
            error(
                "set_voice.invalid_gain",
                ProviderErrorKind::InvalidInput,
                provider.set_voice(
                    voice,
                    VoiceSettings {
                        gain: -1.0,
                        ..settings
                    },
                ),
            )?;
            provider.shutdown();
            provider.shutdown();
            ok("reinitialize", provider.initialize())?;
            error(
                "voice.after_restart",
                ProviderErrorKind::Resource,
                provider.voice_state(voice),
            )
        },
    ));
    cases.push(case(
        &mut factory,
        "audio.spatial",
        ProviderCategory::Audio,
        &[],
        Some(ProviderCapability::SpatialPlayback),
        |provider| {
            let sound = audio_fixture();
            ok("initialize", provider.initialize())?;
            ok("load_sound", provider.load_sound(&sound))?;
            let settings = VoiceSettings {
                gain: 1.0,
                pitch: 1.0,
                position: Some(Vec3::new(1.0, 2.0, 3.0)),
                looping: true,
            };
            let voice = ok("play", provider.play(sound.asset, settings))?;
            let state = ok("voice_state", provider.voice_state(voice))?;
            equal("voice.position", settings.position, state.settings.position)
        },
    ));
    ConformanceReport { cases }
}

pub fn run_platform_suite<P: PlatformProbe>(mut factory: impl FnMut() -> P) -> ConformanceReport {
    let mut cases = Vec::new();
    cases.push(case(
        &mut factory,
        "platform.lifecycle",
        ProviderCategory::Platform,
        &[],
        None,
        |provider| {
            ok(
                "open",
                provider.open(Extent2D {
                    width: 640,
                    height: 480,
                }),
            )?;
            ok(
                "queue.key_down",
                provider.queue_event(PlatformEvent::KeyDown(Key::W)),
            )?;
            ok(
                "queue.resize",
                provider.queue_event(PlatformEvent::Resized(Extent2D {
                    width: 800,
                    height: 600,
                })),
            )?;
            ok("advance_clock", provider.advance_clock(Seconds(0.25)))?;
            let frame = ok("poll", provider.poll())?;
            equal(
                "poll.size",
                Extent2D {
                    width: 800,
                    height: 600,
                },
                frame.size,
            )?;
            near("poll.elapsed", 0.25, frame.elapsed.0)?;
            equal("poll.key_down", true, frame.keys_down.contains(&Key::W))?;
            equal(
                "poll.key_pressed",
                true,
                frame.keys_pressed.contains(&Key::W),
            )?;
            let frame = ok("poll.next", provider.poll())?;
            near("poll.next.elapsed", 0.0, frame.elapsed.0)?;
            equal("poll.next.held", true, frame.keys_down.contains(&Key::W))?;
            equal(
                "poll.next.pressed_cleared",
                true,
                frame.keys_pressed.is_empty(),
            )?;
            equal("present.first", 1, ok("present", provider.present())?)?;
            ok(
                "queue.key_up",
                provider.queue_event(PlatformEvent::KeyUp(Key::W)),
            )?;
            ok(
                "queue.close",
                provider.queue_event(PlatformEvent::CloseRequested),
            )?;
            let frame = ok("poll.close", provider.poll())?;
            equal("poll.released", true, frame.keys_released.contains(&Key::W))?;
            equal("poll.close_requested", true, frame.close_requested)?;
            provider.shutdown();
            provider.shutdown();
            error(
                "poll.after_shutdown",
                ProviderErrorKind::Runtime,
                provider.poll(),
            )
        },
    ));
    cases.push(case(
        &mut factory,
        "platform.errors",
        ProviderCategory::Platform,
        &[],
        None,
        |provider| {
            error(
                "poll.before_open",
                ProviderErrorKind::Runtime,
                provider.poll(),
            )?;
            error(
                "open.invalid_size",
                ProviderErrorKind::InvalidInput,
                provider.open(Extent2D {
                    width: 0,
                    height: 480,
                }),
            )?;
            ok(
                "open.after_error",
                provider.open(Extent2D {
                    width: 640,
                    height: 480,
                }),
            )?;
            error(
                "clock.negative",
                ProviderErrorKind::InvalidInput,
                provider.advance_clock(Seconds(-1.0)),
            )?;
            let frame = ok("poll.after_error", provider.poll())?;
            near("clock.unchanged", 0.0, frame.elapsed.0)
        },
    ));
    ConformanceReport { cases }
}
