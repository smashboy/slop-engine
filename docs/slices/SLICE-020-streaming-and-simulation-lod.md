# SLICE-020 — Streaming and simulation LOD

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

018, 019

## Goal

Scale city beyond one dense block.

## Non-goals

- N
- o
-  
- b
- e
- s
- p
- o
- k
- e
-  
- h
- a
- n
- d
- -
- a
- u
- t
- h
- o
- r
- e
- d
-  
- l
- e
- v
- e
- l
-  
- e
- d
- i
- t
- o
- r
- .

## Tasks

1. Implement world cells and asynchronous asset streaming.
2. Implement active/reduced/dormant simulation tiers.
3. Persist marked state on unload/reload.
4. Add streaming and LOD diagnostics.

## Acceptance criteria

- [ ] Streaming does not reset persistent gameplay state.
- [ ] Distant actors use reduced update frequency.
- [ ] Benchmark captures include load hitches and memory residency.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
