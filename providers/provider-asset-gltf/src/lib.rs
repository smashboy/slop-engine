//! glTF/GLB, image and audio metadata importer.

mod model;
mod package;

use engine_asset_api::*;
use engine_core::{
    ContractVersionRange, ProviderCapabilities, ProviderCapability, ProviderCategory,
    ProviderDescriptor, Version,
};
use image::GenericImageView;
use sha2::{Digest, Sha256};
use std::{fs, io::Cursor, path::Path};

#[derive(Debug, Default, Clone, Copy)]
pub struct GltfImporter;

pub fn descriptor() -> ProviderDescriptor {
    ProviderDescriptor {
        id: "gltf".parse().expect("valid provider ID"),
        version: Version::new(0, 1, 0),
        contract_versions: ContractVersionRange::new(Version::new(0, 1, 0), Version::new(0, 2, 0))
            .unwrap(),
        category: ProviderCategory::Importer,
        required_host_services: Default::default(),
        capabilities: ProviderCapabilities {
            portable: [ProviderCapability::AssetImport].into_iter().collect(),
            ..Default::default()
        },
        portability_notes: vec![
            "glTF resources are packaged into a self-contained GLB.".into(),
            "PNG and JPEG images, WAV and Ogg Vorbis audio are supported.".into(),
        ],
        unsupported_features: Default::default(),
        diagnostic_counters: Default::default(),
    }
}

fn failure(context: &str, error: impl std::fmt::Display) -> AssetError {
    AssetError::invalid(format!("{context}: {error}"))
}

fn read(root: &Path, source: &SourcePath) -> Result<Vec<u8>, AssetError> {
    fs::read(source.in_project(root)).map_err(|e| failure(source.as_str(), e))
}

fn hash(source: &[u8], resources: &std::collections::BTreeMap<String, Vec<u8>>) -> SourceHash {
    let mut digest = Sha256::new();
    digest.update((source.len() as u64).to_le_bytes());
    digest.update(source);
    for (name, bytes) in resources {
        digest.update((name.len() as u64).to_le_bytes());
        digest.update(name.as_bytes());
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(bytes);
    }
    SourceHash(format!("{:x}", digest.finalize()))
}

impl AssetImporter for GltfImporter {
    fn descriptor(&self) -> ProviderDescriptor {
        descriptor()
    }

    fn import(&self, root: &Path, source: &SourcePath) -> Result<ImportData, AssetError> {
        let bytes = read(root, source)?;
        let extension = source
            .as_str()
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase());
        match extension.as_deref() {
            Some("glb" | "gltf") => model::import(root, source, &bytes),
            Some("png" | "jpg" | "jpeg") => import_image(&bytes),
            Some("wav" | "ogg") => import_audio(&bytes, extension.as_deref().unwrap()),
            _ => Err(AssetError::invalid("unsupported asset format")),
        }
    }
}

fn import_image(bytes: &[u8]) -> Result<ImportData, AssetError> {
    let image = image::load_from_memory(bytes).map_err(|e| failure("image", e))?;
    let (width, height) = image.dimensions();
    let channels = image.color().channel_count();
    let thumbnail = image.thumbnail(96, 96).to_rgba8();
    let preview = AssetPreview::Texture {
        width: thumbnail.width(),
        height: thumbnail.height(),
        rgba8: thumbnail.into_raw(),
    };
    Ok(ImportData {
        source_hash: hash(bytes, &Default::default()),
        dependencies: vec![],
        metadata: AssetMetadata::Texture {
            width,
            height,
            channels,
        },
        preview,
        warnings: vec![],
        content: AssetContent::TextureRgba8 {
            width,
            height,
            rgba8: image.to_rgba8().into_raw(),
        },
    })
}

fn import_audio(bytes: &[u8], extension: &str) -> Result<ImportData, AssetError> {
    let (sample_rate, channels, frames) = match extension {
        "wav" => {
            let reader =
                hound::WavReader::new(Cursor::new(bytes)).map_err(|e| failure("WAV", e))?;
            let spec = reader.spec();
            if spec.channels == 0 {
                return Err(AssetError::invalid("WAV has no channels"));
            }
            (
                spec.sample_rate,
                spec.channels,
                u64::from(reader.duration()),
            )
        }
        "ogg" => {
            let mut reader = lewton::inside_ogg::OggStreamReader::new(Cursor::new(bytes))
                .map_err(|e| failure("Ogg Vorbis", e))?;
            let channels = u16::from(reader.ident_hdr.audio_channels);
            let rate = reader.ident_hdr.audio_sample_rate;
            if channels == 0 {
                return Err(AssetError::invalid("Ogg has no channels"));
            }
            let mut frames = 0u64;
            while let Some(packet) = reader
                .read_dec_packet_itl()
                .map_err(|e| failure("Ogg Vorbis", e))?
            {
                frames += (packet.len() / usize::from(channels)) as u64;
            }
            (rate, channels, frames)
        }
        _ => unreachable!(),
    };
    if sample_rate == 0 {
        return Err(AssetError::invalid("audio sample rate is zero"));
    }
    let duration_seconds = frames as f64 / f64::from(sample_rate);
    Ok(ImportData {
        source_hash: hash(bytes, &Default::default()),
        dependencies: vec![],
        metadata: AssetMetadata::Audio {
            sample_rate,
            channels,
            frames,
            duration_seconds,
        },
        preview: AssetPreview::Audio { duration_seconds },
        warnings: vec![],
        content: AssetContent::AudioSource,
    })
}
