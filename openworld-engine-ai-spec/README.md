# Focused Open-World RPG Engine — AI Development Specification

This repository is the working specification for a Rust-based, single-player open-world RPG engine built around **Raylib** for rendering/window/input foundations and **Jolt Physics** for physics. It is intentionally focused on a specific class of games rather than being a general-purpose engine.

The target games are third-person, open-world RPGs with persistent NPCs, branching stories, character customization, vehicles/interiors as later capabilities, and a stylized visual direction inspired by early-2000s 3D open-world games.

## Start here

1. Read [`AI_START_HERE.md`](AI_START_HERE.md).
2. Read [`AGENTS.md`](AGENTS.md) and follow its implementation rules.
3. Read [`docs/01-product-vision.md`](docs/01-product-vision.md), [`docs/02-scope-and-non-goals.md`](docs/02-scope-and-non-goals.md), and [`docs/03-architecture-overview.md`](docs/03-architecture-overview.md).
4. Start with Stage 0, Slice 0.1. Do not skip foundation slices.
5. Implement only one slice at a time. Complete its acceptance criteria before moving on.

## Important Stage 1 clarification

Stage 1 is a **functional blockout**, not a production-art milestone:

- The player is a recognizable human-shaped placeholder with a humanoid skeleton/proportions, not a capsule used as the visible character.
- NPCs use the same human-shaped placeholder character pipeline.
- Characters may use simple placeholder meshes, flat/neutral materials, and basic placeholder animations. They do not need final-quality faces, clothing, hair, or animation polish.
- Buildings use a whitebox level-design approach: simple blockout geometry based on footprints, heights, entrances, and floor/unit metadata.
- The purpose is to validate world partitioning, streaming, map editing, building assignments, time schedules, navigation, and NPC simulation.

Do not interpret the Stage 1 placeholder assets as permission to build the final art pipeline prematurely.

## Stage 1 target demonstration

A small walkable town, approximately 500 × 500 metres as an initial test target, containing several districts, roads, 20–40 whitebox buildings, and roughly 30–50 simulated NPCs. The player can walk through it. NPCs have homes and workplaces, follow day/night schedules, navigate between destinations, and switch between abstract, simplified, and active simulation according to distance and relevance.

The counts and dimensions are test targets, not engine limits.

## Repository layout

- `docs/` — product, architecture, systems, data, testing, and tooling specifications.
- `roadmap/` — staged development roadmap.
- `stage-0/` — foundation slices.
- `stage-1/` — detailed POC slices, grouped by subsystem.
- `stage-2/` through `stage-5/` — later-stage scope and slice outlines.
- `templates/` — reusable slice and architecture-decision templates.
- `decisions/` — initial architectural decision records.

## Status conventions

Every slice starts as `Not started`. Change its `STATUS.md` or the slice status only after implementation and verification. A slice is not complete merely because code compiles; its acceptance criteria and tests must pass.
