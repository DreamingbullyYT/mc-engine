//! Safe, layered filesystem assets and Minecraft asset-index support.
use std::{fs, io, path::PathBuf};

use serde::Deserialize;
use sha1::{Digest, Sha1};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ResourceId {
    namespace: String,
    path: String,
}

impl ResourceId {
    pub fn new(namespace: impl Into<String>, path: impl Into<String>) -> Result<Self, ResourceError> {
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

    pub fn namespace(&self) -> &str { &self.namespace }
    pub fn path(&self) -> &str { &self.path }

    fn relative_path(&self) -> PathBuf {
        PathBuf::from("assets").join(&self.namespace).join(&self.path)
    }
}

fn valid_namespace(value: &str) -> bool {
    !value.is_empty() && value != "." && value != ".."
        && value.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-' || b == b'.')
}

fn valid_resource_path(value: &str) -> bool {
    !value.is_empty() && !value.starts_with('/') && !value.contains('\\')
        && value.split('/').all(|part| !part.is_empty() && part != "." && part != ".."
            && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-' || b == b'.'))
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
    fn from(value: io::Error) -> Self { Self::Io(value) }
}

/// Minecraft asset index objects map logical resource keys to SHA-1 object-store entries.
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
    pub fn object(&self, key: &str) -> Option<&AssetObject> { self.objects.get(key) }
    pub fn len(&self) -> usize { self.objects.len() }
    pub fn is_empty(&self) -> bool { self.objects.is_empty() }
}

/// Ordered filesystem roots; most recently added root has overlay priority.
#[derive(Default, Debug)]
pub struct AssetManager {
    roots: Vec<PathBuf>,
}
impl AssetManager {
    pub fn new() -> Self { Self::default() }
    pub fn add_root(&mut self, root: impl Into<PathBuf>) { self.roots.insert(0, root.into()); }
    pub fn roots(&self) -> &[PathBuf] { &self.roots }

    fn resolve_under_root(&self, root: &PathBuf, relative: &PathBuf) -> Option<PathBuf> {
        let canonical_root = fs::canonicalize(root).ok()?;
        let canonical_file = fs::canonicalize(canonical_root.join(relative)).ok()?;
        (canonical_file.starts_with(&canonical_root) && canonical_file.is_file()).then_some(canonical_file)
    }

    fn locate(&self, id: &ResourceId) -> Result<PathBuf, ResourceError> {
        let relative = id.relative_path();
        for root in &self.roots {
            if let Some(path) = self.resolve_under_root(root, &relative) { return Ok(path); }
        }
        Err(ResourceError::NotFound(id.clone()))
    }

    pub fn read(&self, id: &ResourceId) -> Result<Vec<u8>, ResourceError> {
        fs::read(self.locate(id)?).map_err(ResourceError::Io)
    }
    pub fn read_text(&self, id: &ResourceId) -> Result<String, ResourceError> {
        String::from_utf8(self.read(id)?).map_err(|e| ResourceError::Io(io::Error::new(io::ErrorKind::InvalidData, e)))
    }
    pub fn contains(&self, id: &ResourceId) -> bool { self.locate(id).is_ok() }

    /// Read a vanilla asset from the official-style hash object store and verify both size and SHA-1.
    pub fn read_indexed(&self, index: &AssetIndex, key: &str) -> Result<Vec<u8>, ResourceError> {
        let obj = index.object(key).ok_or_else(|| ResourceError::MissingIndexObject(key.to_owned()))?;
        if obj.hash.len() != 40 || !obj.hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ResourceError::InvalidIndex(format!("bad SHA-1 for {key}")));
        }
        let relative = PathBuf::from("assets/objects").join(&obj.hash[..2]).join(&obj.hash);
        for root in &self.roots {
            let Some(path) = self.resolve_under_root(root, &relative) else { continue; };
            let bytes = fs::read(path)?;
            if bytes.len() as u64 != obj.size {
                return Err(ResourceError::InvalidIndex(format!("size mismatch for {key}")));
            }
            let digest = format!("{:x}", Sha1::digest(&bytes));
            if digest != obj.hash {
                return Err(ResourceError::InvalidIndex(format!("SHA-1 mismatch for {key}")));
            }
            return Ok(bytes);
        }
        Err(ResourceError::MissingIndexObject(key.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let p = std::env::temp_dir().join(format!("mc-assets-{}-{n}", std::process::id()));
            fs::create_dir_all(&p).unwrap(); Self(p)
        }
        fn put(&self, path: &str, bytes: &[u8]) {
            let p = self.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, bytes).unwrap();
        }
    }
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    #[test] fn id_parse_and_validation() {
        assert_eq!(ResourceId::parse("blocks/stone.png").unwrap(), ResourceId::new("minecraft", "blocks/stone.png").unwrap());
        assert_eq!(ResourceId::parse("test:icon.png").unwrap().namespace(), "test");
        for bad in ["../x", "a/../../x", "/root", "a\\b", "a//b", "Upper", "..:x"] { assert!(ResourceId::parse(bad).is_err()); }
    }
    #[test] fn normal_asset_read_and_overlay() {
        let base = Temp::new(); let overlay = Temp::new();
        base.put("assets/minecraft/test.txt", b"base"); overlay.put("assets/minecraft/test.txt", b"pack");
        let mut manager = AssetManager::new(); manager.add_root(base.0.clone()); manager.add_root(overlay.0.clone());
        assert_eq!(manager.read_text(&ResourceId::parse("test.txt").unwrap()).unwrap(), "pack");
    }
    #[test] fn indexed_asset_checks_sha1_and_size() {
        let root = Temp::new();
        let hash = "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"; // SHA-1 of "hello"
        root.put(&format!("assets/objects/{}/{}", &hash[..2], hash), b"hello");
        let index = AssetIndex::parse(&format!(r#"{{"objects":{{"minecraft/test.txt":{{"hash":"{hash}","size":5}}}}}}"#)).unwrap();
        let mut manager = AssetManager::new(); manager.add_root(root.0.clone());
        assert_eq!(manager.read_indexed(&index, "minecraft/test.txt").unwrap(), b"hello");
        assert!(matches!(manager.read_indexed(&index, "missing"), Err(ResourceError::MissingIndexObject(_))));
    }
    #[test] fn index_rejects_corrupt_content() {
        let root = Temp::new();
        let hash = "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d";
        root.put(&format!("assets/objects/{}/{}", &hash[..2], hash), b"bad");
        let index = AssetIndex::parse(&format!(r#"{{"objects":{{"k":{{"hash":"{hash}","size":3}}}}}}"#)).unwrap();
        let mut manager = AssetManager::new(); manager.add_root(root.0.clone());
        assert!(matches!(manager.read_indexed(&index, "k"), Err(ResourceError::InvalidIndex(_))));
    }
    #[test] fn malformed_index_rejected() { assert!(AssetIndex::parse("not-json").is_err()); }
}
