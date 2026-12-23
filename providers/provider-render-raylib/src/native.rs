use crate::descriptor;
use engine_core::{
    AssetId, HandlePool, MaterialId, ProviderDescriptor, ProviderError, ProviderErrorKind,
    Transform, Vec3,
};
use engine_platform_api::{Extent2D, WindowConfig, platform_error};
use engine_render_api::{
    ColorRgba8, RenderAsset, RenderFrame, RenderGeometry, RenderResourceId, RenderResourceTag,
    RendererBackend, RendererFrameStats,
};
use raylib::prelude::*;
use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, OpenOptions},
    io::{self, Write},
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    thread::{self, ThreadId},
    time::Instant,
};

static WINDOW_IN_USE: AtomicBool = AtomicBool::new(false);
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

struct WindowLease;

impl WindowLease {
    fn acquire() -> Result<Self, ProviderError> {
        WINDOW_IN_USE
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Self)
            .map_err(|_| {
                error(
                    ProviderErrorKind::Initialization,
                    "Raylib window is already in use",
                )
            })
    }
}

impl Drop for WindowLease {
    fn drop(&mut self) {
        WINDOW_IN_USE.store(false, Ordering::Release);
    }
}

struct NativeAsset {
    model: Model,
    textures: Vec<raylib::ffi::Texture2D>,
    mesh_materials: Vec<usize>,
    alpha_modes: Vec<AlphaMode>,
    triangles: u64,
}

#[derive(Debug, Clone, Copy)]
enum AlphaMode {
    Opaque,
    Mask(f32),
    Blend,
}

impl NativeAsset {
    fn new(model: Model, alpha_modes: Vec<AlphaMode>) -> Result<Self, ProviderError> {
        // UnloadModel frees material maps but deliberately leaves textures owned by the caller.
        let mut textures = BTreeMap::new();
        let raw = model.as_ref();
        if raw.materialCount > 0 && !raw.materials.is_null() {
            let default_texture = unsafe { raylib::ffi::rlGetTextureIdDefault() };
            for material in model.materials() {
                for map in material.maps() {
                    let texture = *map.texture().as_ref();
                    if texture.id != 0 && texture.id != default_texture {
                        textures.entry(texture.id).or_insert(texture);
                    }
                }
            }
        }
        let mut asset = Self {
            model,
            textures: textures.into_values().collect(),
            mesh_materials: Vec::new(),
            alpha_modes,
            triangles: 0,
        };
        let raw = asset.model.as_ref();
        if !asset.model.is_model_valid()
            || raw.meshCount <= 0
            || raw.meshes.is_null()
            || raw.materialCount <= 0
            || raw.materials.is_null()
            || raw.meshMaterial.is_null()
        {
            return Err(error(
                ProviderErrorKind::Resource,
                "Raylib loaded an empty model",
            ));
        }
        // The model owns meshMaterial with one entry per mesh until it is unloaded.
        let indices =
            unsafe { std::slice::from_raw_parts(raw.meshMaterial, raw.meshCount as usize) };
        for &index in indices {
            if index < 0 || index >= raw.materialCount {
                return Err(error(
                    ProviderErrorKind::Resource,
                    "invalid mesh material index",
                ));
            }
            asset.mesh_materials.push(index as usize);
        }
        asset
            .alpha_modes
            .resize(raw.materialCount as usize, AlphaMode::Opaque);
        asset.triangles = asset
            .model
            .meshes()
            .iter()
            .map(|mesh| mesh.as_ref().triangleCount.max(0) as u64)
            .sum();
        Ok(asset)
    }

    fn has_blending(&self) -> bool {
        self.mesh_materials
            .iter()
            .any(|&index| matches!(self.alpha_modes[index], AlphaMode::Blend))
    }
}

impl Drop for NativeAsset {
    fn drop(&mut self) {
        for texture in self.textures.drain(..) {
            // Each non-default texture is owned by this model and appears only once here.
            unsafe { raylib::ffi::UnloadTexture(texture) };
        }
    }
}

struct ShaderLocations {
    ambient: i32,
    direction: i32,
    light_color: i32,
    intensity: i32,
    camera: i32,
    fog_color: i32,
    fog_range: i32,
    fog_enabled: i32,
    alpha_cutoff: i32,
    alpha_blend: i32,
}

