//! `terraria-tools`: command-line tools for Terraria assets.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use clap::{Parser, Subcommand};
use terraria_assets::TerrariaInstall;
use terraria_assets::xnb::Xnb;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Parser)]
#[command(
    name = "terraria-tools",
    version,
    about = "Tools for Terraria assets (XNB, XACT)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Work with the Content folder of an installed game.
    Assets {
        #[command(subcommand)]
        command: AssetsCommand,
    },
}

#[derive(Debug, Subcommand)]
enum AssetsCommand {
    /// Verify the installation and report license evidence.
    Verify {
        /// Path to the Terraria installation.
        #[arg(long)]
        install: PathBuf,
    },
    /// Inventory the Content folder without decompressing.
    Scan {
        /// Path to the Terraria installation.
        #[arg(long)]
        install: PathBuf,
        /// Emit JSON instead of a table.
        #[arg(long)]
        json: bool,
    },
    /// Deep-parse XNB files: a sample by default, every file with --all.
    Check {
        /// Path to the Terraria installation.
        #[arg(long)]
        install: PathBuf,
        /// Check every file instead of a sample.
        #[arg(long)]
        all: bool,
        /// Sample size when --all is not given.
        #[arg(long, default_value_t = 200)]
        limit: usize,
    },
    /// Write an uncompressed copy of an XNB file.
    Decompress {
        /// Input .xnb file.
        file: PathBuf,
        /// Output path (default: <name>.uncompressed.xnb in the current directory).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Decode a `Texture2D` XNB into a PNG.
    Texture {
        /// Input .xnb file.
        file: PathBuf,
        /// Output .png file.
        #[arg(long)]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Assets { command } => match command {
            AssetsCommand::Verify { install } => verify(&install),
            AssetsCommand::Scan { install, json } => scan(&install, json),
            AssetsCommand::Check {
                install,
                all,
                limit,
            } => check(&install, all, limit),
            AssetsCommand::Decompress { file, out } => decompress(&file, out),
            AssetsCommand::Texture { file, out } => texture(&file, &out),
        },
    }
}

fn open_install(path: &Path) -> Result<TerrariaInstall> {
    Ok(TerrariaInstall::open(path)?)
}

