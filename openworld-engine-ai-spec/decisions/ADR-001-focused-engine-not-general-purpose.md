# ADR-001 — Build a Focused Open-World RPG Engine

- Status: Accepted
- Decision date: 2026-12-24

## Context

The project targets single-player, third-person open-world RPGs with persistent NPCs, branching narrative, modular characters, and a stylized early-2000s-inspired visual direction. A general-purpose engine would create unnecessary scope and dilute the editor/runtime workflow.

## Decision

Build an opinionated engine around this game category. Systems and tools should serve the target workflow directly. The renderer is style-focused; the world editor is map-first; NPC simulation and persistent identities are core; story/player/save systems are planned engine capabilities.

## Consequences

The engine will not attempt to support unrelated genres or photorealistic rendering as first-class goals. Shared foundations remain reusable internally, but public tool surfaces are tailored to the target games.
