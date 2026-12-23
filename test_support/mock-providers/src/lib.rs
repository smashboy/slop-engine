//! Deterministic, in-memory providers for the conformance suite.
//!
//! These mocks are test support and are never linked by the game host.

mod audio;
mod physics;
mod platform;
mod renderer;

pub use audio::MockAudio;
pub use physics::MockPhysics;
pub use platform::MockPlatform;
pub use renderer::MockRenderer;

use engine_core::{
    CONTRACT_VERSION, ContractVersionRange, ProviderCapabilities, ProviderCapability,
    ProviderCategory, ProviderDescriptor, ProviderError, ProviderErrorKind, Version,
};
use std::collections::BTreeSet;

fn descriptor(
    id: &str,
    category: ProviderCategory,
    capabilities: &[ProviderCapability],
) -> ProviderDescriptor {
    ProviderDescriptor {
        id: id.parse().expect("valid mock provider ID"),
        version: Version::new(0, 1, 0),
        contract_versions: ContractVersionRange::new(CONTRACT_VERSION, Version::new(0, 2, 0))
            .unwrap(),
        category,
        required_host_services: BTreeSet::new(),
        capabilities: ProviderCapabilities {
            portable: capabilities.iter().copied().collect(),
            ..Default::default()
        },
        portability_notes: vec!["In-memory conformance mock".into()],
        unsupported_features: BTreeSet::new(),
        diagnostic_counters: BTreeSet::new(),
    }
}

fn error(id: &str, kind: ProviderErrorKind, message: &str) -> ProviderError {
    ProviderError {
        provider: Some(id.parse().expect("valid mock provider ID")),
        kind,
        message: message.into(),
    }
}
