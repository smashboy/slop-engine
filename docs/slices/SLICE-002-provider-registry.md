# SLICE-002 — Provider registry and capability model

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

001

## Goal

Register providers, select them from config, verify versions and required capabilities.

## Non-goals

- N
- o
-  
- d
- y
- n
- a
- m
- i
- c
-  
- l
- i
- b
- r
- a
- r
- y
-  
- l
- o
- a
- d
- i
- n
- g
-  
- o
- r
-  
- h
- o
- t
-  
- s
- w
- a
- p
- .

## Tasks

1. Implement ProviderRegistry and ProviderConfig.
2. Implement API-version compatibility and capability validation.
3. Return structured errors for missing provider, incompatible version and unsupported feature.
4. Document how custom provider crates register.

## Acceptance criteria

- [ ] A test project selects a compiled mock provider by ID.
- [ ] Unavailable providers fail before runtime startup.
- [ ] Unsupported requirements produce stable machine-readable errors.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
