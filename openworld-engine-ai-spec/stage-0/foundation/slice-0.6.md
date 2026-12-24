# Slice 0.6 — TOML Schemas and Asset Identity

**Status:** Not started  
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

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
