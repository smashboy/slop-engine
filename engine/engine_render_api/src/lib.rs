//! Backend-independent rendering data and lifecycle.

use engine_asset_api::{AssetContent, ImportedAsset, SourceHash};
use engine_core::{
    AssetId, EntityId, MaterialId, ProviderDescriptor, ProviderError, Radians, RuntimeHandle,
    Transform, Vec3,
};
use engine_platform_api::{Extent2D, WindowConfig};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

pub enum RenderResourceTag {}
pub type RenderResourceId = RuntimeHandle<RenderResourceTag>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorRgba8(pub u8, pub u8, pub u8, pub u8);

impl ColorRgba8 {
    pub const WHITE: Self = Self(255, 255, 255, 255);
}

/// Portable primitive descriptions and self-contained GLB data.
#[derive(Debug, Clone)]
pub enum RenderGeometry {
    /// Engine-owned indexed triangles. The renderer generates flat normals.
    Triangles {
        positions: Vec<Vec3>,
        indices: Vec<u32>,
    },
    Cube {
        size: Vec3,
    },
    Plane {
        width: f32,
        depth: f32,
    },
    Sphere {
        radius: f32,
        rings: u16,
        slices: u16,
    },
    Cylinder {
        radius: f32,
        height: f32,
        slices: u16,
    },
    Glb(Vec<u8>),
}

#[derive(Debug, Clone)]
pub struct RenderAsset {
    pub id: AssetId,
    pub geometry: RenderGeometry,
}