impl ShaderLocations {
    fn load(shader: &Shader) -> Result<Self, ProviderError> {
        let location = |name| {
            let value = shader.get_shader_location(name);
            if value < 0 {
                Err(error(
                    ProviderErrorKind::Initialization,
                    format!("shader uniform missing: {name}"),
                ))
            } else {
                Ok(value)
            }
        };
        Ok(Self {
            ambient: location("ambientColor")?,
            direction: location("lightDirection")?,
            light_color: location("lightColor")?,
            intensity: location("lightIntensity")?,
            camera: location("cameraPosition")?,
            fog_color: location("fogColor")?,
            fog_range: location("fogRange")?,
            fog_enabled: location("fogEnabled")?,
            alpha_cutoff: location("alphaCutoff")?,
            alpha_blend: location("alphaBlend")?,
        })
    }
}

// Fields drop in declaration order. GPU resources must be released before
// RaylibHandle closes the window, and the lease must be released last.
struct State {
    assets: HashMap<AssetId, NativeAsset>,
    handles: HashMap<RenderResourceId, AssetId>,
    pool: HandlePool<RenderResourceTag>,
    shader: Shader,
    locations: ShaderLocations,
    handle: RaylibHandle,
    thread: RaylibThread,
    owner: ThreadId,
    _lease: WindowLease,
}

/// Thread-affine renderer. Create, use and destroy it on the main thread.
///
/// The renderer cannot be moved to another thread.
///
/// ```compile_fail
/// use provider_render_raylib::RaylibRenderer;
/// let renderer = RaylibRenderer::default();
/// std::thread::spawn(move || drop(renderer));
/// ```
pub struct RaylibRenderer {
    state: Option<State>,
    instancing_enabled: bool,
}

impl Default for RaylibRenderer {
    fn default() -> Self {
        Self {
            state: None,
            instancing_enabled: true,
        }
    }
}

impl RaylibRenderer {
    /// Disable batching for diagnostics and reproducible comparison runs.
    pub fn set_instancing_enabled(&mut self, enabled: bool) {
        self.instancing_enabled = enabled;
    }

    /// Return the current window dimensions in screen coordinates.
    pub fn window_size(&mut self) -> Result<Extent2D, ProviderError> {
        let state = self.active()?;
        Ok(Extent2D {
            width: state.handle.get_screen_width().max(0) as u32,
            height: state.handle.get_screen_height().max(0) as u32,
        })
    }

    fn active(&mut self) -> Result<&mut State, ProviderError> {
        let state = self
            .state
            .as_mut()
            .ok_or_else(|| error(ProviderErrorKind::Runtime, "renderer is not initialized"))?;
        if state.owner != thread::current().id() {
            return Err(error(
                ProviderErrorKind::Runtime,
                "renderer used on a different thread",
            ));
        }
        Ok(state)
    }
}

impl RendererBackend for RaylibRenderer {
    fn descriptor(&self) -> ProviderDescriptor {
        descriptor()
    }

