# 04 — Asset Import and Project Data

## Source assets

Models, textures, rigs, animation clips and authored audio come from external authoring tools. The engine imports and combines them; it does not create/edit them. Initial 3D interchange is glTF 2.0/GLB. Audio source formats and texture formats are a tested allowlist declared by the importer provider.

## Import responsibilities

Validate source files; create thumbnails/metadata for inspection; extract bounds, material slots, skeleton and clip metadata; preserve source hashes; register stable `AssetId`s; optionally transcode or cook runtime cache data. Cooking means preparing existing authored content for efficient loading, not authoring new models/textures/animation.

## Canonical project formats

Project, scene, prefab, state-machine and component-schema files use versioned engine-owned JSON or TOML/JSON formats. Third-party type names do not appear in these files. Migrations are explicit and testable. Provider extensions live in a clearly namespaced optional section.

## Persistent identity

`ProjectId`, `EntityId`, `AssetId`, `PrefabId`, `ComponentTypeId`, `BehaviorId` are stable identifiers. Runtime ECS entity handles, renderer resource handles, physics handles and audio voice handles are ephemeral and private to their provider.

## External source is preserved

A project points to source assets and hashes. Provider caches are disposable. Switching renderer/importer may require re-cooking or re-uploading but must not require editing scene/entity records.
