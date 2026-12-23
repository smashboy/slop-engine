# SLICE-002 — Completion report

**Slice** SLICE-002  
**Status** complete  
**Commit/revision** No commit created. The workspace has no Git metadata.

## Files changed

- `engine/engine_core/src/registry.rs` adds registration, configuration selection and structured validation errors.
- `engine/engine_core/src/provider.rs` and `lib.rs` expose capability names and registry types.
- `engine/engine_core/tests/provider_registry.rs` and its JSON/TOML fixtures cover selection and failures.
- `Cargo.toml`, `engine/engine_core/Cargo.toml` and `Cargo.lock` add TOML as a test dependency.
- `docs/PROVIDER_REGISTRY.md` documents custom provider registration. Dependency notes, inventory, the README and slice status were updated.

## Providers and versions

No native game providers were added. Tests use a compiled mock factory. TOML 1.2.3 is used for configuration tests. The lockfile and [dependency inventory](../DEPENDENCY_INVENTORY.md) record transitive versions.

## Commands run

```text
cargo fmt --all -- --check
python scripts/check_boundaries.py
python -m unittest discover -s scripts/tests -v
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p engine_host --no-default-features --locked
cargo check -p engine_host --all-features --locked
```

## Tests and outputs

All commands passed on Windows x64 with Rust 1.100.1. Six registry tests cover mock selection, unavailable providers, incompatible versions, host services, invalid registrations, configuration parsing and machine-readable errors. JSON and TOML configuration round-trips passed. Workspace tests, Clippy and the three Python boundary tests passed.

## Acceptance criteria

- **Pass** — A project configuration selected and invoked a compiled mock factory by provider ID.
- **Pass** — Missing and incompatible providers failed before factory invocation.
- **Pass** — Unsupported requirements returned a serializable `unsupported_capabilities` error with a sorted list of missing names.

## Known limitations and portability notes

Selection validates against the engine's `CONTRACT_VERSION` and the host services supplied by the caller. Factories are caller-defined so the host can use subsystem interfaces as they are implemented. Linux and the declared Rust 1.85 minimum remain unverified locally.

## Out-of-scope work intentionally not done

No dynamic library loading, hot swapping, native provider implementation or conformance harness was added.
