# Third-Party Libraries and Initial Provider Choices (v0.4)

This document distinguishes an **accepted native technology** from a **Rust binding / adapter candidate**. Native libraries and Rust wrappers are different dependency layers. Exact versions must be pinned in `Cargo.lock` after the relevant slice compiles on the target platforms.

## Accepted initial choices

| Subsystem | Choice | Initial Rust integration | Status |
|---|---|---|---|
| 3D rendering | **Raylib** | [`raylib`](https://docs.rs/raylib/latest/raylib/) Rust binding | Selected as first renderer |
| Physics | **Jolt Physics** | [`oxijolt`](https://docs.rs/oxijolt/latest/oxijolt/) safe Rust wrapper over JoltC | Selected as first physics provider; build/platform spike required |
| Engine UI | **egui** | [`egui`](https://docs.rs/egui/latest/egui/) | Selected for compact observer shell |
| Profiler charts | `egui_plot` | [`egui_plot`](https://docs.rs/egui_plot/latest/egui_plot/) | Optional UI support crate |
| Audio | Kira | [`kira`](https://docs.rs/kira/latest/kira/) | Retained from v0.3 |
| ECS/world | hecs | [`hecs`](https://docs.rs/hecs/latest/hecs/) | Retained as first measurement candidate, not irrevocably fixed |
| Asset import | glTF + image | [`gltf`](https://docs.rs/gltf/latest/gltf/), [`image`](https://docs.rs/image/latest/image/) | Retained |
| Project schemas | Serde + JSON/TOML | [`serde`](https://serde.rs/) | Retained |
| Diagnostics | tracing | [`tracing`](https://docs.rs/tracing/latest/tracing/) | Retained |

## 1. Rendering — Raylib

**Decision:** use Raylib as the initial 3D framework through the Rust [`raylib` crate](https://docs.rs/raylib/latest/raylib/). The current docs describe bindings to Raylib 6.0 and expose 2D/3D rendering, models, materials, textures, shaders, input/windowing and `rlgl`. The Rust handle is thread-affine (`RaylibThread` is `!Send` and `!Sync`), so all Raylib calls and its native resources must stay on the dedicated render/platform thread. Do not pass `RaylibHandle`, `Model`, `Texture2D` or any native handle into engine core.

Raylib is appropriate for the target because the engine does not require a photorealistic render graph. The first implementation should focus on static/skinned mesh rendering, basic materials, directional/ambient lighting, simple shadows, fog, instancing, frustum culling, render targets and debug drawing. The Raylib adapter owns batching, resource caches, upload/reload and render statistics.

**Future alternative:** `wgpu` may be added as `provider-render-wgpu` if we need more explicit GPU control or if the Raylib path cannot meet measured instance/streaming requirements. It must consume the same engine-owned `RenderFrame` and project files.

Raylib's Rust crate also exposes `raygui`; do not use raygui as the main engine UI because that would couple the UI toolkit directly to the Raylib binding and give us a lower-level tool API than we need. UI uses egui (section 3).

## 2. Physics — Jolt Physics

**Decision:** use Jolt as the initial physics engine. The first Rust wrapper to validate is [`oxijolt`](https://docs.rs/oxijolt/latest/oxijolt/) (crate release surfaced as 2.0.1 for Jolt 5.7). Its documented API covers rigid bodies, primitive/mesh/heightfield/compound shapes, ray and shape casts, virtual characters, wheeled/tracked vehicles, motorcycles, ragdolls, constraints, soft bodies, contact events, snapshots, debug line data and optional cross-platform deterministic settings.

`oxijolt` is a Rust wrapper over Jolt's C API (`joltc`) and a raw `oxijolt-sys` layer. Keep it isolated in `provider-physics-jolt`. Its documented model includes process-global Jolt initialization and wrapper-owned callbacks/listeners; do not mix independent raw `oxijolt-sys` ownership with the safe wrapper. Verify native build requirements, supported OS/architectures, linking, license files, debug/release configuration and teardown in SLICE-013 before depending on it outside the adapter.

Portable engine physics data must not expose Jolt's `BodyId`, `Shape`, `PhysicsWorld` or `Vec3`. Engine-owned snapshots preserve common body descriptors, stable entity IDs, poses and velocities. Jolt-specific contacts/constraints/vehicle details are optional provider extensions. A future second provider such as Rapier will be a portability proof, not a reason to weaken the initial Jolt implementation.

Other current Jolt Rust wrappers exist (including `orrin-jolt` and `joltphysics-rs`). They remain fallback binding candidates only if `oxijolt` fails the build/platform/API spike. Do not switch between wrappers outside the adapter crate.

## 3. Engine UI — egui

**Decision:** use [`egui`](https://docs.rs/egui/latest/egui/) as the only UI framework for the first observer workspace. egui is immediate-mode, written in Rust, and explicitly designed to run natively or be integrated into an existing renderer. The engine UI needs only a viewport frame, selection/inspector, asset preview, log/event list, AI operation status, and performance captures/plots. That is a strong fit without adopting a large retained-widget application framework.

Recommended small support set:

- `egui` — core UI layout and widgets.
- `egui_plot` — optional frame-time charts, profiler timelines and capture comparisons.
- `egui_extras` — only if a concrete table/image need appears; do not add pre-emptively.

Do **not** add `egui_dock` initially: users explicitly do not need an advanced/dockable editor UI. Do not adopt `eframe` as the engine host in v0.4; Raylib owns the initial native window and game viewport.

### egui ↔ Raylib integration boundary

The UI framework is egui, but the bridge that feeds input and renders egui output over the Raylib window is a separate adapter (`provider-ui-egui-raylib`). It consumes egui input/output and Raylib's drawing surface; its types stay out of the engine UI model. This is deliberately separate from the game `RendererBackend` so the UI framework can be reused if the renderer changes.

A current third-party [`egui-raylib`](https://docs.rs/egui-raylib/latest/egui_raylib/) integration exists, but the surfaced 0.3.0 release depends on `sola-raylib ^6.4` rather than the `raylib` crate chosen above. Its own docs list unsupported desktop conveniences such as drag-and-drop, IME, OS theme awareness and full cursor support, and its docs coverage is currently very low. Therefore:

1. Build a short integration spike using the selected `raylib` crate and egui.
2. Evaluate `egui-raylib` as a reference/prototype only; adopt it only if its binding/version coupling is acceptable and its input/rendering limitations do not block the workspace.
3. Otherwise implement a thin local bridge inside `provider-ui-egui-raylib`. Do not fork or patch egui itself.
4. Test viewport composition, clipping/scissor, font/texture upload, high-DPI scaling, input capture, keyboard focus, frame pacing and shutdown.

The UI reads immutable `ObserverSnapshot` data and emits `ObserverCommand`s (pause, resume, select entity, toggle overlay, open capture, approve/reject patch). It must never query ECS storage or mutate gameplay state directly.

## 4. Retained dependencies from v0.3

- **Kira** for game audio provider; Raylib audio is not used as the engine audio abstraction.
- **hecs** remains a small ECS candidate behind `WorldBackend`; benchmark component/query/scheduler requirements.
- **glTF/GLB** is the primary interchange format for models, materials, skeletons and animation clips. The engine imports; it does not author.
- **image** decodes external texture formats into canonical import data.
- **Serde + JSON/TOML** serialize project-owned schemas and config.
- **tracing** records spans/events; the engine owns normalized capture schemas.
- `glam` can be used inside adapters, but public contracts should use engine-owned value types or a consciously frozen math contract.

## 5. Provider crate layout

```text
providers/
  provider-render-raylib/
  provider-render-wgpu/       # future portability provider
  provider-physics-jolt/
  provider-physics-rapier/    # future second-provider test
  provider-audio-kira/
  provider-platform-raylib/   # initial Raylib window/input host
  provider-ui-egui-raylib/    # egui draw/input bridge for Raylib host
  provider-world-hecs/
  provider-asset-gltf/
```

## 6. Dependency policy

1. No external crate types in `engine_project`, `engine_ai_protocol`, `engine_core` public contracts or persisted files.
2. Each provider lives in a separate workspace crate and depends on engine-owned APIs; core never depends on providers.
3. Exact versions are pinned in `Cargo.lock`; upgrades run provider conformance, UI bridge tests and the city benchmark.
4. Record license, native build requirements, supported platforms and upstream commit/release for every dependency.
5. UI code consumes observer snapshots only; egui types stay inside the observer/UI workspace crate.
6. Do not use a third-party integration crate solely because it exists. Test its maintenance, version coupling and limitations before adopting it.

## 7. Core value dependencies

SLICE-001 and SLICE-002 added the following Rust libraries. Exact resolved versions and transitive dependencies are pinned in `Cargo.lock`.

| Library | Version | License | Upstream release | Build and platform notes |
|---|---|---|---|---|
| Serde | 1.0.230 | MIT or Apache-2.0 | [serde 1.0.230](https://crates.io/crates/serde/1.0.230) | Rust and derive macros, no separate native SDK. |
| serde_json | 1.0.157 | MIT or Apache-2.0 | [serde_json 1.0.157](https://crates.io/crates/serde_json/1.0.157) | Test dependency, Rust implementation. |
| uuid | 1.26.1 | Apache-2.0 or MIT | [uuid 1.26.1](https://crates.io/crates/uuid/1.26.1) | UUID v4 uses OS randomness through `getrandom`. Windows x64 verified locally. |
| toml | 1.2.3 | MIT or Apache-2.0 | [toml 1.2.3](https://crates.io/crates/toml/1.2.3+spec-1.1.0) | Test dependency for provider configuration parsing and round-trips. Rust implementation. |

The resolved `getrandom` 0.4.4 dependency is [MIT or Apache-2.0](https://crates.io/crates/getrandom/0.4.4) and uses platform-specific OS interfaces. The [dependency inventory](DEPENDENCY_INVENTORY.md) records transitive releases, licenses, build scripts and target conditions. Linux CI is configured and has yet to run in this workspace.

## 8. Optional desktop window host

SLICE-004 adds [winit 0.30.13](https://crates.io/crates/winit/0.30.13), licensed Apache-2.0, to `provider-window-winit`. The adapter enables X11, Wayland and dynamic Wayland loading. Windows x64 builds and the window smoke test were verified locally. Linux needs a working X11 or Wayland desktop and the corresponding system runtime libraries. macOS uses native frameworks. Those platforms remain unverified locally.

The headless host has no winit dependency. The adapter does not provide gamepad input or a GPU surface.

The optional `visual-demo` feature adds [softbuffer 0.4.8](https://crates.io/crates/softbuffer/0.4.8), licensed MIT or Apache-2.0, for CPU drawing in the interactive input monitor. It uses the desktop window system and adds no GPU requirement. Windows x64 was verified locally. Linux and macOS remain unverified locally.

Refresh the locked inventory with `python scripts/update_dependency_inventory.py` after dependency changes.

## 9. Optional native Raylib renderer

SLICE-005 pins the [raylib Rust binding 5.5.1](https://crates.io/crates/raylib/5.5.1) and [raylib-sys 5.5.1](https://crates.io/crates/raylib-sys/5.5.1), both Zlib licensed. The native source vendored by this release identifies itself as **Raylib 5.6-dev** in its header and at runtime. The 6.0 binding requires Rust 1.88, so the spike selected 5.5.1 for the workspace's Rust 1.85 minimum. Rust 1.85 remains unverified locally.

SLICE-006 retains the same versions and adds the production [Raylib renderer](RENDERER.md) with GPU instancing and embedded base-color textures.

The Windows build used Visual Studio 2022 C++ Build Tools, the Windows SDK, CMake 3.31.10, libclang 18.1.1 and Ninja 1.11.1.4. The [Windows setup](RENDERER_SPIKE.md#run-on-windows) installs the last three in a workspace-local Python environment. The native toolchain is enabled by the `native-raylib` feature. Linux and macOS builds remain unverified. The [upstream Windows installation guide](https://raylib-rs.github.io/raylib-rs/book/getting-started/install-windows.html) describes the binding's native prerequisites.

## 10. Asset import

SLICE-008 adds the following Rust dependencies to the glTF provider. The importer uses Rust decoders and requires no additional native SDK. Windows x64 was verified locally. Other platforms remain unverified. Exact transitive versions are recorded in the [dependency inventory](DEPENDENCY_INVENTORY.md).

| Library | Version | License | Use |
|---|---|---|---|
| [gltf](https://crates.io/crates/gltf/1.4.1) | 1.4.1 | MIT or Apache-2.0 | glTF validation, scene and accessor reading |
| [image](https://crates.io/crates/image/0.25.9) | 0.25.9 | MIT or Apache-2.0 | PNG and JPEG decoding, thumbnails, Rust 1.85 minimum |
| [sha2](https://crates.io/crates/sha2/0.10.9) | 0.10.9 | MIT or Apache-2.0 | Source and dependency hashes |
| [base64](https://crates.io/crates/base64/0.22.1) | 0.22.1 | MIT or Apache-2.0 | Embedded glTF data URIs |
| [hound](https://crates.io/crates/hound/3.5.1) | 3.5.1 | Apache-2.0 | WAV metadata |
| [lewton](https://crates.io/crates/lewton/0.10.2) | 0.10.2 | MIT or Apache-2.0 | Ogg Vorbis metadata |

The optional `raylib-preview` feature uses the existing native Raylib toolchain. See [asset import](ASSET_IMPORT.md).

## 11. World storage

SLICE-009 uses [hecs 0.10.5](https://crates.io/crates/hecs/0.10.5) for the world provider. [Shipyard 0.7.8](https://crates.io/crates/shipyard/0.7.8) is a development dependency for the comparison benchmark. Both are MIT or Apache-2.0 licensed and require no additional native SDK.

The [world storage guide](WORLD_STORAGE.md) describes the typed workload. The [benchmark capture](reports/SLICE-009-benchmark.json) records the Windows x64 measurements. Shipyard is not linked into the production world provider.
