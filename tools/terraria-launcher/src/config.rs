//! Persistent launcher settings kept in the user's application data folder.

use std::fs;
use std::path::PathBuf;

/// Settings remembered between launcher runs.
#[derive(Debug, Clone, Default)]
pub struct LauncherConfig {
    /// Original Terraria installation directory.
    pub install_dir: Option<PathBuf>,
    /// Terraria-RS source checkout.
    pub source_root: Option<PathBuf>,
    /// Output directory for decoded assets.
    pub extract_dir: Option<PathBuf>,
    /// Last selected world file.
    pub last_world: Option<PathBuf>,
    /// Last seed used to generate a world.
    pub seed: String,
}

/// Location of the launcher configuration file.
#[must_use]
pub fn config_path() -> Option<PathBuf> {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return Some(
            PathBuf::from(appdata)
                .join("Terraria-RS")
                .join("launcher.json"),
        );
    }
    if let Some(home) = std::env::var_os("HOME") {
        return Some(
            PathBuf::from(home)
                .join(".config")
                .join("terraria-rs")
                .join("launcher.json"),
        );
    }
    None
}

/// Loads saved settings, returning defaults when the file is absent or invalid.
#[must_use]
pub fn load() -> LauncherConfig {
    let Some(path) = config_path() else {
        return LauncherConfig::default();
    };
    let Ok(text) = fs::read_to_string(path) else {
        return LauncherConfig::default();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return LauncherConfig::default();
    };
    let path_field = |key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.is_empty())
            .map(PathBuf::from)
    };
    LauncherConfig {
        install_dir: path_field("install_dir"),
        source_root: path_field("source_root"),
        extract_dir: path_field("extract_dir"),
        last_world: path_field("last_world"),
        seed: value
            .get("seed")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    }
}

/// Saves settings; errors are ignored because persistence is best-effort.
pub fn save(config: &LauncherConfig) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(parent) = path.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return;
    }
    let value = serde_json::json!({
        "format": 1,
        "install_dir": config.install_dir.as_ref().map(|p| p.to_string_lossy().into_owned()),
        "source_root": config.source_root.as_ref().map(|p| p.to_string_lossy().into_owned()),
        "extract_dir": config.extract_dir.as_ref().map(|p| p.to_string_lossy().into_owned()),
        "last_world": config.last_world.as_ref().map(|p| p.to_string_lossy().into_owned()),
        "seed": config.seed,
    });
    if let Ok(text) = serde_json::to_string_pretty(&value) {
        let _ = fs::write(path, text);
    }
}
