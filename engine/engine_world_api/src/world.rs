use crate::{
    ComponentSchema, ComponentStorage, ComponentValue, Persistence, Renderable, SchemaRegistry,
    Velocity, WorldError, WorldErrorKind,
};
use engine_core::{ComponentTypeId, EntityId, ProviderDescriptor, Transform};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityInfo {
    pub id: EntityId,
    pub parent: Option<EntityId>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityRecord {
    pub info: EntityInfo,
    pub components: BTreeMap<ComponentTypeId, ComponentValue>,
}

/// Provider-neutral persistent data. Native ECS handles never appear here.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub schemas: Vec<ComponentSchema>,
    pub entities: Vec<EntityRecord>,
}

impl WorldSnapshot {
    pub fn validate(&self) -> Result<(), WorldError> {
        use WorldErrorKind::InvalidSnapshot;
        let invalid = |message| WorldError::new(InvalidSnapshot, message);
        let mut registry = SchemaRegistry::default();
        let mut schema_ids = BTreeSet::new();
        for schema in &self.schemas {
            if schema.storage != ComponentStorage::Dynamic
                || schema.persistence != Persistence::Persistent
                || !schema_ids.insert(schema.id)
            {
                return Err(invalid(
                    "snapshot contains a duplicate or nonpersistent schema",
                ));
            }
            registry.register(schema.clone())?;
        }
        let mut entities = BTreeMap::new();
        for record in &self.entities {
            if entities
                .insert(record.info.id, record.info.parent)
                .is_some()
            {
                return Err(invalid("snapshot contains duplicate entity IDs"));
            }
            for (&id, value) in &record.components {
                let schema = registry.get(id).ok_or_else(|| {
                    WorldError::new(WorldErrorKind::UnknownSchema, id.to_string())
                })?;
                if schema.persistence != Persistence::Persistent {
                    return Err(invalid("snapshot contains a transient component"));
                }
                registry.normalize(id, value.clone())?;
            }
        }
        let mut children: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
        let mut roots = VecDeque::new();
        for (&id, &parent) in &entities {
            match parent {
                Some(parent) if !entities.contains_key(&parent) => {
                    return Err(invalid("snapshot contains a missing parent"));
                }
                Some(parent) => children.entry(parent).or_default().push(id),
                None => roots.push_back(id),
            }
        }
        let mut visited = 0;
        while let Some(id) = roots.pop_front() {
            visited += 1;
            if let Some(children) = children.get(&id) {
                roots.extend(children);
            }
        }
        if visited != entities.len() {
            return Err(invalid("snapshot contains a hierarchy cycle"));
        }
        Ok(())
    }
}

/// Stable IDs and engine-owned values are the only public world identifiers.
pub trait WorldBackend {
    fn descriptor(&self) -> ProviderDescriptor;
    fn clear(&mut self);
    fn register_schema(&mut self, schema: ComponentSchema) -> Result<(), WorldError>;
    fn schema(&self, id: ComponentTypeId) -> Option<ComponentSchema>;
    fn schemas(&self) -> Vec<ComponentSchema>;
    fn spawn(&mut self, id: EntityId, parent: Option<EntityId>) -> Result<(), WorldError>;
    /// Children must be detached or removed before their parent is removed.
    fn despawn(&mut self, id: EntityId) -> Result<(), WorldError>;
    fn entity_info(&self, id: EntityId) -> Result<EntityInfo, WorldError>;
    /// Return stable IDs in ascending order.
    fn entities(&self) -> Vec<EntityId>;
    fn set_name(&mut self, id: EntityId, name: Option<String>) -> Result<(), WorldError>;
    fn set_parent(&mut self, id: EntityId, parent: Option<EntityId>) -> Result<(), WorldError>;
    fn set_component(
        &mut self,
        entity: EntityId,
        id: ComponentTypeId,
        value: ComponentValue,
    ) -> Result<(), WorldError>;
    fn component(
        &self,
        entity: EntityId,
        id: ComponentTypeId,
    ) -> Result<Option<ComponentValue>, WorldError>;
    fn remove_component(
        &mut self,
        entity: EntityId,
        id: ComponentTypeId,
    ) -> Result<bool, WorldError>;
    fn component_types(&self, entity: EntityId) -> Result<Vec<ComponentTypeId>, WorldError>;

