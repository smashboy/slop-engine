# Slice 1.28 — NPC Simulation Levels

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Implement abstract, simplified, and active simulation levels with state-preserving transitions.

## Dependencies

1.24, 1.26, 1.27, 1.4, 1.8

## Scope and implementation tasks

1. Define L0 abstract, L1 simplified, and L2 active state representations.
2. Implement a policy for selecting level using distance and relevance/priority.
3. Allow L2 to instantiate a humanoid character runtime entity.
4. Allow deactivation to preserve NPC record/activity/destination state.
5. Implement L0 activity/location transitions without character rendering/path animation.
6. Add diagnostic counters and per-NPC level inspection.

## Acceptance criteria

- [ ] NPCs far away can update abstractly without an active character entity.
- [ ] NPCs near the player instantiate a human-shaped active character.
- [ ] Transitions do not duplicate or lose persistent NPC identity.
- [ ] Activity/location state remains coherent across L0/L1/L2 transitions.
- [ ] Simulation level is visible in diagnostics.

## Explicitly out of scope

- Complex visibility occlusion policy, story-priority system, full background population economy, or advanced offscreen prediction.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
