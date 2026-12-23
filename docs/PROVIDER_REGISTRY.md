# Provider registration and selection

The host creates a `ProviderRegistry<F>` and registers each compiled provider's `ProviderDescriptor` and factory. The host chooses `F` as a function pointer, closure or enum of factories for different subsystems. Provider crates depend on `engine_core` and export their descriptor and constructor. The host links the desired crates through Cargo features and registers only those available in the build.

## Register a custom provider

The following example shows the host side of a renderer registration. Real factories can return a `Result` and the appropriate backend interface as those interfaces are implemented.

```rust
use engine_core::{
    CONTRACT_VERSION, ContractVersionRange, ProviderCapabilities, ProviderCapability,
    ProviderCategory, ProviderDescriptor, ProviderRegistry, Version,
};
use std::collections::BTreeSet;

struct MyRenderer;

fn create_renderer() -> MyRenderer {
    MyRenderer
}

fn register_renderer() -> Result<ProviderRegistry<fn() -> MyRenderer>, Box<dyn std::error::Error>> {
    let descriptor = ProviderDescriptor {
        id: "my_renderer".parse()?,
        version: Version::new(1, 0, 0),
        contract_versions: ContractVersionRange::new(CONTRACT_VERSION, Version::new(0, 2, 0))?,
        category: ProviderCategory::Renderer,
        required_host_services: BTreeSet::new(),
        capabilities: ProviderCapabilities {
            portable: BTreeSet::from([ProviderCapability::MeshRendering]),
            non_portable_extensions: BTreeSet::new(),
        },
        portability_notes: Vec::new(),
        unsupported_features: BTreeSet::new(),
        diagnostic_counters: BTreeSet::new(),
    };
    let mut registry = ProviderRegistry::new();
    registry.register(descriptor, create_renderer as fn() -> MyRenderer)?;
    Ok(registry)
}
```

The same provider ID can be registered in different categories, such as a renderer and a platform host. Duplicate registrations within one category and contradictory capability declarations are rejected. Provider extensions must use the owning provider's namespace.

## Select from project configuration

`ProviderConfig` deserializes from the project configuration. Its JSON form matches the following TOML structure.

```toml
[providers]
renderer = "my_renderer"

[requirements]
renderer = ["mesh_rendering"]
```

Call `registry.select(&config, &available_host_services)` before invoking any factory. It checks the engine contract version against each provider's supported range, required host services and requested capabilities. `SelectedProviders::get` returns the registration for a category. The caller can then invoke its factory.

Provider extensions use names such as `provider.my_renderer.debug_lines`. Unknown portable names are preserved during parsing and reported as unsupported. The observer UI bridge remains a tool configuration choice and cannot be selected through game project configuration.

`RegistryError` serializes to an object with a stable `code` field. For example, an unsupported requirement produces `{"code":"unsupported_capabilities","category":"renderer","provider":"my_renderer","missing":["instancing"]}`. Selection returns the first failure in deterministic category order. Missing capabilities for that selection are reported together.

The [registry tests](../engine/engine_core/tests/provider_registry.rs) exercise a compiled mock factory and a [project configuration](../engine/engine_core/tests/fixtures/provider_config.json).
