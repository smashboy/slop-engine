# `engine_runtime`

Composition root and host-owned runtime services.

`FixedTickDriver` converts frame deltas into due fixed simulation ticks while
retaining the sub-step remainder. For the same total elapsed duration, changing
how time is divided between frames does not change the tick count. This initial
driver has no catch-up limit, so hosts must account for long pauses that can
make a large number of ticks due.

The host still chooses the step duration, runs the ECS fixed-update schedule
once per emitted tick, and runs frame update according to the frame loop.

`ScopeTimer` provides named synchronous measurements. `RuntimePerformance`
aggregates frame and fixed-tick durations recorded by the host into sample
count, last, maximum, total, and average values. The current CLI does not start
a game runtime; its `project validate` command demonstrates a measured scope,
and `perf report` explains the host API available for frame/tick samples.
`FrameDiagnostics` reports the latest frame interval and its instantaneous FPS
for renderer debug overlays. Both renderer examples use the same runtime
diagnostic values.

`CellPreparationWorker<T>` runs one CPU-only preparation callback on a named
background thread. It deduplicates stable cell IDs until results are collected
and returns either prepared data or a diagnostic with the same `WorldCellId`.
The host polls completed packets and performs renderer uploads and unloads on
the renderer-owning thread. Dropping the worker drains queued jobs and joins
the thread.

`PhysicsRuntime` owns an `engine_physics::PhysicsWorld` and advances it through
`FixedTickDriver`. Create or destroy bodies through the runtime, call
`advance(frame_delta)` once per rendered frame, and read transforms after its
fixed steps to synchronize renderer or ECS state. The runtime re-exports body
descriptions and handles as engine-facing types.