    fn initialize(&mut self, window: &WindowConfig) -> Result<(), ProviderError> {
        if self.state.is_some() {
            return Err(error(
                ProviderErrorKind::Runtime,
                "renderer is already initialized",
            ));
        }
        window
            .validate()
            .map_err(|message| error(ProviderErrorKind::InvalidInput, message))?;
        if window.size.width > i32::MAX as u32
            || window.size.height > i32::MAX as u32
            || window.title.contains('\0')
        {
            return Err(error(
                ProviderErrorKind::InvalidInput,
                "invalid window size or title",
            ));
        }
        let lease = WindowLease::acquire()?;
        let mut builder = raylib::init();
        builder
            .size(window.size.width as i32, window.size.height as i32)
            .title(&window.title)
            .resizable()
            .vsync();
        let (mut handle, thread) =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| builder.build())).map_err(
                |_| {
                    error(
                        ProviderErrorKind::Initialization,
                        "Raylib could not open the window",
                    )
                },
            )?;
        let mut shader = handle.load_shader_from_memory(
            &thread,
            Some(include_str!("lighting.vert")),
            Some(include_str!("lighting.frag")),
        );
        if !shader.is_shader_valid() {
            return Err(error(
                ProviderErrorKind::Initialization,
                "lighting shader failed to load",
            ));
        }
        let instance_location = shader.get_shader_location_attribute("instanceTransform");
        if instance_location != 8 {
            return Err(error(
                ProviderErrorKind::Initialization,
                "instanced transform attribute is unavailable",
            ));
        }
        // DrawMeshInstanced uses the model-matrix location as a vertex attribute.
        shader.locs_mut()[raylib::consts::ShaderLocationIndex::SHADER_LOC_MATRIX_MODEL as usize] =
            instance_location;
        let locations = ShaderLocations::load(&shader)?;
        self.state = Some(State {
            assets: HashMap::new(),
            handles: HashMap::new(),
            pool: HandlePool::new(),
            shader,
            locations,
            handle,
            thread,
            owner: thread::current().id(),
            _lease: lease,
        });
        Ok(())
    }

    fn upload_asset(&mut self, asset: &RenderAsset) -> Result<RenderResourceId, ProviderError> {
        asset
            .validate()
            .map_err(|message| error(ProviderErrorKind::InvalidInput, message))?;
        let state = self.active()?;
        if state.assets.contains_key(&asset.id) {
            return Err(error(
                ProviderErrorKind::InvalidInput,
                "asset is already uploaded",
            ));
        }
        let mesh = match &asset.geometry {
            RenderGeometry::Triangles { positions, indices } => {
                Some(triangle_mesh(positions, indices)?)
            }
            RenderGeometry::Cube { size } => {
                Some(Mesh::gen_mesh_cube(&state.thread, size.x, size.y, size.z))
            }
            RenderGeometry::Plane { width, depth } => {
                Some(Mesh::gen_mesh_plane(&state.thread, *width, *depth, 1, 1))
            }
            RenderGeometry::Sphere {
                radius,
                rings,
                slices,
            } => Some(Mesh::gen_mesh_sphere(
                &state.thread,
                *radius,
                i32::from(*rings),
                i32::from(*slices),
            )),
            RenderGeometry::Cylinder {
                radius,
                height,
                slices,
            } => Some(Mesh::gen_mesh_cylinder(
                &state.thread,
                *radius,
                *height,
                i32::from(*slices),
            )),
            RenderGeometry::Glb(_) => None,
        };
        let alpha_modes = match &asset.geometry {
            RenderGeometry::Glb(bytes) => validate_glb(bytes)?,
            _ => vec![AlphaMode::Opaque],
        };
        let model = if let Some(mesh) = mesh {
            // Transfer the mesh to the model. On failure the adapter still owns it.
            let weak = unsafe { mesh.make_weak() };
            match state
                .handle
                .load_model_from_mesh(&state.thread, weak.clone())
            {
                Ok(model) => model,
                Err(err) => {
                    unsafe { state.handle.unload_mesh(&state.thread, weak) };
                    return Err(error(ProviderErrorKind::Resource, err.to_string()));
                }
            }
        } else if let RenderGeometry::Glb(bytes) = &asset.geometry {
            let staged = StagedGlb::write(bytes)?;
            let path = staged
                .path
                .to_str()
                .ok_or_else(|| error(ProviderErrorKind::Resource, "temporary path is not UTF-8"))?;
            state
                .handle
                .load_model(&state.thread, path)
                .map_err(|err| error(ProviderErrorKind::Resource, err.to_string()))?
        } else {
            unreachable!()
        };
        let mut native = NativeAsset::new(model, alpha_modes)?;
        for material in native.model.materials_mut() {
            // The model borrows the shared shader. The state owns it until all models drop.
            *material.shader_mut().as_mut() = *state.shader.as_ref();
        }
        let resource = state
            .pool
            .allocate()
            .map_err(|err| error(ProviderErrorKind::Resource, err.to_string()))?;
        state.assets.insert(asset.id, native);
        state.handles.insert(resource, asset.id);
        Ok(resource)
    }

    fn destroy_asset(&mut self, resource: RenderResourceId) -> Result<(), ProviderError> {
        let state = self.active()?;
        if !state.pool.release(resource) {
            return Err(error(
                ProviderErrorKind::Resource,
                "stale or foreign render resource",
            ));
        }
        if let Some(id) = state.handles.remove(&resource) {
            state.assets.remove(&id);
        }
        Ok(())
    }

    fn resize(&mut self, size: Extent2D) -> Result<(), ProviderError> {
        if size.width == 0
            || size.height == 0
            || size.width > i32::MAX as u32
            || size.height > i32::MAX as u32
        {
            return Err(error(
                ProviderErrorKind::InvalidInput,
                "invalid window dimensions",
            ));
        }
        let state = self.active()?;
        state
            .handle
            .set_window_size(size.width as i32, size.height as i32);
        Ok(())
    }

    fn render(&mut self, frame: &RenderFrame) -> Result<RendererFrameStats, ProviderError> {
        let start = Instant::now();
        frame
            .validate()
            .map_err(|message| error(ProviderErrorKind::InvalidInput, message))?;
        let batch_size = if self.instancing_enabled { 16_384 } else { 1 };
        let state = self.active()?;
        let materials: BTreeMap<_, _> = frame.materials.iter().map(|m| (m.id, m.tint)).collect();
        let mut stats = RendererFrameStats::default();
        let mut batches: BTreeMap<(AssetId, Option<MaterialId>, bool), Vec<Matrix>> =
            BTreeMap::new();
        let mut transparent = Vec::new();
        for item in &frame.items {
            let asset = state.assets.get(&item.mesh).ok_or_else(|| {
                error(
                    ProviderErrorKind::Resource,
                    format!("mesh not uploaded: {}", item.mesh),
                )
            })?;
            stats.submitted_instances += 1;
            stats.triangles += asset.triangles;
            let scale = item.transform.scale;
            let mirrored = scale.x.is_sign_negative()
                ^ scale.y.is_sign_negative()
                ^ scale.z.is_sign_negative();
            let tint = item.material.map_or(ColorRgba8::WHITE, |id| materials[&id]);
            let matrix = transform_matrix(item.transform);
            if tint.3 < 255 || asset.has_blending() {
                let offset = item.transform.translation - frame.camera.position;
                transparent.push((offset.dot(offset), item.mesh, tint, mirrored, matrix));
            } else {
                batches
                    .entry((item.mesh, item.material, mirrored))
                    .or_default()
                    .push(matrix);
            }
        }
        // Transparent objects are submitted individually from far to near.
        transparent.sort_by(|a, b| b.0.total_cmp(&a.0));
        let locations = &state.locations;
        let shader = &mut state.shader;
        shader.set_shader_value(locations.ambient, rgb(frame.environment.ambient));
        let light = frame.environment.light;
        let direction = light
            .and_then(|l| l.direction.try_normalized())
            .unwrap_or(Vec3::new(0.0, -1.0, 0.0));
        shader.set_shader_value(locations.direction, [direction.x, direction.y, direction.z]);
        shader.set_shader_value(
            locations.light_color,
            rgb(light.map_or(ColorRgba8::WHITE, |l| l.color)),
        );
        shader.set_shader_value(locations.intensity, light.map_or(0.0, |l| l.intensity));
        let camera = frame.camera;
        shader.set_shader_value(
            locations.camera,
            [camera.position.x, camera.position.y, camera.position.z],
        );
        let fog = frame.environment.fog;
        shader.set_shader_value(
            locations.fog_color,
            rgb(fog.map_or(frame.environment.background, |f| f.color)),
        );
        shader.set_shader_value(
            locations.fog_range,
            fog.map_or([0.0, 1.0], |f| [f.start, f.end]),
        );
        shader.set_shader_value(
            locations.fog_enabled,
            if fog.is_some() { 1.0_f32 } else { 0.0 },
        );
        let native_camera = Camera3D::perspective(
            vec3(camera.position),
            vec3(camera.target),
            vec3(camera.up),
            camera.vertical_fov.to_degrees(),
        );
        let mut draw = state.handle.begin_drawing(&state.thread);
        draw.clear_background(color(frame.environment.background));
        {
            let mut mode = draw.begin_mode3D(native_camera);
            for ((id, material, mirrored), transforms) in batches {
                let tint = material.map_or(ColorRgba8::WHITE, |id| materials[&id]);
                let asset = state.assets.get_mut(&id).expect("validated asset");
                for chunk in transforms.chunks(batch_size) {
                    let calls = draw_batch(asset, shader, &state.locations, chunk, tint, mirrored);
                    stats.draw_calls += calls;
                    if chunk.len() > 1 {
                        stats.instanced_draw_calls += calls;
                    }
                }
            }
            if !transparent.is_empty() {
                // Preserve the depth buffer written by opaque geometry.
                unsafe { raylib::ffi::rlDisableDepthMask() };
                for (_, id, tint, mirrored, matrix) in transparent {
                    let asset = state.assets.get_mut(&id).expect("validated asset");
                    stats.draw_calls +=
                        draw_batch(asset, shader, &state.locations, &[matrix], tint, mirrored);
                }
                unsafe { raylib::ffi::rlEnableDepthMask() };
            }
            for line in &frame.debug_lines {
                mode.draw_line_3D(vec3(line.from), vec3(line.to), color(line.color));
            }
        }
        stats.draw_calls += frame.debug_lines.len() as u64;
        stats.cpu_submission = start.elapsed();
        let present = Instant::now();
        drop(draw);
        stats.present = present.elapsed();
        Ok(stats)
    }

    fn should_close(&self) -> bool {
        self.state
            .as_ref()
            .is_none_or(|state| state.handle.window_should_close())
    }

    fn shutdown(&mut self) {
        self.state.take();
    }
}

