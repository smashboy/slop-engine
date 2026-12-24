# Slice 0.3 — Jolt Physics Adapter

**Status:** Not started  
**Stage:** Stage 0  
**Goal:** Integrate Jolt behind an engine-owned physics API and prove basic rigid-body simulation.

## Dependencies

0.1

## Scope and implementation tasks

1. Evaluate available Rust Jolt bindings with a minimal build and simulation prototype.
2. Choose a binding based on maintenance, platform support, API coverage, and build complexity; record the decision in an ADR.
3. Define engine-owned physics types for handles, body descriptions, transforms, collision layers, and query results.
4. Implement create/destroy body, fixed-step update, transform retrieval, and a simple ground/collision test.
5. Document coordinate system, units, ownership, and thread constraints.

## Acceptance criteria

- [ ] A dynamic body falls and collides with a static ground body.
- [ ] Gameplay/world domain code does not use raw Jolt binding types.
- [ ] Physics updates using an explicit timestep.
- [ ] Coordinate and unit conventions are tested.

## Explicitly out of scope

- Full character controller, vehicles, ragdolls, or advanced physics materials.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
