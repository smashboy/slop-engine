# Slice 1.7.2 — Basic Directional Ground Shadows

**Status:** Complete
**Stage:** Stage 1
**Goal:** Add a reliable, inexpensive directional shadow approximation to the current blockout renderer without starting Slice 1.8 or introducing a shadow-map pipeline.

## Scope and implementation tasks

1. Project each visible bounded object's AABB silhouette away from the sun onto a visible horizontal ground plane.
2. Use current day/night sun direction and intensity; suppress shadows when the sun is below the horizon.
3. Keep static boxes, uploaded bounded models, and the selected cluster proxy eligible as shadow casters.
4. Expose the number of projected casters in renderer diagnostics.
5. Document fallback behavior and approximation limits.

## Acceptance criteria

- [x] Visible bounded objects cast a directional ground shadow opposite the sun direction.
- [x] Shadow direction follows the day/night sun direction and shadows are skipped at night.
- [x] Renderer diagnostics report the number of projected casters.
- [x] Objects without bounds and scenes without a ground plane remain safe and render without shadows.
- [x] Tests cover projection direction, ground placement, and night suppression.

## Explicitly out of scope

- Shadow maps, self-shadowing, per-triangle silhouettes, contact shadows, and performance benchmarking. The user asked to defer larger performance testing for now.

## Completion record

- **Files:** `crates/engine_renderer/src/lib.rs`, `crates/engine_renderer/tests/renderer_api.rs`, `crates/engine_renderer/examples/bootstrap.rs`, `crates/engine_renderer/README.md`, and this record.
- **Verification:** `cargo test -p engine_core -p engine_renderer` (17 tests), `cargo clippy -p engine_core -p engine_renderer --all-targets`, `cargo check -p engine_renderer --example bootstrap`, `cargo fmt --all -- --check`, `git diff --check`, and a live bootstrap run that showed ground shadows and reported three shadow casters.
- **Limitations:** Shadows use a convex hull projected from world-space AABBs, so they are blocky and can overestimate detailed shapes. They are drawn as translucent flat polygons on a horizontal ground plane, capped to 24 m of projection. They do not include occlusion between casters, self-shadowing, or cast shadows onto walls. Bounded models cast shadows; unbounded models do not.