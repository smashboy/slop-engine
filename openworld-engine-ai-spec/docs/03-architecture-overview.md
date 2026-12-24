# Architecture Overview

## High-level layers

```text
Editor Tools
  2D World Map | 3D Viewport | Character/NPC Tools | Story Tools (later) | Debugger
                         |
                         v
Project Data and Asset Pipeline
  TOML Sources | GLB Assets | KTX2 Textures | Validation | Cooking | Asset Registry
                         |
                         v
Engine Domain Systems
  World | Character | NPC | Gameplay | Story | Persistence | Settings
                         |
                         v
Runtime Services
  ECS | Event Bus | Fixed Clock | Resource Management | Navigation | Scripting
                         |
                         v
Platform Adapters
  Raylib Renderer/Window/Input | Jolt Physics | Audio Backend (later)
```

This is a logical architecture. It does not require every layer to be a separate process.

## Core principles

### Domain/runtime separation

Persistent world and NPC records are domain data. ECS entities are runtime representations used while an object is active. A persistent NPC may have no active ECS entity while offscreen.

### Engine-owned adapters

Gameplay modules must not depend directly on Raylib or Jolt types. Renderer and physics adapters convert engine-owned data to/from backend-specific structures.

### Event-driven communication

Systems communicate through typed events and explicit commands. Examples include `NpcDied`, `NpcActivityStarted`, `WorldCellLoaded`, `PlayerEnteredLocation`, and `QuestCompleted`.

Events should describe facts that happened. Commands request an action. Avoid using an untyped string event bus.

### Shared data contracts

The editor, runtime, CLI, and validation tools use the same schemas and stable IDs. The editor must not invent a private representation that differs from runtime data.

### Source and cooked data

TOML and imported assets are editable source content. The build/cook pipeline validates and converts these sources into runtime-friendly structures. Cooked files are generated artifacts and must be reproducible from source.

### AI inspectability

Every major subsystem should expose a query/diagnostic API. The CLI and editor panels should use these APIs rather than reaching into private implementation state.

## Runtime and editor relationship

Prefer one shared domain library used by both editor and runtime. The editor may have its own UI crate, but it should use the same world, building, NPC, character, and asset definitions as the game runtime.

## Dependency direction

`engine_core` must remain foundational. Domain systems can depend on core contracts and narrow services. Platform adapters depend on core interfaces. The runtime composes modules. Avoid cycles between world, NPC, story, and gameplay systems; use stable IDs and events instead.
