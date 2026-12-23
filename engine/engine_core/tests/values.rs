use engine_core::{
    AssetId, BehaviorId, Bounds, CONTRACT_VERSION, ComponentTypeId, ContractVersionRange, EntityId,
    HostService, Meters, PrefabId, ProjectId, ProviderCapabilities, ProviderCapability,
    ProviderCategory, ProviderDescriptor, ProviderError, ProviderErrorKind, ProviderExtension,
    ProviderId, Quat, Radians, Seconds, Transform, Vec2, Vec3, Version,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, fs::OpenOptions, path::Path};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct PersistentIds {
    project: ProjectId,
    entity: EntityId,
    asset: AssetId,
    prefab: PrefabId,
    component: ComponentTypeId,
    behavior: BehaviorId,
}

#[test]
fn persistent_ids_survive_a_file_round_trip() {
    let ids = PersistentIds {
        project: ProjectId::from_u128(1),
        entity: EntityId::from_u128(2),
        asset: AssetId::from_u128(3),
        prefab: PrefabId::from_u128(4),
        component: ComponentTypeId::from_u128(5),
        behavior: BehaviorId::from_u128(6),
    };
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/engine-core-tests");
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join(format!("{}.json", ProjectId::generate()));
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    serde_json::to_writer(file, &ids).unwrap();
    let loaded: PersistentIds = serde_json::from_reader(fs::File::open(&path).unwrap()).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(loaded, ids);
    assert_eq!(
        ids.project.to_string(),
        "00000000-0000-0000-0000-000000000001"
    );
    assert_eq!(
        ids.entity.to_string().parse::<EntityId>().unwrap(),
        ids.entity
    );
    assert!("not-an-id".parse::<AssetId>().is_err());
    assert!(serde_json::from_str::<PrefabId>("\"bad\"").is_err());
}

#[test]
fn generated_ids_have_uuid_v4_layout() {
    let id = AssetId::generate().as_u128();
    assert_eq!((id >> 76) & 0xf, 4);
    assert_eq!((id >> 62) & 0b11, 0b10);
}

#[test]
fn math_values_and_units_have_portable_representations() {
    let transform = Transform::default();
    let json = serde_json::to_string(&transform).unwrap();
    assert_eq!(serde_json::from_str::<Transform>(&json).unwrap(), transform);
    assert_eq!(transform.scale, Vec3::ONE);
    assert_eq!(Vec2::new(1.0, 2.0).dot(Vec2::new(3.0, 4.0)), 11.0);
    assert_eq!(
        Vec3::new(1.0, 0.0, 0.0).cross(Vec3::new(0.0, 1.0, 0.0)),
        Vec3::new(0.0, 0.0, 1.0)
    );
    assert!(Vec3::ZERO.try_normalized().is_none());
    assert!(Quat::from_axis_angle(Vec3::ZERO, Radians(1.0)).is_none());
    let rotation =
        Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), Radians::from_degrees(90.0)).unwrap();
    assert!((rotation.y - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    assert!((Radians::from_degrees(90.0).to_degrees() - 90.0).abs() < 1e-5);
    assert_eq!(serde_json::to_string(&Meters(2.5)).unwrap(), "2.5");
    assert_eq!(serde_json::to_string(&Seconds(0.5)).unwrap(), "0.5");
}

#[test]
fn bounds_reject_invalid_values_on_construction_and_load() {
    let bounds = Bounds::new(Vec3::ZERO, Vec3::ONE).unwrap();
    let json = serde_json::to_string(&bounds).unwrap();
    assert_eq!(serde_json::from_str::<Bounds>(&json).unwrap(), bounds);
    assert!(Bounds::new(Vec3::ONE, Vec3::ZERO).is_none());
    assert!(Bounds::new(Vec3::new(f32::NAN, 0.0, 0.0), Vec3::ONE).is_none());
    assert!(
        serde_json::from_str::<Bounds>(r#"{"min":{"x":2,"y":0,"z":0},"max":{"x":1,"y":1,"z":1}}"#)
            .is_err()
    );
}

#[test]
fn provider_metadata_round_trips_and_validates_names_and_versions() {
    let id: ProviderId = "jolt".parse().unwrap();
    let extension = ProviderExtension::new(&id, "vehicle_controller").unwrap();
    let range = ContractVersionRange::new(CONTRACT_VERSION, Version::new(0, 2, 0)).unwrap();
    assert!(range.contains(CONTRACT_VERSION));
    assert!(!range.contains(Version::new(0, 2, 0)));
    assert!(ContractVersionRange::new(CONTRACT_VERSION, CONTRACT_VERSION).is_err());
    let descriptor = ProviderDescriptor {
        id: id.clone(),
        version: Version::new(1, 2, 3),
        contract_versions: range,
        category: ProviderCategory::Physics,
        required_host_services: BTreeSet::from([HostService::Clock]),
        capabilities: ProviderCapabilities {
            portable: BTreeSet::from([
                ProviderCapability::RigidBodies,
                ProviderCapability::RayQueries,
            ]),
            non_portable_extensions: BTreeSet::from([extension]),
        },
        portability_notes: vec!["Vehicle behavior is provider-specific.".into()],
        unsupported_features: BTreeSet::from([ProviderCapability::SoftBodies]),
        diagnostic_counters: BTreeSet::from(["active_bodies".into()]),
    };
    let json = serde_json::to_string(&descriptor).unwrap();
    assert!(json.contains("rigid_bodies"));
    assert!(json.contains("provider.jolt.vehicle_controller"));
    assert!(json.contains(r#""version":"1.2.3""#));
    let loaded: ProviderDescriptor = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded, descriptor);
    assert!(loaded.capabilities.supports(ProviderCapability::RayQueries));
    assert!(!loaded.capabilities.supports(ProviderCapability::SoftBodies));
    assert!("Jolt".parse::<ProviderId>().is_err());
    assert!("provider.jolt".parse::<ProviderExtension>().is_err());
    assert!(serde_json::from_str::<ProviderId>("\"Jolt\"").is_err());
    assert!(
        serde_json::from_str::<ContractVersionRange>(
            r#"{"min_inclusive":"2.0.0","max_exclusive":"1.0.0"}"#
        )
        .is_err()
    );
    assert!("01.2.3".parse::<Version>().is_err());
    assert!("1.2".parse::<Version>().is_err());
    assert_eq!("1.2.3".parse::<Version>().unwrap(), Version::new(1, 2, 3));
    let error = ProviderError {
        provider: Some(id),
        kind: ProviderErrorKind::UnsupportedCapability,
        message: "soft bodies".into(),
    };
    assert_eq!(
        error.to_string(),
        "jolt: UnsupportedCapability: soft bodies"
    );
}
