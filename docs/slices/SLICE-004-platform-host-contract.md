# SLICE-004 — Platform host contract

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

003

## Goal

Define headless host, event/input types and optional window/surface ownership.

## Non-goals

- D
- o
-  
- n
- o
- t
-  
- a
- s
- s
- u
- m
- e
-  
- w
- i
- n
- i
- t
-  
- i
- s
-  
- m
- a
- n
- d
- a
- t
- o
- r
- y
-  
- f
- o
- r
-  
- e
- v
- e
- r
- y
-  
- r
- e
- n
- d
- e
- r
- e
- r
- .

## Tasks

1. Implement PlatformBackend API and HeadlessPlatform.
2. Add first window host spike with winit.
3. Document host-owned vs renderer-owned window model.
4. Define normalized keyboard, pointer and gamepad event formats.

## Acceptance criteria

- [ ] Headless runtime tests execute without a window.
- [ ] winit host can open/close a window and forward events.
- [ ] Raylib provider can declare bundled window/event-loop ownership without changing core contracts.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
