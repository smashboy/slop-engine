# Instructions for AI Coding Agents

These rules apply to every agent and every implementation slice.

## Product boundaries

Build a focused single-player open-world RPG engine. Its defining capabilities are:

1. A stylized, early-2000s-inspired rendering direction.
2. Large, partitioned worlds with streaming and LOD.
3. A map-first world-building workflow with 2D authoring and a 3D viewport.
4. Persistent NPCs with schedules, activities, home/work assignments, and multiple simulation levels.
5. A shared character definition/assembly pipeline for player characters and NPCs.
6. A graph-based story/quest system, added in a later stage.
7. Data-driven content, persistent saves, scripting extensions, and inspectable runtime behavior.

Do not turn this into a universal engine. Do not add multiplayer, networking replication, VR, general-purpose 2D game support, or photorealistic rendering goals.

## Source of truth

- Product decisions: `docs/` and accepted ADRs in `decisions/`.
- Current implementation status: slice documents/status records and the actual codebase.
- Authored game content: source TOML and imported asset files.
- Cooked runtime data: generated artifacts; never hand-edit them.
- Runtime player/game persistence: SQLite save files.

If a specification conflicts with existing accepted code or an ADR, stop and report the conflict. Do not silently choose one.

## Architecture rules

- Core domain types should not depend on Raylib or Jolt implementation types.
- Rendering and physics integrations live behind engine-owned adapters.
- Systems communicate through typed events, commands, or explicit interfaces. Avoid direct cross-system calls that create cycles.
- Persistent IDs are stable across runs and independent of ECS entity allocation.
- ECS represents currently instantiated/simulated runtime entities, not the entire persistent world database.
- World cells, buildings, and NPC records must retain identity while runtime representations are unloaded.
- The renderer must not own gameplay state.
- The editor and runtime must share schemas and domain definitions.
- Source data is editable and diff-friendly; cooked data is optimized for runtime.

## Rust practices

- Use workspace-level dependency versions and centralize shared dependencies where appropriate.
- Avoid unnecessary crates and abstraction layers.
- Prefer small modules with a clear owner.
- Use `Result` for recoverable failures; avoid panics in normal content/runtime paths.
- Validate external and authored data at boundaries.
- Do not use global mutable state as a substitute for service ownership.
- Keep unsafe code isolated, documented, and justified.
- Avoid premature parallelism. Make thread ownership explicit, especially for Raylib/GPU operations.

## Data practices

- Use TOML for editable project, world, building, NPC, schedule, activity, material, and quest definitions.
- Use GLB/glTF for model interchange and KTX2 for cooked textures where appropriate.
- Use SQLite for player save data and persistent runtime state.
- Use compiled binary packages for large cooked world/chunk data when profiling or loading requirements justify them.
- Every authored definition must have a `schema_version` and stable `id` where applicable.
- References should use stable IDs rather than fragile relative names alone.
- Validation errors must identify the file, entity, field, and invalid reference whenever possible.
- Do not serialize internal ECS entity IDs as durable game identity.

## Stage 1 blockout rules

- Houses and other buildings are whitebox blockout geometry generated from map footprints, heights, and simple metadata.
- The player and NPCs must be recognizable human-shaped placeholders, not visible capsules or floating debug markers.
- Use a shared humanoid skeleton/rig convention for placeholder player and NPCs.
- Placeholder animation may be basic: idle, walk, and optionally run. Motion quality is secondary to correct movement and simulation.
- Use neutral materials and simple geometry. Avoid production-quality character customization assets, detailed facial modeling, final textures, complex interior art, and polished environmental art in Stage 1.
- NPC generator Stage 1 work focuses on definitions, compatibility rules, repeatable assembly, and a usable low-detail placeholder result. Production asset breadth comes later.

## Testing rules

Each slice should add the narrowest meaningful tests. Use:

- Unit tests for pure logic and data validation.
- Integration tests for cross-module contracts.
- Deterministic simulation tests for schedules and NPC transitions.
- Reproducible seeds for random character generation.
- Performance measurements for streaming/simulation only after correctness is established.
- Manual verification steps for editor/viewport interactions.

Do not add flaky tests based on wall-clock timing when a fixed clock or deterministic scheduler can be used.

## Documentation rules

Update docs when public contracts change. Each slice must record its implementation status and actual verification. Add an ADR for decisions that materially affect multiple systems or are expensive to reverse.
