# `engine_core`

Backend-independent contracts shared across engine subsystems.

## Time

- `FrameTime` records real elapsed duration and the latest frame delta.
- `FixedTime` records completed simulation ticks and their fixed-step elapsed
  duration.
- `WorldTime` records in-game elapsed seconds advanced by real time times a
  non-negative acceleration scalar.
- `WorldClock` tracks a repeating 24-hour day from a configured real day
  length, with deterministic advance, pause, and time-scale controls.
- `engine_runtime::FixedTickDriver` accumulates frame durations and emits the
  number of complete fixed steps due.

## Events and commands

Use `EventQueue<E>` for typed facts that have already happened and
`CommandQueue<C>` for typed requests that an owning subsystem must handle.
Each queue is FIFO and single-consumer. Ordering is guaranteed within a queue;
there is no ordering between queues of different types. A command is not an
event and its submission does not imply that the requested action succeeded.
