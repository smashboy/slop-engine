# SLICE-021 — egui ↔ Raylib integration spike

## Required reading

- `ARCHITECTURE.md`
- `BACKEND_CONTRACTS.md`
- `DEPENDENCIES.md`
- `SLICES_INDEX.md`

## Dependencies

004, 006

## Goal

Validate how the selected egui UI framework is presented in the Raylib observer window without coupling engine UI code to Raylib types.

## Non-goals

- Do not build the full inspector/profiler workspace.
- Do not adopt a large desktop UI shell or docking framework.
- Do not make `egui-raylib` an unconditional dependency before checking its binding coupling and limitations.

## Tasks

1. Prototype egui input and rendering in the selected Raylib Rust host.
2. Evaluate the current `egui-raylib` crate as a reference/prototype; record its `sola-raylib` binding dependency, version compatibility and known missing desktop features.
3. Compare against a thin local bridge in `provider-ui-egui-raylib` using the selected `raylib` crate.
4. Verify clipped mesh rendering, texture/font upload, scissor/clipping, DPI scaling, input capture/focus, keyboard navigation, frame pacing and shutdown.
5. Define `ObserverSnapshot` and `ObserverCommand` as the only interface between UI and engine runtime.
6. Record a recommendation: use the third-party bridge as-is, adapt it, or maintain the minimal local bridge.

## Acceptance criteria

- [ ] egui is displayed over the running Raylib game in one host window, or a clearly documented alternative presentation is proven.
- [ ] UI framework types do not cross into engine core/project/AI protocol.
- [ ] The chosen bridge is isolated and can be replaced without rewriting egui panel code.
- [ ] Known limitations and supported platforms are recorded.
