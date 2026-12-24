# Slice 1.4 — World Cell Streaming

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Load and unload cell content around the player/camera using a documented cell state machine.

## Dependencies

1.3, 0.7

## Scope and implementation tasks

1. Define streaming states and legal transitions.
2. Implement load requests based on a configurable radius/priority.
3. Prepare CPU-side cell content off the render thread where practical.
4. Create/upload GPU resources on the renderer-owning thread.
5. Unload cell render resources safely and report failures/queue status.
6. Add debug overlay for loaded, requested, failed, and unloaded cells.

## Acceptance criteria

- [ ] Moving across multiple cells loads required cell content and releases distant render resources.
- [ ] Duplicate load requests do not create duplicate content.
- [ ] Failed loads are visible and can be retried or diagnosed.
- [ ] Cell domain identity remains after render resources unload.

## Explicitly out of scope

- NPC simulation streaming policy, sophisticated async asset streaming, or production memory budgets.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
