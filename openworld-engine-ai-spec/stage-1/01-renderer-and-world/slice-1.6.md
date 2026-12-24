# Slice 1.6 — Basic Culling and Distant Proxies

**Status:** Not started  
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

- [ ] Objects outside the view frustum are excluded from normal draw submission.
- [ ] A distant cluster can be represented by a simplified proxy.
- [ ] Debug counters reflect culling decisions.
- [ ] Persistent world/building records remain intact when not rendered.

## Explicitly out of scope

- Advanced occlusion queries, automatic HLOD cooking, or streaming texture mipmaps.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
