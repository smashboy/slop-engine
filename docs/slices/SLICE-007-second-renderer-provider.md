# SLICE-007 — Second renderer provider portability proof

**Status** skipped for now. The project is focusing on Raylib as its first renderer.

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

006

## Goal

Implement a second RendererBackend and prove project portability.

## Non-goals

- N
- o
-  
- c
- h
- a
- n
- g
- e
- s
-  
- t
- o
-  
- p
- r
- o
- j
- e
- c
- t
-  
- f
- o
- r
- m
- a
- t
-  
- o
- r
-  
- A
- I
-  
- p
- r
- o
- t
- o
- c
- o
- l
-  
- t
- o
-  
- s
- u
- p
- p
- o
- r
- t
-  
- s
- e
- c
- o
- n
- d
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

1. Implement second renderer provider from comparison spike.
2. Use same RenderFrame and asset source IDs.
3. Add capability validation and renderer switching in runtime profile.
4. Document material/shader capability differences.

## Acceptance criteria

- [ ] Identical project loads with both renderers.
- [ ] No project file or AI protocol changes required.
- [ ] Differences are reported through capability/portability report, not silent fallbacks.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
