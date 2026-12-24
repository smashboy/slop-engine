# Slice 1.5 — Basic Mesh LOD

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Select among pre-authored mesh representations according to camera distance and configured thresholds.

## Dependencies

1.1, 1.4

## Scope and implementation tasks

1. Define mesh LOD asset references and per-object distance thresholds.
2. Implement LOD selection with hysteresis or another documented anti-flicker policy.
3. Add debug visualization of selected LOD.
4. Use simple test meshes with visibly different complexity.
5. Keep LOD selection independent from persistent world identity.

## Acceptance criteria

- [ ] Objects switch between at least three configured representations as camera distance changes.
- [ ] LOD transitions do not flicker excessively around thresholds.
- [ ] Debug view identifies selected LOD.
- [ ] Missing LOD references produce validation errors or documented fallback behavior.

## Explicitly out of scope

- Automatic mesh simplification, complex HLOD generation, texture streaming, or impostors.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
