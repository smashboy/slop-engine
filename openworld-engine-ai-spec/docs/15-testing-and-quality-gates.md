# Testing and Quality Gates

## Quality gates for every slice

Before marking a slice complete:

1. Code is formatted.
2. Workspace or affected crates compile.
3. Relevant unit tests pass.
4. Relevant integration tests pass.
5. Slice-specific acceptance criteria are verified.
6. Documentation and status are updated.
7. Known limitations are recorded.

## Test categories

- Unit: pure functions, ID parsing, geometry, schedule selection, schema validation.
- Integration: world editor output loads in runtime; building slots resolve; NPC home/work references resolve.
- Simulation: fixed world clock and seed produce reproducible schedule/activity transitions.
- Serialization: TOML round trips where required; schema migrations are tested.
- Runtime/manual: viewport, input, streaming visuals, human-shaped placeholder rendering.
- Performance: measure after correctness; avoid premature optimization targets.

## Stage 1 integration scenario

Use one automated or repeatable test project:

- A small map with at least two districts.
- Connected roads/waypoints.
- Whitebox residential buildings and workplaces.
- Several NPCs with valid homes/workplaces and schedules.
- A player start point.

Test the following:

1. Project validation succeeds.
2. The world cooks/loads.
3. The player appears as a human-shaped character placeholder.
4. NPCs appear as human-shaped placeholders when active.
5. World cells load/unload without deleting persistent domain records.
6. World time advances deterministically.
7. NPCs select expected schedule activities.
8. NPCs can travel between home and workplace.
9. Distant NPCs can be represented abstractly and reactivated without losing identity/state.
10. Dead NPCs are not recreated by normal streaming.
11. Diagnostics explain a selected NPC's activity and simulation level.

## Error quality

Content errors should point to a source file and stable ID. Runtime failures should include subsystem and relevant identifiers. Avoid generic errors such as `invalid data` when the system can explain the actual problem.
