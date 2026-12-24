# Slice 0.5 — Engine Clock and Typed Event Bus

**Status:** Not started  
**Stage:** Stage 0  
**Goal:** Establish real time, fixed simulation time, world time primitives, and typed event/command conventions.

## Dependencies

0.1, 0.4

## Scope and implementation tasks

1. Define separate frame/real time, fixed simulation time, and in-game world time concepts.
2. Implement a fixed-step accumulator or a testable fixed-tick driver.
3. Implement typed event publication/consumption for a small test event.
4. Distinguish commands from events in APIs and documentation.
5. Add deterministic clock advancement for tests; world-time acceleration can be a simple scalar at this stage.

## Acceptance criteria

- [ ] A test advances a fixed number of simulation ticks independent of frame-time jitter.
- [ ] A typed event can be published and received.
- [ ] World time can be advanced deterministically in tests.
- [ ] Event ordering and queue semantics are documented.

## Explicitly out of scope

- NPC schedules, story event graph, or a complex distributed event system.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
