# World storage and scene persistence

The engine owns entity IDs, component schemas and scene formats. The hecs provider keeps its native handles private. Built-in transforms, renderables and velocities use typed storage. Project-defined components use validated JSON values in a sidecar.

## World operations

```rust
use engine_core::{EntityId, Transform};
use engine_world_api::{ComponentValue, WorldBackend, TRANSFORM};
use provider_world_hecs::HecsWorld;

let mut world = HecsWorld::default();
let root = EntityId::generate();
world.spawn(root, None)?;
world.set_component(root, TRANSFORM, ComponentValue::Transform(Transform::IDENTITY))?;
world.visit_transforms_mut(&mut |_, transform| transform.translation.x += 1.0)?;
# Ok::<(), engine_world_api::WorldError>(())
```

Register a `ComponentSchema` with dynamic storage to add a project component. Fields have types, optional defaults and required flags. Registration rejects conflicting IDs or names. Setting a component validates its fields and applies defaults.

Transform visitors use the native typed path. The renderable visitor joins transforms with renderable components. The velocity visitor joins transforms with velocities. A mutable visitor validates each change before storing it. If a later change fails validation, earlier changes remain applied. Visitor iteration order is unspecified.

## Scene and prefab files

`SceneDocument::capture` records persistent schemas, entity IDs, names, parent IDs and components. Use `save` and `load` for JSON files. Saving writes a temporary file beside the destination and then renames it. Restoring validates the document and replaces the world atomically. Transient components and schemas are excluded from the saved scene and are removed when the world is replaced.

`PrefabDocument::from_scene` extracts a subtree with its own persistent prefab ID. `remap` takes a complete one-to-one entity-ID mapping and updates parent links and schema-declared internal entity references. References outside the subtree remain unchanged. The returned document retains the prefab ID.

Format version 1 is supported. Unknown versions are rejected. Schema versions are stored with dynamic schemas. Schema migration is future work.

## Verification

```powershell
cargo test -p provider-world-hecs --locked
cargo run -p provider-world-hecs --example world_conformance --locked
cargo run --release -p provider-world-hecs --example world_benchmark --locked -- 50000 30 3
```

The benchmark compares single-threaded native hecs and Shipyard storage using the same transform, velocity and renderable mix. It measures spawning and repeated motion and render queries. A separate hecs provider measurement includes stable-ID mapping and transform validation. The workload excludes dynamic sidecar components. Each run checks that all three workloads produce the same checksum.
