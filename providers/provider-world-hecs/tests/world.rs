use engine_conformance::run_world_suite;
use engine_core::{ComponentTypeId, EntityId, Transform};
use engine_project::{PrefabDocument, ProjectError, SceneDocument};
use engine_world_api::*;
use provider_world_hecs::HecsWorld;
use serde_json::json;
use std::{collections::BTreeMap, fs, path::PathBuf};

#[test]
fn world_provider_passes_shared_conformance() {
    let report = run_world_suite(HecsWorld::default);
    assert!(report.fully_exercised(), "{report}");
}

fn schema() -> ComponentSchema {
    ComponentSchema {
        id: ComponentTypeId::from_u128(100),
        name: "Target".into(),
        version: 1,
        storage: ComponentStorage::Dynamic,
        persistence: Persistence::Persistent,
        fields: BTreeMap::from([
            ("target".into(), FieldSchema::required(FieldKind::EntityRef)),
            (
                "weight".into(),
                FieldSchema {
                    kind: FieldKind::Number,
                    required: true,
                    default: Some(json!(1.0)),
                },
            ),
        ]),
    }
}

struct Project(PathBuf);
impl Project {
    fn new() -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-world")
            .join(EntityId::generate().to_string());
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn scene_file_roundtrip_preserves_ids_hierarchy_and_dynamic_schemas() {
    let project = Project::new();
    let mut world = HecsWorld::default();
    let root = EntityId::from_u128(10);
    let child = EntityId::from_u128(11);
    let schema = schema();
    world.register_schema(schema.clone()).unwrap();
    let mut transient = schema.clone();
    transient.id = ComponentTypeId::from_u128(101);
    transient.name = "Selection".into();
    transient.persistence = Persistence::Transient;
    world.register_schema(transient.clone()).unwrap();
    world.spawn(root, None).unwrap();
    world.spawn(child, Some(root)).unwrap();
    world.set_name(root, Some("City".into())).unwrap();
    world
        .set_component(
            root,
            TRANSFORM,
            ComponentValue::Transform(Transform::IDENTITY),
        )
        .unwrap();
    world
        .set_component(
            child,
            schema.id,
            ComponentValue::Dynamic(json!({"target": root})),
        )
        .unwrap();
    world
        .set_component(
            child,
            transient.id,
            ComponentValue::Dynamic(json!({"target": root})),
        )
        .unwrap();
    let scene = SceneDocument::capture(&world).unwrap();
    assert_eq!(
        scene.world.schemas.as_slice(),
        std::slice::from_ref(&schema)
    );
    assert!(
        !scene.world.entities[1]
            .components
            .contains_key(&transient.id)
    );
    let path = project.0.join("city.scene.json");
    scene.save(&path).unwrap();
    scene.save(&path).unwrap();
    let loaded = SceneDocument::load(&path).unwrap();
    assert_eq!(scene, loaded);
    world.clear();
    loaded.restore(&mut world).unwrap();
    assert_eq!(world.entity_info(child).unwrap().parent, Some(root));
    assert_eq!(
        world.entity_info(root).unwrap().name.as_deref(),
        Some("City")
    );
    assert_eq!(
        world.component(child, schema.id).unwrap(),
        Some(ComponentValue::Dynamic(
            json!({"target": root, "weight": 1.0})
        ))
    );
    assert!(world.schema(transient.id).is_none());
    assert_eq!(SceneDocument::capture(&world).unwrap(), scene);
}

#[test]
fn prefab_extracts_subtree_and_remaps_internal_references() {
    let mut world = HecsWorld::default();
    let outside = EntityId::from_u128(1);
    let root = EntityId::from_u128(2);
    let child = EntityId::from_u128(3);
    let schema = schema();
    world.register_schema(schema.clone()).unwrap();
    world.spawn(outside, None).unwrap();
    world.spawn(root, Some(outside)).unwrap();
    world.spawn(child, Some(root)).unwrap();
    world
        .set_component(
            root,
            schema.id,
            ComponentValue::Dynamic(json!({"target": child})),
        )
        .unwrap();
    world
        .set_component(
            child,
            schema.id,
            ComponentValue::Dynamic(json!({"target": outside})),
        )
        .unwrap();
    let scene = SceneDocument::capture(&world).unwrap();
    let prefab = PrefabDocument::from_scene(&scene, root).unwrap();
    assert_eq!(prefab.world.entities.len(), 2);
    assert_eq!(prefab.world.entities[0].info.parent, None);
    let prefab = PrefabDocument::from_json(&prefab.to_json().unwrap()).unwrap();
    let new_root = EntityId::from_u128(20);
    let new_child = EntityId::from_u128(30);
    let remapped = prefab
        .remap(&BTreeMap::from([(root, new_root), (child, new_child)]))
        .unwrap();
    assert_eq!(remapped.id, prefab.id);
    assert_eq!(remapped.root, new_root);
    let root_record = remapped
        .world
        .entities
        .iter()
        .find(|e| e.info.id == new_root)
        .unwrap();
    let child_record = remapped
        .world
        .entities
        .iter()
        .find(|e| e.info.id == new_child)
        .unwrap();
    assert_eq!(
        root_record.components[&schema.id],
        ComponentValue::Dynamic(json!({"target": new_child, "weight": 1.0}))
    );
    assert_eq!(child_record.info.parent, Some(new_root));
    assert_eq!(
        child_record.components[&schema.id],
        ComponentValue::Dynamic(json!({"target": outside, "weight": 1.0}))
    );
    assert!(
        prefab
            .remap(&BTreeMap::from([(root, new_root), (child, new_root)]))
            .is_err()
    );
}

#[test]
fn invalid_documents_and_components_leave_the_world_unchanged() {
    let mut world = HecsWorld::default();
    let a = EntityId::from_u128(10);
    let b = EntityId::from_u128(11);
    world.spawn(a, None).unwrap();
    world.spawn(b, Some(a)).unwrap();
    let schema = schema();
    world.register_schema(schema.clone()).unwrap();
    let before = world.snapshot().unwrap();
    assert!(
        world
            .set_component(
                a,
                schema.id,
                ComponentValue::Dynamic(json!({"target": b, "extra": 1}))
            )
            .is_err()
    );
    assert!(
        world
            .set_component(
                a,
                schema.id,
                ComponentValue::Dynamic(json!({"target": "invalid"}))
            )
            .is_err()
    );
    let mut invalid = before.clone();
    invalid.entities[0].info.parent = Some(b);
    assert!(world.replace(&invalid).is_err());
    assert_eq!(world.snapshot().unwrap(), before);
    let mut scene = SceneDocument::capture(&world).unwrap();
    scene.format_version = 999;
    assert!(matches!(
        scene.restore(&mut world),
        Err(ProjectError::UnsupportedVersion(999))
    ));
    assert!(scene.to_json().is_err());
    assert_eq!(world.snapshot().unwrap(), before);
}
