# Stage 4 — Advanced A-Life and Population Simulation

## Slices

| Slice | Scope | Expected result |
|---|---|---|
| 4.1 | Activity priorities | Preferred schedules plus activity priority/selection rules |
| 4.2 | Interruptions and dynamic schedules | NPCs respond to disruptions without losing schedule identity |
| 4.3 | Relationships | Persistent relationship facts and interaction effects |
| 4.4 | Factions/groups | Group membership, hostility/affinity, basic group-level rules |
| 4.5 | Needs/preferences | Optional hunger, fatigue, safety, social, and personal preference inputs |
| 4.6 | Advanced navigation | Navmesh or improved graph routing, local avoidance, obstacles |
| 4.7 | Crime/danger response | Witnessing, fleeing, reporting, guarding, or confronting according to profiles |
| 4.8 | Player reaction | NPC memory/reaction to selected player actions |
| 4.9 | Offscreen simulation | Population updates with bounded cost and meaningful state transitions |
| 4.10 | World events | Incidents and schedules that alter local NPC behavior |
| 4.11 | Narrative priority | Story-critical NPC activation/persistence policies |

## Design rules

- Keep the persistent NPC record separate from active ECS representation.
- Use the Stage 1 activity/schedule interfaces as the base.
- Use deterministic seeds and explain traces for tests.
- Avoid adding an LLM to the runtime decision loop.
- Profile population cost using representative maps before increasing simulation complexity.

## Exit criteria

NPCs can respond to selected world/player disruptions, exhibit persistent relationships/group behaviors, and simulate beyond player view within a measured and inspectable budget. Behavior should be explainable and reproducible in deterministic test mode.
