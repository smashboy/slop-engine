# 08 — UI Framework and Presentation Bridge

## Selected framework

The engine observer workspace uses egui. It is immediate-mode and independent from the game renderer; engine UI code is ordinary Rust UI code over `ObserverSnapshot` values.

## Separation of concerns

- `engine_observer`: defines panels, UI state and command emission. It uses egui privately.
- `provider-ui-egui-raylib`: translates Raylib input/window events to egui input and presents egui output.
- `RendererBackend`: renders the game world. It does not own inspector/profiler widgets.
- `ObserverSnapshot`: immutable engine-owned view of runtime entities, asset metadata, events, captures and AI activity.
- `ObserverCommand`: narrow command set such as pause/resume, select entity, toggle debug overlay, load capture, approve/reject patch.

The UI must not access ECS storage, Jolt worlds, Raylib native resources, or mutate project data directly.

## Initial panel set

1. Game viewport (main surface).
2. Scene/entity list and read-only inspector.
3. Asset preview.
4. Logs/events.
5. Performance capture and compare. `egui_plot` may render charts.
6. AI operation status and patch diff.

No docking system in MVP. Use a fixed simple layout; add panels only for a demonstrated workflow.

## Adapter requirements

The Raylib bridge must handle event timing, text input, key modifiers, pointer position/buttons, wheel, focus, DPI scale, egui texture deltas, clipped mesh batches, scissor rectangles, resize and orderly shutdown. UI drawing overhead is recorded independently from game rendering timings so profiling UI does not distort the capture without reporting it.

The game viewport may be the Raylib scene directly with egui panels composited around/over it, or a Raylib render texture embedded into an egui panel if the integration proves reliable. Choose the simpler implementation that passes the viewport acceptance tests.

## Third-party integration risk

A current egui-Raylib glue crate is available, but the surfaced release depends on `sola-raylib` rather than the selected `raylib` crate and documents missing desktop features. The integration spike must decide whether to adopt it, borrow its implementation approach, or maintain a minimal local bridge. Do not fork egui.
