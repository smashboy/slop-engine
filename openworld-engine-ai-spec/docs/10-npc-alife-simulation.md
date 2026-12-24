# NPC A-Life Simulation

## Goal

NPCs should have a persistent existence in the world. They are not merely visual actors spawned when the player enters a trigger volume.

An NPC has identity, character definition, home, workplace, schedule, current activity, persistent status, and optional relationships/faction/story references.

## Persistent record versus runtime entity

Persistent NPC record:

- Stable NPC ID.
- Character/archetype reference.
- Home building/unit reference.
- Workplace building/slot reference.
- Schedule reference.
- Persistent lifecycle status.
- Persistent facts needed to reconstruct behavior.

Runtime ECS entity (when active):

- Transform.
- Character visual/animation.
- Physics/controller state where applicable.
- Navigation state.
- Current local interaction state.

The persistent record survives unload. The runtime entity may be created and destroyed as simulation detail changes.

## Simulation levels

### L0 — Abstract

For distant NPCs, update high-level state transitions and destination/location assignment. Do not run skeletal animation, collision, or continuous pathfinding. The NPC can be considered at home, at work, or at another known location.

### L1 — Simplified

For nearby but not fully active NPCs, update activities and simplified movement/location progression. Use cheap path/route estimates or waypoint progression. Full animation/physics is not required.

### L2 — Active

For NPCs close to or relevant to the player, instantiate the character and run navigation, movement, animation, local interactions, and necessary physics.

Transitions must preserve persistent identity and activity state. Distance alone may not be sufficient: visibility, story importance, combat, current interaction, and scripted priority can affect activation.

## Activity and schedule model

A schedule describes preferred activities over world-time intervals. Activities describe intent and completion/interruption rules.

Initial activities:

- Sleep.
- Wake.
- Travel to work.
- Work.
- Break.
- Eat.
- Leisure.
- Socialize.
- Shop.
- Return home.
- Wait.

A schedule is not a hard-coded movement path. The activity system resolves the selected activity to a destination and asks navigation to move the active NPC there.

Stage 1 uses simple deterministic schedules. Later stages can add priorities, interruptions, utility selection, needs, relationships, danger responses, factions, and world events.

## Navigation in Stage 1

Start with a waypoint graph or simple road/pedestrian navigation graph. Buildings expose entrance points. NPC activities choose a destination point, then navigation follows a graph route.

Do not begin with a full dynamic navmesh/crowd simulation requirement. Design an interface that can later be backed by navmesh and local avoidance.

## Lifecycle

At minimum, support alive and dead states in Stage 1. A dead NPC must not respawn from ordinary cell streaming. Persistent lifecycle state must be consulted before creating a runtime character entity.

Later states may include missing, unavailable, imprisoned, or project-specific states, but do not add these prematurely.

## Diagnostics

Every NPC should be inspectable:

- Identity and archetype.
- Persistent lifecycle state.
- Simulation level.
- Current activity and destination.
- Home/workplace references.
- Current schedule interval.
- Next planned transition.
- Last transition reason.
- Navigation status/path where active.

Provide an explain/trace capability that answers why an NPC is doing something. Do not expose only raw coordinates.
