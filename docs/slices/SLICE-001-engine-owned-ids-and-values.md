# SLICE-001 — Engine-owned IDs and value types

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

000

## Goal

Define stable IDs, math/value types, units, errors and capability data owned by engine core.

## Non-goals

- D
- o
-  
- n
- o
- t
-  
- c
- h
- o
- o
- s
- e
-  
- a
- n
-  
- E
- C
- S
-  
- c
- r
- a
- t
- e
-  
- o
- r
-  
- l
- e
- a
- k
-  
- g
- l
- a
- m
- /
- n
- a
- l
- g
- e
- b
- r
- a
- /
- r
- a
- y
- l
- i
- b
-  
- t
- y
- p
- e
- s
- .

## Tasks

1. Implement ProjectId, EntityId, AssetId, PrefabId, ComponentTypeId, BehaviorId.
2. Implement opaque runtime handles with generation checks.
3. Define engine Vec2/Vec3/Quat/Transform/Bounds types or a consciously frozen math contract.
4. Define normalized ProviderDescriptor and ProviderCapabilities.

## Acceptance criteria

- [ ] IDs serialize/deserialize and survive save/load.
- [ ] Runtime handles cannot be serialized as persistent identity.
- [ ] No external math crate type appears in public project schema.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
