# ADR-005 — egui for the Minimal Observer Workspace

**Status:** Accepted for v0.4  
**Date:** 22 December 2026

## Context

Humans need a real game viewport, selection/inspection, asset preview, logs and performance diagnostics. They do not need a large manual authoring editor. The UI should not force the engine to adopt a renderer or game framework.

## Decision

Use **egui** as the Rust UI framework. Use `egui_plot` only for diagnostics charts where useful. Do not add `eframe` as the application host, `egui_dock` as a docking system, or raygui as the primary UI framework in the first release.

Egui widget code lives in `engine_observer`. It reads `ObserverSnapshot` and emits `ObserverCommand`. It does not access ECS storage or native provider handles. A separate `provider-ui-egui-raylib` bridge owns input/event translation and UI drawing in the initial Raylib window. This bridge is not `RendererBackend` and can be replaced when a different host/renderer is used.

## Integration risk

The `egui-raylib` crate is an optional spike candidate, not an accepted runtime dependency yet: the current surfaced release binds to `sola-raylib` rather than the chosen `raylib` crate and its docs list missing desktop conveniences. The implementation slice must compare it with a thin local bridge. The chosen egui framework must remain independent of that bridge choice.

## Consequences

Positive: Rust-native, immediate-mode, renderer-independent UI model; efficient for diagnostic panels and temporary workspace windows; no need to implement a retained widget tree.

Negative: an integration layer is required to route input and render egui meshes/textures; accessibility, native file dialogs and desktop clipboard features may require separate platform crates if they become requirements.

## Non-goals

No visual scripting, graph editor, docking system, material editor, scene authoring suite or general-purpose desktop app shell.
