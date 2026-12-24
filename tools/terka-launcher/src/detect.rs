//! Locating a Terraria installation and collecting structural layout markers.
//!
//! The launcher only checks that the directory looks like a Steam-installed
//! Terraria copy. It does not verify Steam account entitlement or ownership.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use terka_assets::{InstallError, InstallEvidence, TerrariaInstall};

/// A Terraria installation that passed the launcher's structural layout checks.
///
/// This is not ownership or license verification.
#[derive(Debug, Clone)]
pub struct DetectedInstall {
    /// The detected installation.
    pub install: TerrariaInstall,
    /// Human-readable structural check lines (not proof of ownership).
    pub report: InstallationReport,
}

/// Structural installation details collected by the launcher for display.
#[derive(Debug, Clone)]
pub struct InstallationReport {
    /// Installation root.
    pub install_dir: PathBuf,
    /// Steam app id, always 105600 for a valid install.
    pub steam_app_id: u32,
    /// `steam_appid.txt`, when present.
    pub app_id_file: Option<PathBuf>,
    /// `appmanifest_105600.acf`, when present.
    pub app_manifest: Option<PathBuf>,
    /// Number of files found under `Content`.
    pub content_files: usize,
    /// Size of `Terraria.exe` in bytes.
    pub executable_bytes: u64,
    /// `true` when the Steam manifest app id was parsed and matched.
    pub manifest_checked: bool,
}

impl InstallationReport {
    /// Formats the report for logs and the launcher UI.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![
            format!("Terraria install: {}", self.install_dir.display()),
            format!("Steam app id: {} (Terraria)", self.steam_app_id),
            format!("Terraria.exe: {} bytes", self.executable_bytes),
            format!("Content files: {}", self.content_files),
        ];
        if let Some(file) = &self.app_id_file {
            lines.push(format!("steam_appid.txt: {}", file.display()));
        }
        if let Some(manifest) = &self.app_manifest {
            lines.push(format!(
                "appmanifest_105600.acf: {} (manifest app id checked: {})",
                manifest.display(),
                self.manifest_checked
            ));
        }
        lines
    }
}

/// Errors produced while checking an installation.
#[derive(Debug, thiserror::Error)]
pub enum DetectionError {
    /// The structural installation check failed.
    #[error(transparent)]
    Install(#[from] InstallError),
    /// The installation is missing a required content entry.
    #[error(
        "Terraria Content folder is incomplete: missing {0} (the installation must include the full game data)"
    )]
    IncompleteContent(String),
    /// The Steam manifest did not contain the expected app id.
    #[error("Steam manifest {path} does not declare app id 105600")]
    ManifestMismatch {
        /// Manifest that failed the check.
        path: PathBuf,
    },
}

/// Checks installation layout markers and collects details for display.
///
/// This does not verify ownership or Steam entitlement.
pub fn check_install(root: impl AsRef<Path>) -> Result<DetectedInstall, DetectionError> {
    let install = TerrariaInstall::open(root)?;
    let evidence = install.evidence();
    if !evidence.content_dir.join("Images").is_dir()
        || !evidence.content_dir.join("Images/NPC_1.xnb").is_file()
    {
        return Err(DetectionError::IncompleteContent(
            "Content/Images/NPC_1.xnb".to_owned(),
        ));
    }
    if !evidence.content_dir.join("Sounds").is_dir() {
        return Err(DetectionError::IncompleteContent(
            "Content/Sounds".to_owned(),
        ));
    }
    let mut manifest_checked = false;
    if let Some(manifest) = &evidence.app_manifest {
        let text = fs::read_to_string(manifest).unwrap_or_default();
        let app_id_ok =
            find_vdf_value(&text, "appid").is_some_and(|value| value.trim() == "105600");
        if !text.is_empty() && !app_id_ok {
            return Err(DetectionError::ManifestMismatch {
                path: manifest.clone(),
            });
        }
        manifest_checked = app_id_ok;
    }
    let executable_bytes = fs::metadata(&evidence.executable).map_or(0, |meta| meta.len());
    let content_files = count_files(&evidence.content_dir);
    let report = InstallationReport {
        install_dir: evidence.install_dir.clone(),
        steam_app_id: evidence.steam_app_id,
        app_id_file: evidence.steam_app_id_file.clone(),
        app_manifest: evidence.app_manifest.clone(),
        content_files,
        executable_bytes,
        manifest_checked,
    };
    Ok(DetectedInstall { install, report })
}

/// Returns the Steam library root configured in the registry, when available.
fn steam_root_from_registry() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let queries = [
        ("HKCU\\Software\\Valve\\Steam", "SteamPath"),
        ("HKLM\\SOFTWARE\\WOW6432Node\\Valve\\Steam", "InstallPath"),
    ];
    for (key, value) in queries {
        let mut command = Command::new("reg");
        command.args(["query", key, "/v", value]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        if let Ok(output) = command.output()
            && output.status.success()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if let Some(index) = line.find("REG_SZ") {
                    let path = line[index + "REG_SZ".len()..].trim();
                    if !path.is_empty() {
                        roots.push(PathBuf::from(path));
                    }
                }
            }
        }
    }
    roots
}

/// Returns likely Steam root directories from the environment and defaults.
fn steam_root_candidates() -> Vec<PathBuf> {
    let mut roots = steam_root_from_registry();
    for var in ["PROGRAMFILES(X86)", "PROGRAMFILES", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            roots.push(PathBuf::from(base).join("Steam"));
        }
    }
    roots.push(PathBuf::from(r"C:\Steam"));
    roots.push(PathBuf::from(r"D:\Steam"));
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    roots
}

