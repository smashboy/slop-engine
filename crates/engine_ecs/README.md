# `engine_ecs`

Standalone ECS and schedule conventions built on `bevy_ecs`; this crate does
not depend on or initialize the full Bevy engine.

## Schedule phases

The host owns the world, clock, and main loop. It adds systems to the
`EngineSchedules` fields and invokes them at the documented lifecycle points:

1. `startup` once after initial world/resource setup;
2. `fixed_update` for each simulation tick chosen by the host;
3. `frame_update` once per rendered frame, after zero or more fixed ticks.

This is a phase convention, not a complete runtime scheduler. In particular,
this crate does not accumulate elapsed time, cap catch-up ticks, or coordinate
rendering and physics.

## Ownership and identity

Subsystems own components that represent their domain or runtime state. The
ECS crate owns its mechanics and foundational `Transform`/`Vec3` types. These
types contain no Raylib or Jolt types. ECS `Entity` values identify temporary
runtime allocations only and must not be saved as durable game identity.
Persistent records use stable domain IDs and can outlive ECS entities; NPC
identity follows [ADR-003](../../openworld-engine-ai-spec/decisions/ADR-003-persistent-npc-records-separate-from-ecs.md).
