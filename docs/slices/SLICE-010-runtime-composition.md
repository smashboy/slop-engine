# SLICE-010 — Runtime composition and fixed-step loop

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

006, 008, 009

## Goal

Compose scene objects, render extraction, world updates and fixed-step phases.

## Non-goals

- D
- o
-  
- n
- o
- t
-  
- a
- d
- d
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
- o
- r
-  
- c
- i
- t
- y
- -
- s
- c
- a
- l
- e
-  
- L
- O
- D
-  
- y
- e
- t
- .

## Tasks

1. Implement engine loop and phase order.
2. Extract immutable RenderFrame snapshots from world state.
3. Sync asset readiness and runtime handles.
4. Implement update frequency tiers and event queue.

## Acceptance criteria

- [ ] A loaded scene displays and updates.
- [ ] Renderer does not query ECS directly.
- [ ] Frame phase timings are recorded.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
