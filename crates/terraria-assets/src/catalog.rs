//! Asset catalog and lazy-loading cache.
//!
//! The catalog indexes the `Content` tree of a verified installation without
//! following links outside it. The cache decodes an asset on first use and
//! hands out shared [`Arc`]s afterwards.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use crate::install::TerrariaInstall;
use crate::xnb::{DynamicSpriteFont, Effect, SoundEffect, Texture2D, Xnb, XnbError};

/// Everything that can go wrong while indexing or loading an asset.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// A filesystem operation failed.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Underlying error.
        source: io::Error,
    },
    /// The key is absolute, empty or contains `..`.
    #[error("invalid asset key {0}")]
    InvalidKey(PathBuf),
    /// The key resolves outside the `Content` directory.
    #[error("asset {0} resolves outside the Content directory")]
    OutsideRoot(PathBuf),
    /// Only XNB files can be loaded at this stage.
    #[error("{0} is not an XNB file")]
    NotXnb(PathBuf),
    /// The XNB holds a primary object the asset layer does not decode.
    #[error("unsupported primary reader {reader} in {path}")]
    UnsupportedReader {
        /// Asset path relative to `Content`.
        path: PathBuf,
        /// Reader type name from the XNB.
        reader: String,
    },
    /// The XNB could not be parsed.
    #[error("failed to decode {path}: {source}")]
    Xnb {
        /// Asset path relative to `Content`.
        path: PathBuf,
        /// Underlying XNB error.
        source: XnbError,
    },
}

/// A decoded primary asset.
#[derive(Debug, Clone, PartialEq)]
pub enum Asset {
    /// A `Texture2D`.
    Texture(Texture2D),
    /// Terraria's `DynamicSpriteFont`.
    Font(DynamicSpriteFont),
    /// A `SoundEffect`.
    Sound(SoundEffect),
    /// A compiled `Effect`.
    Effect(Effect),
}

/// Immutable index of the files in an installation's `Content` directory.
#[derive(Debug)]
pub struct AssetCatalog {
    root: PathBuf,
    canonical_root: PathBuf,
    entries: BTreeMap<PathBuf, u64>,
}

impl AssetCatalog {
    /// Indexes every regular file below `install.content_dir()`.
    pub fn scan(install: &TerrariaInstall) -> Result<Self, AssetError> {
        let root = install.content_dir().to_path_buf();
        let canonical_root = fs::canonicalize(&root).map_err(|source| AssetError::Io {
            path: root.clone(),
            source,
        })?;
        let mut entries = BTreeMap::new();
        walk(&root, &root, &canonical_root, &mut entries)?;
        Ok(Self {
            root,
            canonical_root,
            entries,
        })
    }

    /// Number of indexed files.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the installation has no content files.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Whether a relative key is indexed.
    #[must_use]
    pub fn contains(&self, key: &Path) -> bool {
        self.entries.contains_key(key)
    }

    /// Indexed files with their sizes in bytes.
    pub fn entries(&self) -> impl Iterator<Item = (&Path, u64)> {
        self.entries
            .iter()
            .map(|(path, size)| (path.as_path(), *size))
    }

    /// Root `Content` directory.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

fn walk(
    root: &Path,
    dir: &Path,
    canonical_root: &Path,
    out: &mut BTreeMap<PathBuf, u64>,
) -> Result<(), AssetError> {
    let entries = fs::read_dir(dir).map_err(|source| AssetError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| AssetError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|source| AssetError::Io {
            path: path.clone(),
            source,
        })?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            let canonical = fs::canonicalize(&path).map_err(|source| AssetError::Io {
                path: path.clone(),
                source,
            })?;
            if canonical.starts_with(canonical_root) {
                walk(root, &path, canonical_root, out)?;
            }
        } else if file_type.is_file() {
            let canonical = fs::canonicalize(&path).map_err(|source| AssetError::Io {
                path: path.clone(),
                source,
            })?;
            if !canonical.starts_with(canonical_root) {
                continue;
            }
            let relative = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
            let size = entry
                .metadata()
                .map_err(|source| AssetError::Io {
                    path: path.clone(),
                    source,
                })?
                .len();
            out.insert(relative, size);
        }
    }
    Ok(())
}

/// Lazy asset cache over a catalog.
#[derive(Debug)]
pub struct AssetCache {
    catalog: AssetCatalog,
    cache: HashMap<PathBuf, Arc<Asset>>,
}

impl AssetCache {
    /// Creates an empty cache for `catalog`.
    #[must_use]
    pub fn new(catalog: AssetCatalog) -> Self {
        Self {
            catalog,
            cache: HashMap::new(),
        }
    }

    /// The underlying catalog.
    #[must_use]
    pub fn catalog(&self) -> &AssetCatalog {
        &self.catalog
    }

    /// Number of decoded assets currently held.
    #[must_use]
    pub fn cached_len(&self) -> usize {
        self.cache.len()
    }

    /// Loads an asset by its path relative to `Content`, decoding it once.
    pub fn load(&mut self, key: &Path) -> Result<Arc<Asset>, AssetError> {
        let key = normalize_key(key)?;
        if let Some(asset) = self.cache.get(&key) {
            return Ok(Arc::clone(asset));
        }
        if !key
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xnb"))
        {
            return Err(AssetError::NotXnb(key));
        }
        let resolved = self.resolve(&key)?;
        let xnb = Xnb::from_path(&resolved).map_err(|source| AssetError::Xnb {
            path: key.clone(),
            source,
        })?;
        let asset = decode(&xnb, &key)?;
        let asset = Arc::new(asset);
        self.cache.insert(key, Arc::clone(&asset));
        Ok(asset)
    }

