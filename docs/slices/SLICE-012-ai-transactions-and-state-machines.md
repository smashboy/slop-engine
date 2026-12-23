# SLICE-012 — AI transactions and state machines

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

011

## Goal

Allow AI to patch scenes and create validated state-machine behaviours.

## Non-goals

- N
- o
-  
- a
- r
- b
- i
- t
- r
- a
- r
- y
-  
- R
- u
- s
- t
-  
- e
- x
- e
- c
- u
- t
- i
- o
- n
-  
- o
- r
-  
- L
- L
- M
-  
- c
- a
- l
- l
- s
-  
- i
- n
-  
- s
- i
- m
- u
- l
- a
- t
- i
- o
- n
-  
- l
- o
- o
- p
- .

## Tasks

1. Implement prepare/validate/diff/commit/journal/undo flow.
2. Define state-machine schema, typed vars, transitions, events and action set.
3. Implement deterministic interpreter with instruction/time budget.
4. Add semantic operations such as place_prefab and populate_block.

## Acceptance criteria

- [ ] Failed mutations leave project unchanged.
- [ ] Committed changes are reversible via compensating revision.
- [ ] Invalid state machines fail validation with exact path/reason.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
