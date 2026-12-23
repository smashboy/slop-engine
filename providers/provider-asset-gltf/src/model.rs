use crate::{failure, package};
use engine_asset_api::*;
use engine_core::{Bounds, Radians, Vec3};
use gltf::{Node, Semantic, mesh::Mode};
use std::{collections::BTreeSet, path::Path};

type Matrix = [[f32; 4]; 4];
const IDENTITY: Matrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    let mut result = [[0.0; 4]; 4];
    for column in 0..4 {
        for row in 0..4 {
            result[column][row] = (0..4).map(|k| a[k][row] * b[column][k]).sum();
        }
    }
    result
}

fn transform(matrix: Matrix, p: [f32; 3]) -> Vec3 {
    let component =
        |r: usize| matrix[0][r] * p[0] + matrix[1][r] * p[1] + matrix[2][r] * p[2] + matrix[3][r];
    Vec3::new(component(0), component(1), component(2))
}

#[derive(Default)]
struct Extents(Option<(Vec3, Vec3)>);

impl Extents {
    fn include(&mut self, point: Vec3) -> Result<(), AssetError> {
        if !point.is_finite() {
            return Err(AssetError::invalid("non-finite model position"));
        }
        self.0 = Some(match self.0 {
            None => (point, point),
            Some((min, max)) => (
                Vec3::new(min.x.min(point.x), min.y.min(point.y), min.z.min(point.z)),
                Vec3::new(max.x.max(point.x), max.y.max(point.y), max.z.max(point.z)),
            ),
        });
        Ok(())
    }
}

fn mesh_bounds(
    mesh: gltf::Mesh<'_>,
    matrix: Matrix,
    buffers: &[Vec<u8>],
    extents: &mut Extents,
) -> Result<(), AssetError> {
    for primitive in mesh.primitives() {
        let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
        if let Some(positions) = reader.read_positions() {
            for position in positions {
                extents.include(transform(matrix, position))?;
            }
        }
    }
    Ok(())
}

fn visit(
    node: Node<'_>,
    parent: Matrix,
    buffers: &[Vec<u8>],
    extents: &mut Extents,
    ancestors: &mut BTreeSet<usize>,
) -> Result<(), AssetError> {
    if !ancestors.insert(node.index()) {
        return Err(AssetError::invalid("cycle in glTF scene"));
    }
    let matrix = multiply(parent, node.transform().matrix());
    if let Some(mesh) = node.mesh() {
        mesh_bounds(mesh, matrix, buffers, extents)?;
    }
    for child in node.children() {
        visit(child, matrix, buffers, extents, ancestors)?;
    }
    ancestors.remove(&node.index());
    Ok(())
}