    fn resolve(&self, key: &Path) -> Result<PathBuf, AssetError> {
        let candidate = self.catalog.root.join(key);
        let canonical = fs::canonicalize(&candidate).map_err(|source| AssetError::Io {
            path: candidate,
            source,
        })?;
        if !canonical.starts_with(&self.catalog.canonical_root) {
            return Err(AssetError::OutsideRoot(key.to_path_buf()));
        }
        Ok(canonical)
    }
}

fn normalize_key(key: &Path) -> Result<PathBuf, AssetError> {
    if key.is_absolute() {
        return Err(AssetError::InvalidKey(key.to_path_buf()));
    }
    let mut normalized = PathBuf::new();
    for component in key.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(AssetError::InvalidKey(key.to_path_buf()));
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        return Err(AssetError::InvalidKey(key.to_path_buf()));
    }
    Ok(normalized)
}

fn decode(xnb: &Xnb, path: &Path) -> Result<Asset, AssetError> {
    let reader = xnb.primary_reader().type_name();
    let decoded = match reader {
        "Texture2DReader" => xnb.texture2d().map(Asset::Texture),
        "DynamicSpriteFontReader" => xnb.dynamic_sprite_font().map(Asset::Font),
        "SoundEffectReader" => xnb.sound_effect().map(Asset::Sound),
        "EffectReader" => xnb.effect().map(Asset::Effect),
        other => {
            return Err(AssetError::UnsupportedReader {
                path: path.to_path_buf(),
                reader: other.to_owned(),
            });
        }
    };
    decoded.map_err(|source| AssetError::Xnb {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    fn seven_bit(mut value: u32, out: &mut Vec<u8>) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            out.push(byte);
            if value == 0 {
                break;
            }
        }
    }

    fn string(value: &str, out: &mut Vec<u8>) {
        seven_bit(value.len() as u32, out);
        out.extend_from_slice(value.as_bytes());
    }

    fn tiny_texture_xnb() -> Vec<u8> {
        const READER: &str = "Microsoft.Xna.Framework.Content.Texture2DReader, \
Microsoft.Xna.Framework.Graphics, Version=4.0.0.0, Culture=neutral, \
PublicKeyToken=842cf8be1de50553";
        let mut payload = Vec::new();
        payload.extend_from_slice(&0i32.to_le_bytes()); // Color
        payload.extend_from_slice(&1i32.to_le_bytes()); // width
        payload.extend_from_slice(&1i32.to_le_bytes()); // height
        payload.extend_from_slice(&1i32.to_le_bytes()); // mips
        payload.extend_from_slice(&4i32.to_le_bytes()); // mip size
        payload.extend_from_slice(&[1, 2, 3, 4]);

        let mut body = Vec::new();
        seven_bit(1, &mut body);
        string(READER, &mut body);
        body.extend_from_slice(&0i32.to_le_bytes());
        seven_bit(0, &mut body);
        seven_bit(1, &mut body);
        body.extend_from_slice(&payload);

        let total = 10 + body.len();
        let mut file = Vec::new();
        file.extend_from_slice(b"XNB");
        file.extend_from_slice(&[b'w', 5, 0]);
        file.extend_from_slice(&(total as u32).to_le_bytes());
        file.extend_from_slice(&body);
        file
    }

    fn fake_install() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("steam_appid.txt"), "105600").unwrap();
        fs::write(dir.path().join("Terraria.exe"), b"MZ").unwrap();
        fs::create_dir_all(dir.path().join("Content/Images")).unwrap();
        fs::write(
            dir.path().join("Content/Images/one.xnb"),
            tiny_texture_xnb(),
        )
        .unwrap();
        fs::write(dir.path().join("Content/notes.txt"), b"not an asset").unwrap();
        dir
    }

    #[test]
    fn catalog_indexes_content_files() {
        let dir = fake_install();
        let install = TerrariaInstall::open(dir.path()).unwrap();
        let catalog = AssetCatalog::scan(&install).unwrap();
        assert_eq!(catalog.len(), 2);
        assert!(catalog.contains(Path::new("Images/one.xnb")));
        assert!(catalog.contains(Path::new("notes.txt")));
    }

    #[test]
    fn cache_loads_an_asset_once() {
        let dir = fake_install();
        let install = TerrariaInstall::open(dir.path()).unwrap();
        let mut cache = AssetCache::new(AssetCatalog::scan(&install).unwrap());
        let first = cache.load(Path::new("Images/one.xnb")).unwrap();
        let second = cache.load(Path::new("Images/one.xnb")).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(cache.cached_len(), 1);
        match &*first {
            Asset::Texture(texture) => assert_eq!(texture.width(), 1),
            other => panic!("expected texture, got {other:?}"),
        }
    }

    #[test]
    fn cache_rejects_parent_traversal() {
        let dir = fake_install();
        let install = TerrariaInstall::open(dir.path()).unwrap();
        let mut cache = AssetCache::new(AssetCatalog::scan(&install).unwrap());
        let err = cache.load(Path::new("../outside.xnb")).unwrap_err();
        assert!(matches!(err, AssetError::InvalidKey(_)));
    }

    #[test]
    fn cache_rejects_non_xnb_files() {
        let dir = fake_install();
        let install = TerrariaInstall::open(dir.path()).unwrap();
        let mut cache = AssetCache::new(AssetCatalog::scan(&install).unwrap());
        let err = cache.load(Path::new("notes.txt")).unwrap_err();
        assert!(matches!(err, AssetError::NotXnb(_)));
    }
}
