# Slice 1.31 — NPC Debugger and Explain Trace

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Provide tools that explain NPC state, schedule selection, simulation level, and navigation.

## Dependencies

0.7, 1.24–1.30

## Scope and implementation tasks

1. Add NPC list and inspect query by stable ID.
2. Show character archetype, lifecycle state, home/work, current activity, simulation level, destination, and next transition.
3. Record concise transition reasons and recent state changes.
4. Visualize path/waypoints and simulation level in the 3D viewport.
5. Add CLI commands or equivalent diagnostic API for `npc list`, `npc inspect`, and `npc explain`.

## Acceptance criteria

- [ ] Developer can inspect any registered NPC by stable ID.
- [ ] Explain output states why the NPC is in its current activity and simulation level.
- [ ] Path failures and invalid destinations are visible.
- [ ] No private ECS storage inspection is required by the CLI/editor to answer basic NPC questions.

## Explicitly out of scope

- Full AI planning visualizer, advanced profiler UI, or natural-language LLM integration.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
