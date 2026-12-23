use crate::{descriptor, error};
use engine_conformance::{
    BodyBinding, BodyFixture, BodyHandle, BodyKind, BodyState, BodyTag, PhysicsProbe, ProbeResult,
    ProviderProbe, RayHit, RayQuery,
};
use engine_core::{
    HandlePool, Meters, ProviderCapability, ProviderCategory, ProviderDescriptor,
    ProviderErrorKind, Seconds, Vec3,
};
use std::collections::{BTreeSet, HashMap};

const ID: &str = "mock_physics";

#[derive(Default)]
pub struct MockPhysics {
    gravity: Option<Vec3>,
    pool: HandlePool<BodyTag>,
    bodies: HashMap<BodyHandle, BodyFixture>,
}

impl MockPhysics {
    fn active(&self) -> ProbeResult<Vec3> {
        self.gravity
            .ok_or_else(|| error(ID, ProviderErrorKind::Runtime, "physics is not initialized"))
    }

    fn valid_state(state: BodyState) -> bool {
        state.transform.translation.is_finite() && state.linear_velocity.is_finite()
    }

    fn valid_body(body: BodyFixture) -> bool {
        body.sphere_radius.0.is_finite()
            && body.sphere_radius.0 > 0.0
            && Self::valid_state(body.state)
    }

    fn invalid_handle() -> engine_core::ProviderError {
        error(ID, ProviderErrorKind::Resource, "invalid body handle")
    }
}

impl ProviderProbe for MockPhysics {
    fn descriptor(&self) -> ProviderDescriptor {
        descriptor(
            ID,
            ProviderCategory::Physics,
            &[
                ProviderCapability::RigidBodies,
                ProviderCapability::RayQueries,
                ProviderCapability::Snapshots,
            ],
        )
    }

    fn shutdown(&mut self) {
        self.bodies.clear();
        self.pool = HandlePool::new();
        self.gravity = None;
    }
}

impl PhysicsProbe for MockPhysics {
    fn initialize(&mut self, gravity: Vec3) -> ProbeResult<()> {
        if !gravity.is_finite() {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "gravity must be finite",
            ));
        }
        self.gravity = Some(gravity);
        Ok(())
    }

    fn create_body(&mut self, body: BodyFixture) -> ProbeResult<BodyHandle> {
        self.active()?;
        if !Self::valid_body(body) {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid sphere body",
            ));
        }
        if self
            .bodies
            .values()
            .any(|existing| existing.entity == body.entity)
        {
            return Err(error(
                ID,
                ProviderErrorKind::Resource,
                "entity already has a body",
            ));
        }
        let handle = self
            .pool
            .allocate()
            .map_err(|_| error(ID, ProviderErrorKind::Resource, "body capacity exceeded"))?;
        self.bodies.insert(handle, body);
        Ok(handle)
    }

    fn update_body(&mut self, handle: BodyHandle, state: BodyState) -> ProbeResult<()> {
        self.active()?;
        if !Self::valid_state(state) {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid body state",
            ));
        }
        self.bodies
            .get_mut(&handle)
            .ok_or_else(Self::invalid_handle)?
            .state = state;
        Ok(())
    }

    fn body_state(&self, handle: BodyHandle) -> ProbeResult<BodyState> {
        self.active()?;
        self.bodies
            .get(&handle)
            .map(|body| body.state)
            .ok_or_else(Self::invalid_handle)
    }

    fn destroy_body(&mut self, handle: BodyHandle) -> ProbeResult<()> {
        self.active()?;
        if !self.pool.release(handle) {
            return Err(Self::invalid_handle());
        }
        self.bodies.remove(&handle);
        Ok(())
    }

    fn step(&mut self, dt: Seconds, substeps: u32) -> ProbeResult<()> {
        let gravity = self.active()?;
        if !dt.0.is_finite() || dt.0 <= 0.0 || substeps == 0 {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid fixed step",
            ));
        }
        let step = dt.0 / substeps as f32;
        for _ in 0..substeps {
            for body in self
                .bodies
                .values_mut()
                .filter(|body| body.kind == BodyKind::Dynamic)
            {
                body.state.linear_velocity = body.state.linear_velocity + gravity * step;
                body.state.transform.translation =
                    body.state.transform.translation + body.state.linear_velocity * step;
            }
        }
        Ok(())
    }

    fn raycast(&self, query: RayQuery) -> ProbeResult<Option<RayHit>> {
        self.active()?;
        if !query.origin.is_finite()
            || !query.direction.is_finite()
            || !query.max_distance.0.is_finite()
            || query.max_distance.0 < 0.0
            || (query.direction.length() - 1.0).abs() > 1e-4
        {
            return Err(error(ID, ProviderErrorKind::InvalidInput, "invalid ray"));
        }
        let mut hits = Vec::new();
        for body in self.bodies.values() {
            let offset = query.origin - body.state.transform.translation;
            let b = offset.dot(query.direction);
            let c = offset.dot(offset) - body.sphere_radius.0 * body.sphere_radius.0;
            let discriminant = b * b - c;
            if discriminant < 0.0 {
                continue;
            }
            let root = discriminant.sqrt();
            let mut distance = -b - root;
            if distance < 0.0 {
                distance = -b + root;
            }
            if distance >= 0.0 && distance <= query.max_distance.0 {
                hits.push(RayHit {
                    entity: body.entity,
                    distance: Meters(distance),
                });
            }
        }
        hits.sort_by(|a, b| {
            a.distance
                .0
                .total_cmp(&b.distance.0)
                .then(a.entity.cmp(&b.entity))
        });
        Ok(hits.into_iter().next())
    }

    fn snapshot(&self) -> ProbeResult<Vec<BodyFixture>> {
        self.active()?;
        let mut bodies: Vec<_> = self.bodies.values().copied().collect();
        bodies.sort_by_key(|body| body.entity);
        Ok(bodies)
    }

    fn restore(&mut self, bodies: &[BodyFixture]) -> ProbeResult<Vec<BodyBinding>> {
        let gravity = self.active()?;
        let mut ids = BTreeSet::new();
        if bodies
            .iter()
            .any(|body| !Self::valid_body(*body) || !ids.insert(body.entity))
        {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid body snapshot",
            ));
        }
        let mut restored = Self::default();
        restored.initialize(gravity)?;
        let mut bindings = Vec::new();
        for &body in bodies {
            bindings.push(BodyBinding {
                entity: body.entity,
                handle: restored.create_body(body)?,
            });
        }
        bindings.sort_by_key(|binding| binding.entity);
        *self = restored;
        Ok(bindings)
    }
}