pub fn import(root: &Path, source: &SourcePath, bytes: &[u8]) -> Result<ImportData, AssetError> {
    let package = package::package(root, source, bytes)?;
    let parsed = gltf::Gltf::from_slice(bytes).map_err(|e| failure("glTF", e))?;
    let doc = &parsed.document;
    let mut warnings = BTreeSet::new();
    if let Some(extensions) = package
        .json
        .get("extensionsUsed")
        .and_then(|v| v.as_array())
    {
        for extension in extensions.iter().filter_map(|v| v.as_str()) {
            warnings.insert(format!(
                "glTF extension {extension} is not interpreted by the importer"
            ));
        }
    }
    let mut materials = Vec::new();
    for material in doc.materials() {
        let pbr = material.pbr_metallic_roughness();
        let label = material
            .name()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("material {}", material.index().unwrap_or(0)));
        if material.normal_texture().is_some() {
            warnings.insert(format!("{label}: normal texture is not rendered"));
        }
        if material.occlusion_texture().is_some() {
            warnings.insert(format!("{label}: occlusion texture is not rendered"));
        }
        if material.emissive_texture().is_some() || material.emissive_factor() != [0.0; 3] {
            warnings.insert(format!("{label}: emissive material data is not rendered"));
        }
        if pbr.metallic_roughness_texture().is_some()
            || pbr.metallic_factor() != 0.0
            || pbr.roughness_factor() != 1.0
        {
            warnings.insert(format!("{label}: metallic/roughness data is not rendered"));
        }
        if pbr
            .base_color_texture()
            .is_some_and(|info| info.tex_coord() != 0)
        {
            warnings.insert(format!(
                "{label}: base color uses an unsupported texture coordinate set"
            ));
        }
        if material.double_sided() {
            warnings.insert(format!(
                "{label}: double-sided rendering depends on the renderer"
            ));
        }
        materials.push(MaterialMetadata {
            name: material.name().map(str::to_owned),
            base_color: pbr.base_color_factor(),
            base_color_texture: pbr
                .base_color_texture()
                .map(|info| info.texture().index() as u32),
            metallic: pbr.metallic_factor(),
            roughness: pbr.roughness_factor(),
            alpha_mode: format!("{:?}", material.alpha_mode()),
            double_sided: material.double_sided(),
        });
    }
    let mut primitive_count = 0;
    let mut triangle_count = 0u64;
    for mesh in doc.meshes() {
        for primitive in mesh.primitives() {
            primitive_count += 1;
            let Some(positions) = primitive.get(&Semantic::Positions) else {
                warnings.insert("A primitive has no position attribute".into());
                continue;
            };
            let count = primitive
                .indices()
                .map_or(positions.count(), |indices| indices.count());
            match primitive.mode() {
                Mode::Triangles => triangle_count += (count / 3) as u64,
                Mode::TriangleStrip | Mode::TriangleFan => {
                    triangle_count += count.saturating_sub(2) as u64;
                    warnings
                        .insert("Triangle strip/fan primitives require renderer support".into());
                }
                mode => {
                    warnings.insert(format!(
                        "Primitive mode {mode:?} is not supported by the triangle renderer"
                    ));
                }
            }
            if primitive.morph_targets().next().is_some() {
                warnings.insert(
                    "Morph targets are imported as source data and are not played by the renderer"
                        .into(),
                );
            }
        }
    }
    let skeletons: Vec<_> = doc
        .skins()
        .map(|skin| SkeletonMetadata {
            name: skin.name().map(str::to_owned),
            joint_count: skin.joints().count(),
            has_inverse_bind_matrices: skin.inverse_bind_matrices().is_some(),
        })
        .collect();
    if !skeletons.is_empty() {
        warnings
            .insert("Skinning is imported as source data and is not played by the renderer".into());
    }
    let mut clips = Vec::new();
    for animation in doc.animations() {
        let mut duration = 0.0f32;
        let mut interpolations = BTreeSet::new();
        let mut channel_count = 0;
        for channel in animation.channels() {
            channel_count += 1;
            interpolations.insert(format!("{:?}", channel.sampler().interpolation()));
            let reader =
                channel.reader(|buffer| package.buffers.get(buffer.index()).map(Vec::as_slice));
            if let Some(inputs) = reader.read_inputs() {
                for time in inputs {
                    if !time.is_finite() || time < 0.0 {
                        return Err(AssetError::invalid("invalid animation time"));
                    }
                    duration = duration.max(time);
                }
            } else {
                warnings.insert("An animation input accessor could not be read".into());
            }
        }
        clips.push(ClipMetadata {
            name: animation.name().map(str::to_owned),
            duration_seconds: duration,
            channel_count,
            interpolations: interpolations.into_iter().collect(),
        });
    }
    if !clips.is_empty() {
        warnings.insert(
            "Animation clips are imported as metadata; runtime playback is unavailable".into(),
        );
    }
    let mut extents = Extents::default();
    if let Some(scene) = doc.default_scene().or_else(|| doc.scenes().next()) {
        for node in scene.nodes() {
            visit(
                node,
                IDENTITY,
                &package.buffers,
                &mut extents,
                &mut BTreeSet::new(),
            )?;
        }
    } else {
        for mesh in doc.meshes() {
            mesh_bounds(mesh, IDENTITY, &package.buffers, &mut extents)?;
        }
    }
    let bounds = extents.0.and_then(|(min, max)| Bounds::new(min, max));
    let (target, radius) = bounds.map_or((Vec3::ZERO, 1.0), |bounds| {
        let center = (bounds.min() + bounds.max()) * 0.5;
        (
            center,
            (bounds.max() - bounds.min()).length().max(0.01) * 0.5,
        )
    });
    let vertical_fov = Radians::from_degrees(50.0);
    let distance = radius / (vertical_fov.0 * 0.5).sin() * 1.15;
    let direction = Vec3::new(1.0, 0.75, 1.0).try_normalized().unwrap();
    let preview = AssetPreview::Model {
        position: target + direction * distance,
        target,
        vertical_fov,
    };
    Ok(ImportData {
        source_hash: package.hash,
        dependencies: package.dependencies,
        metadata: AssetMetadata::Model(ModelMetadata {
            bounds,
            primitive_count,
            triangle_count,
            materials,
            skeletons,
            clips,
        }),
        preview,
        warnings: warnings.into_iter().collect(),
        content: AssetContent::ModelGlb(package.glb),
    })
}
