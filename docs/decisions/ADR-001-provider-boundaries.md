# ADR-001 — Engine-Owned Contracts and Replaceable Providers

**Status:** Accepted for v0.4  
**Date:** 22 December 2026

## Context

The previous version selected a full game framework as the main foundation. This makes it difficult to replace the renderer/physics stack independently and makes project architecture inherit framework assumptions. The product needs freedom to replace a 3D framework or physics engine and to add custom providers.

## Decision

Own the engine core, canonical project model, AI protocol and normalized subsystem contracts. Treat renderer, physics, audio, platform/window, world storage/ECS and importers as providers. Each provider lives in a separate workspace crate and depends on engine-owned contracts; core never depends on provider crates.

MVP provider selection is static linking plus config selection among compiled providers. Dynamic Rust ABI loading is not part of MVP.

## Consequences

Positive: provider swaps do not rewrite project data or AI protocol; custom provider crates can be added; dependencies and licenses are isolated; adapter conformance tests can catch portability gaps.

Negative: adapters and conformance tests require upfront work; the engine must own normalized data structures; some backend features cannot be expressed portably; physics migration can be lossy; multiple renderer implementations increase test burden.

## Guardrails

No native provider types in public contracts or serialized project files. Provider-specific features are namespaced and capability-checked. A feature is only portable if the target provider passes the relevant tests. Changes to contracts require versioning and migration notes.
