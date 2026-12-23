use engine_core::{
    CONTRACT_VERSION, ContractVersionRange, DescriptorIssue, HostService, ProviderCapabilities,
    ProviderCapability, ProviderCategory, ProviderConfig, ProviderDescriptor, ProviderExtension,
    ProviderRegistry, RegistryError, Version,
};
use std::{cell::Cell, collections::BTreeSet};

fn descriptor(category: ProviderCategory, id: &str) -> ProviderDescriptor {
    ProviderDescriptor {
        id: id.parse().unwrap(),
        version: Version::new(1, 0, 0),
        contract_versions: ContractVersionRange::new(CONTRACT_VERSION, Version::new(0, 2, 0))
            .unwrap(),
        category,
        required_host_services: BTreeSet::new(),
        capabilities: ProviderCapabilities::default(),
        portability_notes: Vec::new(),
        unsupported_features: BTreeSet::new(),
        diagnostic_counters: BTreeSet::new(),
    }
}

fn mock_renderer() -> &'static str {
    "compiled mock renderer"
}

#[test]
fn project_selects_a_compiled_mock_by_id() {
    let mut mock = descriptor(ProviderCategory::Renderer, "mock_renderer");
    mock.capabilities.portable = BTreeSet::from([
        ProviderCapability::MeshRendering,
        ProviderCapability::Instancing,
    ]);
    mock.capabilities
        .non_portable_extensions
        .insert(ProviderExtension::new(&mock.id, "debug_lines").unwrap());
    mock.required_host_services.insert(HostService::Clock);
    let mut registry = ProviderRegistry::new();
    registry
        .register(mock, mock_renderer as fn() -> &'static str)
        .unwrap();
    let project: ProviderConfig =
        serde_json::from_str(include_str!("fixtures/provider_config.json")).unwrap();
    let selected = registry
        .select(&project, &BTreeSet::from([HostService::Clock]))
        .unwrap();
    let renderer = selected.get(ProviderCategory::Renderer).unwrap();
    assert_eq!(renderer.descriptor().id.as_str(), "mock_renderer");
    assert_eq!((renderer.factory())(), "compiled mock renderer");
    assert_eq!(selected.iter().count(), 1);
    assert!(selected.get(ProviderCategory::Physics).is_none());
}

#[test]
fn unavailable_and_incompatible_providers_fail_before_factories_run() {
    let calls = Cell::new(0);
    let mut registry = ProviderRegistry::new();
    let mut mock = descriptor(ProviderCategory::Renderer, "mock_renderer");
    mock.contract_versions =
        ContractVersionRange::new(Version::new(0, 2, 0), Version::new(0, 3, 0)).unwrap();
    registry
        .register(mock, || calls.set(calls.get() + 1))
        .unwrap();
    let missing: ProviderConfig =
        serde_json::from_str(r#"{"providers":{"renderer":"absent"}}"#).unwrap();
    let error = registry.select(&missing, &BTreeSet::new()).err().unwrap();
    assert!(matches!(error, RegistryError::MissingProvider { .. }));
    assert_eq!(
        serde_json::to_value(&error).unwrap()["code"],
        "missing_provider"
    );
    let incompatible: ProviderConfig =
        serde_json::from_str(r#"{"providers":{"renderer":"mock_renderer"}}"#).unwrap();
    let error = registry
        .select(&incompatible, &BTreeSet::new())
        .err()
        .unwrap();
    assert!(matches!(
        error,
        RegistryError::IncompatibleVersion {
            required: CONTRACT_VERSION,
            ..
        }
    ));
    assert_eq!(
        serde_json::to_value(&error).unwrap()["code"],
        "incompatible_version"
    );
    assert_eq!(calls.get(), 0);
}

#[test]
fn unsupported_requirements_have_stable_machine_readable_errors() {
    let mut registry = ProviderRegistry::new();
    registry
        .register(
            descriptor(ProviderCategory::Renderer, "mock"),
            mock_renderer as fn() -> &'static str,
        )
        .unwrap();
    let config: ProviderConfig = serde_json::from_str(
        r#"{"providers":{"renderer":"mock"},"requirements":{"renderer":["instancing","future_feature","provider.other.effect"]}}"#,
    ).unwrap();
    let error = registry.select(&config, &BTreeSet::new()).err().unwrap();
    assert_eq!(
        serde_json::to_value(&error).unwrap(),
        serde_json::json!({
            "code": "unsupported_capabilities",
            "category": "renderer",
            "provider": "mock",
            "missing": ["future_feature", "instancing", "provider.other.effect"]
        })
    );
    assert_eq!(
        serde_json::from_str::<RegistryError>(&serde_json::to_string(&error).unwrap()).unwrap(),
        error
    );
}

#[test]
fn host_services_and_missing_selections_are_checked() {
    let mut mock = descriptor(ProviderCategory::Physics, "mock");
    mock.required_host_services.insert(HostService::Clock);
    let mut registry = ProviderRegistry::new();
    registry.register(mock, ()).unwrap();
    let config: ProviderConfig =
        serde_json::from_str(r#"{"providers":{"physics":"mock"}}"#).unwrap();
    let error = registry.select(&config, &BTreeSet::new()).err().unwrap();
    assert!(matches!(error, RegistryError::MissingHostServices { .. }));
    assert!(
        registry
            .select(&config, &BTreeSet::from([HostService::Clock]))
            .is_ok()
    );
    let no_selection: ProviderConfig =
        serde_json::from_str(r#"{"requirements":{"physics":["rigid_bodies"]}}"#).unwrap();
    assert!(matches!(
        registry
            .select(&no_selection, &BTreeSet::new())
            .err()
            .unwrap(),
        RegistryError::MissingSelection { .. }
    ));
    let ui: ProviderConfig = serde_json::from_str(r#"{"providers":{"ui_bridge":"mock"}}"#).unwrap();
    assert!(matches!(
        registry.select(&ui, &BTreeSet::new()).err().unwrap(),
        RegistryError::ToolOnlyCategory { .. }
    ));
}

#[test]
fn registration_rejects_duplicates_and_invalid_descriptors() {
    let mut registry = ProviderRegistry::new();
    let mock = descriptor(ProviderCategory::Renderer, "mock");
    registry.register(mock.clone(), 1).unwrap();
    assert!(matches!(
        registry.register(mock, 2),
        Err(RegistryError::DuplicateProvider { .. })
    ));
    registry
        .register(descriptor(ProviderCategory::Physics, "mock"), 3)
        .unwrap();
    let mut contradictory = descriptor(ProviderCategory::Renderer, "contradictory");
    contradictory
        .capabilities
        .portable
        .insert(ProviderCapability::Instancing);
    contradictory
        .unsupported_features
        .insert(ProviderCapability::Instancing);
    assert!(matches!(
        registry.register(contradictory, 4),
        Err(RegistryError::InvalidDescriptor {
            issue: DescriptorIssue::ContradictoryCapabilities { .. },
            ..
        })
    ));
    let mut foreign = descriptor(ProviderCategory::Renderer, "foreign");
    foreign
        .capabilities
        .non_portable_extensions
        .insert("provider.other.effect".parse().unwrap());
    assert!(matches!(
        registry.register(foreign, 5),
        Err(RegistryError::InvalidDescriptor {
            issue: DescriptorIssue::ForeignExtension { .. },
            ..
        })
    ));
    let config: ProviderConfig =
        serde_json::from_str(r#"{"providers":{"renderer":"mock"}}"#).unwrap();
    assert_eq!(
        *registry
            .select(&config, &BTreeSet::new())
            .unwrap()
            .get(ProviderCategory::Renderer)
            .unwrap()
            .factory(),
        1
    );
}

#[test]
fn configuration_validates_names_and_round_trips() {
    let config: ProviderConfig =
        serde_json::from_str(include_str!("fixtures/provider_config.json")).unwrap();
    let from_toml: ProviderConfig =
        toml::from_str(include_str!("fixtures/provider_config.toml")).unwrap();
    assert_eq!(from_toml, config);
    assert_eq!(
        toml::from_str::<ProviderConfig>(&toml::to_string(&config).unwrap()).unwrap(),
        config
    );
    assert_eq!(
        serde_json::from_str::<ProviderConfig>(&serde_json::to_string(&config).unwrap()).unwrap(),
        config
    );
    assert!(
        serde_json::from_str::<ProviderConfig>(r#"{"providers":{"renderer":"Bad Name"}}"#).is_err()
    );
    assert!(
        serde_json::from_str::<ProviderConfig>(r#"{"requirements":{"renderer":["Bad Name"]}}"#)
            .is_err()
    );
    assert!(serde_json::from_str::<ProviderConfig>(r#"{"unknown":{}}"#).is_err());
}
