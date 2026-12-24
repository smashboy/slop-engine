# Slice 0.4 — ECS Integration

**Status:** Not started  
**Stage:** Stage 0  
**Goal:** Integrate a standalone ECS and define a small engine scheduling convention.

## Dependencies

0.1

## Scope and implementation tasks

1. Prototype Bevy ECS as a standalone dependency without adopting the full Bevy engine.
2. Define entity/component ownership and a minimal schedule for startup, fixed update, and frame update.
3. Add a transform component or clearly document why transforms belong elsewhere.
4. Add a test that creates entities, queries components, and runs a system.
5. Document the rule that ECS entity IDs are transient runtime identity, not persistent domain IDs.

## Acceptance criteria

- [ ] ECS systems execute in a documented schedule.
- [ ] Unit/integration test creates and queries entities successfully.
- [ ] No renderer/physics backend types leak into foundational domain components.
- [ ] Persistent ID versus ECS ID distinction is documented.

## Explicitly out of scope

- Building the complete runtime scheduler or parallel simulation architecture.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
