# engine_physics

Engine-owned rigid-body API backed by `oxijolt` and Jolt Physics 5.7. Jolt body IDs and math types stay private to this crate. `BodyHandle` is an engine-local body reference, not a persistent world or gameplay ID.

## Coordinate and unit convention

- Right-handed world coordinates, with +Y up.
- Positions, lengths, and shape extents use metres.
- Linear velocity uses metres per second; angular quantities use radians and radians per second.
- Simulation steps receive an explicit duration in seconds. Call the adapter from the engine's fixed simulation tick.
- `engine_runtime::PhysicsRuntime` owns this adapter and runs it from its fixed-tick accumulator for game loops.
- The initial collision setup has `Static` and `Moving` object layers. Static geometry collides with moving bodies; moving bodies collide with both layers.

## Ownership and threading

`PhysicsWorld` owns its Jolt world and body-handle mapping. Mutations require `&mut PhysicsWorld`, so one thread mutates or steps a world at a time. Read-only transforms use `&PhysicsWorld`. Independent worlds can be owned and stepped separately; the adapter does not promise bitwise deterministic results across platforms.

## Native build

The dependency is `oxijolt` 2.x (Jolt 5.7). Its default prebuilt feature downloads a hash-verified native archive for x86_64 Windows MSVC, Linux GNU, and Apple silicon. When an archive does not match the target/configuration, the binding builds pinned Jolt sources and needs CMake 3.20+ and a C++17 compiler. The prebuilt Windows path was used for Slice 0.3 verification.
