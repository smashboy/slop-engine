# `engine_runtime`

Composition root and host-owned runtime services.

`FixedTickDriver` converts frame deltas into due fixed simulation ticks while
retaining the sub-step remainder. For the same total elapsed duration, changing
how time is divided between frames does not change the tick count. This initial
driver has no catch-up limit, so hosts must account for long pauses that can
make a large number of ticks due.

The host still chooses the step duration, runs the ECS fixed-update schedule
once per emitted tick, and runs frame update according to the frame loop.
