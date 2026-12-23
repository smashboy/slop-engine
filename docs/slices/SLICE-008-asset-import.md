# SLICE-008 — Asset IDs and external import

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

001, 006

## Goal

Import external GLB and texture/audio source metadata into stable engine assets.

## Non-goals

- N
- o
-  
- m
- o
- d
- e
- l
- l
- i
- n
- g
- ,
-  
- U
- V
-  
- e
- d
- i
- t
- i
- n
- g
- ,
-  
- t
- e
- x
- t
- u
- r
- e
-  
- p
- a
- i
- n
- t
- i
- n
- g
- ,
-  
- r
- i
- g
- g
- i
- n
- g
-  
- o
- r
-  
- a
- n
- i
- m
- a
- t
- i
- o
- n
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
- .

## Tasks

1. Implement importer provider interface.
2. Implement GLB/GLTF import metadata using gltf crate.
3. Extract bounds, materials, skeleton/clip metadata and source hashes.
4. Add asset preview data.
5. Add disposable renderer cache upload path.

## Acceptance criteria

- [x] A supplied GLB loads and previews.
- [x] AssetIds survive reload and source paths can be moved through project-relative mapping.
- [x] Importer reports unsupported material/animation data explicitly.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
