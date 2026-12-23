# SLICE-013 — Physics provider: Jolt

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md`
- `SLICES_INDEX.md`

## Dependencies

003, 009, 010

## Goal

Implement `PhysicsBackend` using Jolt Physics via a Rust wrapper isolated in `provider-physics-jolt`. The first binding candidate is `oxijolt`.

## Non-goals

- Do not expose Jolt, `oxijolt`, `joltc` or `BodyId` types in project schemas or public engine contracts.
- Do not add vehicle or ragdoll gameplay systems before the portable body/query contract works.
- Do not implement a second physics provider here.

## Tasks

1. Compile the binding on the initial target OS/architectures; record native toolchain/build/link requirements and licenses.
2. Create/destroy normalized bodies and colliders; map native IDs to stable `EntityId` values.
3. Implement fixed-step simulation, ray/shape queries, collision layers and normalized contact/activation events.
4. Implement common-state snapshot/restore and a migration report.
5. Add character-controller and vehicle capability probes; expose them as provider capabilities only after tests pass.
6. Capture step time, body count, active body count, pair/contact counts and memory.

## Acceptance criteria

- [ ] Jolt binding builds and runs on each declared initial target.
- [ ] Static/dynamic/kinematic body and query scenarios pass.
- [ ] Character controller is validated or reported unsupported.
- [ ] 500 and 2,000 body tests produce repeatable captures.
- [ ] Physics provider passes the common conformance suite.

## Stop conditions

If the selected Rust wrapper cannot be built or lacks required capabilities, do not leak a workaround into core. Evaluate a different Jolt wrapper or direct JoltC integration within this adapter and record the choice.