fn transform_matrix(transform: Transform) -> Matrix {
    let q = transform
        .rotation
        .try_normalized()
        .expect("validated rotation");
    let (x, y, z, w) = (q.x, q.y, q.z, q.w);
    let s = transform.scale;
    Matrix {
        m0: (1.0 - 2.0 * (y * y + z * z)) * s.x,
        m1: (2.0 * (x * y + z * w)) * s.x,
        m2: (2.0 * (x * z - y * w)) * s.x,
        m4: (2.0 * (x * y - z * w)) * s.y,
        m5: (1.0 - 2.0 * (x * x + z * z)) * s.y,
        m6: (2.0 * (y * z + x * w)) * s.y,
        m8: (2.0 * (x * z + y * w)) * s.z,
        m9: (2.0 * (y * z - x * w)) * s.z,
        m10: (1.0 - 2.0 * (x * x + y * y)) * s.z,
        m12: transform.translation.x,
        m13: transform.translation.y,
        m14: transform.translation.z,
        ..Matrix::identity()
    }
}

fn triangle_mesh(positions: &[Vec3], indices: &[u32]) -> Result<Mesh, ProviderError> {
    // Raylib owns these allocations after UploadMesh and frees them in UnloadMesh.
    let bytes = (indices.len() * 3 * std::mem::size_of::<f32>()) as u32;
    let mut raw: raylib::ffi::Mesh = unsafe { std::mem::zeroed() };
    raw.vertexCount = indices.len() as i32;
    raw.triangleCount = (indices.len() / 3) as i32;
    raw.vertices = unsafe { raylib::ffi::MemAlloc(bytes).cast() };
    raw.normals = unsafe { raylib::ffi::MemAlloc(bytes).cast() };
    let mut mesh = unsafe { Mesh::from_raw(raw) };
    if mesh.as_ref().vertices.is_null() || mesh.as_ref().normals.is_null() {
        return Err(error(ProviderErrorKind::Resource, "mesh allocation failed"));
    }
    // The validated index count bounds both arrays and every referenced position.
    unsafe {
        let vertices = std::slice::from_raw_parts_mut(mesh.as_mut().vertices, indices.len() * 3);
        let normals = std::slice::from_raw_parts_mut(mesh.as_mut().normals, indices.len() * 3);
        for (face, triangle) in indices.chunks_exact(3).enumerate() {
            let points = [
                positions[triangle[0] as usize],
                positions[triangle[1] as usize],
                positions[triangle[2] as usize],
            ];
            let normal = (points[1] - points[0])
                .cross(points[2] - points[0])
                .try_normalized()
                .expect("validated triangle");
            for (corner, point) in points.into_iter().enumerate() {
                let offset = (face * 3 + corner) * 3;
                vertices[offset..offset + 3].copy_from_slice(&[point.x, point.y, point.z]);
                normals[offset..offset + 3].copy_from_slice(&[normal.x, normal.y, normal.z]);
            }
        }
        raylib::ffi::UploadMesh(mesh.as_mut(), false);
    }
    if mesh.as_ref().vboId.is_null() {
        return Err(error(ProviderErrorKind::Resource, "mesh upload failed"));
    }
    Ok(mesh)
}

