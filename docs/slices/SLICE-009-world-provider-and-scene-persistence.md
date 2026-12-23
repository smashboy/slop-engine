# SLICE-009 — World provider and scene persistence

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

001, 002, 003

## Goal

Implement world storage behind WorldBackend and persist scene/entity/component data.

## Non-goals

- Do not expose hecs or other ECS handles to project files.

## Tasks

1. Benchmark hecs against one alternative on the target component mix.
2. Implement stable EntityId mapping and component registration.
3. Implement dynamic schema sidecar storage and native hot component path.
4. Implement versioned scene/prefab serialization.

## Acceptance criteria

- [x] Save/load preserves IDs, hierarchy and component schemas.
- [x] Dynamic components can be inspected without recompilation.
- [x] World provider passes its conformance tests.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