fn verify(path: &Path) -> Result<()> {
    let install = open_install(path)?;
    let evidence = install.evidence();
    let executable_size = std::fs::metadata(&evidence.executable)?.len();
    println!("Terraria install: {}", evidence.install_dir.display());
    println!(
        "  executable:     {} ({} bytes)",
        evidence.executable.display(),
        executable_size
    );
    if let Some(file) = &evidence.steam_app_id_file {
        println!(
            "  steam app id:   {} ({})",
            evidence.steam_app_id,
            file.display()
        );
    }
    if let Some(manifest) = &evidence.app_manifest {
        println!("  app manifest:   {}", manifest.display());
    }
    println!(
        "  content dir:    {} ({} entries)",
        evidence.content_dir.display(),
        evidence.content_entries
    );
    println!("license evidence: OK");
    Ok(())
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

fn scan(path: &Path, json: bool) -> Result<()> {
    let install = open_install(path)?;
    let mut files = Vec::new();
    collect_files(install.content_dir(), &mut files)?;

    let mut by_category: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    let mut by_extension: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    let mut total_count = 0usize;
    let mut total_bytes = 0u64;
    for file in &files {
        let size = std::fs::metadata(file)?.len();
        let relative = file.strip_prefix(install.content_dir()).unwrap_or(file);
        let components = relative.components().count();
        let category = match relative.components().next() {
            Some(first) if components > 1 => first.as_os_str().to_string_lossy().into_owned(),
            _ => "<root>".to_owned(),
        };
        let extension = file.extension().map_or_else(
            || "<none>".to_owned(),
            |ext| ext.to_string_lossy().into_owned(),
        );
        let category_entry = by_category.entry(category).or_default();
        category_entry.0 += 1;
        category_entry.1 += size;
        let extension_entry = by_extension.entry(extension).or_default();
        extension_entry.0 += 1;
        extension_entry.1 += size;
        total_count += 1;
        total_bytes += size;
    }

    if json {
        let categories: serde_json::Map<String, serde_json::Value> = by_category
            .iter()
            .map(|(name, (count, bytes))| {
                (
                    name.clone(),
                    serde_json::json!({ "files": count, "bytes": bytes }),
                )
            })
            .collect();
        let extensions: serde_json::Map<String, serde_json::Value> = by_extension
            .iter()
            .map(|(name, (count, bytes))| {
                (
                    name.clone(),
                    serde_json::json!({ "files": count, "bytes": bytes }),
                )
            })
            .collect();
        let report = serde_json::json!({
            "install": install.root().to_string_lossy(),
            "files": total_count,
            "bytes": total_bytes,
            "by_category": categories,
            "by_extension": extensions,
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Content: {} files, {}",
            total_count,
            human_bytes(total_bytes)
        );
        for (name, (count, bytes)) in &by_category {
            println!("  {name:<24} {count:>6} files  {}", human_bytes(*bytes));
        }
        println!("By extension:");
        for (name, (count, bytes)) in &by_extension {
            println!("  {name:<24} {count:>6} files  {}", human_bytes(*bytes));
        }
    }
    Ok(())
}

enum CheckedAsset {
    Texture { format: &'static str, bytes: u64 },
    Font { pages: usize, glyphs: usize },
    Sound { bytes: u64 },
    Effect { bytes: u64 },
}

fn check(path: &Path, all: bool, limit: usize) -> Result<()> {
    let install = open_install(path)?;
    let mut files = Vec::new();
    collect_files(install.content_dir(), &mut files)?;
    files.retain(|file| {
        file.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xnb"))
    });
    files.sort();
    let take = if all {
        files.len()
    } else {
        files.len().min(limit)
    };

    let started = Instant::now();
    let mut ok = 0usize;
    let mut failed = 0usize;
    let mut textures = 0usize;
    let mut texture_bytes = 0u64;
    let mut fonts = 0usize;
    let mut font_pages = 0usize;
    let mut font_glyphs = 0usize;
    let mut sounds = 0usize;
    let mut sound_bytes = 0u64;
    let mut effects = 0usize;
    let mut effect_bytes = 0u64;
    let mut formats: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut errors: Vec<(PathBuf, String)> = Vec::new();
    for file in files.iter().take(take) {
        match check_one(file) {
            Ok(asset) => {
                ok += 1;
                match asset {
                    CheckedAsset::Texture { format, bytes } => {
                        textures += 1;
                        texture_bytes += bytes;
                        *formats.entry(format).or_default() += 1;
                    }
                    CheckedAsset::Font { pages, glyphs } => {
                        fonts += 1;
                        font_pages += pages;
                        font_glyphs += glyphs;
                    }
                    CheckedAsset::Sound { bytes } => {
                        sounds += 1;
                        sound_bytes += bytes;
                    }
                    CheckedAsset::Effect { bytes } => {
                        effects += 1;
                        effect_bytes += bytes;
                    }
                }
            }
            Err(err) => {
                failed += 1;
                if errors.len() < 20 {
                    errors.push((file.clone(), err.to_string()));
                }
            }
        }
    }

    println!(
        "checked {take} of {} files in {:.1}s",
        files.len(),
        started.elapsed().as_secs_f64()
    );
    println!("  ok:       {ok}");
    println!("  failed:   {failed}");
    println!(
        "  textures: {textures} ({})",
        formats
            .iter()
            .map(|(name, count)| format!("{name} {count}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!("  texture data: {}", human_bytes(texture_bytes));
    println!("  fonts:    {fonts} ({font_pages} pages, {font_glyphs} glyphs)");
    println!("  sounds:   {sounds} ({})", human_bytes(sound_bytes));
    println!("  effects:  {effects} ({})", human_bytes(effect_bytes));
    for (file, err) in &errors {
        println!("  FAILED {}: {err}", file.display());
    }
    if failed > 0 {
        return Err(format!("{failed} files failed").into());
    }
    Ok(())
}

fn check_one(path: &Path) -> Result<CheckedAsset> {
    let xnb = Xnb::from_path(path)?;
    match xnb.primary_reader().type_name() {
        "Texture2DReader" => {
            let texture = xnb.texture2d()?;
            let bytes: u64 = texture
                .mipmaps()
                .iter()
                .map(|mip| mip.data().len() as u64)
                .sum();
            Ok(CheckedAsset::Texture {
                format: texture.format().name(),
                bytes,
            })
        }
        "DynamicSpriteFontReader" => {
            let font = xnb.dynamic_sprite_font()?;
            Ok(CheckedAsset::Font {
                pages: font.pages().len(),
                glyphs: font.pages().iter().map(|page| page.glyphs().len()).sum(),
            })
        }
        "SoundEffectReader" => {
            let sound = xnb.sound_effect()?;
            Ok(CheckedAsset::Sound {
                bytes: sound.samples().len() as u64,
            })
        }
        "EffectReader" => {
            let effect = xnb.effect()?;
            Ok(CheckedAsset::Effect {
                bytes: effect.bytecode().len() as u64,
            })
        }
        other => Err(format!("unsupported primary reader {other}").into()),
    }
}

fn decompress(file: &Path, out: Option<PathBuf>) -> Result<()> {
    let xnb = Xnb::from_path(file)?;
    let out = out.unwrap_or_else(|| {
        let mut name = file
            .file_stem()
            .map_or_else(|| "asset".into(), std::ffi::OsStr::to_os_string);
        name.push(".uncompressed.xnb");
        PathBuf::from(name)
    });
    let bytes = xnb.to_uncompressed_file()?;
    std::fs::write(&out, &bytes)?;
    println!(
        "{} -> {} ({} bytes, reader {})",
        file.display(),
        out.display(),
        bytes.len(),
        xnb.primary_reader().type_name()
    );
    Ok(())
}

fn texture(file: &Path, out: &Path) -> Result<()> {
    let xnb = Xnb::from_path(file)?;
    let texture = xnb.texture2d()?;
    let rgba = texture.to_rgba8();
    write_png(out, texture.width(), texture.height(), &rgba)?;
    println!(
        "{}: {}x{} {} -> {}",
        file.display(),
        texture.width(),
        texture.height(),
        texture.format().name(),
        out.display()
    );
    Ok(())
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<()> {
    let file = std::fs::File::create(path)?;
    let writer = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png = encoder.write_header()?;
    png.write_image_data(rgba)?;
    Ok(())
}

#[allow(clippy::cast_precision_loss)]
fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    match UNITS.get(unit) {
        Some(name) => format!("{value:.1} {name}"),
        None => format!("{bytes} B"),
    }
}
