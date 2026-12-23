//! Run the shared renderer conformance suite on the main thread with a desktop.

use engine_conformance::{
    Extent2D, MeshFixture, ProbeResult, ProviderProbe, RenderMeshHandle, RenderMeshTag,
    RenderObservation, RenderScene, RendererProbe, run_renderer_suite,
};
use engine_core::{HandlePool, ProviderDescriptor, ProviderErrorKind, Vec3};
use engine_platform_api::{Extent2D as WindowExtent, WindowConfig, platform_error};
use engine_render_api::{
    ColorRgba8, RenderAsset, RenderCamera, RenderEnvironment, RenderFrame, RenderGeometry,
    RenderItem, RenderResourceId, RendererBackend,
};
use provider_render_raylib::RaylibRenderer;
use std::{collections::HashMap, path::PathBuf};

#[derive(Default)]
struct Probe {
    renderer: RaylibRenderer,
    pool: HandlePool<RenderMeshTag>,
    resources: HashMap<RenderMeshHandle, RenderResourceId>,
}

impl ProviderProbe for Probe {
    fn descriptor(&self) -> ProviderDescriptor {
        RendererBackend::descriptor(&self.renderer)
    }

    fn shutdown(&mut self) {
        self.renderer.shutdown();
        self.resources.clear();
        self.pool = HandlePool::new();
    }
}

impl RendererProbe for Probe {
    fn initialize(&mut self, size: Extent2D) -> ProbeResult<()> {
        self.renderer.initialize(&WindowConfig {
            title: "Engine - Raylib Conformance".into(),
            size: WindowExtent {
                width: size.width,
                height: size.height,
            },
        })
    }

    fn resize(&mut self, size: Extent2D) -> ProbeResult<()> {
        self.renderer.resize(WindowExtent {
            width: size.width,
            height: size.height,
        })
    }

    fn upload_mesh(&mut self, mesh: &MeshFixture) -> ProbeResult<RenderMeshHandle> {
        let resource = self.renderer.upload_asset(&RenderAsset {
            id: mesh.asset,
            geometry: RenderGeometry::Triangles {
                positions: mesh.vertices.clone(),
                indices: mesh.indices.clone(),
            },
        })?;
        let handle = match self.pool.allocate() {
            Ok(handle) => handle,
            Err(error) => {
                let _ = self.renderer.destroy_asset(resource);
                return Err(platform_error(
                    "raylib",
                    ProviderErrorKind::Resource,
                    error.to_string(),
                ));
            }
        };
        self.resources.insert(handle, resource);
        Ok(handle)
    }

    fn destroy_mesh(&mut self, handle: RenderMeshHandle) -> ProbeResult<()> {
        if !self.pool.contains(handle) {
            return Err(platform_error(
                "raylib",
                ProviderErrorKind::Resource,
                "stale probe handle",
            ));
        }
        let resource = self.resources[&handle];
        self.renderer.destroy_asset(resource)?;
        self.resources.remove(&handle);
        self.pool.release(handle);
        Ok(())
    }

    fn render(&mut self, scene: &RenderScene) -> ProbeResult<RenderObservation> {
        let rotation = scene.camera.rotation.try_normalized().unwrap_or_default();
        let axis = Vec3::new(rotation.x, rotation.y, rotation.z);
        let rotate = |v: Vec3| v + axis.cross(axis.cross(v) + v * rotation.w) * 2.0;
        let frame = RenderFrame {
            camera: RenderCamera {
                position: scene.camera.translation,
                target: scene.camera.translation + rotate(Vec3::new(0.0, 0.0, -1.0)),
                up: rotate(Vec3::new(0.0, 1.0, 0.0)),
                vertical_fov: scene.vertical_fov,
            },
            environment: RenderEnvironment {
                background: ColorRgba8::WHITE,
                ambient: ColorRgba8::WHITE,
                light: None,
                fog: None,
            },
            materials: Vec::new(),
            items: scene
                .items
                .iter()
                .map(|item| RenderItem {
                    entity: item.entity,
                    mesh: item.mesh,
                    material: None,
                    transform: item.transform,
                })
                .collect(),
            debug_lines: Vec::new(),
        };
        let stats = self.renderer.render(&frame)?;
        Ok(RenderObservation {
            visible_instances: stats.submitted_instances,
            triangles: stats.triangles,
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let report = run_renderer_suite(Probe::default);
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/raylib-conformance.json");
    std::fs::create_dir_all(path.parent().ok_or("missing report directory")?)?;
    std::fs::write(path, serde_json::to_vec_pretty(&report)?)?;
    println!("{report}");
    report.assert_passed();
    assert!(report.fully_exercised(), "{report}");
    Ok(())
}
