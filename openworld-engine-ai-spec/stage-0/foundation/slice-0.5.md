# Slice 0.5 — Engine Clock and Typed Event Bus

**Status:** Complete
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

### Implemented

- Added `FrameTime`, `FixedTime`, and `WorldTime` primitives to `engine_core`; world time advances deterministically using a validated non-negative acceleration scalar.
- Added `FixedTickDriver` to `engine_runtime`, which retains frame-time remainder and reports due fixed ticks.
- Added separate typed FIFO `EventQueue<E>` and `CommandQueue<C>` APIs. Events describe facts; commands represent requests for an owning subsystem to handle.
- Documented single-consumer behavior, FIFO ordering within a typed queue, and the absence of ordering guarantees across separate queues.
- Added integration tests under `engine_runtime/tests` for frame-jitter-independent tick counts, deterministic world time, typed event/command queues, and invalid zero-step rejection.

### Files changed

- `crates/engine_core/src/lib.rs`
- `crates/engine_core/src/event.rs`
- `crates/engine_core/src/time.rs`
- `crates/engine_core/README.md`
- `crates/engine_runtime/Cargo.toml`
- `crates/engine_runtime/src/lib.rs`
- `crates/engine_runtime/tests/clock_events.rs`
- `crates/engine_runtime/README.md`
- Root `README.md`
- This slice status record

### Verification

- `cargo fmt --all` — passed
- `cargo test -p engine_runtime` — passed; 4 integration tests and doc tests passed

### Acceptance criteria

- [x] Same total real time divided into different frame durations produces the same number of fixed simulation ticks.
- [x] A typed event can be published and received.
- [x] World time advances deterministically in tests using an acceleration scalar.
- [x] Event ordering and queue semantics are documented; commands have separate APIs and semantics.

### Known limitations

- The fixed-tick driver has no catch-up cap; long pauses can produce many due ticks.
- Event and command queues are typed per queue and single-consumer; fan-out subscriptions and cross-type ordering are not provided.
- World time is elapsed seconds only; calendar/date semantics are deferred.

### Recommended next slice

- Slice 0.6 — TOML Schemas and Asset Identity
