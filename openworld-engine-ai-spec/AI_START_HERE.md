# AI Start Here

You are an implementation agent working on a focused Rust open-world RPG engine. Treat this repository as the source of product and architecture requirements.

## First task

Implement **Stage 0, Slice 0.1 — Rust workspace and crate boundaries** only.

Before editing code:

1. Read `AGENTS.md`.
2. Read the product vision, scope/non-goals, architecture overview, crate architecture, and the exact slice document.
3. Inspect the existing repository. Preserve existing work; do not overwrite or recreate files without understanding them.
4. Write a short implementation plan naming files to create/change and tests to run.

Then implement the slice, run formatting, compilation, and applicable tests, and update the slice status with what was actually verified.

## Hard project constraints

- Language: Rust.
- Rendering foundation: Raylib. Keep Raylib calls behind engine-owned interfaces.
- Physics: Jolt Physics behind an engine-owned physics interface.
- Target: single-player, third-person, open-world RPGs.
- Stage 1 is a blockout. The visible player and NPCs must be human-shaped placeholders; whitebox geometry is used for houses/buildings.
- The 2D world map is authoritative for world planning data. The 3D viewport visualizes and refines that data; it must not become a competing source of truth.
- Persistent NPC identity must not be the same thing as a transient ECS entity ID.
- NPC simulation must not depend on whether a character mesh is currently loaded or rendered.
- Authored game content uses versioned TOML source files. Do not make JSON the primary content format.
- Runtime save data uses SQLite, one database per save slot is the initial design.
- Build a narrow engine. Do not add unrelated general-purpose features.
- Do not implement future-stage features early unless a slice explicitly requires an interface or contract for them.

## Implementation discipline

- One slice per task/PR whenever practical.
- Do not claim unimplemented functionality exists.
- Do not invent APIs in other crates; inspect current code and documented contracts first.
- Do not broaden a slice's scope without documenting why.
- Add tests for behavior, serialization, validation, and integration where applicable.
- Prefer explicit types and stable IDs over stringly typed hidden conventions.
- Keep errors actionable: include the asset/entity ID and relevant field or file when possible.
- Expose useful diagnostics for systems that can fail or make decisions.
- Keep public interfaces small and documented.
- Avoid circular crate dependencies.
- Record architectural changes in `decisions/`.

## Completion report format

At the end of each slice, report:

- Implemented:
- Not implemented / deferred:
- Files changed:
- Tests and commands run:
- Acceptance criteria passed/failed:
- Known limitations:
- Recommended next slice:

Never mark a slice complete if an acceptance criterion is unverified.
