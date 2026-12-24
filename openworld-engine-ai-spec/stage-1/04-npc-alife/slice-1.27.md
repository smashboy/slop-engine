# Slice 1.27 — Waypoint Navigation Between Destinations

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Allow active NPCs to move between building entrances and points using a simple waypoint graph.

## Dependencies

1.10, 1.12, 1.25, 0.3

## Scope and implementation tasks

1. Define waypoint nodes and edges or derive a simple pedestrian graph from authored roads/paths.
2. Associate buildings with entrance/arrival points.
3. Implement path query and route following for active NPCs.
4. Add basic movement speed and arrival tolerance.
5. Expose path and failure diagnostics in the viewport.

## Acceptance criteria

- [ ] Active NPC can travel between a home entrance and workplace entrance.
- [ ] Route requests are deterministic for a fixed graph and tie-breaking rule.
- [ ] Unreachable destination produces a diagnostic instead of an infinite movement loop.
- [ ] NPC follows a path with correct facing/ground contact.

## Explicitly out of scope

- Dynamic navmesh, crowd avoidance, traffic, complex indoor navigation, or advanced route costs.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
