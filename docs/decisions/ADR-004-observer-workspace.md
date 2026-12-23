# ADR-004 — Inspect-First Human Workspace

**Status:** Accepted for v0.4  
**Date:** 22 December 2026

## Decision

Build a small observer workspace rather than a traditional editor. The actual game viewport is mandatory. Add selection/inspector, asset preview, log/event stream, diagnostics and AI-operation diff/approval. Do not build asset-authoring tools, visual scripting, node graphs or extensive custom layout systems.

## Rationale

AI is the primary authoring surface. A large editor duplicates AI operations, increases development cost and encourages manual workflows that are not the product's core differentiator.

## Human control

Humans can launch/stop/pause the game, select/inspect entities, adjust a small number of diagnostic/runtime toggles, approve destructive project operations and inspect performance. Source project files and AI protocol remain the primary authoring interface.
