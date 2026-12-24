# ADR-002 — The 2D Map Is the Authoritative World-Planning Surface

- Status: Accepted
- Decision date: 2026-12-24

## Context

The target workflow resembles city planning: developers define districts, zones, roads, plots, buildings, and NPC assignments on a 2D map, then inspect the resulting environment in 3D.

## Decision

World-planning data is authored in the 2D map model. The 3D viewport visualizes and refines derived geometry and supported object properties. The editor must not create an unrelated 3D level database that competes with the map source.

## Consequences

Map/3D selection must share stable IDs. 3D preview geometry is derived/cache data where appropriate. Detailed freeform 3D set dressing can be introduced later as a complementary layer, not as a replacement for map-authored world structure.
