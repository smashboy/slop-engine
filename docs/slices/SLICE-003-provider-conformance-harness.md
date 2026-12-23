# SLICE-003 — Provider conformance harness

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

002

## Goal

Build test contracts and mock providers for renderer, physics, audio and platform.

## Non-goals

- D
- o
-  
- n
- o
- t
-  
- w
- r
- i
- t
- e
-  
- p
- r
- o
- d
- u
- c
- t
- i
- o
- n
-  
- r
- e
- n
- d
- e
- r
- i
- n
- g
-  
- o
- r
-  
- p
- h
- y
- s
- i
- c
- s
-  
- y
- e
- t
- .

## Tasks

1. Implement reusable contract test traits/fixtures.
2. Create deterministic test scenes and normalized tolerance comparisons.
3. Test create/update/destroy and error/shutdown paths.
4. Record provider descriptor/capability snapshot per test.

## Acceptance criteria

- [ ] Mock providers pass all contracts.
- [ ] A deliberately broken provider fails tests with useful diagnostics.
- [ ] Contract tests do not import native provider types.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
