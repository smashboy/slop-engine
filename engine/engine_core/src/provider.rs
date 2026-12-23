use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, error::Error, fmt, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderValueError {
    InvalidId,
    InvalidExtension,
    InvalidCapability,
    InvalidVersion,
    InvalidVersionRange,
}

impl fmt::Display for ProviderValueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidId => "provider ID must be a lowercase identifier",
            Self::InvalidExtension => "extension must have the form provider.<id>.<feature>",
            Self::InvalidCapability => {
                "capability must be a snake_case name or a provider extension"
            }
            Self::InvalidVersion => "version must have the form major.minor.patch",
            Self::InvalidVersionRange => {
                "version range must have an inclusive minimum below its exclusive maximum"
            }
        })
    }
}

impl Error for ProviderValueError {}

fn valid_identifier(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

/// Stable, lowercase provider name, such as `raylib` or `jolt`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProviderId(String);

impl ProviderId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for ProviderId {
    type Err = ProviderValueError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        valid_identifier(value)
            .then(|| Self(value.to_owned()))
            .ok_or(ProviderValueError::InvalidId)
    }
}

impl TryFrom<String> for ProviderId {
    type Error = ProviderValueError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<ProviderId> for String {
    fn from(value: ProviderId) -> Self {
        value.0
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// An explicitly non-portable feature, named `provider.<id>.<feature>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProviderExtension(String);

impl ProviderExtension {
    pub fn new(provider: &ProviderId, feature: &str) -> Result<Self, ProviderValueError> {
        format!("provider.{provider}.{feature}").parse()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn belongs_to(&self, provider: &ProviderId) -> bool {
        self.0
            .strip_prefix("provider.")
            .and_then(|rest| rest.split_once('.'))
            .is_some_and(|(owner, _)| owner == provider.as_str())
    }
}

impl FromStr for ProviderExtension {
    type Err = ProviderValueError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (provider, feature) = value
            .strip_prefix("provider.")
            .and_then(|rest| rest.split_once('.'))
            .ok_or(ProviderValueError::InvalidExtension)?;
        if !valid_identifier(provider) || !feature.split('.').all(valid_identifier) {
            return Err(ProviderValueError::InvalidExtension);
        }
        Ok(Self(value.to_owned()))
    }
}

impl TryFrom<String> for ProviderExtension {
    type Error = ProviderValueError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<ProviderExtension> for String {
    fn from(value: ProviderExtension) -> Self {
        value.0
    }
}

impl fmt::Display for ProviderExtension {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// A semantic release version with major, minor and patch components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for Version {
    type Err = ProviderValueError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        fn component(value: &str) -> Option<u32> {
            if value.is_empty()
                || (value.len() > 1 && value.starts_with('0'))
                || !value.bytes().all(|byte| byte.is_ascii_digit())
            {
                return None;
            }
            value.parse().ok()
        }

        let mut parts = value.split('.');
        let major = parts.next().and_then(component);
        let minor = parts.next().and_then(component);
        let patch = parts.next().and_then(component);
        match (major, minor, patch, parts.next()) {
            (Some(major), Some(minor), Some(patch), None) => Ok(Self::new(major, minor, patch)),
            _ => Err(ProviderValueError::InvalidVersion),
        }
    }
}

impl TryFrom<String> for Version {
    type Error = ProviderValueError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Version> for String {
    fn from(value: Version) -> Self {
        value.to_string()
    }
}

pub const CONTRACT_VERSION: Version = Version::new(0, 1, 0);

/// Supported engine contract versions, with an inclusive minimum and exclusive maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "VersionRangeFields")]
pub struct ContractVersionRange {
    min_inclusive: Version,
    max_exclusive: Version,
}

#[derive(Deserialize)]
struct VersionRangeFields {
    min_inclusive: Version,
    max_exclusive: Version,
}

impl TryFrom<VersionRangeFields> for ContractVersionRange {
    type Error = ProviderValueError;

    fn try_from(value: VersionRangeFields) -> Result<Self, Self::Error> {
        Self::new(value.min_inclusive, value.max_exclusive)
    }
}

impl ContractVersionRange {
    pub fn new(min_inclusive: Version, max_exclusive: Version) -> Result<Self, ProviderValueError> {
        if min_inclusive >= max_exclusive {
            return Err(ProviderValueError::InvalidVersionRange);
        }
        Ok(Self {
            min_inclusive,
            max_exclusive,
        })
    }

    pub fn contains(self, version: Version) -> bool {
        self.min_inclusive <= version && version < self.max_exclusive
    }

    pub const fn min_inclusive(self) -> Version {
        self.min_inclusive
    }

    pub const fn max_exclusive(self) -> Version {
        self.max_exclusive
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderCategory {
    Renderer,
    Physics,
    Audio,
    Platform,
    World,
    Importer,
    UiBridge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostService {
    Clock,
    Input,
    Window,
    PresentationSurface,
    AssetAccess,
}

macro_rules! capabilities {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        /// Portable features defined by the engine contract.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum ProviderCapability {
            $(#[serde(rename = $name)] $variant),+
        }

        impl ProviderCapability {
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $name),+ }
            }
        }
    };
}

capabilities! {
    MeshRendering => "mesh_rendering",
    Instancing => "instancing",
    SkinnedPlayback => "skinned_playback",
    TextureArrays => "texture_arrays",
    ShadowMaps => "shadow_maps",
    RenderToTexture => "render_to_texture",
    CustomPassInjection => "custom_pass_injection",
    GpuTimestampQueries => "gpu_timestamp_queries",
    RigidBodies => "rigid_bodies",
    RayQueries => "ray_queries",
    ShapeQueries => "shape_queries",
    Joints => "joints",
    VehicleController => "vehicle_controller",
    CharacterController => "character_controller",
    Ccd => "ccd",
    DeterministicStepping => "deterministic_stepping",
    Snapshots => "snapshots",
    Rollback => "rollback",
    SoftBodies => "soft_bodies",
    SpatialPlayback => "spatial_playback",
    StreamingAudio => "streaming_audio",
    AudioBuses => "audio_buses",
    AudioEffects => "audio_effects",
    SampleAccurateClock => "sample_accurate_clock",
    WindowEmbedding => "window_embedding",
    RawWindowHandle => "raw_window_handle",
    Gamepads => "gamepads",
    Headless => "headless",
    WorldStorage => "world_storage",
    AssetImport => "asset_import",
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub portable: BTreeSet<ProviderCapability>,
    pub non_portable_extensions: BTreeSet<ProviderExtension>,
}

impl ProviderCapabilities {
    pub fn supports(&self, capability: ProviderCapability) -> bool {
        self.portable.contains(&capability)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderDescriptor {
    pub id: ProviderId,
    pub version: Version,
    pub contract_versions: ContractVersionRange,
    pub category: ProviderCategory,
    pub required_host_services: BTreeSet<HostService>,
    pub capabilities: ProviderCapabilities,
    pub portability_notes: Vec<String>,
    pub unsupported_features: BTreeSet<ProviderCapability>,
    pub diagnostic_counters: BTreeSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderErrorKind {
    Initialization,
    UnsupportedCapability,
    InvalidInput,
    Resource,
    Runtime,
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderError {
    pub provider: Option<ProviderId>,
    pub kind: ProviderErrorKind,
    pub message: String,
}

impl fmt::Display for ProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(provider) = &self.provider {
            write!(formatter, "{provider}: ")?;
        }
        write!(formatter, "{:?}: {}", self.kind, self.message)
    }
}

impl Error for ProviderError {}
