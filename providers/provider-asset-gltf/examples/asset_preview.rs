//! Preview an imported model through the disposable renderer cache.
use engine_asset_api::{AssetCatalog, AssetPreview, SourcePath};
use engine_core::{EntityId, Transform, Vec3};
use engine_platform_api::WindowConfig;
use engine_render_api::{
    ColorRgba8, DirectionalLight, RenderAssetCache, RenderCamera, RenderEnvironment, RenderFrame,
    RenderItem, RendererBackend,
};
use provider_asset_gltf::GltfImporter;
use provider_render_raylib::RaylibRenderer;
use std::{error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut frames = None;
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut source = "providers/provider-render-raylib/assets/city_building.glb".to_owned();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--frames" => {
                let count: u32 = args.next().ok_or("missing frame count")?.parse()?;
                if count == 0 {
                    return Err("frame count must be positive".into());
                }
                frames = Some(count);
            }
            "--project" => root = args.next().ok_or("missing project root")?.into(),
            "--source" => source = args.next().ok_or("missing source path")?,
            _ => {
                return Err(
                    "usage: asset_preview [--project ROOT] [--source PATH] [--frames N]".into(),
                );
            }
        }
    }
    let mut catalog = AssetCatalog::default();
    let source = SourcePath::new(&source)?;
    let first = catalog.import(&GltfImporter, &root, source.clone())?;
    let mut restored = AssetCatalog::from_json(&catalog.to_json()?)?;
    let asset = restored.import(&GltfImporter, &root, source)?;
    if first.record.id != asset.record.id {
        return Err("catalog identity changed".into());
    }
    let AssetPreview::Model {
        position,
        target,
        vertical_fov,
    } = asset.record.preview
    else {
        return Err("preview requires a model source".into());
    };
    let frame = RenderFrame {
        camera: RenderCamera {
            position,
            target,
            vertical_fov,
            up: Vec3::new(0.0, 1.0, 0.0),
        },
        environment: RenderEnvironment {
            background: ColorRgba8(25, 35, 48, 255),
            ambient: ColorRgba8(125, 125, 125, 255),
            light: Some(DirectionalLight {
                direction: Vec3::new(-0.5, -1.0, -0.7),
                color: ColorRgba8::WHITE,
                intensity: 0.85,
            }),
            fog: None,
        },
        materials: vec![],
        items: vec![RenderItem {
            entity: EntityId::from_u128(1),
            mesh: asset.record.id,
            material: None,
            transform: Transform::IDENTITY,
        }],
        debug_lines: vec![],
    };
    let window = WindowConfig {
        title: "Engine asset preview".into(),
        ..Default::default()
    };
    let mut renderer = RaylibRenderer::default();
    renderer.initialize(&window)?;
    let result = (|| -> Result<u32, Box<dyn Error>> {
        let mut cache = RenderAssetCache::default();
        let handle = cache.upload(&mut renderer, &asset)?;
        if handle != cache.upload(&mut renderer, &asset)? {
            return Err("cache missed unchanged asset".into());
        }
        let mut rendered = 0;
        while !renderer.should_close() && frames.is_none_or(|limit| rendered < limit) {
            let stats = renderer.render(&frame)?;
            if stats.triangles == 0 {
                return Err("preview submitted no triangles".into());
            }
            rendered += 1;
        }
        cache.clear(&mut renderer)?;
        if frames.is_some_and(|limit| rendered != limit) {
            return Err("window closed early".into());
        }
        Ok(rendered)
    })();
    renderer.shutdown();
    let rendered = result?;
    println!(
        "Asset preview rendered {rendered} frames for {}",
        asset.record.source.as_str()
    );
    Ok(())
}
