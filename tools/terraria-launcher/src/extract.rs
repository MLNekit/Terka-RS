//! Decoding the original installation's XNB content into local files.
//!
//! The extracted directory is for local use only and is ignored by git. The
//! launcher never uploads or redistributes these files.

#![allow(clippy::cast_precision_loss)]

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use terraria_assets::TerrariaInstall;
use terraria_assets::xnb::Xnb;

/// Progress snapshot delivered to the UI while extraction runs.
#[derive(Debug, Clone)]
pub struct ExtractProgress {
    /// Files processed so far.
    pub done: usize,
    /// Total files in `Content`.
    pub total: usize,
    /// Relative path of the current file.
    pub current: String,
    /// Asset kind being written (`texture`, `font`, `sound`, `effect`, `copy`).
    pub kind: &'static str,
}

/// Summary of an extraction run.
#[derive(Debug, Clone)]
pub struct ExtractReport {
    /// Directory containing decoded assets.
    pub output_dir: PathBuf,
    /// Files visited.
    pub total: usize,
    /// PNG textures written.
    pub textures: usize,
    /// Font pages written (one font XNB may contain several pages).
    pub font_pages: usize,
    /// WAV sounds written.
    pub sounds: usize,
    /// Effect bytecode files written.
    pub effects: usize,
    /// Non-XNB files copied verbatim (XACT banks and settings).
    pub copied: usize,
    /// XNB files with an unsupported primary reader.
    pub unsupported: usize,
    /// Files that failed to decode.
    pub failed: usize,
    /// First failures, for diagnostics.
    pub errors: Vec<String>,
    /// Elapsed wall-clock milliseconds.
    pub elapsed_ms: u128,
}

impl ExtractReport {
    /// Formats a compact report for the UI and logs.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "Extracted {} textures, {} font pages, {} sounds, {} effects, copied {} files to {} ({} failed, {} unsupported) in {:.1}s",
            self.textures,
            self.font_pages,
            self.sounds,
            self.effects,
            self.copied,
            self.output_dir.display(),
            self.failed,
            self.unsupported,
            self.elapsed_ms as f64 / 1000.0
        )
    }
}

/// Errors that abort an extraction run.
#[derive(Debug, thiserror::Error)]
pub enum ExtractError {
    /// A filesystem operation failed.
    #[error("io error at {path}: {source}")]
    Io {
        /// Path involved.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The user cancelled extraction.
    #[error("extraction cancelled")]
    Cancelled,
    /// The manifest could not be serialized.
    #[error("failed to write extraction manifest: {0}")]
    Manifest(String),
}

/// Decodes every file under the installation's `Content` directory into
/// `out_dir`, preserving relative paths.
pub fn extract_assets(
    install: &TerrariaInstall,
    out_dir: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(&ExtractProgress),
) -> Result<ExtractReport, ExtractError> {
    let started = Instant::now();
    let mut files = Vec::new();
    collect_files(install.content_dir(), &mut files)?;
    files.sort();
    let total = files.len();
    let out_dir = out_dir.to_path_buf();
    fs::create_dir_all(&out_dir).map_err(|source| ExtractError::Io {
        path: out_dir.clone(),
        source,
    })?;

    let mut report = ExtractReport {
        output_dir: out_dir.clone(),
        total,
        textures: 0,
        font_pages: 0,
        sounds: 0,
        effects: 0,
        copied: 0,
        unsupported: 0,
        failed: 0,
        errors: Vec::new(),
        elapsed_ms: 0,
    };

    for (done, file) in files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(ExtractError::Cancelled);
        }
        let relative = file
            .strip_prefix(install.content_dir())
            .unwrap_or(file)
            .to_path_buf();
        let is_xnb = file
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xnb"));
        let kind = if is_xnb { "xnb" } else { "copy" };
        on_progress(&ExtractProgress {
            done,
            total,
            current: relative.to_string_lossy().into_owned(),
            kind,
        });

        if is_xnb {
            match extract_xnb(file, &relative, &out_dir) {
                Ok(kind) => match kind {
                    XnbOutcome::Texture => report.textures += 1,
                    XnbOutcome::Font(pages) => report.font_pages += pages,
                    XnbOutcome::Sound => report.sounds += 1,
                    XnbOutcome::Effect => report.effects += 1,
                    XnbOutcome::Unsupported => report.unsupported += 1,
                },
                Err(err) => {
                    report.failed += 1;
                    if report.errors.len() < 20 {
                        report.errors.push(format!("{}: {err}", relative.display()));
                    }
                }
            }
        } else {
            let target = out_dir.join(&relative);
            match copy_file(file, &target) {
                Ok(()) => report.copied += 1,
                Err(err) => {
                    report.failed += 1;
                    if report.errors.len() < 20 {
                        report.errors.push(format!("{}: {err}", relative.display()));
                    }
                }
            }
        }
    }
    on_progress(&ExtractProgress {
        done: total,
        total,
        current: String::new(),
        kind: "done",
    });
    report.elapsed_ms = started.elapsed().as_millis();
    write_manifest(install, &report)?;
    Ok(report)
}

enum XnbOutcome {
    Texture,
    Font(usize),
    Sound,
    Effect,
    Unsupported,
}