    fn entities_with(&self, components: &[ComponentTypeId]) -> Result<Vec<EntityId>, WorldError> {
        for id in components {
            if self.schema(*id).is_none() {
                return Err(WorldError::new(
                    WorldErrorKind::UnknownSchema,
                    id.to_string(),
                ));
            }
        }
        let mut result = Vec::new();
        for entity in self.entities() {
            let types = self.component_types(entity)?;
            if components.iter().all(|id| types.contains(id)) {
                result.push(entity);
            }
        }
        Ok(result)
    }

    /// A typed hot path. Iteration order is unspecified.
    fn visit_transforms(&self, visitor: &mut dyn FnMut(EntityId, &Transform));
    /// Visit entities with both a transform and a renderable.
    fn visit_renderables(&self, visitor: &mut dyn FnMut(EntityId, &Transform, &Renderable));
    /// Each change is validated before storage. Earlier changes remain if a later one fails.
    fn visit_transforms_mut(
        &mut self,
        visitor: &mut dyn FnMut(EntityId, &mut Transform),
    ) -> Result<(), WorldError>;
    /// Visit moving entities with the same per-change validation as transform updates.
    fn visit_transforms_with_velocity(
        &mut self,
        visitor: &mut dyn FnMut(EntityId, &mut Transform, &Velocity),
    ) -> Result<(), WorldError>;

    fn snapshot(&self) -> Result<WorldSnapshot, WorldError> {
        capture_world(self)
    }
    /// Validate and replace the entire world atomically, including its schemas.
    fn replace(&mut self, snapshot: &WorldSnapshot) -> Result<(), WorldError>;
}

pub fn capture_world<W: WorldBackend + ?Sized>(world: &W) -> Result<WorldSnapshot, WorldError> {
    let mut schemas: Vec<_> = world
        .schemas()
        .into_iter()
        .filter(|s| {
            s.storage == ComponentStorage::Dynamic && s.persistence == Persistence::Persistent
        })
        .collect();
    schemas.sort_by_key(|schema| schema.id);
    let mut entities = Vec::new();
    for id in world.entities() {
        let info = world.entity_info(id)?;
        let mut components = BTreeMap::new();
        for component in world.component_types(id)? {
            let schema = world.schema(component).ok_or_else(|| {
                WorldError::new(WorldErrorKind::UnknownSchema, component.to_string())
            })?;
            if schema.persistence == Persistence::Persistent {
                if let Some(value) = world.component(id, component)? {
                    components.insert(component, value);
                }
            }
        }
        entities.push(EntityRecord { info, components });
    }
    entities.sort_by_key(|record| record.info.id);
    let snapshot = WorldSnapshot { schemas, entities };
    snapshot.validate()?;
    Ok(snapshot)
}

/// Populate a fresh staging world. Providers can swap it into place on success.
pub fn populate_world<W: WorldBackend + ?Sized>(
    world: &mut W,
    snapshot: &WorldSnapshot,
) -> Result<(), WorldError> {
    snapshot.validate()?;
    if !world.entities().is_empty() {
        return Err(WorldError::new(
            WorldErrorKind::InvalidSnapshot,
            "destination must be empty",
        ));
    }
    for schema in &snapshot.schemas {
        world.register_schema(schema.clone())?;
    }
    let mut children: BTreeMap<Option<EntityId>, Vec<&EntityRecord>> = BTreeMap::new();
    for record in &snapshot.entities {
        children.entry(record.info.parent).or_default().push(record);
    }
    let mut queue: VecDeque<_> = children.remove(&None).unwrap_or_default().into();
    while let Some(record) = queue.pop_front() {
        let id = record.info.id;
        world.spawn(id, record.info.parent)?;
        world.set_name(id, record.info.name.clone())?;
        for (&component, value) in &record.components {
            world.set_component(id, component, value.clone())?;
        }
        queue.extend(children.remove(&Some(id)).unwrap_or_default());
    }
    Ok(())
}
