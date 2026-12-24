//! Structural detection of a Terraria installation.
//!
//! Assets are never bundled: the engine reads them from a user-supplied copy of
//! the game. [`TerrariaInstall::open`] checks installation layout markers
//! (Steam app id file or app manifest, executable, `Content` folder). It does
//! **not** verify ownership, Steam account entitlement or a license, and no
//! Steamworks check is performed. Files can be forged; see `docs/LEGAL.md`.

use std::fs;
use std::path::{Path, PathBuf};

/// Steam application id of Terraria.
pub const TERRARIA_APP_ID: u32 = 105_600;

/// File that tells the Steam client which app a game directory belongs to.
pub const STEAM_APP_ID_FILE: &str = "steam_appid.txt";

/// Everything that can go wrong while locating a Terraria installation.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// Neither `--install` nor `TERRARIA_DIR` was given.
    #[error("no Terraria installation specified: pass a path or set TERRARIA_DIR")]
    NotConfigured,
    /// The path is not a directory.
    #[error("Terraria installation not found: {0}")]
    NotADirectory(PathBuf),
    /// A required file or directory is missing.
    #[error("missing {missing} in {dir}")]
    MissingFile {
        /// Installation directory.
        dir: PathBuf,
        /// Expected entry.
        missing: &'static str,
    },
    /// Neither `steam_appid.txt` nor the Steam app manifest is present.
    #[error(
        "no Steam installation marker in {0}: expected {1} = {TERRARIA_APP_ID} or appmanifest_{TERRARIA_APP_ID}.acf"
    )]
    MissingInstallMarker(PathBuf, &'static str),
    /// The recorded app id belongs to another game.
    #[error("Steam app id mismatch in {path}: expected {TERRARIA_APP_ID}, found {found}")]
    AppIdMismatch {
        /// File that recorded the id.
        path: PathBuf,
        /// Id that was found.
        found: String,
    },
    /// Reading from disk failed.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
}

/// Structural markers found in a Terraria installation directory.
///
/// These markers only indicate the layout of a game installation; they are not
/// proof of ownership or license entitlement.
#[derive(Debug, Clone)]
pub struct InstallEvidence {
    /// Installation root.
    pub install_dir: PathBuf,
    /// `Terraria.exe`.
    pub executable: PathBuf,
    /// Steam app id (105600).
    pub steam_app_id: u32,
    /// `steam_appid.txt`, when present.
    pub steam_app_id_file: Option<PathBuf>,
    /// `appmanifest_105600.acf` from the surrounding Steam library, when found.
    pub app_manifest: Option<PathBuf>,
    /// `Content` directory with the original assets.
    pub content_dir: PathBuf,
    /// Number of entries directly inside `Content`.
    pub content_entries: usize,
}

/// A detected Terraria installation (structural layout markers only).
#[derive(Debug, Clone)]
pub struct TerrariaInstall {
    root: PathBuf,
    content: PathBuf,
    evidence: InstallEvidence,
}

impl TerrariaInstall {
    /// Opens the installation given explicitly or through `TERRARIA_DIR`.
    pub fn discover(explicit: Option<PathBuf>) -> Result<Self, InstallError> {
        if let Some(path) = explicit {
            return Self::open(path);
        }
        if let Some(path) = std::env::var_os("TERRARIA_DIR") {
            return Self::open(path);
        }
        Err(InstallError::NotConfigured)
    }

    /// Verifies and opens the installation at `root`.
    ///
    /// The check is structural: it proves the directory looks like a Terraria
    /// install registered with Steam app 105600, not that the user owns it.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, InstallError> {
        let root = root.as_ref();
        if !root.is_dir() {
            return Err(InstallError::NotADirectory(root.to_path_buf()));
        }
        let executable = root.join("Terraria.exe");
        if !executable.is_file() {
            return Err(InstallError::MissingFile {
                dir: root.to_path_buf(),
                missing: "Terraria.exe",
            });
        }