/// Extracts all library paths from a Steam `libraryfolders.vdf` document.
///
/// This also handles the legacy `"1" "D:\\SteamLibrary"` format, where every
/// quoted path value is collected and deduplicated.
#[must_use]
pub fn parse_library_folders(text: &str) -> Vec<PathBuf> {
    let mut paths = BTreeSet::new();
    let mut quoted: Vec<String> = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '"' {
            continue;
        }
        let mut value = String::new();
        while let Some(next) = chars.next() {
            match next {
                '"' => break,
                '\\' => {
                    if let Some(escaped) = chars.next() {
                        value.push(escaped);
                    }
                }
                other => value.push(other),
            }
        }
        quoted.push(value);
    }
    for value in quoted {
        let trimmed = value.trim();
        if looks_like_windows_path(trimmed) {
            paths.insert(PathBuf::from(trimmed));
        }
    }
    paths.into_iter().collect()
}

fn looks_like_windows_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Returns all likely Terraria installation directories, best candidates first.
#[must_use]
pub fn find_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut push = |path: PathBuf| {
        let key = path.to_string_lossy().to_lowercase();
        if seen.insert(key) {
            out.push(path);
        }
    };
    if let Some(explicit) = std::env::var_os("TERRARIA_DIR") {
        push(PathBuf::from(explicit));
    }
    let mut steam_roots: Vec<PathBuf> = Vec::new();
    for root in steam_root_candidates() {
        push(root.join("steamapps").join("common").join("Terraria"));
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = fs::read_to_string(&vdf) {
            for library in parse_library_folders(&text) {
                push(library.join("steamapps").join("common").join("Terraria"));
            }
        }
        steam_roots.push(root);
    }
    for root in &steam_roots {
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = fs::read_to_string(&vdf) {
            for library in parse_library_folders(&text) {
                push(library.join("steamapps").join("common").join("Terraria"));
            }
        }
    }
    out
}

/// Finds the first valid Terraria installation among the detected candidates.
pub fn auto_detect() -> Option<DetectedInstall> {
    for candidate in find_candidates() {
        if let Ok(detected) = check_install(&candidate) {
            return Some(detected);
        }
    }
    None
}

fn count_files(dir: &Path) -> usize {
    let mut count = 0;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            count += count_files(&path);
        } else if path.is_file() {
            count += 1;
        }
    }
    count
}

/// Reads a simple top-level `"key" "value"` pair from a Valve `KeyValues` file.
fn find_vdf_value(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    for line in text.lines() {
        if let Some(index) = line.find(&needle) {
            let rest = &line[index + needle.len()..];
            let start = rest.find('"')?;
            let rest = &rest[start + 1..];
            let end = rest.find('"')?;
            return Some(rest[..end].to_owned());
        }
    }
    None
}

/// Returns structural layout markers from a detected install.
///
/// These markers are not ownership verification.
#[must_use]
pub fn evidence(install: &TerrariaInstall) -> &InstallEvidence {
    install.evidence()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_install() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("steam_appid.txt"), "105600").unwrap();
        fs::write(dir.path().join("Terraria.exe"), b"MZ").unwrap();
        fs::create_dir_all(dir.path().join("Content/Images")).unwrap();
        fs::create_dir_all(dir.path().join("Content/Sounds")).unwrap();
        fs::write(dir.path().join("Content/Images/NPC_1.xnb"), b"x").unwrap();
        dir
    }

    #[test]
    fn accepts_a_complete_fake_install() {
        let dir = fake_install();
        let detected = check_install(dir.path()).unwrap();
        assert_eq!(detected.report.steam_app_id, 105_600);
        assert_eq!(detected.report.content_files, 1);
        assert!(
            detected
                .report
                .lines()
                .iter()
                .any(|line| line.contains("105600"))
        );
    }

    #[test]
    fn rejects_incomplete_content() {
        let dir = fake_install();
        fs::remove_file(dir.path().join("Content/Images/NPC_1.xnb")).unwrap();
        let err = check_install(dir.path()).unwrap_err();
        assert!(matches!(err, DetectionError::IncompleteContent(_)));
    }

    #[test]
    fn rejects_manifest_with_wrong_app_id() {
        let library = tempfile::tempdir().unwrap();
        let steamapps = library.path().join("steamapps");
        let dir = steamapps.join("common").join("Terraria");
        fs::create_dir_all(dir.join("Content/Images")).unwrap();
        fs::create_dir_all(dir.join("Content/Sounds")).unwrap();
        fs::write(dir.join("Terraria.exe"), b"MZ").unwrap();
        fs::write(dir.join("Content/Images/NPC_1.xnb"), b"x").unwrap();
        let manifest = steamapps.join("appmanifest_105600.acf");
        fs::write(&manifest, "\"AppState\"\n{\n\t\"appid\"\t\"440\"\n}\n").unwrap();
        let err = check_install(&dir).unwrap_err();
        assert!(matches!(err, DetectionError::ManifestMismatch { .. }));
    }

    #[test]
    fn parses_modern_and_legacy_vdf() {
        let modern = r#"
"libraryfolders"
{
    "0"
    {
        "path" "C:\\Program Files (x86)\\Steam"
    }
    "1"
    {
        "path" "D:\\SteamLibrary"
    }
}
"#;
        let paths = parse_library_folders(modern);
        assert!(paths.contains(&PathBuf::from(r"C:\Program Files (x86)\Steam")));
        assert!(paths.contains(&PathBuf::from(r"D:\SteamLibrary")));
        let legacy = "\"LibraryFolders\"\n{\n\t\"1\"\t\"E:\\\\Games\\\\Steam\"\n}\n";
        assert_eq!(
            parse_library_folders(legacy),
            vec![PathBuf::from(r"E:\Games\Steam")]
        );
    }
}
