# Slice 1.29 — World-Time Integration and Time Acceleration

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Connect NPC schedule evaluation to the global world clock and provide test-time acceleration.

## Dependencies

1.7, 1.26, 1.28

## Scope and implementation tasks

1. Ensure NPC schedule evaluation uses world time rather than wall-clock time.
2. Add configurable world-time rate and pause controls.
3. Update sky/ambient lighting and NPC schedule evaluation from the same time source.
4. Add deterministic fast-forward for tests and development.
5. Define how active NPC travel behaves when time is accelerated.

## Acceptance criteria

- [ ] Accelerating world time advances schedules and lighting together.
- [ ] Pausing world time stops schedule progression.
- [ ] Fast-forward can be reproduced in tests.
- [ ] No schedule code reads system clock directly.

## Explicitly out of scope

- Weather simulation, calendar/season simulation, or complex time-dependent game economies.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
