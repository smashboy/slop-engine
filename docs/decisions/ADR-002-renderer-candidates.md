# ADR-002 — Raylib as Initial Renderer

**Status:** Accepted for v0.4  
**Date:** 22 December 2026

## Context

The engine needs modest 3D visuals, a quick path to a working game viewport and a rendering provider that can later be replaced without changing project files or AI operations.

## Decision

Use Raylib as the initial 3D renderer through the Rust `raylib` binding. Put all Raylib types and handles in `provider-render-raylib`. Raylib also initially owns the native window/render host via `provider-platform-raylib`, but this is a platform-host implementation detail, not a project-format assumption.

## Consequences

Positive: fast route to functional 3D rendering; simple API; native window/input integration; good fit for non-photorealistic visual target.

Negative: Raylib is less explicit than a low-level GPU API for custom render graphs and advanced GPU-driven rendering. Its Rust handle is thread-affine. Custom batching/instancing and streaming limits must be measured, not assumed.

## Future portability

`wgpu` is the planned second renderer provider, added only after the initial Raylib provider is complete and the RenderBackend conformance harness exists. It must consume the same RenderFrame/asset IDs. The engine core never depends on Raylib.
