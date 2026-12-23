use crate::{failure, hash, read};
use base64::Engine;
use engine_asset_api::{AssetError, SourceHash, SourcePath};
use gltf::{buffer, image as gltf_image};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

struct Resources<'a> {
    root: &'a Path,
    source: &'a SourcePath,
    files: BTreeMap<String, Vec<u8>>,
    paths: BTreeSet<SourcePath>,
}

impl Resources<'_> {
    fn load(&mut self, uri: &str) -> Result<Vec<u8>, AssetError> {
        if let Some(data) = uri.strip_prefix("data:") {
            let (header, body) = data
                .split_once(',')
                .ok_or_else(|| AssetError::invalid("invalid data URI"))?;
            if !header.ends_with(";base64") {
                return Err(AssetError::invalid("only base64 data URIs are supported"));
            }
            return base64::engine::general_purpose::STANDARD
                .decode(body)
                .map_err(|e| failure("data URI", e));
        }
        if let Some(bytes) = self.files.get(uri) {
            return Ok(bytes.clone());
        }
        let decoded = decode_uri(uri)?;
        let path = self.source.resolve(&decoded)?;
        let bytes = read(self.root, &path)?;
        self.paths.insert(path);
        self.files.insert(uri.to_owned(), bytes.clone());
        Ok(bytes)
    }
}

fn decode_uri(uri: &str) -> Result<String, AssetError> {
    let mut bytes = Vec::new();
    let mut input = uri.as_bytes().iter().copied();
    while let Some(byte) = input.next() {
        if byte == b'%' {
            let high = input.next().and_then(|c| (c as char).to_digit(16));
            let low = input.next().and_then(|c| (c as char).to_digit(16));
            let (Some(high), Some(low)) = (high, low) else {
                return Err(AssetError::invalid("invalid URI escape"));
            };
            bytes.push((high * 16 + low) as u8);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).map_err(|e| failure("resource URI", e))
}

pub struct Package {
    pub glb: Vec<u8>,
    pub buffers: Vec<Vec<u8>>,
    pub hash: SourceHash,
    pub dependencies: Vec<SourcePath>,
    pub json: Value,
}

fn append_aligned(out: &mut Vec<u8>, bytes: &[u8]) -> usize {
    out.resize((out.len() + 3) & !3, 0);
    let offset = out.len();
    out.extend_from_slice(bytes);
    offset
}

pub fn package(root: &Path, source: &SourcePath, bytes: &[u8]) -> Result<Package, AssetError> {
    let parsed = gltf::Gltf::from_slice(bytes).map_err(|e| failure("glTF", e))?;
    let json_bytes = if bytes.starts_with(b"glTF") {
        gltf::binary::Glb::from_slice(bytes)
            .map_err(|e| failure("GLB", e))?
            .json
            .into_owned()
    } else {
        bytes.to_vec()
    };
    let mut json: Value =
        serde_json::from_slice(&json_bytes).map_err(|e| failure("glTF JSON", e))?;
    let mut resources = Resources {
        root,
        source,
        files: BTreeMap::new(),
        paths: BTreeSet::new(),
    };
    let mut buffers = Vec::new();
    for buffer in parsed.document.buffers() {
        let mut data = match buffer.source() {
            buffer::Source::Bin => parsed
                .blob
                .clone()
                .ok_or_else(|| AssetError::invalid("missing GLB binary chunk"))?,
            buffer::Source::Uri(uri) => resources.load(uri)?,
        };
        if data.len() < buffer.length() {
            return Err(AssetError::invalid("glTF buffer is shorter than declared"));
        }
        data.truncate(buffer.length());
        buffers.push(data);
    }

    let mut binary = Vec::new();
    let offsets: Vec<_> = buffers
        .iter()
        .map(|data| append_aligned(&mut binary, data))
        .collect();
    if let Some(views) = json.get_mut("bufferViews").and_then(Value::as_array_mut) {
        for view in views {
            let index = view["buffer"]
                .as_u64()
                .ok_or_else(|| AssetError::invalid("missing buffer index"))?
                as usize;
            let offset = view["byteOffset"].as_u64().unwrap_or(0) as usize;
            let base = *offsets
                .get(index)
                .ok_or_else(|| AssetError::invalid("invalid buffer index"))?;
            view["buffer"] = json!(0);
            view["byteOffset"] = json!(base + offset);
        }
    }
    if json.get("bufferViews").is_none() {
        json["bufferViews"] = json!([]);
    }
    for image in parsed.document.images() {
        let (data, external) = match image.source() {
            gltf_image::Source::Uri { uri, .. } => (resources.load(uri)?, true),
            gltf_image::Source::View { view, .. } => {
                let buffer = &buffers[view.buffer().index()];
                let end = view
                    .offset()
                    .checked_add(view.length())
                    .ok_or_else(|| AssetError::invalid("image view overflow"))?;
                let data = buffer
                    .get(view.offset()..end)
                    .ok_or_else(|| AssetError::invalid("image view outside buffer"))?;
                (data.to_vec(), false)
            }
        };
        let format = image::guess_format(&data).map_err(|e| failure("glTF image", e))?;
        let mime = match format {
            image::ImageFormat::Png => "image/png",
            image::ImageFormat::Jpeg => "image/jpeg",
            _ => {
                return Err(AssetError::invalid(
                    "only PNG and JPEG glTF images are supported",
                ));
            }
        };
        image::load_from_memory(&data).map_err(|e| failure("glTF image", e))?;
        if external {
            let offset = append_aligned(&mut binary, &data);
            let views = json["bufferViews"].as_array_mut().unwrap();
            let index = views.len();
            views.push(json!({"buffer": 0, "byteOffset": offset, "byteLength": data.len()}));
            let entry = &mut json["images"][image.index()];
            entry.as_object_mut().unwrap().remove("uri");
            entry["bufferView"] = json!(index);
            entry["mimeType"] = json!(mime);
        }
    }
    json["buffers"] = json!([{ "byteLength": binary.len() }]);
    let mut json_chunk = serde_json::to_vec(&json).map_err(|e| failure("GLB JSON", e))?;
    json_chunk.resize((json_chunk.len() + 3) & !3, b' ');
    binary.resize((binary.len() + 3) & !3, 0);
    let length = 12usize
        .checked_add(8 + json_chunk.len())
        .and_then(|n| n.checked_add(8 + binary.len()))
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| AssetError::invalid("GLB exceeds format size"))?;
    let mut glb = Vec::with_capacity(length as usize);
    glb.extend_from_slice(b"glTF");
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&length.to_le_bytes());
    glb.extend_from_slice(&(json_chunk.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"JSON");
    glb.extend_from_slice(&json_chunk);
    glb.extend_from_slice(&(binary.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"BIN\0");
    glb.extend_from_slice(&binary);
    gltf::Gltf::from_slice(&glb).map_err(|e| failure("packaged GLB", e))?;
    Ok(Package {
        glb,
        buffers,
        hash: hash(bytes, &resources.files),
        dependencies: resources.paths.into_iter().collect(),
        json,
    })
}
