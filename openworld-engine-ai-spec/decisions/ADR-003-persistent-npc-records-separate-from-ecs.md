# ADR-003 — Persistent NPC Records Are Separate from ECS Entities

- Status: Accepted
- Decision date: 2026-12-24

## Context

NPCs must continue to exist when far from the player or when their world cells and character representations are unloaded. ECS entity IDs are runtime allocation details and are not durable identity.

## Decision

Every NPC has a stable persistent ID and domain record. ECS entities are temporary runtime representations instantiated according to simulation level. Rendering, animation, physics, and navigation state are reconstructed as needed.

## Consequences

NPC identity, lifecycle, home/work assignments, schedule, and required persistent facts survive streaming. Systems reference NPC IDs, not ECS entity IDs. Save files serialize domain snapshots rather than the entire ECS storage.
