# Shared Character Definition and NPC Generator

## Shared foundation

Player characters and NPCs use the same character definition and assembly pipeline. Their control/decision systems differ, but their visual identity and modular asset rules should be shared.

## Character definition concepts

A character definition may reference:

- Stable character/archetype ID.
- Gender/body presentation category as project data.
- Body type: skinny, normal, fat, muscular.
- Appearance profile.
- Skin palette/variant.
- Head/face asset.
- Hair asset.
- Upper-body clothing.
- Lower-body clothing.
- Shoes.
- Headwear and accessories.
- Skeleton/rig identifier.
- Animation set identifier.

Appearance profiles and their names must be data-driven/extensible, not a closed Rust enum. A project can define its own profiles. Skin palettes may be associated with an appearance profile and may also support explicit override.

## Asset compatibility

Every modular asset declares compatibility metadata:

- Supported skeleton/rig.
- Supported body categories/body types.
- Required attachment points or mesh slots.
- Conflicting or mutually exclusive assets.
- Optional material/skin palette slots.

Validate compatibility before assembling a character. Report clipping/visual intersections as preview warnings where automatic validation is not possible.

## Stage 1 generator scope

Stage 1 should prove the data model and assembly path, not create a large polished asset library.

Required Stage 1 behavior:

- One shared humanoid rig convention.
- Human-shaped placeholder body with head, torso, arms, and legs.
- Basic placeholder player and NPC assembly.
- Data definitions for male/female categories, extensible appearance profiles, up to three initial skin palette variants per profile, and the four requested body types.
- Attachment/slot definitions for upper clothing, lower clothing, hair, hats, and glasses.
- A small number of simple placeholder variants if needed to demonstrate assembly.
- Character preview and seeded random generation.
- Save/export a character or archetype definition to source data.

The placeholders may be neutral gray/white and low-detail. Do not create final human art, detailed face systems, complex clothing simulation, or large content packs in Stage 1.

## Skeleton and animation

Choose a humanoid skeleton/rig contract early and document bone names, hierarchy, forward direction, scale, and attachment points. Player and NPC assets must follow it.

Minimum Stage 1 animation set: idle and walk. Run is desirable but not a blocker if it delays the core POC. A physics capsule may be used as collision shape while the visible model remains human-shaped.

## Random generation

Randomization must accept an explicit seed for repeatability. A generated NPC archetype should be reproducible and serializable. Ensure compatibility constraints are applied before selection; do not select random incompatible assets and hope the renderer handles them.
