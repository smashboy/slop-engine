//! Versioned, provider-independent scene and prefab documents.

use engine_core::{ComponentTypeId, EntityId, PrefabId};
use engine_world_api::{ComponentValue, FieldKind, WorldBackend, WorldError, WorldSnapshot};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    error::Error,
    fmt, fs,
    io::{self, Write},
    path::Path,
};

const FORMAT_VERSION: u32 = 1;

#[derive(Debug)]
pub enum ProjectError {
    Io(io::Error),
    Json(serde_json::Error),
    World(WorldError),
    UnsupportedVersion(u32),
    InvalidPrefab(String),
}

impl fmt::Display for ProjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => e.fmt(f),
            Self::Json(e) => e.fmt(f),
            Self::World(e) => e.fmt(f),
            Self::UnsupportedVersion(v) => write!(f, "unsupported document version {v}"),
            Self::InvalidPrefab(message) => write!(f, "invalid prefab {message}"),
        }
    }
}
impl Error for ProjectError {}
impl From<io::Error> for ProjectError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<serde_json::Error> for ProjectError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<WorldError> for ProjectError {
    fn from(e: WorldError) -> Self {
        Self::World(e)
    }
}

fn version(version: u32) -> Result<(), ProjectError> {
    if version == FORMAT_VERSION {
        Ok(())
    } else {
        Err(ProjectError::UnsupportedVersion(version))
    }
}

fn write_document(path: &Path, data: &str) -> Result<(), ProjectError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing file name"))?;
    let temporary = parent.join(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        EntityId::generate()
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = (|| -> io::Result<()> {
        file.write_all(data.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    Ok(result?)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneDocument {
    pub format_version: u32,
    pub world: WorldSnapshot,
}

impl SceneDocument {
    pub fn capture(world: &dyn WorldBackend) -> Result<Self, ProjectError> {
        Ok(Self {
            format_version: FORMAT_VERSION,
            world: world.snapshot()?,
        })
    }
    pub fn validate(&self) -> Result<(), ProjectError> {
        version(self.format_version)?;
        Ok(self.world.validate()?)
    }
    pub fn restore(&self, world: &mut dyn WorldBackend) -> Result<(), ProjectError> {
        self.validate()?;
        Ok(world.replace(&self.world)?)
    }
    pub fn to_json(&self) -> Result<String, ProjectError> {
        self.validate()?;
        Ok(serde_json::to_string_pretty(self)?)
    }
    pub fn from_json(data: &str) -> Result<Self, ProjectError> {
        let document: Self = serde_json::from_str(data)?;
        document.validate()?;
        Ok(document)
    }
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        write_document(path, &self.to_json()?)
    }
    pub fn load(path: &Path) -> Result<Self, ProjectError> {
        Self::from_json(&fs::read_to_string(path)?)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrefabDocument {
    pub format_version: u32,
    pub id: PrefabId,
    pub root: EntityId,
    pub world: WorldSnapshot,
}

impl PrefabDocument {
    /// Extract a root and its descendants, retaining schemas used by the subtree.
    pub fn from_scene(scene: &SceneDocument, root: EntityId) -> Result<Self, ProjectError> {
        scene.validate()?;
        if !scene.world.entities.iter().any(|e| e.info.id == root) {
            return Err(ProjectError::InvalidPrefab("root does not exist".into()));
        }
        let mut children: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
        for entity in &scene.world.entities {
            if let Some(parent) = entity.info.parent {
                children.entry(parent).or_default().push(entity.info.id);
            }
        }
        let mut selected = BTreeSet::new();
        let mut queue = VecDeque::from([root]);
        while let Some(id) = queue.pop_front() {
            selected.insert(id);
            if let Some(children) = children.get(&id) {
                queue.extend(children);
            }
        }
        let mut entities: Vec<_> = scene
            .world
            .entities
            .iter()
            .filter(|e| selected.contains(&e.info.id))
            .cloned()
            .collect();
        let used: BTreeSet<ComponentTypeId> = entities
            .iter()
            .flat_map(|e| e.components.keys().copied())
            .collect();
        for entity in &mut entities {
            if entity.info.id == root {
                entity.info.parent = None;
            }
        }
        let schemas = scene
            .world
            .schemas
            .iter()
            .filter(|s| used.contains(&s.id))
            .cloned()
            .collect();
        let prefab = Self {
            format_version: FORMAT_VERSION,
            id: PrefabId::generate(),
            root,
            world: WorldSnapshot { schemas, entities },
        };
        prefab.validate()?;
        Ok(prefab)
    }

    pub fn validate(&self) -> Result<(), ProjectError> {
        version(self.format_version)?;
        self.world.validate()?;
        let roots: Vec<_> = self
            .world
            .entities
            .iter()
            .filter(|e| e.info.parent.is_none())
            .map(|e| e.info.id)
            .collect();
        if roots != [self.root] {
            return Err(ProjectError::InvalidPrefab(
                "must have exactly the declared root".into(),
            ));
        }
        Ok(())
    }

    /// Remap entity IDs and schema-declared entity references inside the prefab.
    /// References to entities outside the prefab remain unchanged.
    pub fn remap(&self, ids: &BTreeMap<EntityId, EntityId>) -> Result<Self, ProjectError> {
        self.validate()?;
        let old: BTreeSet<_> = self.world.entities.iter().map(|e| e.info.id).collect();
        let keys: BTreeSet<_> = ids.keys().copied().collect();
        let values: BTreeSet<_> = ids.values().copied().collect();
        if old != keys || values.len() != ids.len() {
            return Err(ProjectError::InvalidPrefab(
                "ID mapping must cover every entity exactly once".into(),
            ));
        }
        let mut result = self.clone();
        result.root = ids[&self.root];
        for entity in &mut result.world.entities {
            entity.info.id = ids[&entity.info.id];
            entity.info.parent = entity.info.parent.map(|parent| ids[&parent]);
            for schema in &result.world.schemas {
                let Some(ComponentValue::Dynamic(value)) = entity.components.get_mut(&schema.id)
                else {
                    continue;
                };
                for (name, field) in &schema.fields {
                    if field.kind != FieldKind::EntityRef {
                        continue;
                    }
                    let Some(value) = value.get_mut(name) else {
                        continue;
                    };
                    if value.is_null() {
                        continue;
                    }
                    let reference: EntityId = serde_json::from_value(value.clone())?;
                    if let Some(replacement) = ids.get(&reference) {
                        *value = serde_json::to_value(replacement)?;
                    }
                }
            }
        }
        result.validate()?;
        Ok(result)
    }
    pub fn to_json(&self) -> Result<String, ProjectError> {
        self.validate()?;
        Ok(serde_json::to_string_pretty(self)?)
    }
    pub fn from_json(data: &str) -> Result<Self, ProjectError> {
        let document: Self = serde_json::from_str(data)?;
        document.validate()?;
        Ok(document)
    }
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        write_document(path, &self.to_json()?)
    }
    pub fn load(path: &Path) -> Result<Self, ProjectError> {
        Self::from_json(&fs::read_to_string(path)?)
    }
}
