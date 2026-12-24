# Slice 0.6 — TOML Schemas and Asset Identity

**Status:** Complete
**Stage:** Stage 0  
**Goal:** Load and validate a small versioned TOML definition with stable IDs.

## Dependencies

0.1

## Scope and implementation tasks

1. Choose TOML parsing/serialization support and define a minimal schema version convention.
2. Define a stable ID type or validated ID wrapper for project content.
3. Implement loading and validation of one example project definition.
4. Report parse/validation errors with source path and field context where possible.
5. Document source data versus future cooked data.

## Acceptance criteria

- [ ] Valid TOML content loads into typed Rust data.
- [ ] Invalid/missing fields produce actionable errors.
- [ ] Duplicate IDs are detected within the implemented registry scope.
- [ ] Example files are checked into the repository and documented.

## Explicitly out of scope

- Complete asset importer, binary cooker, or every future domain schema.

## Completion record

### Implemented

- Added `engine_assets` with Serde/TOML support and a version-1 project manifest (`schema_version`, stable project ID, name, and asset entries).
- Added a validated `ContentId` type using lowercase dot-separated stable IDs, independent of filesystem paths and ECS IDs.
- Added project loading and validation for schema version, required fields, empty values, malformed IDs, and duplicate asset IDs. Errors include the source path/label and field context.
- Added a checked-in minimal project manifest and documented editable TOML source versus future generated/cooked runtime data.

### Files changed

- `Cargo.toml` and `Cargo.lock`
- `crates/engine_assets/Cargo.toml`
- `crates/engine_assets/src/lib.rs`
- `crates/engine_assets/tests/project_loader.rs`
- `crates/engine_assets/README.md`
- `examples/minimal-project/project.toml`
- Root `README.md`
- This slice status record

### Verification

- `cargo fmt --all` — passed
- `cargo test -p engine_assets` — passed; 6 integration tests passed
- `cargo check -p engine_assets -p engine_runtime -p engine_cli --all-targets` — passed for the new asset and CLI dependency path.
- The checked-in example manifest was loaded both by the crate integration test and the CLI acceptance test.

### Acceptance criteria

- [x] Valid versioned TOML loads into typed Rust data.
- [x] Invalid and missing fields return actionable diagnostics with source and field context.
- [x] Duplicate asset IDs are detected within one project registry.
- [x] A documented example project file is checked in.

### Known limitations

- The initial project schema only declares source asset IDs, kinds, and paths. It does not resolve references, require source files to exist, or cook runtime data.
- Only schema version 1 is supported; other versions fail clearly and no migration is provided yet.

### Recommended next slice

- Slice 0.7 — CLI, Logging, and Profiling Skeleton
