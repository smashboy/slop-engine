# Slice 1.13 — Residential Units and Workplace Slots

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Add building metadata for NPC homes, residential units, work roles, and employee slots.

## Dependencies

1.12

## Scope and implementation tasks

1. Extend building templates/instances with residential unit definitions and workplace slots.
2. Give units and slots stable IDs scoped to their building or globally namespaced.
3. Allow decorative buildings with no units/slots.
4. Allow empty residential units and unfilled workplace slots.
5. Validate duplicate slot IDs and invalid capacity/role configuration.

## Acceptance criteria

- [ ] A residential building can expose multiple unit slots.
- [ ] A workplace can expose one or more job/employee slots.
- [ ] Decorative buildings can have no NPC assignment metadata.
- [ ] Slot data is saved and visible in the inspector/map overlay.

## Explicitly out of scope

- NPC schedules, employee simulation, actual interior navigation, or economic simulation.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