fn draw_batch(
    asset: &mut NativeAsset,
    shader: &mut Shader,
    locations: &ShaderLocations,
    transforms: &[Matrix],
    tint: ColorRgba8,
    mirrored: bool,
) -> u64 {
    let model_transform = *asset.model.transform();
    let matrices: Vec<raylib::ffi::Matrix> = transforms
        .iter()
        .map(|&matrix| (model_transform * matrix).into())
        .collect();
    if mirrored {
        // Mirroring reverses winding. Render both sides for these batches.
        unsafe { raylib::ffi::rlDisableBackfaceCulling() };
    }
    for (mesh_index, &material_index) in asset.mesh_materials.iter().enumerate() {
        let mesh = *asset.model.meshes()[mesh_index].as_ref();
        let material = &mut asset.model.materials_mut()[material_index];
        let diffuse = material.maps_mut()[0].color_mut();
        let original = *diffuse;
        let multiply = |a: u8, b: u8| ((u16::from(a) * u16::from(b)) / 255) as u8;
        *diffuse = Color::new(
            multiply(original.r, tint.0),
            multiply(original.g, tint.1),
            multiply(original.b, tint.2),
            multiply(original.a, tint.3),
        );
        let (cutoff, blend) = match asset.alpha_modes[material_index] {
            AlphaMode::Opaque => (0.0, tint.3 < 255),
            AlphaMode::Mask(cutoff) => (cutoff * f32::from(tint.3) / 255.0, tint.3 < 255),
            AlphaMode::Blend => (0.0, true),
        };
        shader.set_shader_value(locations.alpha_cutoff, cutoff);
        shader.set_shader_value(locations.alpha_blend, if blend { 1.0_f32 } else { 0.0 });
        // The binding's convenience method drops its converted matrix buffer before the call.
        // Keep the owned buffer alive until Raylib has consumed it.
        unsafe {
            raylib::ffi::DrawMeshInstanced(
                mesh,
                *material.as_ref(),
                matrices.as_ptr(),
                matrices.len() as i32,
            );
        }
        *material.maps_mut()[0].color_mut() = original;
    }
    if mirrored {
        unsafe { raylib::ffi::rlEnableBackfaceCulling() };
    }
    asset.mesh_materials.len() as u64
}

