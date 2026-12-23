# 00 — Product, Scope and Non-Goals

## Product

A Rust engine optimized for AI-authored 3D games. Humans inspect the result; AI authors most of the project. Visual complexity is intentionally modest and readable; scene density and diagnostics are more important than advanced graphical effects.

## Engine responsibilities

- Combine imported models, textures, materials, rigs, animation clips and sounds into scenes and runtime entities.
- Execute state-machine gameplay, components, physics, animation playback, audio, input and world management.
- Provide project validation, build/test launch, inspection and structured performance evidence.
- Expose a stable protocol to external AI clients.

## Not engine responsibilities

- Creating 3D models, UVs, textures, rigs, keyframes or authored sound.
- Replacing Blender, Maya, Substance tools or audio workstations.
- Hosting a mandatory LLM or requiring a specific AI vendor.
- Providing full visual scripting, model editing, material editing or animation authoring.

## Human workspace

Actual game viewport; object selection and read-only inspector; asset preview; console/log; performance capture/timeline; AI operation diff/approval. Avoid any UI that exists only to replicate the same operations the AI protocol already supports.

## Core acceptance target

A dense urban benchmark that demonstrates a higher object density than early-2000s open-world games while maintaining the 16.67 ms target on a named modest PC. The exact CPU/GPU/RAM/OS reference profile must be selected before slice 018 can pass.
