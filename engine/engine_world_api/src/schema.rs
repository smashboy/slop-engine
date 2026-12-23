use engine_core::{AssetId, ComponentTypeId, MaterialId, Transform, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, error::Error, fmt};

pub const TRANSFORM: ComponentTypeId = ComponentTypeId::from_u128(1);
pub const RENDERABLE: ComponentTypeId = ComponentTypeId::from_u128(2);
pub const VELOCITY: ComponentTypeId = ComponentTypeId::from_u128(3);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Renderable {
    pub mesh: AssetId,
    pub material: Option<MaterialId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Velocity {
    pub linear: Vec3,
    pub angular: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Bool,
    Integer,
    Number,
    String,
    Vec3,
    Quaternion,
    EntityRef,
    AssetRef,
    MaterialRef,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldSchema {
    pub kind: FieldKind,
    pub required: bool,
    pub default: Option<Value>,
}

impl FieldSchema {
    pub fn required(kind: FieldKind) -> Self {
        Self {
            kind,
            required: true,
            default: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentStorage {
    Native,
    Dynamic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Persistence {
    Persistent,
    Transient,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentSchema {
    pub id: ComponentTypeId,
    pub name: String,
    pub version: u32,
    pub storage: ComponentStorage,
    pub persistence: Persistence,
    pub fields: BTreeMap<String, FieldSchema>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "storage", content = "value", rename_all = "snake_case")]
pub enum ComponentValue {
    Transform(Transform),
    Renderable(Renderable),
    Velocity(Velocity),
    Dynamic(Value),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldErrorKind {
    DuplicateEntity,
    UnknownEntity,
    HasChildren,
    HierarchyCycle,
    UnknownSchema,
    SchemaConflict,
    InvalidSchema,
    InvalidComponent,
    InvalidSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldError {
    pub kind: WorldErrorKind,
    pub message: String,
}

impl WorldError {
    pub fn new(kind: WorldErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}
impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} {}", self.kind, self.message)
    }
}
impl Error for WorldError {}

fn native_schema(id: ComponentTypeId, name: &str, fields: &[(&str, FieldKind)]) -> ComponentSchema {
    ComponentSchema {
        id,
        name: name.into(),
        version: 1,
        storage: ComponentStorage::Native,
        persistence: Persistence::Persistent,
        fields: fields
            .iter()
            .map(|(name, kind)| ((*name).into(), FieldSchema::required(*kind)))
            .collect(),
    }
}

fn valid_field(kind: FieldKind, value: &Value) -> bool {
    match kind {
        FieldKind::Bool => value.is_boolean(),
        FieldKind::Integer => value.as_i64().is_some(),
        FieldKind::Number => value.as_f64().is_some_and(f64::is_finite),
        FieldKind::String => value.is_string(),
        FieldKind::Vec3 => serde_json::from_value::<Vec3>(value.clone()).is_ok_and(Vec3::is_finite),
        FieldKind::Quaternion => serde_json::from_value::<engine_core::Quat>(value.clone())
            .is_ok_and(|q| q.try_normalized().is_some()),
        FieldKind::EntityRef => {
            serde_json::from_value::<engine_core::EntityId>(value.clone()).is_ok()
        }
        FieldKind::AssetRef => serde_json::from_value::<AssetId>(value.clone()).is_ok(),
        FieldKind::MaterialRef => serde_json::from_value::<MaterialId>(value.clone()).is_ok(),
    }
}

/// Built-in schemas are fixed. Project schemas can be registered without recompilation.
#[derive(Debug, Clone)]
pub struct SchemaRegistry {
    schemas: BTreeMap<ComponentTypeId, ComponentSchema>,
}

impl Default for SchemaRegistry {
    fn default() -> Self {
        use FieldKind::*;
        let mut renderable = native_schema(
            RENDERABLE,
            "Renderable",
            &[("mesh", AssetRef), ("material", MaterialRef)],
        );
        renderable.fields.get_mut("material").unwrap().required = false;
        let schemas = [
            native_schema(
                TRANSFORM,
                "Transform",
                &[
                    ("translation", Vec3),
                    ("rotation", Quaternion),
                    ("scale", Vec3),
                ],
            ),
            renderable,
            native_schema(VELOCITY, "Velocity", &[("linear", Vec3), ("angular", Vec3)]),
        ]
        .into_iter()
        .map(|schema| (schema.id, schema))
        .collect();
        Self { schemas }
    }
}

impl SchemaRegistry {
    pub fn get(&self, id: ComponentTypeId) -> Option<&ComponentSchema> {
        self.schemas.get(&id)
    }
    pub fn iter(&self) -> impl Iterator<Item = &ComponentSchema> {
        self.schemas.values()
    }

    pub fn register(&mut self, schema: ComponentSchema) -> Result<(), WorldError> {
        use WorldErrorKind::*;
        if let Some(existing) = self.get(schema.id) {
            return if existing == &schema {
                Ok(())
            } else {
                Err(WorldError::new(
                    SchemaConflict,
                    format!("schema {} already exists", schema.id),
                ))
            };
        }
        if schema.storage != ComponentStorage::Dynamic
            || schema.name.trim().is_empty()
            || schema.version == 0
            || self.iter().any(|s| s.name == schema.name)
            || schema.fields.iter().any(|(name, field)| {
                name.trim().is_empty()
                    || field.default.as_ref().is_some_and(|v| {
                        !(v.is_null() && !field.required) && !valid_field(field.kind, v)
                    })
            })
        {
            return Err(WorldError::new(
                InvalidSchema,
                format!("invalid dynamic schema {}", schema.name),
            ));
        }
        self.schemas.insert(schema.id, schema);
        Ok(())
    }

    /// Validate and fill dynamic defaults before a component is stored.
    pub fn normalize(
        &self,
        id: ComponentTypeId,
        value: ComponentValue,
    ) -> Result<ComponentValue, WorldError> {
        let schema = self
            .get(id)
            .ok_or_else(|| WorldError::new(WorldErrorKind::UnknownSchema, id.to_string()))?;
        let invalid = || {
            WorldError::new(
                WorldErrorKind::InvalidComponent,
                format!("invalid {} component", schema.name),
            )
        };
        match (id, value) {
            (TRANSFORM, ComponentValue::Transform(t))
                if t.translation.is_finite()
                    && t.scale.is_finite()
                    && t.rotation.try_normalized().is_some() =>
            {
                Ok(ComponentValue::Transform(t))
            }
            (RENDERABLE, ComponentValue::Renderable(r)) => Ok(ComponentValue::Renderable(r)),
            (VELOCITY, ComponentValue::Velocity(v))
                if v.linear.is_finite() && v.angular.is_finite() =>
            {
                Ok(ComponentValue::Velocity(v))
            }
            (_, ComponentValue::Dynamic(value)) if schema.storage == ComponentStorage::Dynamic => {
                let mut fields = value.as_object().cloned().ok_or_else(invalid)?;
                if fields.keys().any(|key| !schema.fields.contains_key(key)) {
                    return Err(invalid());
                }
                for (name, field) in &schema.fields {
                    if !fields.contains_key(name) {
                        if let Some(default) = &field.default {
                            fields.insert(name.clone(), default.clone());
                        }
                    }
                    match fields.get(name) {
                        Some(v) if v.is_null() && !field.required => {}
                        Some(v) if valid_field(field.kind, v) => {}
                        None if !field.required => {}
                        _ => {
                            return Err(WorldError::new(
                                WorldErrorKind::InvalidComponent,
                                format!("invalid {}.{} field", schema.name, name),
                            ));
                        }
                    }
                }
                Ok(ComponentValue::Dynamic(Value::Object(fields)))
            }
            _ => Err(invalid()),
        }
    }
}
