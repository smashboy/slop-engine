# 06 — Minimal Human Workspace and Diagnostics

## UI framework

Use **egui** for the human-facing workspace. It is an immediate-mode Rust UI library and is kept separate from the game-renderer contract. Do not build a large traditional editor shell. `egui_plot` may be used for frame-time charts and profiler timelines. Do not add a docking framework in the first release.

The current Raylib integration is a small `provider-ui-egui-raylib` adapter. It maps native input events to egui and translates egui's clipped meshes/textures to the Raylib host. Treat the adapter as a separate boundary so another renderer can receive the same egui output later. Evaluate the existing `egui-raylib` crate during the integration spike, but do not accept its `sola-raylib` binding/version coupling without a compatibility test.

## Workspace surfaces

- Game viewport: actual running game, not a mock scene editor.
- Selection/inspection: selected entity ID, transform, components, asset refs, state-machine state and runtime flags; read-only by default.
- Asset preview: imported model/material/texture/skeleton/animation playback inspection only.
- Log/event stream: structured runtime events with entity/system/provider IDs.
- Performance view: frame timeline, CPU/GPU split, system/provider timings, memory, draw/instance/batch counts, physics counts and capture comparison.
- AI activity: current operation, validation, patch diff and approval for destructive changes.

No visual scripting, material graph, scene-authoring suite, animation authoring, docking framework or extensive property editor for MVP. Human UI controls runtime observation and diagnostics; AI protocol and versioned project files remain the authoring interface.

## Diagnostics architecture

The engine owns the normalized capture schema. `tracing` spans/events, counters and provider telemetry feed a bounded ring buffer. A capture stores timestamp/frame index, build hash, project revision, scene/asset hashes, provider IDs/versions, CPU/GPU/device metadata, system spans, object counts, resource counts, memory, errors and optional replay inputs. Provider-specific raw details may be attached as namespaced optional payloads, but core fields remain normalized.

## AI diagnosis loop

Reproduce scenario → capture baseline → inspect normalized frame/system/provider metrics → generate one targeted project/code change → run same scenario → capture candidate → compare p50/p95/p99 and functional checks → accept/revert. The engine reports evidence and differences, not unsupported causal claims.
