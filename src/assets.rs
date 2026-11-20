//! Safe, layered filesystem assets and Minecraft asset-index support.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::Deserialize;
use sha1::{Digest, Sha1};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResourceId {
    namespace: String,
    path: String,
}

impl ResourceId {
    pub fn new(
        namespace: impl Into<String>,
        path: impl Into<String>,
    ) -> Result<Self, ResourceError> {
        let namespace = namespace.into();
        let path = path.into();
        if !valid_namespace(&namespace) || !valid_resource_path(&path) {
            return Err(ResourceError::InvalidId(format!("{namespace}:{path}")));
        }
        Ok(Self { namespace, path })
    }
    pub fn parse(value: &str) -> Result<Self, ResourceError> {
        let (namespace, path) = value.split_once(':').unwrap_or(("minecraft", value));
        Self::new(namespace, path)
    }
    pub fn namespace(&self) -> &str {
        &self.namespace
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    fn relative_path(&self) -> PathBuf {
        PathBuf::from("assets")
            .join(&self.namespace)
            .join(&self.path)
    }
}

fn valid_namespace(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-' || b == b'.'
        })
}
fn valid_resource_path(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('/')
        && !value.contains('\\')
        && value.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part.bytes().all(|b| {
                    b.is_ascii_lowercase()
                        || b.is_ascii_digit()
                        || b == b'_'
                        || b == b'-'
                        || b == b'.'
                })
        })
}

#[derive(Debug)]
pub enum ResourceError {
    InvalidId(String),
    NotFound(ResourceId),
    MissingIndexObject(String),
    InvalidIndex(String),
    Io(io::Error),
}
impl std::fmt::Display for ResourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId(id) => write!(f, "invalid resource identifier: {id}"),
            Self::NotFound(id) => write!(f, "resource not found: {}:{}", id.namespace, id.path),
            Self::MissingIndexObject(key) => write!(f, "asset index missing object: {key}"),
            Self::InvalidIndex(message) => write!(f, "invalid asset index: {message}"),
            Self::Io(error) => write!(f, "asset I/O error: {error}"),
        }
    }
}
impl std::error::Error for ResourceError {}
impl From<io::Error> for ResourceError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// Asset-index metadata embedded in official version manifests.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct AssetIndexMetadata {
    pub id: String,
    pub url: String,
    pub sha1: String,
    pub size: Option<u64>,
    #[serde(rename = "totalSize")]
    pub total_size: Option<u64>,
}

/// Official version-manifest entries contain the index descriptor under this field.
#[derive(Debug, Deserialize)]
pub struct VersionAssets {
    #[serde(rename = "assetIndex")]
    pub asset_index: AssetIndexMetadata,
}
impl VersionAssets {
    pub fn parse(version_json: &str) -> Result<Self, ResourceError> {
        serde_json::from_str(version_json).map_err(|e| ResourceError::InvalidIndex(e.to_string()))
    }
}

/// Asset-index object table. Logical keys map to SHA-1-addressed files.
#[derive(Debug, Deserialize)]
pub struct AssetIndex {
    objects: std::collections::HashMap<String, AssetObject>,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}
impl AssetIndex {
    pub fn parse(json: &str) -> Result<Self, ResourceError> {
        serde_json::from_str(json).map_err(|e| ResourceError::InvalidIndex(e.to_string()))
    }
    pub fn parse_verified(json: &str, expected_sha1: &str) -> Result<Self, ResourceError> {
        if expected_sha1.len() != 40 || !expected_sha1.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ResourceError::InvalidIndex(
                "invalid expected index SHA-1".into(),
            ));
        }
        let actual = format!("{:x}", Sha1::digest(json.as_bytes()));
        if actual != expected_sha1.to_ascii_lowercase() {
            return Err(ResourceError::InvalidIndex(
                "asset index SHA-1 mismatch".into(),
            ));
        }
        Self::parse(json)
    }
    pub fn object(&self, key: &str) -> Option<&AssetObject> {
        self.objects.get(key)
    }
    pub fn len(&self) -> usize {
        self.objects.len()
    }
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
}

