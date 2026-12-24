# Slice 1.25 — Home and Workplace Assignment

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Resolve NPC home and workplace references against building units and workplace slots.

## Dependencies

1.13, 1.24

## Scope and implementation tasks

1. Add home building/unit and workplace building/slot references to NPC records.
2. Validate that referenced buildings and slots exist and are compatible.
3. Allow unassigned/dummy buildings and empty slots.
4. Provide editor/CLI views for NPC assignments.
5. Add query helpers to resolve an NPC destination to a world position/entrance.

## Acceptance criteria

- [ ] NPC home/work references resolve to valid world objects.
- [ ] Invalid assignments are caught during validation.
- [ ] NPCs can be assigned to building units and workplace slots without hardcoded coordinates.
- [ ] Unassigned decorative buildings remain valid.

## Explicitly out of scope

- Employee capacity simulation, housing economy, interior pathfinding, or automated city population.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
