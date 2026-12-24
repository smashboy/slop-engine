# Stage 2 — Gameplay Foundation

Stage 2 extends the integrated Stage 1 world with playable RPG foundations. Do not replace the Stage 1 world, persistent NPC identity, character assembly, or event contracts.

## Slices

| Slice | Scope | Expected result |
|---|---|---|
| 2.1 | Full third-person controller | Tunable movement, camera, acceleration, interaction range |
| 2.2 | Character locomotion animation | Idle/walk/run transitions and blending |
| 2.3 | Player character customization | Player uses shared character assembly and saved appearance definition |
| 2.4 | Inventory primitives | Items, stacks, equipment slots, containers |
| 2.5 | Attributes and progression | Data-defined stats, abilities, upgrades |
| 2.6 | Interaction system | Contextual target selection and interaction contracts |
| 2.7 | Dialogue foundations | Actors, lines, choices, conditions, effects, localization keys |
| 2.8 | Combat foundation | Damage, health, hit detection, basic weapon interfaces |
| 2.9 | Vehicle foundation | Enter/exit, vehicle controller, physics integration, camera behavior |
| 2.10 | Interior foundation | Interior spaces, entrances, transition/streaming integration |

## Exit criteria

The player can move through the world, interact with objects/NPCs, use basic inventory/equipment and progression primitives, and enter/exit at least one test vehicle and one interior test space. Combat is functional at a basic level. All systems expose stable IDs/events needed by Stage 3 story and saves.
