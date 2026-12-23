//! Persistent asset identity, import contracts and provider-independent metadata.

use engine_core::{AssetId, Bounds, ProviderDescriptor, Radians, Vec3};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    error::Error,
    fmt,
    path::{Path, PathBuf},
};

/// A normalized project-relative source path, using forward slashes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SourcePath(String);

impl SourcePath {
    pub fn new(path: &str) -> Result<Self, AssetError> {
        let path = path.replace('\\', "/");
        if path.starts_with('/') || path.contains(':') || path.contains('\0') {
            return Err(AssetError::invalid("source path must be project-relative"));
        }
        let mut parts = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    if parts.pop().is_none() {
                        return Err(AssetError::invalid("source path leaves the project"));
                    }
                }
                _ => parts.push(part),
            }
        }
        if parts.is_empty() {
            return Err(AssetError::invalid("source path is empty"));
        }
        Ok(Self(parts.join("/")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn in_project(&self, root: &Path) -> PathBuf {
        self.0
            .split('/')
            .fold(root.to_path_buf(), |path, part| path.join(part))
    }

    /// Resolve a glTF resource URI relative to this source file.
    pub fn resolve(&self, relative: &str) -> Result<Self, AssetError> {
        let relative = relative.replace('\\', "/");
        if relative.starts_with('/') || relative.contains(':') {
            return Err(AssetError::invalid("resource path must be relative"));
        }
        let parent = self.0.rsplit_once('/').map_or("", |(parent, _)| parent);
        Self::new(format!("{parent}/{relative}").trim_start_matches('/'))
    }
}

impl TryFrom<String> for SourcePath {
    type Error = AssetError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(&value)
    }
}
impl From<SourcePath> for String {
    fn from(value: SourcePath) -> Self {
        value.0
    }
}

/// SHA-256 of the source and its imported dependencies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SourceHash(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetError(pub String);

impl AssetError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}
impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for AssetError {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialMetadata {
    pub name: Option<String>,
    pub base_color: [f32; 4],
    pub base_color_texture: Option<u32>,
    pub metallic: f32,
    pub roughness: f32,
    pub alpha_mode: String,
    pub double_sided: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkeletonMetadata {
    pub name: Option<String>,
    pub joint_count: usize,
    pub has_inverse_bind_matrices: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClipMetadata {
    pub name: Option<String>,
    pub duration_seconds: f32,
    pub channel_count: usize,
    pub interpolations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelMetadata {
    pub bounds: Option<Bounds>,
    pub primitive_count: usize,
    pub triangle_count: u64,
    pub materials: Vec<MaterialMetadata>,
    pub skeletons: Vec<SkeletonMetadata>,
    pub clips: Vec<ClipMetadata>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AssetMetadata {
    Model(ModelMetadata),
    Texture {
        width: u32,
        height: u32,
        channels: u8,
    },
    Audio {
        sample_rate: u32,
        channels: u16,
        frames: u64,
        duration_seconds: f64,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AssetPreview {
    Model {
        position: Vec3,
        target: Vec3,
        vertical_fov: Radians,
    },
    Texture {
        width: u32,
        height: u32,
        rgba8: Vec<u8>,
    },
    Audio {
        duration_seconds: f64,
    },
}

/// Cooked content can be discarded and regenerated from the source.
#[derive(Debug, Clone)]
pub enum AssetContent {
    ModelGlb(Vec<u8>),
    TextureRgba8 {
        width: u32,
        height: u32,
        rgba8: Vec<u8>,
    },
    AudioSource,
}

#[derive(Debug, Clone)]
pub struct ImportData {
    pub source_hash: SourceHash,
    pub dependencies: Vec<SourcePath>,
    pub metadata: AssetMetadata,
    pub preview: AssetPreview,
    pub warnings: Vec<String>,
    pub content: AssetContent,
}

pub trait AssetImporter {
    fn descriptor(&self) -> ProviderDescriptor;
    fn import(&self, project_root: &Path, source: &SourcePath) -> Result<ImportData, AssetError>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssetRecord {
    pub id: AssetId,
    pub source: SourcePath,
    pub source_hash: SourceHash,
    pub dependencies: Vec<SourcePath>,
    pub metadata: AssetMetadata,
    pub preview: AssetPreview,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ImportedAsset {
    pub record: AssetRecord,
    pub content: AssetContent,
}

/// The serialized catalog owns IDs. Source paths and cooked resources can change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetCatalog {
    schema_version: u32,
    records: BTreeMap<AssetId, AssetRecord>,
}

impl Default for AssetCatalog {
    fn default() -> Self {
        Self {
            schema_version: 1,
            records: BTreeMap::new(),
        }
    }
}

impl AssetCatalog {
    pub fn get(&self, id: AssetId) -> Option<&AssetRecord> {
        self.records.get(&id)
    }

    pub fn to_json(&self) -> Result<String, AssetError> {
        serde_json::to_string_pretty(self).map_err(|e| AssetError::invalid(e.to_string()))
    }

    pub fn from_json(json: &str) -> Result<Self, AssetError> {
        let catalog: Self =
            serde_json::from_str(json).map_err(|e| AssetError::invalid(e.to_string()))?;
        let mut sources = std::collections::BTreeSet::new();
        if catalog.schema_version != 1
            || catalog
                .records
                .iter()
                .any(|(id, record)| *id != record.id || !sources.insert(record.source.clone()))
        {
            return Err(AssetError::invalid(
                "invalid asset catalog version or duplicate identity",
            ));
        }
        Ok(catalog)
    }

    pub fn import(
        &mut self,
        importer: &dyn AssetImporter,
        root: &Path,
        source: SourcePath,
    ) -> Result<ImportedAsset, AssetError> {
        let id = self
            .records
            .values()
            .find(|record| record.source == source)
            .map_or_else(AssetId::generate, |record| record.id);
        self.import_as(importer, root, source, id)
    }

    pub fn relocate(
        &mut self,
        importer: &dyn AssetImporter,
        root: &Path,
        id: AssetId,
        source: SourcePath,
    ) -> Result<ImportedAsset, AssetError> {
        if !self.records.contains_key(&id) {
            return Err(AssetError::invalid("unknown asset ID"));
        }
        if self
            .records
            .values()
            .any(|record| record.id != id && record.source == source)
        {
            return Err(AssetError::invalid("source path belongs to another asset"));
        }
        self.import_as(importer, root, source, id)
    }

    fn import_as(
        &mut self,
        importer: &dyn AssetImporter,
        root: &Path,
        source: SourcePath,
        id: AssetId,
    ) -> Result<ImportedAsset, AssetError> {
        let data = importer.import(root, &source)?;
        let record = AssetRecord {
            id,
            source,
            source_hash: data.source_hash,
            dependencies: data.dependencies,
            metadata: data.metadata,
            preview: data.preview,
            warnings: data.warnings,
        };
        self.records.insert(id, record.clone());
        Ok(ImportedAsset {
            record,
            content: data.content,
        })
    }
}
