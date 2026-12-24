//! Discovering saved worlds and starting the built client.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::build::hide_console;

/// How the client should obtain its world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldSelection {
    /// Load an existing `.wld` save.
    World(PathBuf),
    /// Generate a fresh world from a numeric seed.
    Generate(u64),
}

/// One saved world file shown in the launcher.
#[derive(Debug, Clone)]
pub struct WorldEntry {
    /// Display name (file stem).
    pub name: String,
    /// Full path to the `.wld` file.
    pub path: PathBuf,
}

/// Result of starting the game process.
#[derive(Debug, Clone)]
pub struct Launched {
    /// Process id of the client.
    pub pid: u32,
    /// File receiving the client's stdout/stderr.
    pub log_path: PathBuf,
}

/// Errors produced while launching the client.
#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    /// The client executable does not exist yet.
    #[error("client executable not found: {0}; build the game first")]
    ClientMissing(PathBuf),
    /// Starting the process failed.
    #[error("failed to start client: {0}")]
    Spawn(std::io::Error),
    /// The log file could not be created.
    #[error("failed to create client log: {0}")]
    Log(std::io::Error),
}

/// Returns the user's Terraria Worlds directory when it exists.
#[must_use]
pub fn worlds_directory() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    let home = PathBuf::from(home);
    let candidates = [
        home.join("Documents")
            .join("My Games")
            .join("Terraria")
            .join("Worlds"),
        home.join("OneDrive")
            .join("Documents")
            .join("My Games")
            .join("Terraria")
            .join("Worlds"),
    ];
    candidates.into_iter().find(|path| path.is_dir())
}

/// Lists `.wld` files in `directory`, sorted by name.
#[must_use]
pub fn list_worlds_in(directory: &Path) -> Vec<WorldEntry> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut worlds: Vec<WorldEntry> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("wld"))
        })
        .map(|path| WorldEntry {
            name: path.file_stem().map_or_else(
                || path.display().to_string(),
                |stem| stem.to_string_lossy().into_owned(),
            ),
            path,
        })
        .collect();
    worlds.sort_by_key(|entry| entry.name.to_lowercase());
    worlds
}

/// Lists saved worlds from the user's Terraria folder.
#[must_use]
pub fn list_worlds() -> Vec<WorldEntry> {
    worlds_directory()
        .map(|dir| list_worlds_in(&dir))
        .unwrap_or_default()
}

/// Builds client command-line arguments for a world selection.
#[must_use]
pub fn client_args(install_dir: &Path, selection: &WorldSelection) -> Vec<String> {
    let mut args = vec!["--install".to_owned(), install_dir.display().to_string()];
    match selection {
        WorldSelection::World(path) => {
            args.push("--world".to_owned());
            args.push(path.display().to_string());
        }
        WorldSelection::Generate(seed) => {
            args.push("--generate".to_owned());
            args.push(seed.to_string());
        }
    }
    args
}

/// Starts the built client with the chosen installation and world.
pub fn launch_client(
    client_exe: &Path,
    install_dir: &Path,
    selection: &WorldSelection,
) -> Result<Launched, LaunchError> {
    if !client_exe.is_file() {
        return Err(LaunchError::ClientMissing(client_exe.to_path_buf()));
    }
    let log_path = std::env::temp_dir().join("terraria-rs-client.log");
    let log = File::create(&log_path).map_err(LaunchError::Log)?;
    let log_err = log.try_clone().map_err(LaunchError::Log)?;
    let mut command = Command::new(client_exe);
    command
        .args(client_args(install_dir, selection))
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));
    hide_console(&mut command);
    let child = command.spawn().map_err(LaunchError::Spawn)?;
    Ok(Launched {
        pid: child.id(),
        log_path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_world_files_sorted() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("beta.wld"), b"b").unwrap();
        fs::write(dir.path().join("Alpha.WLD"), b"a").unwrap();
        fs::write(dir.path().join("notes.txt"), b"n").unwrap();
        let worlds = list_worlds_in(dir.path());
        assert_eq!(worlds.len(), 2);
        assert_eq!(worlds[0].name, "Alpha");
        assert_eq!(worlds[1].name, "beta");
    }

    #[test]
    fn builds_expected_command_line() {
        let install = Path::new(r"D:\Games\Terraria");
        let world = Path::new(r"C:\Users\me\world.wld");
        let args = client_args(install, &WorldSelection::World(world.to_path_buf()));
        assert_eq!(args[0], "--install");
        assert_eq!(args[1], r"D:\Games\Terraria");
        assert_eq!(args[2], "--world");
        assert_eq!(args[3], r"C:\Users\me\world.wld");
        let args = client_args(install, &WorldSelection::Generate(12345));
        assert_eq!(&args[2..], ["--generate", "12345"]);
    }
}
