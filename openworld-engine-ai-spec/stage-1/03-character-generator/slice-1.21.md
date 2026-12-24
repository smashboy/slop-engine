# Slice 1.21 — Character Preview and Inspector

**Status:** Not started  
**Stage:** Stage 1  
**Goal:** Provide a usable character preview with selection and definition inspection.

## Dependencies

1.17–1.20, 0.2

## Scope and implementation tasks

1. Embed or host a 3D preview scene in the editor.
2. Add rotate, zoom, and reset-camera controls.
3. Add inspectors for body type, appearance profile, palette, and modular slots.
4. Show validation/compatibility errors in context.
5. Save edited character definitions as TOML source.

## Acceptance criteria

- [ ] User can inspect and rotate a generated human-shaped placeholder.
- [ ] Changing a supported field updates the preview.
- [ ] Invalid selections show actionable messages.
- [ ] Character source definition saves and reloads.

## Explicitly out of scope

- Final character creator UX, sliders for detailed facial geometry, or production materials.

## Completion record

When implemented, add the actual files changed, commands/tests run, acceptance criteria results, and known limitations here. Do not mark complete based on intention alone.
