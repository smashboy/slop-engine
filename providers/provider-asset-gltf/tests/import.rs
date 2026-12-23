use engine_asset_api::{
    AssetCatalog, AssetContent, AssetImporter, AssetMetadata, AssetPreview, SourcePath,
};
use provider_asset_gltf::GltfImporter;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}
fn source(path: &str) -> SourcePath {
    SourcePath::new(path).unwrap()
}

struct Project(PathBuf);
impl Project {
    fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-assets")
            .join(engine_core::AssetId::generate().to_string());
        fs::create_dir_all(root.join("original")).unwrap();
        for entry in fs::read_dir(fixtures()).unwrap() {
            let entry = entry.unwrap();
            fs::copy(entry.path(), root.join("original").join(entry.file_name())).unwrap();
        }
        Self(root)
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn supplied_glb_is_previewable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data = GltfImporter
        .import(
            &root,
            &source("providers/provider-render-raylib/assets/city_building.glb"),
        )
        .unwrap();
    let AssetMetadata::Model(model) = data.metadata else {
        panic!("expected model")
    };
    assert!(model.bounds.is_some() && model.triangle_count > 0 && !model.materials.is_empty());
    assert!(matches!(data.preview, AssetPreview::Model { .. }));
    let AssetContent::ModelGlb(glb) = data.content else {
        panic!("expected GLB")
    };
    assert!(gltf::Gltf::from_slice(&glb).is_ok());
    assert!(data.dependencies.is_empty());
}

#[test]
fn external_resources_are_packaged_and_hashed() {
    let project = Project::new();
    let data = GltfImporter
        .import(&project.0, &source("original/city.gltf"))
        .unwrap();
    assert_eq!(
        data.dependencies,
        vec![
            source("original/city.bin"),
            source("original/wall color.png")
        ]
    );
    assert!(
        data.warnings
            .iter()
            .any(|warning| warning.contains("normal texture"))
    );
    let AssetContent::ModelGlb(bytes) = data.content else {
        panic!("expected GLB")
    };
    let glb = gltf::Gltf::from_slice(&bytes).unwrap();
    assert!(glb.blob.is_some());
    assert!(
        glb.buffers()
            .all(|buffer| matches!(buffer.source(), gltf::buffer::Source::Bin))
    );
    assert!(
        glb.images()
            .all(|image| matches!(image.source(), gltf::image::Source::View { .. }))
    );
    let bin = project.0.join("original/city.bin");
    let mut changed = fs::read(&bin).unwrap();
    changed.push(0);
    fs::write(bin, changed).unwrap();
    let reimported = GltfImporter
        .import(&project.0, &source("original/city.gltf"))
        .unwrap();
    assert_ne!(data.source_hash, reimported.source_hash);
}

#[test]
fn catalog_reload_and_relocation_preserve_identity() {
    let project = Project::new();
    let mut catalog = AssetCatalog::default();
    let first = catalog
        .import(&GltfImporter, &project.0, source("original/city.gltf"))
        .unwrap();
    let json = catalog.to_json().unwrap();
    let mut catalog = AssetCatalog::from_json(&json).unwrap();
    let again = catalog
        .import(&GltfImporter, &project.0, source("original/city.gltf"))
        .unwrap();
    assert_eq!(first.record.id, again.record.id);
    fs::rename(project.0.join("original"), project.0.join("moved")).unwrap();
    let moved = catalog
        .relocate(
            &GltfImporter,
            &project.0,
            first.record.id,
            source("moved/city.gltf"),
        )
        .unwrap();
    assert_eq!(first.record.id, moved.record.id);
    assert_eq!(first.record.source_hash, moved.record.source_hash);
    assert_eq!(
        catalog.get(first.record.id).unwrap().source,
        source("moved/city.gltf")
    );
    let before = catalog.to_json().unwrap();
    assert!(
        catalog
            .relocate(
                &GltfImporter,
                &project.0,
                first.record.id,
                source("missing.glb")
            )
            .is_err()
    );
    assert_eq!(before, catalog.to_json().unwrap());
    let texture = catalog
        .import(&GltfImporter, &project.0, source("moved/wall color.png"))
        .unwrap();
    assert!(
        catalog
            .relocate(
                &GltfImporter,
                &project.0,
                first.record.id,
                texture.record.source
            )
            .is_err()
    );
}

