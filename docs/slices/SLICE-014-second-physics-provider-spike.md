# SLICE-014 — Second physics provider spike: Rapier

**Status** skipped for now. The project is focusing on Jolt as its first physics provider.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md`
- `SLICES_INDEX.md`

## Dependencies

013

## Goal

Add Rapier as a portability test implementation of the same `PhysicsBackend` contract after the Jolt baseline is working.

## Non-goals

- Do not replace the Jolt baseline without benchmark and migration evidence.
- Do not require identical solver results; use documented tolerances.
- Do not leak Rapier types beyond its adapter.

## Tasks

1. Implement only the common portable body/collider/query/joint capabilities.
2. Run the same `PhysicsScenario` fixtures used by Jolt.
3. Compare body lifecycle, queries, contacts, fixed-step behavior, snapshot conversion and performance.
4. Report unsupported Jolt-specific capabilities honestly.

## Acceptance criteria

- [ ] Same portable scenario runs in both providers within declared tolerances.
- [ ] Provider capability differences are reported before launch.
- [ ] Project files and AI protocol do not change to select the provider.
