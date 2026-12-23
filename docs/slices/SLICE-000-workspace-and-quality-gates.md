# SLICE-000 — Workspace and quality gates

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

none

## Goal

Create a compiling Cargo workspace with core/provider crate boundaries, formatting, linting and test commands.

## Non-goals

- D
- o
-  
- n
- o
- t
-  
- i
- m
- p
- l
- e
- m
- e
- n
- t
-  
- r
- u
- n
- t
- i
- m
- e
-  
- s
- y
- s
- t
- e
- m
- s
-  
- o
- r
-  
- s
- e
- l
- e
- c
- t
-  
- f
- i
- n
- a
- l
-  
- r
- e
- n
- d
- e
- r
- e
- r
- /
- p
- h
- y
- s
- i
- c
- s
-  
- p
- r
- o
- v
- i
- d
- e
- r
- .

## Tasks

1. Create crates listed in BACKEND_CONTRACTS.md.
2. Add cargo fmt, clippy and unit-test CI.
3. Add dependency-boundary check: core/project/protocol/diagnostics cannot depend on provider crates.
4. Add feature flags for optional providers without implementing them.

## Acceptance criteria

- [ ] Clean cargo check for default feature set.
- [ ] CI verifies forbidden dependency edges fail.
- [ ] Workspace can compile with no renderer/physics providers linked (headless test host).

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