fn error(kind: ProviderErrorKind, message: impl Into<String>) -> ProviderError {
    platform_error("raylib", kind, message)
}
fn vec3(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}
fn color(c: ColorRgba8) -> Color {
    Color::new(c.0, c.1, c.2, c.3)
}
fn rgb(c: ColorRgba8) -> [f32; 3] {
    [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0]
}

// Raylib loads embedded images from GLB. External paths are left to the asset importer.
fn validate_glb(bytes: &[u8]) -> Result<Vec<AlphaMode>, ProviderError> {
    let invalid = || {
        error(
            ProviderErrorKind::InvalidInput,
            "GLB must contain valid self-contained data and embedded images",
        )
    };
    if bytes.len() < 20 || &bytes[16..20] != b"JSON" {
        return Err(invalid());
    }
    let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json = bytes
        .get(20..20_usize.checked_add(length).ok_or_else(invalid)?)
        .ok_or_else(invalid)?;
    let document: serde_json::Value = serde_json::from_slice(json).map_err(|_| invalid())?;
    if document
        .get("images")
        .and_then(|v| v.as_array())
        .is_some_and(|images| {
            images.iter().any(|image| {
                image.get("uri").is_some()
                    || image.get("bufferView").and_then(|v| v.as_u64()).is_none()
            })
        })
        || document
            .get("buffers")
            .and_then(|v| v.as_array())
            .is_some_and(|buffers| buffers.iter().any(|buffer| buffer.get("uri").is_some()))
    {
        return Err(invalid());
    }
    let mut modes = vec![AlphaMode::Opaque]; // Raylib reserves material index zero.
    if let Some(materials) = document.get("materials").and_then(|v| v.as_array()) {
        for material in materials {
            let mode = match material
                .get("alphaMode")
                .and_then(|v| v.as_str())
                .unwrap_or("OPAQUE")
            {
                "OPAQUE" => AlphaMode::Opaque,
                "MASK" => AlphaMode::Mask(
                    material
                        .get("alphaCutoff")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.5)
                        .clamp(0.0, 1.0) as f32,
                ),
                "BLEND" => AlphaMode::Blend,
                _ => return Err(invalid()),
            };
            modes.push(mode);
        }
    }
    Ok(modes)
}

