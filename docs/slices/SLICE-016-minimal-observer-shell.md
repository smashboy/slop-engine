# SLICE-016 — Minimal observer shell: egui

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md`
- `SLICES_INDEX.md`

## Dependencies

006, 010, 011, 021

## Goal

Build a compact egui workspace that shows the real game and exposes inspection/diagnostics without becoming a traditional content editor.

## Non-goals

- No visual scripting, material graph, scene-authoring suite or asset-authoring tools.
- No docking framework or complex customizable editor layout.
- No direct UI mutation of gameplay world state.

## Tasks

1. Implement `ObserverUi` using egui; keep egui widget types inside the observer crate.
2. Consume immutable `ObserverSnapshot` values and emit narrow `ObserverCommand` values.
3. Add actual game viewport, entity selection/read-only inspector, asset preview, logs and AI task status.
4. Add minimal performance panels and use `egui_plot` only where a chart/timeline materially improves diagnosis.
5. Verify UI panels remain separate from project/scene schemas and from Raylib/Jolt native handles.

## Acceptance criteria

- [ ] Human can view the live game, select an entity and inspect stable ID/components.
- [ ] Asset preview is inspection/playback only; no authoring controls exist.
- [ ] UI can pause/resume, select and inspect via observer commands.
- [ ] All project mutations remain available through AI protocol, not UI-only workflows.
