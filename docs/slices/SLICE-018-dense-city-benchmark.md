# SLICE-018 — Dense city benchmark

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

013, 015, 017

## Goal

Create benchmark scene that validates performance and object density.

## Non-goals

- D
- o
-  
- n
- o
- t
-  
- b
- u
- i
- l
- d
-  
- f
- u
- l
- l
-  
- o
- p
- e
- n
- -
- w
- o
- r
- l
- d
-  
- s
- t
- r
- e
- a
- m
- i
- n
- g
-  
- y
- e
- t
- .

## Tasks

1. Define exact reference hardware and render settings.
2. Create deterministic block from imported assets and prefabs.
3. Test instance/batch/collider/actor profiles.
4. Set p95 target and capture regressions.

## Acceptance criteria

- [ ] Benchmark is repeatable with fixed seed and route.
- [ ] Output reports all workload categories and frame percentiles.
- [ ] 60 FPS target is evaluated on named reference PC.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
