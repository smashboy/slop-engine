use crate::{descriptor, error};
use engine_conformance::{
    Extent2D, MeshFixture, ProbeResult, ProviderProbe, RenderMeshHandle, RenderMeshTag,
    RenderObservation, RenderScene, RendererProbe,
};
use engine_core::{
    HandlePool, ProviderCapability, ProviderCategory, ProviderDescriptor, ProviderErrorKind,
};
use std::collections::HashMap;

const ID: &str = "mock_renderer";

#[derive(Default)]
pub struct MockRenderer {
    size: Option<Extent2D>,
    pool: HandlePool<RenderMeshTag>,
    meshes: HashMap<RenderMeshHandle, MeshFixture>,
}

impl MockRenderer {
    fn active(&self) -> ProbeResult<()> {
        self.size.map(|_| ()).ok_or_else(|| {
            error(
                ID,
                ProviderErrorKind::Runtime,
                "renderer is not initialized",
            )
        })
    }

    fn valid_size(size: Extent2D) -> ProbeResult<()> {
        if size.width == 0 || size.height == 0 {
            Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "extent must be positive",
            ))
        } else {
            Ok(())
        }
    }
}

impl ProviderProbe for MockRenderer {
    fn descriptor(&self) -> ProviderDescriptor {
        descriptor(
            ID,
            ProviderCategory::Renderer,
            &[
                ProviderCapability::MeshRendering,
                ProviderCapability::Instancing,
            ],
        )
    }

    fn shutdown(&mut self) {
        self.meshes.clear();
        self.pool = HandlePool::new();
        self.size = None;
    }
}

impl RendererProbe for MockRenderer {
    fn initialize(&mut self, size: Extent2D) -> ProbeResult<()> {
        Self::valid_size(size)?;
        self.size = Some(size);
        Ok(())
    }

    fn resize(&mut self, size: Extent2D) -> ProbeResult<()> {
        self.active()?;
        Self::valid_size(size)?;
        self.size = Some(size);
        Ok(())
    }

    fn upload_mesh(&mut self, mesh: &MeshFixture) -> ProbeResult<RenderMeshHandle> {
        self.active()?;
        if mesh.vertices.is_empty()
            || mesh.indices.is_empty()
            || !mesh.indices.chunks_exact(3).remainder().is_empty()
            || mesh.vertices.iter().any(|vertex| !vertex.is_finite())
            || mesh
                .indices
                .iter()
                .any(|&index| index as usize >= mesh.vertices.len())
        {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid triangle mesh",
            ));
        }
        if self
            .meshes
            .values()
            .any(|existing| existing.asset == mesh.asset)
        {
            return Err(error(
                ID,
                ProviderErrorKind::Resource,
                "mesh already uploaded",
            ));
        }
        let handle = self
            .pool
            .allocate()
            .map_err(|_| error(ID, ProviderErrorKind::Resource, "mesh capacity exceeded"))?;
        self.meshes.insert(handle, mesh.clone());
        Ok(handle)
    }

    fn destroy_mesh(&mut self, mesh: RenderMeshHandle) -> ProbeResult<()> {
        self.active()?;
        if !self.pool.release(mesh) {
            return Err(error(
                ID,
                ProviderErrorKind::Resource,
                "invalid mesh handle",
            ));
        }
        self.meshes.remove(&mesh);
        Ok(())
    }

    fn render(&mut self, scene: &RenderScene) -> ProbeResult<RenderObservation> {
        self.active()?;
        let mut triangles = 0;
        for item in &scene.items {
            let mesh = self
                .meshes
                .values()
                .find(|mesh| mesh.asset == item.mesh)
                .ok_or_else(|| error(ID, ProviderErrorKind::Resource, "mesh is not uploaded"))?;
            triangles += (mesh.indices.len() / 3) as u64;
        }
        Ok(RenderObservation {
            visible_instances: scene.items.len() as u64,
            triangles,
        })
    }
}
