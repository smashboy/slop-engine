# Slice 1.22 — Seeded Random Character Generation

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Generate reproducible placeholder characters from configurable archetype pools.

## Dependencies

1.16–1.21

## Scope and implementation tasks

1. Define randomization pools and weights in source data.
2. Accept an explicit seed and use a deterministic selection path.
3. Filter candidates by compatibility before selection.
4. Generate a complete character definition and preview it.
5. Allow regeneration and saving/exporting the result.

## Acceptance criteria

- [ ] Same input seed and data produce the same character definition under the documented version.
- [ ] Generated combinations are compatibility-valid.
- [ ] User can save generated definition to a reusable file.
- [ ] Generation failures report which required slot/pool is unsatisfied.

## Explicitly out of scope

- Procedural face generation, LLM-generated appearances, or population-level variety balancing.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
