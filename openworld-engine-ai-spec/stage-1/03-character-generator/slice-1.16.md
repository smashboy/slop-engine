# Slice 1.16 — Character Definition and Rig Contract

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Define shared character data and humanoid rig conventions for player and NPCs.

## Dependencies

1.8, 0.6

## Scope and implementation tasks

1. Document humanoid coordinate, forward, scale, skeleton hierarchy, naming, and attachment point conventions.
2. Define versioned character and archetype TOML schemas.
3. Define supported body categories, body types, appearance profile references, and asset slot references.
4. Add schema validation for missing or incompatible rig identifiers.
5. Use one placeholder asset to prove the contract.

## Acceptance criteria

- [ ] Character definitions load from TOML.
- [ ] Player and NPC placeholder can use the same rig convention.
- [ ] Invalid/missing rig references produce clear errors.
- [ ] Rig/attachment contract is documented and versioned.

## Explicitly out of scope

- Detailed customization UI, large asset library, facial rig, or production art.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
