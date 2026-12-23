# AI-Native Game Engine — AI Implementation Pack

**Version:** 0.4 (selected initial providers)  
**Date:** 22 December 2026  
**Language:** Rust  
**Visual target:** GTA: San Andreas-era rendering complexity, with a denser urban scene target  
**Performance target:** 60 FPS on a defined modest reference PC (16.67 ms/frame; hardware profile to be frozen)

## Accepted initial technology choices

| Area | Initial choice | Boundary |
|---|---|---|
| 3D rendering | **Raylib** through the Rust `raylib` binding | `RendererBackend`; Raylib types stay inside its adapter |
| Physics | **Jolt Physics** through the Rust `oxijolt` binding | `PhysicsBackend`; Jolt state stays inside its adapter |
| Engine UI | **egui** | Small observer/diagnostics shell; not a game-authoring editor |
| UI charts | `egui_plot` (optional support crate) | Used only for profiler plots and timelines |
| Audio | Kira (unchanged) | `AudioBackend` |
| ECS/world storage | `hecs` initial candidate (unchanged) | Private `WorldBackend` implementation |
| Assets | glTF/GLB + image decoding (unchanged) | Import external assets; do not author them |
| Project data | Serde + JSON/TOML (unchanged) | Engine-owned canonical schemas |
| Diagnostics | tracing + engine-owned capture format (unchanged) | Provider-neutral evidence for AI and developers |

These are initial implementations, not a framework lock-in. The engine's project format, AI protocol, normalized data and component model must not expose third-party types.

## Core architectural rule

**The engine owns the contracts and project model. Third-party libraries provide replaceable implementations.** Rendering, physics, audio, platform/window/input, ECS storage, asset importing and the UI draw/input bridge stay behind explicit boundaries. Custom implementations are Rust crates that implement engine-owned contracts and are statically linked in the first release.

## Product boundary

The engine does not create 3D models, textures, rigs, animation clips or recorded audio. Those are authored externally and imported. The engine composes them with scenes, components, state-machine gameplay, physics, audio playback, input and runtime systems.

Humans get an inspect-first workspace: the actual game viewport, object selection/inspection, imported-asset preview, logs and diagnostics. AI performs most project construction through a structured API and versioned project files. There is no goal to recreate Blender, a visual scripting editor or a large traditional game-engine editor.

## Read order for an AI coding agent

1. `ARCHITECTURE.md` — compact authoritative design.
2. `BACKEND_CONTRACTS.md` — engine-owned provider contracts.
3. `decisions/` — accepted architecture decisions and consequences.
4. `DEPENDENCIES.md` — selected initial libraries, alternatives and integration risks.
5. `SLICES_INDEX.md` — implementation dependency order.
6. Read only the assigned slice and the architecture pages it references.

## Rules for AI coding agents

- Implement one slice at a time. Do not implement future slices speculatively.
- Treat `ARCHITECTURE.md`, accepted ADRs and the assigned slice as the contract.
- Never leak Raylib, Jolt/oxijolt, egui, Kira, hecs, winit or other provider-specific types into project files or public engine APIs.
- Persistent IDs, component schemas, scene files, AI requests, capture files and test fixtures are engine-owned and backend-neutral.
- Put third-party-specific code only in its adapter crate. Enforce dependency boundaries in CI.
- A provider is swappable only when it passes the same conformance suite. A trait definition alone does not prove portability.
- Provider selection is configuration-driven among compiled providers. Dynamic library hot-loading is out of scope for the first version; custom providers are Rust crates implementing the documented contract and linked into the host.
- Backend-specific extensions are allowed but must be namespaced and explicitly marked non-portable. Never silently discard them during a provider switch.
- No mesh modelling, texture painting, rigging, keyframe editing, audio recording, visual scripting or material graph tools.
- UI must stay minimal: viewport, selection/inspection, asset preview, logs, AI operation status and diagnostics. Do not add general-purpose editing panels unless a concrete requirement justifies them.
- Every mutating AI operation must validate, produce a diff, commit transactionally and be reversible.
- Every performance claim must be backed by a reproducible capture with build, project, provider, hardware and scene metadata.

## First vertical slice

A headless test host loads a project containing one imported GLB building, creates an entity with a stable project ID, sends a backend-neutral render packet to the Raylib provider, and returns a machine-readable runtime snapshot. A Jolt physics scenario runs through the same engine-owned physics contract. The observer shell uses egui and can inspect the running scene and performance capture. A later second renderer/physics provider must run the same project without changing project data.

## Completion report format

```text
Slice: SLICE-NNN
Status: complete | partial | blocked
Commit/revision:
Files changed:
Provider(s) used + versions:
Commands run:
Tests and outputs:
Acceptance criteria: pass/fail with evidence
Known limitations / portability notes:
Out-of-scope work intentionally not done:
```
