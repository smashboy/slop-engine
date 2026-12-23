# Implementation Slices — Dependency Order (v0.4)

Each slice is a self-contained task for an AI coding agent. Implement only the assigned slice and its explicit dependencies. A slice is complete only when its acceptance checks have evidence.

| Order | Slice | Outcome | Depends on |
|---:|---|---|---|
| 000 | Workspace and quality gates | Rust workspace, CI and crate boundaries | — |
| 001 | Engine-owned IDs and value types | Stable project/entity/asset IDs and math contract | 000 |
| 002 | Provider registry and capability model | Selectable providers with version/capability validation | 001 |
| 003 | Provider conformance harness | Mock renderer/physics/audio providers and contract tests | 002 |
| 004 | Platform host contract | Headless host + first window/input host | 003 |
| 005 | Raylib renderer capability spike | Prove Raylib renders the canonical test scene | 003, 004 |
| 006 | First renderer provider: Raylib | Production Raylib RendererBackend | 005 |
| 007 | Second renderer provider: wgpu | Prove renderer portability with the same project | 006 |
| 008 | Asset IDs and external import | Import GLB and textures without authoring tools | 001, 006 |
| 009 | World provider and scene persistence | ECS storage behind WorldBackend; save/load scene | 001, 002, 003 |
| 010 | Runtime composition | Compose assets, transforms, components and runtime phases | 006, 008, 009 |
| 011 | AI read/inspect protocol | AI can inspect project, scene, assets and runtime | 010 |
| 012 | AI transactions and state machines | AI can safely author gameplay data and behaviours | 011 |
| 013 | Physics provider: Jolt | Jolt bodies, queries, contacts, character/vehicle scenarios | 003, 009, 010 |
| 014 | Second physics provider spike: Rapier | Prove the common physics contract is portable | 013 |
| 015 | Audio provider: Kira | Event-driven playback via normalized audio commands | 003, 008, 010 |
| 021 | egui ↔ Raylib integration spike | Select/validate the egui drawing and input bridge | 004, 006 |
| 016 | Minimal observer shell: egui | Viewport, inspector, asset preview, logs and profiler panels | 006, 010, 011, 021 |
| 017 | Diagnostics and capture | Structured CPU/GPU/system/provider captures | 003, 010, 016 |
| 018 | Dense city benchmark | Repeatable city scene and 60 FPS target profile | 013, 015, 017 |
| 019 | Backend swap regression | Renderer + physics switch without project schema changes | 007, 014, 018 |
| 020 | Streaming and simulation LOD | World cells, activation bands, reduced-frequency actors | 018, 019 |

## First vertical milestone

After slices 000–012, an AI can inspect a project, import/identify an external GLB, place it in a scene, define a state-machine behaviour, launch the game and inspect runtime state. Raylib is the first renderer. Jolt is integrated in slice 013. The egui observer workspace becomes available after the UI bridge spike.

## AI execution rule

Do not begin a slice until every dependency is marked complete with evidence. A coding agent must not implement future slices early. If an acceptance test cannot run, report it as blocked rather than complete.

SLICE-007 and SLICE-014 are skipped for now to focus on Raylib and Jolt. Skipped slices do not satisfy dependencies. SLICE-019 and its dependents remain pending until those slices are completed or their scope is revised.

## Implementation status

| Slice | Status | Evidence |
|---|---|---|
| 000 | Complete | [Completion report](reports/SLICE-000.md) |
| 001 | Complete | [Completion report](reports/SLICE-001.md) |
| 002 | Complete | [Completion report](reports/SLICE-002.md) |
| 003 | Complete | [Completion report](reports/SLICE-003.md) |
| 004 | Complete | [Completion report](reports/SLICE-004.md) |
| 005 | Complete | [Completion report](reports/SLICE-005.md) |
| 006 | Complete | [Completion report](reports/SLICE-006.md) |
| 007 | Skipped | [Deferred second renderer](slices/SLICE-007-second-renderer-provider.md) |
| 008 | Complete | [Completion report](reports/SLICE-008.md) |
| 009 | Complete | [Completion report](reports/SLICE-009.md) |
| 014 | Skipped | [Deferred second physics provider](slices/SLICE-014-second-physics-provider-spike.md) |