        let app_id_file = root.join(STEAM_APP_ID_FILE);
        let mut steam_app_id_file = None;
        if app_id_file.is_file() {
            let text = fs::read_to_string(&app_id_file).map_err(|source| InstallError::Io {
                path: app_id_file.clone(),
                source,
            })?;
            let trimmed = text.trim();
            let id: u32 = trimmed.parse().map_err(|_| InstallError::AppIdMismatch {
                path: app_id_file.clone(),
                found: trimmed.to_owned(),
            })?;
            if id != TERRARIA_APP_ID {
                return Err(InstallError::AppIdMismatch {
                    path: app_id_file.clone(),
                    found: id.to_string(),
                });
            }
            steam_app_id_file = Some(app_id_file);
        }

        let manifest_name = format!("appmanifest_{TERRARIA_APP_ID}.acf");
        let app_manifest = root.parent().and_then(|parent| {
            let direct = parent.join(&manifest_name);
            if direct.is_file() {
                return Some(direct);
            }
            // Standard Steam layout: steamapps/common/Terraria, so the
            // manifest lives one level above `common`.
            parent
                .parent()
                .map(|steamapps| steamapps.join(&manifest_name))
                .filter(|path| path.is_file())
        });

        if steam_app_id_file.is_none() && app_manifest.is_none() {
            return Err(InstallError::MissingInstallMarker(
                root.to_path_buf(),
                STEAM_APP_ID_FILE,
            ));
        }

        let content = root.join("Content");
        if !content.is_dir() {
            return Err(InstallError::MissingFile {
                dir: root.to_path_buf(),
                missing: "Content",
            });
        }
        let content_entries = fs::read_dir(&content)
            .map_err(|source| InstallError::Io {
                path: content.clone(),
                source,
            })?
            .flatten()
            .count();

        let evidence = InstallEvidence {
            install_dir: root.to_path_buf(),
            executable,
            steam_app_id: TERRARIA_APP_ID,
            steam_app_id_file,
            app_manifest,
            content_dir: content.clone(),
            content_entries,
        };
        Ok(Self {
            root: root.to_path_buf(),
            content,
            evidence,
        })
    }

    /// Installation root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Directory with the original XNB assets.
    #[must_use]
    pub fn content_dir(&self) -> &Path {
        &self.content
    }

    /// Structural installation markers (not proof of ownership).
    #[must_use]
    pub fn evidence(&self) -> &InstallEvidence {
        &self.evidence
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_install(
        steam_app_id: Option<&str>,
        with_exe: bool,
        with_content: bool,
    ) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        if let Some(id) = steam_app_id {
            fs::write(dir.path().join(STEAM_APP_ID_FILE), id).unwrap();
        }
        if with_exe {
            fs::write(dir.path().join("Terraria.exe"), b"MZ").unwrap();
        }
        if with_content {
            fs::create_dir(dir.path().join("Content")).unwrap();
        }
        dir
    }

    #[test]
    fn accepts_valid_layout() {
        let dir = fake_install(Some("105600"), true, true);
        let install = TerrariaInstall::open(dir.path()).unwrap();
        assert_eq!(install.evidence().steam_app_id, TERRARIA_APP_ID);
        assert!(install.evidence().steam_app_id_file.is_some());
        assert_eq!(install.evidence().content_entries, 0);
    }

    #[test]
    fn rejects_wrong_app_id() {
        let dir = fake_install(Some("440"), true, true);
        let err = TerrariaInstall::open(dir.path()).unwrap_err();
        assert!(matches!(err, InstallError::AppIdMismatch { .. }));
    }

    #[test]
    fn rejects_missing_installation_marker() {
        let dir = fake_install(None, true, true);
        let err = TerrariaInstall::open(dir.path()).unwrap_err();
        assert!(matches!(err, InstallError::MissingInstallMarker(..)));
    }

    #[test]
    fn rejects_missing_executable() {
        let dir = fake_install(Some("105600"), false, true);
        let err = TerrariaInstall::open(dir.path()).unwrap_err();
        assert!(matches!(
            err,
            InstallError::MissingFile {
                missing: "Terraria.exe",
                ..
            }
        ));
    }

    #[test]
    fn rejects_missing_content() {
        let dir = fake_install(Some("105600"), true, false);
        let err = TerrariaInstall::open(dir.path()).unwrap_err();
        assert!(matches!(
            err,
            InstallError::MissingFile {
                missing: "Content",
                ..
            }
        ));
    }

    #[test]
    fn rejects_missing_directory() {
        let err = TerrariaInstall::open("this path does not exist").unwrap_err();
        assert!(matches!(err, InstallError::NotADirectory(_)));
    }
}
