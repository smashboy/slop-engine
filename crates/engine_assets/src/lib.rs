//! Editable project source loading and validation.
//!
//! This slice implements the small versioned project manifest only. Source
//! TOML remains the editable source of truth; future cooking can validate it
//! and generate optimized runtime data without changing stable content IDs.

use std::{
    collections::HashSet,
    fmt::{Display, Formatter},
    fs,
    path::Path,
    str::FromStr,
};

use serde::Deserialize;

/// Initial supported project manifest schema version.
pub const PROJECT_SCHEMA_VERSION: u32 = 1;

/// Stable content identity independent of source file location or ECS entity.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentId(String);

impl ContentId {
    /// Validate and construct a stable content ID.
    ///
    /// IDs use dot-separated lowercase segments, such as `project.blockout`
    /// or `asset.placeholder_cube`. Each segment starts with a lowercase ASCII
    /// letter; remaining characters may be lowercase letters, digits, `_`, or
    /// `-`.
    pub fn new(value: impl Into<String>) -> Result<Self, String> {
        let value = value.into();
        let valid = value.split('.').all(|segment| {
            let mut chars = segment.chars();
            matches!(chars.next(), Some(first) if first.is_ascii_lowercase())
                && chars.all(|ch| {
                    ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-'
                })
        });
        if !valid || !value.contains('.') {
            return Err(format!(
                "'{value}' must contain dot-separated lowercase segments; each segment starts with a-z and then uses a-z, 0-9, '_' or '-'"
            ));
        }
        Ok(Self(value))
    }

    /// The stable ID string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for ContentId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for ContentId {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

/// Typed project manifest after schema and identity validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectDefinition {
    /// Manifest schema version. Currently always [`PROJECT_SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Stable project identity.
    pub id: ContentId,
    /// Human-readable project title.
    pub name: String,
    /// Asset declarations in source order.
    pub assets: Vec<AssetDefinition>,
}

/// A source asset declaration with stable identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetDefinition {
    /// Stable identity used by references.
    pub id: ContentId,
    /// Asset kind label from source TOML.
    pub kind: String,
    /// Editable source path, relative to the project file by convention.
    pub source: String,
}

#[derive(Deserialize)]
struct RawProjectDefinition {
    schema_version: u32,
    id: String,
    name: String,
    #[serde(default)]
    assets: Vec<RawAssetDefinition>,
}

#[derive(Deserialize)]
struct RawAssetDefinition {
    id: String,
    kind: String,
    source: String,
}

/// Read, parse, and validate a project manifest at `path`.
pub fn load_project(path: impl AsRef<Path>) -> Result<ProjectDefinition, String> {
    let path = path.as_ref();
    let source = fs::read_to_string(path)
        .map_err(|error| format!("{}: could not read project TOML: {error}", path.display()))?;
    parse_project(&source, &path.display().to_string())
}

/// Parse and validate a project manifest while preserving a caller-supplied
/// source label in diagnostics (for example a path or test fixture name).
pub fn parse_project(source: &str, source_label: &str) -> Result<ProjectDefinition, String> {
    let raw: RawProjectDefinition = toml::from_str(source)
        .map_err(|error| format!("{source_label}: invalid project TOML: {error}"))?;
    if raw.schema_version != PROJECT_SCHEMA_VERSION {
        return Err(format!(
            "{source_label}: field 'schema_version' is {}, supported version is {}",
            raw.schema_version, PROJECT_SCHEMA_VERSION
        ));
    }
    let id = ContentId::new(raw.id)
        .map_err(|error| format!("{source_label}: field 'id' is invalid: {error}"))?;
    if raw.name.trim().is_empty() {
        return Err(format!("{source_label}: field 'name' must not be empty"));
    }

    let mut seen_ids = HashSet::with_capacity(raw.assets.len());
    let mut assets = Vec::with_capacity(raw.assets.len());
    for (index, asset) in raw.assets.into_iter().enumerate() {
        let field = format!("assets[{index}]");
        let asset_id = ContentId::new(asset.id)
            .map_err(|error| format!("{source_label}: field '{field}.id' is invalid: {error}"))?;
        if !seen_ids.insert(asset_id.clone()) {
            return Err(format!(
                "{source_label}: field '{field}.id' duplicates asset ID '{asset_id}'"
            ));
        }
        if asset.kind.trim().is_empty() {
            return Err(format!(
                "{source_label}: field '{field}.kind' must not be empty"
            ));
        }
        if asset.source.trim().is_empty() {
            return Err(format!(
                "{source_label}: field '{field}.source' must not be empty"
            ));
        }
        assets.push(AssetDefinition {
            id: asset_id,
            kind: asset.kind,
            source: asset.source,
        });
    }

    Ok(ProjectDefinition {
        schema_version: raw.schema_version,
        id,
        name: raw.name,
        assets,
    })
}
