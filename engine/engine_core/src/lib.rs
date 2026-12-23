//! Backend-independent values shared by the engine and its providers.

mod handles;
mod ids;
mod math;
mod provider;
mod registry;

pub use handles::{HandleError, HandlePool, RuntimeHandle};
pub use ids::{
    AssetId, BehaviorId, ComponentTypeId, EntityId, IdParseError, MaterialId, PrefabId, ProjectId,
};
pub use math::{Bounds, Meters, Quat, Radians, Seconds, Transform, Vec2, Vec3};
pub use provider::{
    CONTRACT_VERSION, ContractVersionRange, HostService, ProviderCapabilities, ProviderCapability,
    ProviderCategory, ProviderDescriptor, ProviderError, ProviderErrorKind, ProviderExtension,
    ProviderId, ProviderValueError, Version,
};
pub use registry::{
    CapabilityRequirement, DescriptorIssue, ProviderConfig, ProviderRegistry, RegisteredProvider,
    RegistryError, SelectedProviders,
};
