# TypeScript Scripting Integration (Later Stage)

## Role division

Rust owns performance-sensitive engine systems and authoritative core behavior. TypeScript provides higher-level game-specific logic and extension points.

Good TypeScript use cases:

- Quest-specific conditions and actions.
- Custom interactions.
- Dialogue conditions/effects.
- Mission-specific event handlers.
- Game-specific scripted sequences.

Rust remains responsible for:

- Rendering.
- Physics integration.
- World streaming.
- ECS infrastructure.
- Navigation core.
- NPC simulation core.
- Save infrastructure.
- Asset management.

## Runtime approach

TypeScript is not executed directly by the JavaScript runtime. It is type-checked/transpiled during development/build, then the resulting JavaScript module is loaded into an embedded runtime such as QuickJS through a Rust integration.

Treat the runtime choice as a prototype decision. Compare binding maintenance, memory behavior, module loading, debugging, platform support, and build complexity before committing.

## API boundary

Scripts must use a narrow, versioned engine API. They should not receive unrestricted ECS access, raw renderer/physics handles, or unrestricted filesystem access.

Expose commands and event subscriptions such as:

```typescript
export function onNpcDied(event: NpcDiedEvent) {
  if (event.npcId === "npc.blacksmith_01") {
    Story.startQuest("quest.investigate_blacksmith");
  }
}
```

The example describes an intended API, not an implemented one.

## Requirements

- Module lifecycle and reload behavior.
- Script error reporting with useful stack traces.
- Hot reload in development.
- Execution limits/watchdogs.
- Capability-restricted API.
- Script versioning and API compatibility.
- Deterministic test hooks where practical.
- Clear distinction between script failure and engine failure.
