# Platform host contract

`engine_platform_api` owns the host lifecycle, input events, clock and ownership metadata. `PlatformBackend` initializes, polls, requests closure and shuts down. A poll drains ordered events and returns the current input state, elapsed time, uptime, focus, optional physical size and a latched close request. Shutdown is idempotent.

## Window and surface ownership

| Host | Window and event loop | Presentation surface |
|---|---|---|
| Headless | None | None |
| winit desktop spike | Host-owned | Renderer-owned when rendering is integrated |
| Raylib declaration | Renderer-owned | Renderer-owned |

The platform descriptor combines the common provider descriptor with window and surface ownership. A host can wrap a renderer's bundled event loop and translate its events into the same contract. Native window and graphics resources remain inside provider adapters. The winit spike creates a window and pumps events. GPU surface creation and renderer integration remain for a renderer-specific adapter. Raylib currently declares ownership only. Its native integration belongs to the Raylib slices.

Winit requires initialization and polling on the main thread. Its event loop can be created once per process. The desktop spike targets Windows, Linux and macOS, with local verification on Windows x64. Winit's event pumping has platform-specific limitations, particularly during native resizing. See the [upstream pump documentation](https://docs.rs/winit/0.30.13/winit/platform/pump_events/trait.EventLoopExtPumpEvents.html).

## Input and time

- Keys identify physical positions. Text and IME commits arrive as Unicode text events.
- Pointer positions use physical pixels. Wheel events retain line or pixel units, with positive values moving content right or down.
- Gamepad IDs are local to a connection. Stick axes range from -1 to 1, with positive Y down. Triggers range from 0 to 1. Disconnecting removes the stored state.
- Losing focus releases held keyboard and pointer buttons in stable order. Gamepad state remains independent of window focus.
- Resize events may contain zero dimensions when a surface is suspended. Initial dimensions must be nonzero.
- The headless clock advances only when explicitly requested. The desktop host measures monotonic elapsed time between polls. The winit spike does not supply gamepad events.

## Run locally

```text
cargo run -p engine_host --locked
cargo test -p engine_platform_api --locked
cargo run -p provider-window-winit --example window_smoke --locked
```

The last command opens a desktop window briefly, requests a resize, checks the forwarded size and closes the window. The regular test suite remains windowless.

## Interactive window demo

Run the following command to keep the winit window open.

```text
cargo run -p provider-window-winit --features visual-demo --example window_demo --locked
```

Move the cyan marker with WASD or the arrow keys. Click in the play area to move it and show a pulse. Space and the mouse wheel also trigger a pulse. The panel shows the latest input event. Press Escape or use the window close button to exit.

The optional demo uses softbuffer to draw the input monitor in software. It exercises the real winit platform host and does not require a game renderer.
