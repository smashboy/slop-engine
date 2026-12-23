use crate::{
    CONTRACT_VERSION, HostService, ProviderCapabilities, ProviderCapability, ProviderCategory,
    ProviderDescriptor, ProviderExtension, ProviderId, ProviderValueError, Version,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    str::FromStr,
};

/// A portable feature name or a namespaced provider extension.
/// Unknown portable names are retained so validation can report them as unsupported.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CapabilityRequirement(String);

impl CapabilityRequirement {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_supported_by(&self, capabilities: &ProviderCapabilities) -> bool {
        capabilities
            .portable
            .iter()
            .any(|feature| feature.as_str() == self.0)
            || capabilities
                .non_portable_extensions
                .iter()
                .any(|feature| feature.as_str() == self.0)
    }
}

impl FromStr for CapabilityRequirement {
    type Err = ProviderValueError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let valid = if value.contains('.') {
            value.parse::<ProviderExtension>().is_ok()
        } else {
            let mut bytes = value.bytes();
            bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
                && bytes
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        };
        valid
            .then(|| Self(value.to_owned()))
            .ok_or(ProviderValueError::InvalidCapability)
    }
}

impl TryFrom<String> for CapabilityRequirement {
    type Error = ProviderValueError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<CapabilityRequirement> for String {
    fn from(value: CapabilityRequirement) -> Self {
        value.0
    }
}

impl From<ProviderCapability> for CapabilityRequirement {
    fn from(value: ProviderCapability) -> Self {
        Self(value.as_str().to_owned())
    }
}

impl From<ProviderExtension> for CapabilityRequirement {
    fn from(value: ProviderExtension) -> Self {
        Self(value.into())
    }
}

impl fmt::Display for CapabilityRequirement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Game runtime provider selections and their required capabilities.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProviderConfig {
    pub providers: BTreeMap<ProviderCategory, ProviderId>,
    pub requirements: BTreeMap<ProviderCategory, BTreeSet<CapabilityRequirement>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DescriptorIssue {
    ContradictoryCapabilities {
        capabilities: BTreeSet<ProviderCapability>,
    },
    ForeignExtension {
        extension: ProviderExtension,
    },
}

/// Failures are serializable with stable `code` fields for tools and project validation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum RegistryError {
    DuplicateProvider {
        category: ProviderCategory,
        provider: ProviderId,
    },
    InvalidDescriptor {
        category: ProviderCategory,
        provider: ProviderId,
        issue: DescriptorIssue,
    },
    ToolOnlyCategory {
        category: ProviderCategory,
    },
    MissingSelection {
        category: ProviderCategory,
    },
    MissingProvider {
        category: ProviderCategory,
        provider: ProviderId,
    },
    IncompatibleVersion {
        category: ProviderCategory,
        provider: ProviderId,
        required: Version,
        supported: crate::ContractVersionRange,
    },
    MissingHostServices {
        category: ProviderCategory,
        provider: ProviderId,
        missing: BTreeSet<HostService>,
    },
    UnsupportedCapabilities {
        category: ProviderCategory,
        provider: ProviderId,
        missing: BTreeSet<CapabilityRequirement>,
    },
}

impl fmt::Display for RegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateProvider { category, provider } => {
                write!(formatter, "duplicate {category:?} provider {provider}")
            }
            Self::InvalidDescriptor {
                category,
                provider,
                issue,
            } => write!(
                formatter,
                "invalid {category:?} provider {provider}: {issue:?}"
            ),
            Self::ToolOnlyCategory { category } => {
                write!(formatter, "{category:?} is a tool-only provider category")
            }
            Self::MissingSelection { category } => write!(
                formatter,
                "no provider selected for {category:?} requirements"
            ),
            Self::MissingProvider { category, provider } => write!(
                formatter,
                "{category:?} provider {provider} is not registered"
            ),
            Self::IncompatibleVersion {
                category,
                provider,
                required,
                ..
            } => write!(
                formatter,
                "{category:?} provider {provider} does not support contract {required}"
            ),
            Self::MissingHostServices {
                category,
                provider,
                missing,
            } => write!(
                formatter,
                "{category:?} provider {provider} requires host services {missing:?}"
            ),
            Self::UnsupportedCapabilities {
                category,
                provider,
                missing,
            } => write!(
                formatter,
                "{category:?} provider {provider} lacks capabilities {missing:?}"
            ),
        }
    }
}

impl Error for RegistryError {}