impl RenderAsset {
    pub fn validate(&self) -> Result<(), &'static str> {
        let positive = |value: f32| value.is_finite() && value > 0.0;
        match &self.geometry {
            RenderGeometry::Triangles { positions, indices }
                if !positions.is_empty()
                    && positions.iter().all(|position| position.is_finite())
                    && !indices.is_empty()
                    && indices.chunks_exact(3).remainder().is_empty()
                    && indices.len() <= (u32::MAX as usize / (3 * std::mem::size_of::<f32>()))
                    && indices
                        .iter()
                        .all(|&index| (index as usize) < positions.len())
                    && indices.chunks_exact(3).all(|triangle| {
                        let a = positions[triangle[0] as usize];
                        let b = positions[triangle[1] as usize];
                        let c = positions[triangle[2] as usize];
                        (b - a).cross(c - a).try_normalized().is_some()
                    }) =>
            {
                Ok(())
            }
            RenderGeometry::Cube { size }
                if size.is_finite() && positive(size.x) && positive(size.y) && positive(size.z) =>
            {
                Ok(())
            }
            RenderGeometry::Plane { width, depth } if positive(*width) && positive(*depth) => {
                Ok(())
            }
            RenderGeometry::Sphere {
                radius,
                rings,
                slices,
            } if positive(*radius) && (2..=256).contains(rings) && (3..=256).contains(slices) => {
                Ok(())
            }
            RenderGeometry::Cylinder {
                radius,
                height,
                slices,
            } if positive(*radius) && positive(*height) && (3..=256).contains(slices) => Ok(()),
            RenderGeometry::Glb(bytes)
                if bytes.len() >= 20
                    && &bytes[..4] == b"glTF"
                    && u32::from_le_bytes(bytes[4..8].try_into().unwrap()) == 2
                    && u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize
                        == bytes.len() =>
            {
                Ok(())
            }
            _ => Err("invalid geometry or GLB header"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RenderCamera {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub vertical_fov: Radians,
}

#[derive(Debug, Clone, Copy)]
pub struct RenderMaterial {
    pub id: MaterialId,
    /// Multiplied with the asset's imported base color.
    pub tint: ColorRgba8,
}

#[derive(Debug, Clone, Copy)]
pub struct DirectionalLight {
    /// Direction in which the light travels.
    pub direction: Vec3,
    pub color: ColorRgba8,
    pub intensity: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Fog {
    pub color: ColorRgba8,
    pub start: f32,
    pub end: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct RenderEnvironment {
    pub background: ColorRgba8,
    pub ambient: ColorRgba8,
    pub light: Option<DirectionalLight>,
    pub fog: Option<Fog>,
}

#[derive(Debug, Clone, Copy)]
pub struct RenderItem {
    pub entity: EntityId,
    pub mesh: AssetId,
    /// An absent material preserves the asset's imported colors.
    pub material: Option<MaterialId>,
    pub transform: Transform,
}

#[derive(Debug, Clone, Copy)]
pub struct DebugLine {
    pub from: Vec3,
    pub to: Vec3,
    pub color: ColorRgba8,
}

#[derive(Debug, Clone)]
pub struct RenderFrame {
    pub camera: RenderCamera,
    pub environment: RenderEnvironment,
    pub materials: Vec<RenderMaterial>,
    pub items: Vec<RenderItem>,
    pub debug_lines: Vec<DebugLine>,
}

impl RenderFrame {
    pub fn validate(&self) -> Result<(), &'static str> {
        let camera = self.camera;
        if !camera.position.is_finite()
            || !camera.target.is_finite()
            || !camera.up.is_finite()
            || (camera.target - camera.position)
                .cross(camera.up)
                .try_normalized()
                .is_none()
            || !camera.vertical_fov.0.is_finite()
            || !(0.0..std::f32::consts::PI).contains(&camera.vertical_fov.0)
            || camera.vertical_fov.0 == 0.0
        {
            return Err("invalid camera");
        }
        if let Some(light) = self.environment.light {
            if light.direction.try_normalized().is_none()
                || !light.intensity.is_finite()
                || light.intensity < 0.0
            {
                return Err("invalid directional light");
            }
        }
        if let Some(fog) = self.environment.fog {
            if !fog.start.is_finite()
                || !fog.end.is_finite()
                || fog.start < 0.0
                || fog.end <= fog.start
            {
                return Err("invalid fog range");
            }
        }
        let materials: BTreeSet<_> = self.materials.iter().map(|material| material.id).collect();
        if materials.len() != self.materials.len() {
            return Err("duplicate material ID");
        }
        for item in &self.items {
            let transform = item.transform;
            if !transform.translation.is_finite()
                || !transform.scale.is_finite()
                || transform.scale.x == 0.0
                || transform.scale.y == 0.0
                || transform.scale.z == 0.0
                || transform.rotation.try_normalized().is_none()
                || item.material.is_some_and(|id| !materials.contains(&id))
            {
                return Err("invalid item transform or material");
            }
        }
        if self
            .debug_lines
            .iter()
            .any(|line| !line.from.is_finite() || !line.to.is_finite())
        {
            return Err("invalid debug line");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RendererFrameStats {
    pub submitted_instances: u64,
    /// Mesh batch and debug-line submissions, independent of driver batching.
    pub draw_calls: u64,
    /// Mesh batches containing more than one instance.
    pub instanced_draw_calls: u64,
    pub triangles: u64,
    pub cpu_submission: Duration,
    /// Time spent ending the drawing scope, including swap and event polling.
    pub present: Duration,
}

/// The selected renderer may own its window and presentation surface.
pub trait RendererBackend {
    fn descriptor(&self) -> ProviderDescriptor;
    fn initialize(&mut self, window: &WindowConfig) -> Result<(), ProviderError>;
    fn upload_asset(&mut self, asset: &RenderAsset) -> Result<RenderResourceId, ProviderError>;
    fn destroy_asset(&mut self, resource: RenderResourceId) -> Result<(), ProviderError>;
    fn resize(&mut self, size: Extent2D) -> Result<(), ProviderError>;
    fn render(&mut self, frame: &RenderFrame) -> Result<RendererFrameStats, ProviderError>;
    fn should_close(&self) -> bool;
    fn shutdown(&mut self);

    /// Rebuild after a window or device loss using canonical asset data.
    /// All previous resource handles become invalid, even if rebuilding fails.
    fn recreate(
        &mut self,
        window: &WindowConfig,
        assets: &[RenderAsset],
    ) -> Result<Vec<RenderResourceId>, ProviderError> {
        self.shutdown();
        let result: Result<Vec<RenderResourceId>, ProviderError> = (|| {
            self.initialize(window)?;
            assets
                .iter()
                .map(|asset| self.upload_asset(asset))
                .collect()
        })();
        if result.is_err() {
            self.shutdown();
        }
        result
    }
}

/// Disposable GPU resources for imported models. The catalog retains identity.
#[derive(Default)]
pub struct RenderAssetCache {
    resources: BTreeMap<AssetId, (SourceHash, RenderResourceId)>,
}

impl RenderAssetCache {
    pub fn upload(
        &mut self,
        renderer: &mut dyn RendererBackend,
        asset: &ImportedAsset,
    ) -> Result<RenderResourceId, ProviderError> {
        let AssetContent::ModelGlb(bytes) = &asset.content else {
            return Err(ProviderError {
                provider: None,
                kind: engine_core::ProviderErrorKind::InvalidInput,
                message: "only model assets can be uploaded to the mesh cache".into(),
            });
        };
        let id = asset.record.id;
        if let Some((hash, resource)) = self.resources.get(&id) {
            if hash == &asset.record.source_hash {
                return Ok(*resource);
            }
            renderer.destroy_asset(*resource)?;
            self.resources.remove(&id);
        }
        let resource = renderer.upload_asset(&RenderAsset {
            id,
            geometry: RenderGeometry::Glb(bytes.clone()),
        })?;
        self.resources
            .insert(id, (asset.record.source_hash.clone(), resource));
        Ok(resource)
    }

    pub fn clear(&mut self, renderer: &mut dyn RendererBackend) -> Result<(), ProviderError> {
        while let Some((&id, &(_, resource))) = self.resources.first_key_value() {
            renderer.destroy_asset(resource)?;
            self.resources.remove(&id);
        }
        Ok(())
    }

    /// Call after the renderer has shut down or recreated its resource pool.
    pub fn forget_after_shutdown(&mut self) {
        self.resources.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct CacheRenderer {
        pool: engine_core::HandlePool<RenderResourceTag>,
        uploads: usize,
        destroys: usize,
    }

    impl RendererBackend for CacheRenderer {
        fn descriptor(&self) -> ProviderDescriptor {
            unimplemented!()
        }
        fn initialize(&mut self, _: &WindowConfig) -> Result<(), ProviderError> {
            Ok(())
        }
        fn upload_asset(&mut self, _: &RenderAsset) -> Result<RenderResourceId, ProviderError> {
            self.uploads += 1;
            Ok(self.pool.allocate().unwrap())
        }
        fn destroy_asset(&mut self, resource: RenderResourceId) -> Result<(), ProviderError> {
            assert!(self.pool.release(resource));
            self.destroys += 1;
            Ok(())
        }
        fn resize(&mut self, _: Extent2D) -> Result<(), ProviderError> {
            Ok(())
        }
        fn render(&mut self, _: &RenderFrame) -> Result<RendererFrameStats, ProviderError> {
            unimplemented!()
        }
        fn should_close(&self) -> bool {
            false
        }
        fn shutdown(&mut self) {
            self.pool = Default::default();
        }
    }

    #[test]
    fn imported_cache_reuses_replaces_and_rebuilds_resources() {
        use engine_asset_api::{
            AssetMetadata, AssetPreview, AssetRecord, ModelMetadata, SourcePath,
        };
        use engine_core::Radians;
        let mut asset = ImportedAsset {
            record: AssetRecord {
                id: AssetId::from_u128(1),
                source: SourcePath::new("mesh.glb").unwrap(),
                source_hash: SourceHash("first".into()),
                dependencies: vec![],
                warnings: vec![],
                metadata: AssetMetadata::Model(ModelMetadata {
                    bounds: None,
                    primitive_count: 1,
                    triangle_count: 1,
                    materials: vec![],
                    skeletons: vec![],
                    clips: vec![],
                }),
                preview: AssetPreview::Model {
                    position: Vec3::ONE,
                    target: Vec3::ZERO,
                    vertical_fov: Radians(1.0),
                },
            },
            content: AssetContent::ModelGlb(vec![1]),
        };
        let mut renderer = CacheRenderer::default();
        let mut cache = RenderAssetCache::default();
        let first = cache.upload(&mut renderer, &asset).unwrap();
        assert_eq!(first, cache.upload(&mut renderer, &asset).unwrap());
        assert_eq!(renderer.uploads, 1);
        asset.record.source_hash = SourceHash("second".into());
        let second = cache.upload(&mut renderer, &asset).unwrap();
        assert_ne!(first, second);
        assert_eq!(renderer.destroys, 1);
        cache.clear(&mut renderer).unwrap();
        assert_eq!(renderer.destroys, 2);
        cache.upload(&mut renderer, &asset).unwrap();
        renderer.shutdown();
        cache.forget_after_shutdown();
        cache.upload(&mut renderer, &asset).unwrap();
        assert_eq!(renderer.uploads, 4);
        asset.content = AssetContent::AudioSource;
        assert!(cache.upload(&mut renderer, &asset).is_err());
    }

    fn frame() -> RenderFrame {
        RenderFrame {
            camera: RenderCamera {
                position: Vec3::new(0.0, 1.0, 3.0),
                target: Vec3::ZERO,
                up: Vec3::new(0.0, 1.0, 0.0),
                vertical_fov: Radians::from_degrees(60.0),
            },
            environment: RenderEnvironment {
                background: ColorRgba8::WHITE,
                ambient: ColorRgba8::WHITE,
                light: None,
                fog: None,
            },
            materials: Vec::new(),
            items: Vec::new(),
            debug_lines: Vec::new(),
        }
    }

    #[test]
    fn rejects_invalid_camera_fog_and_material_references() {
        let mut frame = frame();
        assert!(frame.validate().is_ok());
        frame.camera.up = Vec3::ZERO;
        assert_eq!(frame.validate(), Err("invalid camera"));
        frame.camera.up = Vec3::new(0.0, 1.0, 0.0);
        frame.environment.fog = Some(Fog {
            color: ColorRgba8::WHITE,
            start: 5.0,
            end: 4.0,
        });
        assert_eq!(frame.validate(), Err("invalid fog range"));
        frame.environment.fog = None;
        frame.items.push(RenderItem {
            entity: EntityId::from_u128(1),
            mesh: AssetId::from_u128(2),
            material: Some(MaterialId::from_u128(3)),
            transform: Transform::IDENTITY,
        });
        assert_eq!(frame.validate(), Err("invalid item transform or material"));
    }

    #[test]
    fn rejects_invalid_geometry_and_glb_headers() {
        let asset = |geometry| RenderAsset {
            id: AssetId::from_u128(1),
            geometry,
        };
        assert!(
            asset(RenderGeometry::Cube { size: Vec3::ONE })
                .validate()
                .is_ok()
        );
        assert!(
            asset(RenderGeometry::Sphere {
                radius: f32::NAN,
                rings: 8,
                slices: 12,
            })
            .validate()
            .is_err()
        );
        assert!(
            asset(RenderGeometry::Glb(b"glTF".to_vec()))
                .validate()
                .is_err()
        );
        let positions = vec![
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        assert!(
            asset(RenderGeometry::Triangles {
                positions: positions.clone(),
                indices: vec![0, 1, 2]
            })
            .validate()
            .is_ok()
        );
        assert!(
            asset(RenderGeometry::Triangles {
                positions: positions.clone(),
                indices: vec![0, 1, 3]
            })
            .validate()
            .is_err()
        );
        assert!(
            asset(RenderGeometry::Triangles {
                positions,
                indices: vec![0, 1, 1]
            })
            .validate()
            .is_err()
        );
    }
}