#[derive(Default, Debug)]
pub struct AssetManager {
    roots: Vec<PathBuf>,
}
impl AssetManager {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_root(&mut self, root: impl Into<PathBuf>) {
        self.roots.insert(0, root.into());
    }
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    fn resolve_under_root(root: &Path, relative: &Path) -> Option<PathBuf> {
        let canonical_root = fs::canonicalize(root).ok()?;
        let canonical_file = fs::canonicalize(canonical_root.join(relative)).ok()?;
        (canonical_file.starts_with(&canonical_root) && canonical_file.is_file())
            .then_some(canonical_file)
    }
    fn locate(&self, id: &ResourceId) -> Result<PathBuf, ResourceError> {
        for root in &self.roots {
            if let Some(path) = Self::resolve_under_root(root, &id.relative_path()) {
                return Ok(path);
            }
        }
        Err(ResourceError::NotFound(id.clone()))
    }
    pub fn read(&self, id: &ResourceId) -> Result<Vec<u8>, ResourceError> {
        fs::read(self.locate(id)?).map_err(ResourceError::Io)
    }
    pub fn read_text(&self, id: &ResourceId) -> Result<String, ResourceError> {
        String::from_utf8(self.read(id)?)
            .map_err(|e| ResourceError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))
    }
    pub fn contains(&self, id: &ResourceId) -> bool {
        self.locate(id).is_ok()
    }

    /// Read a vanilla asset from the hash object store and verify size and SHA-1.
    pub fn read_indexed(&self, index: &AssetIndex, key: &str) -> Result<Vec<u8>, ResourceError> {
        let object = index
            .object(key)
            .ok_or_else(|| ResourceError::MissingIndexObject(key.to_owned()))?;
        if object.hash.len() != 40 || !object.hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ResourceError::InvalidIndex(format!("bad SHA-1 for {key}")));
        }
        let relative = PathBuf::from("assets/objects")
            .join(&object.hash[..2])
            .join(&object.hash);
        for root in &self.roots {
            let Some(path) = Self::resolve_under_root(root, &relative) else {
                continue;
            };
            let bytes = fs::read(path)?;
            if bytes.len() as u64 != object.size {
                return Err(ResourceError::InvalidIndex(format!(
                    "size mismatch for {key}"
                )));
            }
            if format!("{:x}", Sha1::digest(&bytes)) != object.hash {
                return Err(ResourceError::InvalidIndex(format!(
                    "SHA-1 mismatch for {key}"
                )));
            }
            return Ok(bytes);
        }
        Err(ResourceError::MissingIndexObject(key.to_owned()))
    }
}

/// Decoded RGBA image data suitable for uploading to the renderer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
impl ImageData {
    /// Valid RGBA images can safely be sampled by the software canvas.
    pub fn is_valid(&self) -> bool {
        let Some(pixel_count) = (self.width as usize).checked_mul(self.height as usize) else {
            return false;
        };
        pixel_count.checked_mul(4) == Some(self.rgba.len()) && self.width > 0 && self.height > 0
    }