/// A statically linked provider's descriptor and caller-owned factory.
pub struct RegisteredProvider<F> {
    descriptor: ProviderDescriptor,
    factory: F,
}

impl<F> RegisteredProvider<F> {
    pub fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    pub fn factory(&self) -> &F {
        &self.factory
    }
}

/// A validated set of registrations. Factories have not been called.
pub struct SelectedProviders<'a, F> {
    providers: BTreeMap<ProviderCategory, &'a RegisteredProvider<F>>,
}

impl<'a, F> SelectedProviders<'a, F> {
    pub fn get(&self, category: ProviderCategory) -> Option<&'a RegisteredProvider<F>> {
        self.providers.get(&category).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (ProviderCategory, &'a RegisteredProvider<F>)> + '_ {
        self.providers
            .iter()
            .map(|(category, provider)| (*category, *provider))
    }
}

/// The host registers compiled providers and chooses the factory type `F`.
pub struct ProviderRegistry<F> {
    providers: BTreeMap<(ProviderCategory, ProviderId), RegisteredProvider<F>>,
}

impl<F> Default for ProviderRegistry<F> {
    fn default() -> Self {
        Self {
            providers: BTreeMap::new(),
        }
    }
}

impl<F> ProviderRegistry<F> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        descriptor: ProviderDescriptor,
        factory: F,
    ) -> Result<(), RegistryError> {
        let category = descriptor.category;
        let provider = descriptor.id.clone();
        let key = (category, provider.clone());
        if self.providers.contains_key(&key) {
            return Err(RegistryError::DuplicateProvider { category, provider });
        }
        let contradictory: BTreeSet<_> = descriptor
            .capabilities
            .portable
            .intersection(&descriptor.unsupported_features)
            .copied()
            .collect();
        let issue = if !contradictory.is_empty() {
            Some(DescriptorIssue::ContradictoryCapabilities {
                capabilities: contradictory,
            })
        } else {
            descriptor
                .capabilities
                .non_portable_extensions
                .iter()
                .find(|extension| !extension.belongs_to(&provider))
                .cloned()
                .map(|extension| DescriptorIssue::ForeignExtension { extension })
        };
        if let Some(issue) = issue {
            return Err(RegistryError::InvalidDescriptor {
                category,
                provider,
                issue,
            });
        }
        self.providers.insert(
            key,
            RegisteredProvider {
                descriptor,
                factory,
            },
        );
        Ok(())
    }

    /// Validate all selections before returning any factories to the host.
    pub fn select(
        &self,
        config: &ProviderConfig,
        host_services: &BTreeSet<HostService>,
    ) -> Result<SelectedProviders<'_, F>, RegistryError> {
        for &category in config.providers.keys().chain(config.requirements.keys()) {
            if category == ProviderCategory::UiBridge {
                return Err(RegistryError::ToolOnlyCategory { category });
            }
            if !config.providers.contains_key(&category) {
                return Err(RegistryError::MissingSelection { category });
            }
        }
        let mut selected = BTreeMap::new();
        for (&category, provider) in &config.providers {
            let registration = self
                .providers
                .get(&(category, provider.clone()))
                .ok_or_else(|| RegistryError::MissingProvider {
                    category,
                    provider: provider.clone(),
                })?;
            let descriptor = registration.descriptor();
            if !descriptor.contract_versions.contains(CONTRACT_VERSION) {
                return Err(RegistryError::IncompatibleVersion {
                    category,
                    provider: provider.clone(),
                    required: CONTRACT_VERSION,
                    supported: descriptor.contract_versions,
                });
            }
            let missing_services = descriptor
                .required_host_services
                .difference(host_services)
                .copied()
                .collect::<BTreeSet<_>>();
            if !missing_services.is_empty() {
                return Err(RegistryError::MissingHostServices {
                    category,
                    provider: provider.clone(),
                    missing: missing_services,
                });
            }
            if let Some(requirements) = config.requirements.get(&category) {
                let missing = requirements
                    .iter()
                    .filter(|feature| !feature.is_supported_by(&descriptor.capabilities))
                    .cloned()
                    .collect::<BTreeSet<_>>();
                if !missing.is_empty() {
                    return Err(RegistryError::UnsupportedCapabilities {
                        category,
                        provider: provider.clone(),
                        missing,
                    });
                }
            }
            selected.insert(category, registration);
        }
        Ok(SelectedProviders {
            providers: selected,
        })
    }
}