#[test]
fn rig_metadata_and_unsupported_playback_are_reported() {
    let data = GltfImporter
        .import(&fixtures(), &source("rig.gltf"))
        .unwrap();
    let AssetMetadata::Model(model) = data.metadata else {
        panic!("expected model")
    };
    assert_eq!(model.triangle_count, 1);
    assert_eq!(model.skeletons[0].joint_count, 1);
    assert!(model.skeletons[0].has_inverse_bind_matrices);
    assert_eq!(model.clips[0].duration_seconds, 1.5);
    assert_eq!(model.clips[0].channel_count, 1);
    assert_eq!(model.clips[0].interpolations, ["Linear"]);
    assert_eq!(model.bounds.unwrap().min().x, 2.0);
    assert!(data.warnings.iter().any(|w| w.contains("Skinning")));
    assert!(data.warnings.iter().any(|w| w.contains("Animation clips")));
}

#[test]
fn multiple_data_uri_buffers_are_combined() {
    use base64::Engine;
    let project = Project::new();
    let mut json: serde_json::Value =
        serde_json::from_slice(&fs::read(project.0.join("original/rig.gltf")).unwrap()).unwrap();
    let binary = fs::read(project.0.join("original/rig.bin")).unwrap();
    let encode = |bytes: &[u8]| {
        format!(
            "data:application/octet-stream;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        )
    };
    json["buffers"] = serde_json::json!([
        {"byteLength": 36, "uri": encode(&binary[..36])},
        {"byteLength": binary.len() - 36, "uri": encode(&binary[36..])}
    ]);
    for view in json["bufferViews"].as_array_mut().unwrap() {
        let offset = view["byteOffset"].as_u64().unwrap_or(0);
        if offset >= 36 {
            view["buffer"] = serde_json::json!(1);
            view["byteOffset"] = serde_json::json!(offset - 36);
        }
    }
    fs::write(
        project.0.join("original/inline.gltf"),
        serde_json::to_vec(&json).unwrap(),
    )
    .unwrap();
    let data = GltfImporter
        .import(&project.0, &source("original/inline.gltf"))
        .unwrap();
    assert!(data.dependencies.is_empty());
    let AssetMetadata::Model(model) = data.metadata else {
        panic!("expected model")
    };
    assert_eq!(model.clips[0].duration_seconds, 1.5);
    let AssetContent::ModelGlb(bytes) = data.content else {
        panic!("expected GLB")
    };
    let glb = gltf::Gltf::from_slice(&bytes).unwrap();
    assert_eq!(glb.buffers().count(), 1);
    assert!(glb.views().all(|view| view.buffer().index() == 0));
}

#[test]
fn texture_and_audio_have_previews() {
    let texture = GltfImporter
        .import(&fixtures(), &source("wall color.png"))
        .unwrap();
    let AssetMetadata::Texture { width, height, .. } = texture.metadata else {
        panic!("expected texture")
    };
    assert!(width > 0 && height > 0);
    let AssetPreview::Texture {
        width,
        height,
        rgba8,
    } = texture.preview
    else {
        panic!("expected thumbnail")
    };
    assert_eq!(rgba8.len(), (width * height * 4) as usize);
    let audio = GltfImporter
        .import(&fixtures(), &source("tone.wav"))
        .unwrap();
    assert!(matches!(
        audio.metadata,
        AssetMetadata::Audio {
            sample_rate: 8000,
            channels: 1,
            frames: 800,
            ..
        }
    ));
    assert!(matches!(
        audio.preview,
        AssetPreview::Audio {
            duration_seconds: 0.1
        }
    ));
}

#[test]
fn invalid_sources_and_missing_resources_fail() {
    assert!(SourcePath::new("../outside").is_err());
    assert!(SourcePath::new("C:/outside").is_err());
    assert_eq!(
        source("scenes/a.gltf").resolve("../texture.png").unwrap(),
        source("texture.png")
    );
    let project = Project::new();
    fs::remove_file(project.0.join("original/city.bin")).unwrap();
    assert!(
        GltfImporter
            .import(&project.0, &source("original/city.gltf"))
            .is_err()
    );
    assert!(
        GltfImporter
            .import(&project.0, &source("original/tone.wav.broken"))
            .is_err()
    );
}
