# Slice 1.6 — Basic Culling and Distant Proxies

**Status:** Complete
**Stage:** Stage 1  
**Goal:** Reduce unnecessary draw submission with frustum culling and a basic proxy/HLOD path.

## Dependencies

1.3, 1.5

## Scope and implementation tasks

1. Implement camera frustum tests for renderable bounds.
2. Add a simple far proxy representation for a cluster or building group.
3. Expose visible/culled/proxy counts in diagnostics.
4. Keep a safe fallback for objects without proxy data.
5. Profile only enough to verify that culling is functioning; do not claim a target performance improvement without measurement.

## Acceptance criteria

- [x] Objects outside the view frustum are excluded from normal draw submission.
- [x] A distant cluster can be represented by a simplified proxy.
- [x] Debug counters reflect culling decisions.
- [x] Persistent world/building records remain intact when not rendered.

## Explicitly out of scope

- Advanced occlusion queries, automatic HLOD cooking, or streaming texture mipmaps.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.

### Completion record

- **Files:** `crates/engine_renderer/src/lib.rs`, `crates/engine_renderer/tests/renderer_api.rs`, `crates/engine_renderer/examples/bootstrap.rs`, `crates/engine_renderer/README.md`, and `assets/blockout/cluster_proxy.obj`.
- **Verification:** `cargo test -p engine_renderer` (12 tests), `cargo clippy -p engine_renderer --all-targets`, `cargo check -p engine_renderer --example bootstrap`, `cargo fmt --all -- --check`, `git diff --check`, and a live bootstrap run. The live overlay showed visible, culled, and proxy counts while the cluster proxy was active. A boundary test checks that small frustum-edge movement does not immediately drop a bound.
- **Limitations:** Bounds are caller supplied AABBs; models without bounds remain visible. Proxy membership and thresholds are authored manually. Counts describe submissions, not GPU timings. World registry records stay independent of renderer handles and are not removed by culling. The far proxy is a deliberately simple pair of boxes, not a detailed merged building mesh.
