# SLICE-017 — Diagnostics and capture

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

003, 010, 016

## Goal

Implement normalized performance capture and comparison.

## Non-goals

- N
- o
-  
- A
- I
- -
- g
- e
- n
- e
- r
- a
- t
- e
- d
-  
- a
- u
- t
- o
- m
- a
- t
- i
- c
-  
- f
- i
- x
- e
- s
-  
- w
- i
- t
- h
- o
- u
- t
-  
- e
- v
- i
- d
- e
- n
- c
- e
- .

## Tasks

1. Use tracing spans/events and bounded buffers.
2. Capture CPU/GPU/system/provider metrics and scene/build metadata.
3. Add frame selection, p50/p95/p99, top systems/providers and capture diff.
4. Record capture overhead.

## Acceptance criteria

- [ ] Same deterministic scenario produces readable capture.
- [ ] Capture comparison links project revision and provider versions.
- [ ] Capture overhead stays within agreed budget and is reported.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
