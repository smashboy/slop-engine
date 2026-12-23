//! hecs-backed world storage. Native entity handles remain private.

use engine_core::{
    ComponentTypeId, ContractVersionRange, EntityId, ProviderCapabilities, ProviderCapability,
    ProviderCategory, ProviderDescriptor, Transform, Version,
};
use engine_world_api::*;
use std::collections::{BTreeMap, BTreeSet};

pub fn descriptor() -> ProviderDescriptor {
    ProviderDescriptor {
        id: "hecs".parse().unwrap(),
        version: Version::new(0, 1, 0),
        contract_versions: ContractVersionRange::new(Version::new(0, 1, 0), Version::new(0, 2, 0))
            .unwrap(),
        category: ProviderCategory::World,
        required_host_services: Default::default(),
        capabilities: ProviderCapabilities {
            portable: [ProviderCapability::WorldStorage].into_iter().collect(),
            ..Default::default()
        },
        portability_notes: vec!["Persistent IDs and component schemas are engine-owned.".into()],
        unsupported_features: Default::default(),
        diagnostic_counters: Default::default(),
    }
}

#[derive(Clone, Copy)]
struct StableId(EntityId);

struct Entry {
    handle: hecs::Entity,
    info: EntityInfo,
    types: BTreeSet<ComponentTypeId>,
    dynamic: BTreeMap<ComponentTypeId, serde_json::Value>,
}

#[derive(Default)]
pub struct HecsWorld {
    world: hecs::World,
    entries: BTreeMap<EntityId, Entry>,
    schemas: SchemaRegistry,
}

impl HecsWorld {
    fn entry(&self, id: EntityId) -> Result<&Entry, WorldError> {
        self.entries
            .get(&id)
            .ok_or_else(|| WorldError::new(WorldErrorKind::UnknownEntity, id.to_string()))
    }

    fn check_schema(&self, id: ComponentTypeId) -> Result<(), WorldError> {
        self.schemas
            .get(id)
            .map(|_| ())
            .ok_or_else(|| WorldError::new(WorldErrorKind::UnknownSchema, id.to_string()))
    }

    fn storage_error() -> WorldError {
        WorldError::new(
            WorldErrorKind::InvalidComponent,
            "inconsistent native component storage",
        )
    }
}

impl WorldBackend for HecsWorld {
    fn descriptor(&self) -> ProviderDescriptor {
        descriptor()
    }
    fn clear(&mut self) {
        *self = Self::default();
    }
    fn register_schema(&mut self, schema: ComponentSchema) -> Result<(), WorldError> {
        self.schemas.register(schema)
    }
    fn schema(&self, id: ComponentTypeId) -> Option<ComponentSchema> {
        self.schemas.get(id).cloned()
    }
    fn schemas(&self) -> Vec<ComponentSchema> {
        self.schemas.iter().cloned().collect()
    }

    fn spawn(&mut self, id: EntityId, parent: Option<EntityId>) -> Result<(), WorldError> {
        if self.entries.contains_key(&id) {
            return Err(WorldError::new(
                WorldErrorKind::DuplicateEntity,
                id.to_string(),
            ));
        }
        if let Some(parent) = parent {
            self.entry(parent)?;
        }
        let handle = self.world.spawn((StableId(id),));
        self.entries.insert(
            id,
            Entry {
                handle,
                info: EntityInfo {
                    id,
                    parent,
                    name: None,
                },
                types: BTreeSet::new(),
                dynamic: BTreeMap::new(),
            },
        );
        Ok(())
    }

    fn despawn(&mut self, id: EntityId) -> Result<(), WorldError> {
        let handle = self.entry(id)?.handle;
        if self
            .entries
            .values()
            .any(|entry| entry.info.parent == Some(id))
        {
            return Err(WorldError::new(WorldErrorKind::HasChildren, id.to_string()));
        }
        self.world
            .despawn(handle)
            .map_err(|_| Self::storage_error())?;
        self.entries.remove(&id);
        Ok(())
    }

    fn entity_info(&self, id: EntityId) -> Result<EntityInfo, WorldError> {
        Ok(self.entry(id)?.info.clone())
    }
    fn entities(&self) -> Vec<EntityId> {
        self.entries.keys().copied().collect()
    }
    fn set_name(&mut self, id: EntityId, name: Option<String>) -> Result<(), WorldError> {
        self.entry(id)?;
        self.entries.get_mut(&id).unwrap().info.name = name;
        Ok(())
    }

    fn set_parent(&mut self, id: EntityId, parent: Option<EntityId>) -> Result<(), WorldError> {
        self.entry(id)?;
        let mut cursor = parent;
        while let Some(current) = cursor {
            if current == id {
                return Err(WorldError::new(
                    WorldErrorKind::HierarchyCycle,
                    id.to_string(),
                ));
            }
            cursor = self.entry(current)?.info.parent;
        }
        self.entries.get_mut(&id).unwrap().info.parent = parent;
        Ok(())
    }

