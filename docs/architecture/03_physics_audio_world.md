# 03 — Physics, Audio and World Runtime

## Physics: Jolt first

Use Jolt Physics as the initial physics engine through a Rust binding isolated in `provider-physics-jolt`. The first binding candidate is `oxijolt`, a safe Rust wrapper over JoltC/Jolt 5.7. The adapter must verify native build/toolchain support, target-platform support, body lifecycle, query APIs, contact events, character controller, vehicle support, snapshots and shutdown behaviour before the dependency is considered production-ready.

The physics world is independent from ECS storage. Engine components define portable body/collider intent; the adapter owns Jolt simulation state. At fixed-step boundaries, the engine synchronizes requested changes, advances simulation, returns transforms/events and maps native handles to stable entity IDs.

Portable contract: static/dynamic/kinematic bodies; primitive and triangle-mesh colliders; mass/damping/friction/restitution; collision layers; ray/shape queries; contact events; basic joints; character controller capability; portable snapshots of common state. Vehicle, soft-body, ragdoll and advanced constraint features are capability-gated extensions. Use Jolt-specific functionality where needed without leaking Jolt types into the project schema.

A future second physics provider may use Rapier to prove the contract. It is not the initial physics implementation.

## Audio

Gameplay produces normalized audio events (`PlaySound`, `StopVoice`, `AttachVoiceToEntity`, `SetListener`, bus/gain/effect commands). Kira remains the first audio provider. Raylib's built-in audio functions are not the engine audio abstraction.

## State-machine runtime

AI authors serializable state-machine definitions with named states, typed variables, transitions, event triggers, actions and explicit budgets. The runtime validates before launch and interprets deterministically at fixed update/event boundaries. No arbitrary generated Rust code or hidden LLM calls execute inside the simulation loop.

## ECS / world storage

Engine persistent IDs and component schemas are provider-neutral. Built-in performance-critical components are native typed data. AI-defined components use schema storage/sidecar data until a hot path is promoted to native code. `hecs` remains the first private WorldBackend candidate; the choice does not make it a public engine dependency.
