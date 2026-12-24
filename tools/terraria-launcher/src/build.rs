//! Finding the Rust toolchain and the source checkout, and building the client.

use std::ffi::OsString;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

/// Errors produced while building the client.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    /// No Cargo executable was found.
    #[error(
        "Cargo was not found: install Rust (https://rustup.rs) or set the CARGO environment variable"
    )]
    CargoNotFound,
    /// The source checkout could not be located.
    #[error(
        "Terraria-RS source checkout not found: place the launcher in target/release or set TERRARIA_RS_ROOT"
    )]
    SourceNotFound,
    /// Starting Cargo failed.
    #[error("failed to start Cargo at {path}: {source}")]
    Spawn {
        /// Cargo path.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// Cargo exited with an error.
    #[error("cargo build failed with exit code {0:?}")]
    Failed(Option<i32>),
    /// The build succeeded but the executable is missing.
    #[error("build finished but {0} was not produced")]
    MissingOutput(PathBuf),
}

/// Hides the console window for child processes on Windows.
pub(crate) fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}

/// Returns `true` when `path` is a Terraria-RS source checkout.
#[must_use]
pub fn is_source_root(path: &Path) -> bool {
    let manifest = path.join("Cargo.toml");
    let Ok(text) = std::fs::read_to_string(manifest) else {
        return false;
    };
    text.contains("[workspace]") && path.join("crates/terraria-client/Cargo.toml").is_file()
}

/// Finds the Terraria-RS source checkout using an explicit path, environment
/// variable, the launcher executable location, or the current directory.
#[must_use]
pub fn find_source_root(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = explicit
        && is_source_root(path)
    {
        return Some(path.to_path_buf());
    }
    if let Some(path) = std::env::var_os("TERRARIA_RS_ROOT") {
        let path = PathBuf::from(path);
        if is_source_root(&path) {
            return Some(path);
        }
    }
    let mut starts = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        starts.push(exe);
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    for start in starts {
        let mut current = start.parent();
        while let Some(dir) = current {
            if is_source_root(dir) {
                return Some(dir.to_path_buf());
            }
            current = dir.parent();
        }
    }
    // A launcher stored in a dist folder next to the checkout.
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
        && let Some(parent) = dir.parent()
        && is_source_root(parent)
    {
        return Some(parent.to_path_buf());
    }
    None
}

/// Locates a Cargo executable from the environment, `PATH`, or rustup's home.
#[must_use]
pub fn find_cargo() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("CARGO") {
        let path = PathBuf::from(explicit);
        if path.is_file() {
            return Some(path);
        }
    }
    let names: &[&str] = if cfg!(windows) {
        &["cargo.exe", "cargo"]
    } else {
        &["cargo"]
    };
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    let home = PathBuf::from(home?);
    let shim = home.join(".cargo").join("bin").join("cargo.exe");
    if shim.is_file() {
        return Some(shim);
    }
    let toolchains = home.join(".rustup").join("toolchains");
    if let Ok(entries) = std::fs::read_dir(&toolchains) {
        let mut candidates: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path().join("bin").join("cargo.exe"))
            .filter(|path| path.is_file())
            .collect();
        candidates.sort();
        if let Some(path) = candidates.pop() {
            return Some(path);
        }
    }
    None
}

fn cargo_with_path(cargo: &Path) -> OsString {
    let mut paths = vec![cargo.parent().map(Path::to_path_buf).unwrap_or_default()];
    if let Some(existing) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&existing));
    }
    std::env::join_paths(paths).unwrap_or_default()
}

/// Builds `terraria-client` in release mode and returns the executable path.
///
/// Output lines are streamed to `on_log`.
pub fn build_client(
    source_root: &Path,
    on_log: &mut dyn FnMut(String),
) -> Result<PathBuf, BuildError> {
    let cargo = find_cargo().ok_or(BuildError::CargoNotFound)?;
    let mut command = Command::new(&cargo);
    command
        .args(["build", "--release", "-p", "terraria-client"])
        .current_dir(source_root)
        .env("PATH", cargo_with_path(&cargo))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_console(&mut command);
    let mut child = command.spawn().map_err(|source| BuildError::Spawn {
        path: cargo.clone(),
        source,
    })?;
    let (sender, receiver) = mpsc::channel::<String>();
    let mut readers = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        let sender = sender.clone();
        readers.push(thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = sender.send(line);
            }
        }));
    }
    if let Some(stderr) = child.stderr.take() {
        let sender = sender.clone();
        readers.push(thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let _ = sender.send(line);
            }
        }));
    }
    drop(sender);
    for line in receiver {
        on_log(line);
    }
    for reader in readers {
        let _ = reader.join();
    }
    let status = child.wait().map_err(|source| BuildError::Spawn {
        path: cargo,
        source,
    })?;
    if !status.success() {
        return Err(BuildError::Failed(status.code()));
    }
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| source_root.join("target"), PathBuf::from);
    let exe_name = if cfg!(windows) {
        "terraria-client.exe"
    } else {
        "terraria-client"
    };
    let exe = target.join("release").join(exe_name);
    if !exe.is_file() {
        return Err(BuildError::MissingOutput(exe));
    }
    Ok(exe)
}

/// Returns the conventional client executable path for a source checkout.
#[must_use]
pub fn client_executable(source_root: &Path) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| source_root.join("target"), PathBuf::from);
    let exe_name = if cfg!(windows) {
        "terraria-client.exe"
    } else {
        "terraria-client"
    };
    target.join("release").join(exe_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_source_root_from_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(is_source_root(&root.join("../..").canonicalize().unwrap()));
        assert!(!is_source_root(root));
    }

    #[test]
    fn finds_cargo_in_this_environment() {
        assert!(find_cargo().is_some());
    }
}
