# SLICE-015 — Audio provider

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

003, 008, 010

## Goal

Implement normalized audio events and first Kira adapter.

## Non-goals

- N
- o
-  
- s
- o
- u
- n
- d
-  
- r
- e
- c
- o
- r
- d
- i
- n
- g
-  
- o
- r
-  
- c
- o
- n
- t
- e
- n
- t
-  
- a
- u
- t
- h
- o
- r
- i
- n
- g
-  
- t
- o
- o
- l
- s
- .

## Tasks

1. Implement audio event queue and stable Sound AssetIds.
2. Add Kira adapter for play/stop/loop/volume/pitch/spatial position.
3. Collect active voice and streaming diagnostics.

## Acceptance criteria

- [ ] Imported audio can be triggered by state-machine events.
- [ ] Audio provider passes conformance tests.
- [ ] Gameplay data has no Kira-native voice handles.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
