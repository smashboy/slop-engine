# Slice 1.26 — Activity Definitions and Daily Schedules

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Implement deterministic world-time schedules and a small set of NPC activities.

## Dependencies

0.5, 1.7, 1.24, 1.25

## Scope and implementation tasks

1. Define activity IDs and schedule schemas in TOML.
2. Implement weekday schedule intervals and a simple default schedule.
3. Support sleep, work, leisure, travel, wait, and return-home activities at minimum.
4. Resolve interval boundaries and schedule transitions deterministically.
5. Expose current/next activity and transition reason for inspection.

## Acceptance criteria

- [ ] World-time advancement selects the expected activity for test schedules.
- [ ] Boundary conditions (start/end/midnight) are tested.
- [ ] Schedule can reference home/work destinations by stable ID.
- [ ] Activity transition diagnostics explain why the activity changed.

## Explicitly out of scope

- Utility AI, dynamic needs, complex interruption priorities, or relationship-driven activity selection.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
