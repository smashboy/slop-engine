# SLICE-011 — AI read/inspect protocol

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

010

## Goal

Expose safe read-only AI tools using versioned local JSON-RPC.

## Non-goals

- N
- o
-  
- m
- u
- t
- a
- t
- i
- o
- n
- s
- ,
-  
- s
- h
- e
- l
- l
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
- e
- x
- t
- e
- r
- n
- a
- l
-  
- n
- e
- t
- w
- o
- r
- k
-  
- c
- a
- l
- l
- s
- .

## Tasks

1. Implement protocol version handshake.
2. Expose project/scene/assets/runtime/diagnostic inspection.
3. Use paging, filters and bounded payload sizes.
4. Add JSON schema and protocol tests.

## Acceptance criteria

- [ ] External test client can inspect scene and runtime.
- [ ] Responses contain stable IDs and structured errors.
- [ ] Protocol contains no provider-specific native fields.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
