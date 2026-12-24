# Slice 1.7 — World Clock and Basic Day/Night Lighting

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Drive a simple sky/ambient/sun lighting approximation from in-game world time.

## Dependencies

0.5, 1.1

## Scope and implementation tasks

1. Define world clock configuration and time scale.
2. Implement day progression and deterministic time advancement.
3. Drive sun direction/intensity and simple sky/ambient color from time-of-day parameters.
4. Add simple directional shadows if supported reliably by the current renderer foundation; otherwise document the fallback and expose the interface.
5. Expose time acceleration and current in-game time in a debug panel/CLI.

## Acceptance criteria

- [ ] World time can advance, pause, and accelerate.
- [ ] Lighting changes visibly between morning, midday, evening, and night.
- [ ] NPC-independent tests can advance world time deterministically.
- [ ] No expensive real-time GI system is introduced.

## Explicitly out of scope

- Production weather, full GI, complex local-lighting, and final atmosphere pipeline.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