struct StagedGlb {
    path: PathBuf,
}

impl StagedGlb {
    fn write(bytes: &[u8]) -> Result<Self, ProviderError> {
        for _ in 0..32 {
            let serial = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("engine-raylib-{}-{serial}.glb", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let staged = Self { path };
                    let written = file.write_all(bytes);
                    drop(file);
                    written.map_err(|err| error(ProviderErrorKind::Resource, err.to_string()))?;
                    return Ok(staged);
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(error(ProviderErrorKind::Resource, err.to_string())),
            }
        }
        Err(error(
            ProviderErrorKind::Resource,
            "could not allocate a temporary GLB",
        ))
    }
}

impl Drop for StagedGlb {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_operations_do_not_open_a_window() {
        let mut renderer = RaylibRenderer::default();
        assert!(renderer.should_close());
        assert!(
            renderer
                .resize(Extent2D {
                    width: 1,
                    height: 1
                })
                .is_err()
        );
        assert!(
            renderer
                .initialize(&WindowConfig {
                    title: "bad\0title".into(),
                    ..Default::default()
                })
                .is_err()
        );
        renderer.shutdown();
        renderer.shutdown();
    }

    #[test]
    fn staged_fixture_is_removed() {
        let bytes = include_bytes!("../assets/spike_building.glb");
        validate_glb(bytes).unwrap();
        let staged = StagedGlb::write(bytes).unwrap();
        let path = staged.path.clone();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        drop(staged);
        assert!(!path.exists());
        assert!(validate_glb(b"invalid").is_err());
    }

    #[test]
    fn transform_preserves_rotation_scale_and_translation() {
        let matrix = transform_matrix(Transform {
            translation: Vec3::new(5.0, 6.0, 7.0),
            rotation: engine_core::Quat::from_axis_angle(
                Vec3::new(0.0, 1.0, 0.0),
                engine_core::Radians::from_degrees(90.0),
            )
            .unwrap(),
            scale: Vec3::new(2.0, 3.0, 4.0),
        });
        assert!(matrix.m0.abs() < 1e-5);
        assert!((matrix.m2 + 2.0).abs() < 1e-5);
        assert!((matrix.m5 - 3.0).abs() < 1e-5);
        assert!((matrix.m8 - 4.0).abs() < 1e-5);
        assert_eq!((matrix.m12, matrix.m13, matrix.m14), (5.0, 6.0, 7.0));
    }

    #[test]
    fn glb_material_modes_and_embedded_images_are_checked() {
        fn glb(document: serde_json::Value) -> Vec<u8> {
            let mut json = serde_json::to_vec(&document).unwrap();
            json.resize((json.len() + 3) & !3, b' ');
            let mut bytes = Vec::new();
            bytes.extend_from_slice(b"glTF");
            bytes.extend_from_slice(&2_u32.to_le_bytes());
            bytes.extend_from_slice(&((20 + json.len()) as u32).to_le_bytes());
            bytes.extend_from_slice(&(json.len() as u32).to_le_bytes());
            bytes.extend_from_slice(b"JSON");
            bytes.extend_from_slice(&json);
            bytes
        }
        let modes = validate_glb(&glb(serde_json::json!({
            "materials": [{"alphaMode": "MASK", "alphaCutoff": 0.3}, {"alphaMode": "BLEND"}],
            "images": [{"bufferView": 0}], "buffers": [{"byteLength": 4}]
        })))
        .unwrap();
        assert!(matches!(modes[1], AlphaMode::Mask(cutoff) if (cutoff - 0.3).abs() < 1e-5));
        assert!(matches!(modes[2], AlphaMode::Blend));
        for document in [
            serde_json::json!({"images": [{"uri": "image.png"}]}),
            serde_json::json!({"buffers": [{"uri": "geometry.bin"}]}),
            serde_json::json!({"materials": [{"alphaMode": "UNKNOWN"}]}),
        ] {
            assert!(validate_glb(&glb(document)).is_err());
        }
        assert!(validate_glb(include_bytes!("../assets/city_building.glb")).is_ok());
    }
}
