# Renderer and Stage 1 Blockout Visual Requirements

## Renderer goal

Build a renderer suited to stylized early-2000s-inspired open-world games. The renderer is opinionated and has a curated default style profile. It is not a general photorealistic renderer.

The engine should own a narrow renderer API. Gameplay and world systems submit render descriptions or handles; they do not call Raylib draw functions directly.

## Stage 1 is deliberately simple

Stage 1 rendering is a functional blockout renderer. It must support:

- 3D camera and scene rendering.
- Meshes and basic materials.
- Whitebox building geometry.
- A recognizable human-shaped player placeholder.
- Recognizable human-shaped NPC placeholders using the same character representation.
- Basic lighting sufficient to distinguish forms and time of day.
- World cells, streaming, mesh LOD, and basic culling.
- Debug visualization for cells, bounds, LOD, navigation, and simulation.

Do not spend Stage 1 building final visual quality.

## Human-shaped placeholder requirement

A capsule may be used for physics collision, but it must not be the visible player/NPC model. The visible placeholder should have recognizable human proportions and distinguishable head, torso, arms, and legs. It should use a humanoid skeleton/rig convention shared by the player and NPCs.

Minimum visual/animation target:

- Neutral, simple material.
- Human silhouette at normal gameplay camera distance.
- Idle and walk animation or an equivalent clear locomotion representation.
- Basic run animation if it can be added without delaying core simulation.
- Correct ground contact and facing direction.
- Same skeleton/asset convention for player and NPCs.

No detailed face, hair grooming, cloth simulation, facial animation, or production outfit library is required in Stage 1.

## Whitebox building requirements

Buildings are generated from 2D footprints and metadata:

- Footprint polygon or supported simple footprint shape.
- Height and optional floor count.
- Optional roof blockout.
- Entrance markers.
- Optional interior/room/unit metadata, even if interiors are not rendered yet.
- Residential unit slots and/or workplace slots.

Use white/neutral surfaces and simple geometry. Windows and doors can be represented by simple inset shapes, material bands, or markers if helpful. Do not build final facade materials or detailed interiors.

## Future renderer feature set

The future stylized renderer may include:

- Style profile and curated material types.
- Diffuse/albedo materials, vertex color support, simple roughness/specular controls, and emissive materials.
- Baked lighting and lightmap support.
- Vertex lighting and light probes for dynamic characters.
- Directional sun, sky/ground ambient lighting, and simple local lights.
- Cascaded or otherwise distance-appropriate sun shadows.
- Ambient occlusion approximation.
- Fog, haze, sky, and time-of-day transitions.
- Terrain and terrain material layers.
- Water surfaces.
- Vegetation instancing and billboards.
- Mesh LOD and HLOD.
- Frustum and occlusion culling.
- Texture mip streaming and asset residency management.
- Decals and simple environment effects.
- Skeletal animation and blending.
- Color grading and restrained post-processing.

## Lighting direction

Prefer a cost-effective stylized combination:

- Baked lighting for static environment assets.
- Vertex colors for ambient variation and broad shading.
- Sky/ground ambient approximation.
- Dynamic directional sun following world time.
- Practical shadow maps.
- Distance fog/haze.
- Light probes or simple ambient sampling for dynamic characters.

The exact technique should be chosen through visual and performance prototypes. Avoid committing to costly real-time GI in the POC.
