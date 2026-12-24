# Slice 1.8 — Human-Shaped Player Placeholder

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Allow the player to walk through the blockout using a recognizable human-shaped visual character and physics capsule/controller.

## Dependencies

0.3, 0.4, 1.1, 1.2

## Scope and implementation tasks

1. Create or import a low-detail humanoid placeholder with distinct head, torso, arms, and legs.
2. Define the initial humanoid skeleton/rig convention for player and NPC reuse.
3. Implement a basic third-person camera and movement input.
4. Use a capsule or suitable collider for physics, but render the humanoid model rather than the collider.
5. Implement basic ground contact, facing direction, and idle/walk animation or equivalent simple locomotion pose control.

## Acceptance criteria

- [ ] Player is visually recognizable as a human at normal gameplay camera distance.
- [ ] Player can walk and turn around the blockout scene with collision.
- [ ] Visible character is not merely a capsule.
- [ ] Rig convention is documented for NPC reuse.
- [ ] Movement update uses the physics/simulation timestep convention.

## Explicitly out of scope

- Final player art, advanced locomotion graph, combat, inventory, or character customization UI.

## Important note

A physics capsule is acceptable only as an invisible collision shape. The visible placeholder must have human proportions.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
