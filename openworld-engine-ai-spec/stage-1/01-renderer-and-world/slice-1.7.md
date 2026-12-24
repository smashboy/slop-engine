# Slice 1.7 — World Clock and Basic Day/Night Lighting

**Status:** Complete
**Stage:** Stage 1  
**Goal:** Drive a simple sky/ambient/sun lighting approximation from in-game world time.

## Dependencies

0.5, 1.1

## Scope and implementation tasks

1. Define world clock configuration and time scale.
2. Implement day progression and deterministic time advancement.
3. Drive sun direction/intensity and simple sky/ambient color from time-of-day parameters.
4. Add simple directional shadows if supported reliably by the current renderer foundation; otherwise document the fallback and expose the interface.
5. Expose time acceleration and current in-game time in a debug panel/CLI.

## Acceptance criteria

- [x] World time can advance, pause, and accelerate.
- [x] Lighting changes visibly between morning, midday, evening, and night.
- [x] NPC-independent tests can advance world time deterministically.
- [x] No expensive real-time GI system is introduced.

## Explicitly out of scope

- Production weather, full GI, complex local-lighting, and final atmosphere pipeline.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.

### Completion record

- **Files:** `crates/engine_core/src/time.rs`, `crates/engine_core/README.md`, `crates/engine_core/tests/world_clock.rs`, `crates/engine_renderer/src/lib.rs`, `crates/engine_renderer/tests/renderer_api.rs`, `crates/engine_renderer/examples/bootstrap.rs`, and `crates/engine_renderer/README.md`.
- **Verification:** `cargo test -p engine_core -p engine_renderer` (16 tests), `cargo clippy -p engine_core -p engine_renderer --all-targets`, `cargo check -p engine_renderer --example bootstrap`, `cargo fmt --all -- --check`, and `git diff --check`. The bootstrap launched with time, scale, sun direction, and intensity shown in its overlay.
- **Limitations:** The current Raylib blockout renderer has no directional shadow-map path, so this slice applies sky and material tint and exposes sun parameters for later shadows. No real-time GI was added.