fn extract_xnb(file: &Path, relative: &Path, out_dir: &Path) -> Result<XnbOutcome, String> {
    let xnb = Xnb::from_path(file).map_err(|err| err.to_string())?;
    match xnb.primary_reader().type_name() {
        "Texture2DReader" => {
            let texture = xnb.texture2d().map_err(|err| err.to_string())?;
            let target = out_dir.join(relative).with_extension("png");
            write_png(
                &target,
                texture.width(),
                texture.height(),
                &texture.to_rgba8(),
            )
            .map_err(|err| format!("{err}"))?;
            Ok(XnbOutcome::Texture)
        }
        "DynamicSpriteFontReader" => {
            let font = xnb.dynamic_sprite_font().map_err(|err| err.to_string())?;
            let directory = out_dir.join(relative).with_extension("");
            let mut pages = 0;
            for (index, page) in font.pages().iter().enumerate() {
                let texture = page.texture();
                let target = directory.join(format!("page_{index:03}.png"));
                write_png(
                    &target,
                    texture.width(),
                    texture.height(),
                    &texture.to_rgba8(),
                )
                .map_err(|err| format!("{err}"))?;
                pages += 1;
            }
            Ok(XnbOutcome::Font(pages))
        }
        "SoundEffectReader" => {
            let sound = xnb.sound_effect().map_err(|err| err.to_string())?;
            let target = out_dir.join(relative).with_extension("wav");
            write_bytes(&target, &sound.to_wav()).map_err(|err| format!("{err}"))?;
            Ok(XnbOutcome::Sound)
        }
        "EffectReader" => {
            let effect = xnb.effect().map_err(|err| err.to_string())?;
            let target = out_dir.join(relative).with_extension("fx");
            write_bytes(&target, effect.bytecode()).map_err(|err| format!("{err}"))?;
            Ok(XnbOutcome::Effect)
        }
        _ => Ok(XnbOutcome::Unsupported),
    }
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), ExtractError> {
    let entries = fs::read_dir(dir).map_err(|source| ExtractError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| ExtractError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|source| ExtractError::Io {
            path: path.clone(),
            source,
        })?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            collect_files(&path, out)?;
        } else if file_type.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn copy_file(source: &Path, target: &Path) -> Result<(), ExtractError> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|source| ExtractError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::copy(source, target)
        .map(|_| ())
        .map_err(|source| ExtractError::Io {
            path: target.to_path_buf(),
            source,
        })
}

fn write_bytes(target: &Path, bytes: &[u8]) -> Result<(), ExtractError> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|source| ExtractError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(target, bytes).map_err(|source| ExtractError::Io {
        path: target.to_path_buf(),
        source,
    })
}

fn write_png(target: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), ExtractError> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|source| ExtractError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let file = File::create(target).map_err(|source| ExtractError::Io {
        path: target.to_path_buf(),
        source,
    })?;
    let mut writer = BufWriter::new(file);
    {
        let mut encoder = png::Encoder::new(&mut writer, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut png_writer = encoder
            .write_header()
            .map_err(|err| ExtractError::Manifest(err.to_string()))?;
        png_writer
            .write_image_data(rgba)
            .map_err(|err| ExtractError::Manifest(err.to_string()))?;
    }
    writer.flush().map_err(|source| ExtractError::Io {
        path: target.to_path_buf(),
        source,
    })
}

fn write_manifest(install: &TerrariaInstall, report: &ExtractReport) -> Result<(), ExtractError> {
    let manifest = serde_json::json!({
        "format": 1,
        "source": install.root().to_string_lossy(),
        "steam_app_id": install.evidence().steam_app_id,
        "output_dir": report.output_dir.to_string_lossy(),
        "files_total": report.total,
        "textures": report.textures,
        "font_pages": report.font_pages,
        "sounds": report.sounds,
        "effects": report.effects,
        "copied": report.copied,
        "unsupported": report.unsupported,
        "failed": report.failed,
        "elapsed_ms": report.elapsed_ms,
    });
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|err| ExtractError::Manifest(err.to_string()))?;
    write_bytes(
        &report.output_dir.join("extraction-manifest.json"),
        text.as_bytes(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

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
        payload.extend_from_slice(&0i32.to_le_bytes());
        payload.extend_from_slice(&1i32.to_le_bytes());
        payload.extend_from_slice(&1i32.to_le_bytes());
        payload.extend_from_slice(&1i32.to_le_bytes());
        payload.extend_from_slice(&4i32.to_le_bytes());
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

    #[test]
    fn extracts_texture_and_copies_banks() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("steam_appid.txt"), "105600").unwrap();
        fs::write(dir.path().join("Terraria.exe"), b"MZ").unwrap();
        fs::create_dir_all(dir.path().join("Content/Images")).unwrap();
        fs::create_dir_all(dir.path().join("Content/Sounds")).unwrap();
        fs::write(
            dir.path().join("Content/Images/NPC_1.xnb"),
            tiny_texture_xnb(),
        )
        .unwrap();
        fs::write(dir.path().join("Content/Wave Bank.xwb"), b"bank").unwrap();
        let install = TerrariaInstall::open(dir.path()).unwrap();
        let out = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        let mut progress_calls = 0;
        let report = extract_assets(&install, out.path(), &cancel, &mut |_progress| {
            progress_calls += 1;
        })
        .unwrap();
        assert_eq!(report.textures, 1);
        assert_eq!(report.copied, 1);
        assert_eq!(report.failed, 0);
        assert!(progress_calls >= 2);
        assert!(out.path().join("Images/NPC_1.png").is_file());
        assert!(out.path().join("Wave Bank.xwb").is_file());
        assert!(out.path().join("extraction-manifest.json").is_file());
        let png = fs::read(out.path().join("Images/NPC_1.png")).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    }
}
