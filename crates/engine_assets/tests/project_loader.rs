use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use engine_assets::{ContentId, load_project, parse_project};

const VALID: &str = r#"
schema_version = 1
id = "project.blockout"
name = "Blockout"

[[assets]]
id = "asset.placeholder_cube"
kind = "model"
source = "assets/placeholder_cube.glb"
"#;

#[test]
fn parses_versioned_project_and_stable_asset_identity() {
    let project = parse_project(VALID, "fixture.toml").expect("valid fixture");
    assert_eq!(project.schema_version, 1);
    assert_eq!(project.id.as_str(), "project.blockout");
    assert_eq!(project.assets.len(), 1);
    assert_eq!(project.assets[0].id.as_str(), "asset.placeholder_cube");
}

#[test]
fn diagnostics_include_source_and_invalid_field_context() {
    let error = parse_project(
        "schema_version = 1\nid = 'Bad'\nname = 'X'",
        "maps/game.toml",
    )
    .expect_err("invalid ID");
    assert!(error.contains("maps/game.toml"));
    assert!(error.contains("field 'id'"));

    let error = parse_project("schema_version = 1\nid = 'project.valid'", "missing.toml")
        .expect_err("missing name");
    assert!(error.contains("missing.toml"));
    assert!(error.contains("name"));
}

#[test]
fn rejects_duplicate_asset_ids_and_unknown_schema_versions() {
    let duplicate = VALID.replace(
        "source = \"assets/placeholder_cube.glb\"",
        "source = \"assets/placeholder_cube.glb\"\n\n[[assets]]\nid = \"asset.placeholder_cube\"\nkind = \"model\"\nsource = \"assets/other.glb\"",
    );
    let error = parse_project(&duplicate, "project.toml").expect_err("duplicate ID");
    assert!(error.contains("assets[1].id"));
    assert!(error.contains("duplicates"));

    let unknown = VALID.replace("schema_version = 1", "schema_version = 7");
    let error = parse_project(&unknown, "project.toml").expect_err("unsupported schema");
    assert!(error.contains("schema_version"));
    assert!(error.contains("supported version is 1"));
}

#[test]
fn loads_checked_in_example_by_path() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/minimal-project/project.toml");
    let project = load_project(path).expect("checked-in example loads");
    assert_eq!(project.id.as_str(), "project.blockout");
}

#[test]
fn stable_ids_reject_empty_or_malformed_segments() {
    assert!(ContentId::new("asset.valid-id_2").is_ok());
    assert!(ContentId::new("asset..bad").is_err());
    assert!(ContentId::new("asset.Bad").is_err());
}

#[test]
fn load_project_reports_path_for_missing_file() {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "engine-assets-missing-{}-{}.toml",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let error = load_project(&path).expect_err("missing file");
    assert!(error.contains(&path.display().to_string()));
    let _ = fs::remove_file(path);
}
