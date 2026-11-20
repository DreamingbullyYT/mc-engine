//! Safe, layered filesystem asset access. Resource identifiers are namespaced
//! (e.g. \`minecraft:ui/title.png\`) and resolve under \`assets/<namespace>/\`.

use std::{fs, io, path::PathBuf};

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
        PathBuf::from("assets").join(&self.namespace).join(&self.path)
    }
}

fn valid_namespace(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || b == b'_'
                || b == b'-'
                || b == b'.'
        })
}

fn valid_resource_path(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('/')
        && !value.contains('\\')
        && value.split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && segment.bytes().all(|b| {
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
    Io(io::Error),
}

impl std::fmt::Display for ResourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId(id) => write!(f, "invalid resource identifier: {id}"),
            Self::NotFound(id) => write!(f, "resource not found: {}:{}", id.namespace, id.path),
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

/// New roots have priority over previously-added roots, enabling resource-pack overlays.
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

    fn locate(&self, id: &ResourceId) -> Result<PathBuf, ResourceError> {
        let relative = id.relative_path();
        for root in &self.roots {
            let root = match fs::canonicalize(root) {
                Ok(path) => path,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            let candidate = match fs::canonicalize(root.join(&relative)) {
                Ok(path) => path,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.into()),
            };
            if candidate.starts_with(&root) && candidate.is_file() {
                return Ok(candidate);
            }
        }
        Err(ResourceError::NotFound(id.clone()))
    }

    pub fn read(&self, id: &ResourceId) -> Result<Vec<u8>, ResourceError> {
        fs::read(self.locate(id)?).map_err(ResourceError::Io)
    }

    pub fn read_text(&self, id: &ResourceId) -> Result<String, ResourceError> {
        String::from_utf8(self.read(id)?).map_err(|error| {
            ResourceError::Io(io::Error::new(io::ErrorKind::InvalidData, error))
        })
    }

    pub fn contains(&self, id: &ResourceId) -> bool {
        self.locate(id).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock")
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "mc-engine-assets-{}-{nonce}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create temp test directory");
            Self(path)
        }

        fn write(&self, relative: &str, bytes: &[u8]) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
            fs::write(path, bytes).expect("write fixture");
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn parses_default_and_explicit_namespace() {
        assert_eq!(
            ResourceId::parse("textures/block/stone.png").unwrap(),
            ResourceId::new("minecraft", "textures/block/stone.png").unwrap()
        );
        assert_eq!(
            ResourceId::parse("example:ui/icon.png").unwrap().namespace(),
            "example"
        );
    }

    #[test]
    fn rejects_traversal_and_invalid_characters() {
        for bad in [
            "../secret",
            "a/../../secret",
            "/absolute",
            "a\\b",
            "a//b",
            "UPPER.png",
        ] {
            assert!(ResourceId::parse(bad).is_err(), "accepted {bad}");
        }
        assert!(ResourceId::new("../escape", "x").is_err());
        assert!(ResourceId::new("..", "x").is_err());
    }

    #[test]
    fn reads_namespaced_assets_from_root() {
        let root = TestDir::new();
        root.write("assets/minecraft/textures/block/stone.png", b"stone");
        let mut assets = AssetManager::new();
        assets.add_root(root.0.clone());
        let id = ResourceId::parse("textures/block/stone.png").unwrap();
        assert_eq!(assets.read(&id).unwrap(), b"stone");
        assert!(assets.contains(&id));
    }

    #[test]
    fn newest_root_overlays_previous_root() {
        let base = TestDir::new();
        let pack = TestDir::new();
        base.write("assets/minecraft/test.txt", b"base");
        pack.write("assets/minecraft/test.txt", b"pack");
        let mut assets = AssetManager::new();
        assets.add_root(base.0.clone());
        assets.add_root(pack.0.clone());
        assert_eq!(
            assets.read_text(&ResourceId::parse("test.txt").unwrap()).unwrap(),
            "pack"
        );
    }

    #[test]
    fn missing_asset_is_reported() {
        let assets = AssetManager::new();
        assert!(matches!(
            assets.read(&ResourceId::parse("missing.bin").unwrap()),
            Err(ResourceError::NotFound(_))
        ));
    }
}