    pub fn decode_png(bytes: &[u8]) -> Result<Self, ResourceError> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder
            .read_info()
            .map_err(|e| ResourceError::InvalidIndex(format!("PNG decode: {e}")))?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader
            .next_frame(&mut buffer)
            .map_err(|e| ResourceError::InvalidIndex(format!("PNG decode: {e}")))?;
        let source = &buffer[..info.buffer_size()];
        let pixel_count = (info.width as usize)
            .checked_mul(info.height as usize)
            .ok_or_else(|| ResourceError::InvalidIndex("PNG dimensions overflow".into()))?;
        let rgba_capacity = pixel_count
            .checked_mul(4)
            .ok_or_else(|| ResourceError::InvalidIndex("PNG dimensions overflow".into()))?;
        let mut rgba = Vec::with_capacity(rgba_capacity);
        match info.color_type {
            png::ColorType::Rgba => rgba.extend_from_slice(source),
            png::ColorType::Rgb => {
                for pixel in source.as_chunks::<3>().0 {
                    rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
                }
            }
            png::ColorType::Grayscale => {
                for &gray in source {
                    rgba.extend_from_slice(&[gray, gray, gray, 255]);
                }
            }
            png::ColorType::GrayscaleAlpha => {
                for pixel in source.as_chunks::<2>().0 {
                    rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]);
                }
            }
            png::ColorType::Indexed => {
                return Err(ResourceError::InvalidIndex(
                    "indexed PNG remained after expansion".into(),
                ));
            }
        }
        Ok(Self {
            width: info.width,
            height: info.height,
            rgba,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path =
                std::env::temp_dir().join(format!("mc-assets-{}-{nonce}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn put(&self, relative: &str, bytes: &[u8]) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn png_decoder_converts_rgb_to_rgba() {
        // Valid 1x1 RGB PNG fixture.
        let png = [
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92,
            0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        let image = ImageData::decode_png(&png).expect("decode fixture");
        assert_eq!((image.width, image.height), (1, 1));
        assert_eq!(image.rgba.len(), 4);
        assert_eq!(image.rgba, [255, 0, 0, 255]);
    }

    #[test]
    fn png_decoder_rejects_bad_bytes() {
        assert!(ImageData::decode_png(b"not png").is_err());
    }

    #[test]
    fn resource_ids_parse_and_reject_traversal() {
        assert_eq!(
            ResourceId::parse("blocks/stone.png").unwrap(),
            ResourceId::new("minecraft", "blocks/stone.png").unwrap()
        );
        assert_eq!(
            ResourceId::parse("test:icon.png").unwrap().namespace(),
            "test"
        );
        for bad in [
            "../x",
            "a/../../x",
            "/root",
            "a\\b",
            "a//b",
            "Upper",
            "..:x",
        ] {
            assert!(ResourceId::parse(bad).is_err());
        }
    }
    #[test]
    fn root_overlay_resolves_latest_first() {
        let base = Temp::new();
        let overlay = Temp::new();
        base.put("assets/minecraft/test.txt", b"base");
        overlay.put("assets/minecraft/test.txt", b"pack");
        let mut manager = AssetManager::new();
        manager.add_root(base.0.clone());
        manager.add_root(overlay.0.clone());
        assert_eq!(
            manager
                .read_text(&ResourceId::parse("test.txt").unwrap())
                .unwrap(),
            "pack"
        );
    }
    #[test]
    fn indexed_object_sha1_is_verified() {
        let root = Temp::new();
        let hash = "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d";
        root.put(&format!("assets/objects/{}/{}", &hash[..2], hash), b"hello");
        let index = AssetIndex::parse(&format!(
            r#"{{"objects":{{"minecraft/test.txt":{{"hash":"{hash}","size":5}}}}}}"#
        ))
        .unwrap();
        let mut manager = AssetManager::new();
        manager.add_root(root.0.clone());
        assert_eq!(
            manager.read_indexed(&index, "minecraft/test.txt").unwrap(),
            b"hello"
        );
        assert!(matches!(
            manager.read_indexed(&index, "absent"),
            Err(ResourceError::MissingIndexObject(_))
        ));
    }
    #[test]
    fn indexed_object_corruption_is_rejected() {
        let root = Temp::new();
        let hash = "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d";
        root.put(&format!("assets/objects/{}/{}", &hash[..2], hash), b"bad");
        let index = AssetIndex::parse(&format!(
            r#"{{"objects":{{"key":{{"hash":"{hash}","size":3}}}}}}"#
        ))
        .unwrap();
        let mut manager = AssetManager::new();
        manager.add_root(root.0.clone());
        assert!(matches!(
            manager.read_indexed(&index, "key"),
            Err(ResourceError::InvalidIndex(_))
        ));
    }

    #[test]
    fn parses_version_manifest_asset_index_descriptor() {
        let version = VersionAssets::parse(r#"{"assetIndex":{"id":"26","url":"https://example.invalid/index.json","sha1":"aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d","size":10,"totalSize":20}}"#).unwrap();
        assert_eq!(version.asset_index.id, "26");
        assert_eq!(version.asset_index.total_size, Some(20));
    }
    #[test]
    fn verifies_asset_index_json_digest() {
        let json = r#"{"objects":{}}"#;
        let digest = format!("{:x}", Sha1::digest(json.as_bytes()));
        assert!(AssetIndex::parse_verified(json, &digest).is_ok());
        assert!(matches!(
            AssetIndex::parse_verified(json, "0000000000000000000000000000000000000000"),
            Err(ResourceError::InvalidIndex(_))
        ));
    }
    #[test]
    fn malformed_json_index_fails() {
        assert!(AssetIndex::parse("not-json").is_err());
    }
}
