# SLICE-019 — Backend swap regression

## Context

This slice is one independently verifiable unit in the v0.4 implementation roadmap. The engine uses engine-owned contracts and replaceable providers. Never leak external crate types into public project data or AI protocol.

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md` where relevant
- `SLICES_INDEX.md`

## Dependencies

007, 014, 018

## Goal

Prove render and physics provider changes do not rewrite project files.

## Non-goals

- N
- o
-  
- l
- i
- v
- e
-  
- m
- i
- d
- -
- f
- r
- a
- m
- e
-  
- h
- o
- t
-  
- s
- w
- i
- t
- c
- h
- i
- n
- g
- .

## Tasks

1. Switch renderer provider, rebuild GPU cache and run same scene.
2. Switch physics provider from portable checkpoint.
3. Emit migration/portability reports for missing features.
4. Run same test suite and compare outputs.

## Acceptance criteria

- [ ] Project and AI protocol files remain byte-identical across provider switches.
- [ ] Renderer switching rebuilds cache and resumes.
- [ ] Physics switch reports unsupported/lossy features; no silent data loss.

## Deliverables

- Code and tests limited to this slice.
- Updated provider/version notes if a dependency was added or changed.
- Completion report using the template in `README.md`.

## Stop conditions

Stop and report a blocker if a required upstream capability does not exist, a provider violates the engine contract, a test cannot be made deterministic, or a design change would alter an accepted ADR. Do not silently work around the contract.
