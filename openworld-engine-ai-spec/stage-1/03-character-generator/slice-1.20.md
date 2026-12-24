# Slice 1.20 — Hair, Headwear, and Accessories

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Add simple attachment slots for hair, hats, and glasses.

## Dependencies

1.16, 1.17

## Scope and implementation tasks

1. Define head attachment points in the rig contract.
2. Add asset slots for hair, headwear, and glasses/accessories.
3. Implement compatibility checks and simple placeholder attachment meshes.
4. Expose slot state in character preview.
5. Ensure empty slots are valid.

## Acceptance criteria

- [ ] Hair/headwear/accessory placeholders attach to the expected locations.
- [ ] Missing optional accessories do not invalidate a character.
- [ ] Compatibility rules are data-driven.
- [ ] Player and NPC assembly share the same code path.

## Explicitly out of scope

- Hair simulation, advanced face attachments, or production asset variety.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
