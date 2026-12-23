# 05 — AI Authoring Protocol

## Transport

Versioned local JSON-RPC over stdio or local socket. An MCP adapter can expose the same methods to agents that speak MCP, but MCP is not the internal source of truth. The engine runtime does not call an LLM.

## Read tools

`project.summary`, `project.inspect`, `scene.query`, `scene.find_by_tag`, `asset.list`, `asset.inspect`, `behavior.inspect`, `runtime.launch_status`, `runtime.snapshot`, `runtime.query_entities`, `diagnostics.last_capture`, `diagnostics.compare`.

## Mutation tools

`scene.apply_patch`, `prefab.upsert`, `component_schema.upsert`, `behavior.upsert_state_machine`, `asset.bind`, `project.set_provider_profile`, `test.create_or_update`. Mutations support dry-run and return structured validation errors, change diffs and revision IDs.

## Semantic authoring

Prefer intentful operations: `populate_city_block`, `place_prefab`, `connect_interaction`, `assign_asset_to_slot`, `create_patrol_behavior`, `set_world_population_profile`. Each semantic operation expands into a deterministic patch plan that can be inspected before commit.

## Transactions

Every mutation: acquire project revision → validate permissions/schema/references/capabilities → create dry-run plan → return diff → commit atomically → append journal entry → return new revision. Undo creates a compensating revision; it does not erase history.

## Runtime access

Separate runtime read/diagnostic permissions from project mutation. A running game can be paused, snapshotted and queried. Live modifications must declare scope: transient play-only, saved project, or test fixture. No raw shell or arbitrary filesystem access by default.

## AI coding-agent work protocol

AI coding agents implementing the engine follow one slice at a time, run all acceptance tests, produce a completion report with evidence and do not silently change ADR decisions. Slice docs are self-contained to reduce context consumption.
