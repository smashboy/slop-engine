# Slice 1.17 — Humanoid Placeholder Assembly

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Assemble low-detail human-shaped characters from body parts or a compatible base mesh.

## Dependencies

1.16

## Scope and implementation tasks

1. Create a shared placeholder body representation with head, torso, arms, and legs.
2. Implement simple body type variants or data parameters for skinny, normal, fat, and muscular silhouettes.
3. Ensure assembled result remains human-shaped and uses shared rig/scale conventions.
4. Implement a basic asset/mesh slot assembly path.
5. Provide a neutral material preview.

## Acceptance criteria

- [ ] Generator produces visible human-shaped characters, not capsules or abstract markers.
- [ ] At least the four body-type definitions resolve to valid placeholder results.
- [ ] Player and NPC can consume the same assembled character representation.
- [ ] Invalid part combinations are rejected or reported.

## Explicitly out of scope

- High-quality body sculpting, skin deformation systems, cloth simulation, or production character art.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
