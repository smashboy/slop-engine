# Slice 1.18 — Appearance Profiles and Skin Palettes

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Make appearance profiles and skin palette variants data-driven and extensible.

## Dependencies

1.16, 1.17

## Scope and implementation tasks

1. Define project-authored appearance profile records rather than closed Rust enums.
2. Support up to three initial palette variants per profile as a configurable convention.
3. Allow an explicit palette override where appropriate.
4. Validate that selected palette/material references exist.
5. Keep profile naming/content project-defined and respectful; avoid baking demographic assumptions into engine logic.

## Acceptance criteria

- [ ] Project can add an appearance profile without changing Rust code.
- [ ] Character definition can select a profile and one of its available palettes.
- [ ] Palette selection is visible in preview and persists through serialization.
- [ ] Invalid profile/palette references are diagnosed.

## Explicitly out of scope

- Complex skin shader, detailed face customization, or any fixed exhaustive list of human populations.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
