# Data Formats and Content Pipeline

## Format policy

Use a small set of formats with clear responsibilities.

| Format | Responsibility |
|---|---|
| TOML | Editable project, world, building, character, NPC, schedule, activity, material, quest, and settings definitions |
| GLB/glTF | Model interchange, meshes, skeletons, and animation assets |
| KTX2 | Cooked texture assets where suitable |
| SQLite | Runtime save data and persistent game state |
| Engine binary packages | Cooked world cells, compiled indices, navigation products, and other runtime-optimized data |
| Markdown | Human/AI documentation, slice specifications, and diagnostic reports |

Do not make JSON the default authored-content format. JSON may still appear inside third-party formats or protocol boundaries where required, but should not become the source-of-truth format for project content.

## TOML conventions

- Use `schema_version` on versioned definitions.
- Use stable `id` values for entities and assets.
- Use explicit units in field names or schema documentation (for example `height_m`, `cell_size_m`).
- Use references by stable ID.
- Keep files reasonably scoped; avoid one giant project file.
- Add comments when a non-obvious configuration choice needs explanation.
- Do not rely on file paths as the only identity of an asset/entity.

Example:

```toml
schema_version = 1
id = "building.blacksmith"
category = "workplace"
height_m = 8.0
floors = 2

[whitebox]
footprint_asset = "footprints/blacksmith_a"
show_entrance_marker = true

[[workplace_slots]]
id = "blacksmith"
role = "blacksmith"
capacity = 1
```

## Source versus cooked data

Source content is editable and version-controlled. Cooking performs:

1. Parsing.
2. Schema validation.
3. Stable ID/reference validation.
4. Asset dependency resolution.
5. Domain-specific validation.
6. Conversion to runtime structures.
7. Optional binary packing/indexing.

Runtime should load cooked data for large content sets, while development workflows may support hot reload from source after validation.

## Asset registry

The registry maps stable asset IDs to source and cooked locations, type information, dependencies, and import metadata. It should support duplicate-ID detection and missing-dependency errors.

## Schema evolution

Version schemas. Provide explicit migrations or clear incompatibility errors. Do not silently reinterpret older content. Add tests for migrations.