    fn set_component(
        &mut self,
        entity: EntityId,
        id: ComponentTypeId,
        value: ComponentValue,
    ) -> Result<(), WorldError> {
        let handle = self.entry(entity)?.handle;
        let value = self.schemas.normalize(id, value)?;
        match value {
            ComponentValue::Transform(value) => self
                .world
                .insert_one(handle, value)
                .map_err(|_| Self::storage_error())?,
            ComponentValue::Renderable(value) => self
                .world
                .insert_one(handle, value)
                .map_err(|_| Self::storage_error())?,
            ComponentValue::Velocity(value) => self
                .world
                .insert_one(handle, value)
                .map_err(|_| Self::storage_error())?,
            ComponentValue::Dynamic(value) => {
                self.entries
                    .get_mut(&entity)
                    .unwrap()
                    .dynamic
                    .insert(id, value);
            }
        }
        self.entries.get_mut(&entity).unwrap().types.insert(id);
        Ok(())
    }

    fn component(
        &self,
        entity: EntityId,
        id: ComponentTypeId,
    ) -> Result<Option<ComponentValue>, WorldError> {
        let entry = self.entry(entity)?;
        self.check_schema(id)?;
        if !entry.types.contains(&id) {
            return Ok(None);
        }
        let value = match id {
            TRANSFORM => ComponentValue::Transform(
                *self
                    .world
                    .get::<&Transform>(entry.handle)
                    .map_err(|_| Self::storage_error())?,
            ),
            RENDERABLE => ComponentValue::Renderable(
                *self
                    .world
                    .get::<&Renderable>(entry.handle)
                    .map_err(|_| Self::storage_error())?,
            ),
            VELOCITY => ComponentValue::Velocity(
                *self
                    .world
                    .get::<&Velocity>(entry.handle)
                    .map_err(|_| Self::storage_error())?,
            ),
            _ => ComponentValue::Dynamic(
                entry
                    .dynamic
                    .get(&id)
                    .ok_or_else(Self::storage_error)?
                    .clone(),
            ),
        };
        Ok(Some(value))
    }

    fn remove_component(
        &mut self,
        entity: EntityId,
        id: ComponentTypeId,
    ) -> Result<bool, WorldError> {
        let entry = self.entry(entity)?;
        let handle = entry.handle;
        self.check_schema(id)?;
        if !entry.types.contains(&id) {
            return Ok(false);
        }
        match id {
            TRANSFORM => {
                self.world
                    .remove_one::<Transform>(handle)
                    .map_err(|_| Self::storage_error())?;
            }
            RENDERABLE => {
                self.world
                    .remove_one::<Renderable>(handle)
                    .map_err(|_| Self::storage_error())?;
            }
            VELOCITY => {
                self.world
                    .remove_one::<Velocity>(handle)
                    .map_err(|_| Self::storage_error())?;
            }
            _ => {
                self.entries.get_mut(&entity).unwrap().dynamic.remove(&id);
            }
        }
        self.entries.get_mut(&entity).unwrap().types.remove(&id);
        Ok(true)
    }

    fn component_types(&self, entity: EntityId) -> Result<Vec<ComponentTypeId>, WorldError> {
        Ok(self.entry(entity)?.types.iter().copied().collect())
    }

    fn entities_with(&self, components: &[ComponentTypeId]) -> Result<Vec<EntityId>, WorldError> {
        for id in components {
            self.check_schema(*id)?;
        }
        Ok(self
            .entries
            .iter()
            .filter(|(_, entry)| components.iter().all(|id| entry.types.contains(id)))
            .map(|(&id, _)| id)
            .collect())
    }

    fn visit_transforms(&self, visitor: &mut dyn FnMut(EntityId, &Transform)) {
        for (_, (id, transform)) in self.world.query::<(&StableId, &Transform)>().iter() {
            visitor(id.0, transform);
        }
    }

    fn visit_renderables(&self, visitor: &mut dyn FnMut(EntityId, &Transform, &Renderable)) {
        for (_, (id, transform, renderable)) in self
            .world
            .query::<(&StableId, &Transform, &Renderable)>()
            .iter()
        {
            visitor(id.0, transform, renderable);
        }
    }

    fn visit_transforms_mut(
        &mut self,
        visitor: &mut dyn FnMut(EntityId, &mut Transform),
    ) -> Result<(), WorldError> {
        for (_, (id, transform)) in self.world.query_mut::<(&StableId, &mut Transform)>() {
            let mut next = *transform;
            visitor(id.0, &mut next);
            self.schemas
                .normalize(TRANSFORM, ComponentValue::Transform(next))?;
            *transform = next;
        }
        Ok(())
    }

    fn visit_transforms_with_velocity(
        &mut self,
        visitor: &mut dyn FnMut(EntityId, &mut Transform, &Velocity),
    ) -> Result<(), WorldError> {
        for (_, (id, transform, velocity)) in self
            .world
            .query_mut::<(&StableId, &mut Transform, &Velocity)>()
        {
            let mut next = *transform;
            visitor(id.0, &mut next, velocity);
            self.schemas
                .normalize(TRANSFORM, ComponentValue::Transform(next))?;
            *transform = next;
        }
        Ok(())
    }

    fn replace(&mut self, snapshot: &WorldSnapshot) -> Result<(), WorldError> {
        let mut staging = Self::default();
        populate_world(&mut staging, snapshot)?;
        *self = staging;
        Ok(())
    }
}
