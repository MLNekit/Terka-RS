//! `terraria-parity`: strict differential testing against original captures.
//!
//! Exit codes: `0` parity, `1` differences, `2` error.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use terraria_parity::{
    Rect, RgbaImage, Tolerance, band_diffs, best_alignment, compare_images, compare_worlds,
    diff_image, diff_regions, full_score, full_score_at, ignore_region, locate_template,
    placement, scale_image,
};

#[derive(Debug, Parser)]
#[command(
    name = "terraria-parity",
    version,
    about = "Strict differential testing against captured original-game output"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Compares two PNG screenshots.
    Image {
        /// Reference capture from the original game.
        reference: PathBuf,
        /// Our rendered frame.
        actual: PathBuf,
        /// Writes a diff heatmap here.
        #[arg(long)]
        diff: Option<PathBuf>,
        /// Allowed differing pixels (default 0).
        #[arg(long, default_value_t = 0)]
        max_different_pixels: u64,
        /// Allowed per-channel delta (default 0).
        #[arg(long, default_value_t = 0)]
        max_channel_delta: u8,
        /// Report differences per horizontal band (0 = off).
        #[arg(long, default_value_t = 0)]
        bands: u32,
        /// Report this many largest connected difference regions (0 = off).
        #[arg(long, default_value_t = 8)]
        regions: usize,
        /// Ignore differences inside `x,y,width,height` (repeatable).
        #[arg(long)]
        ignore: Vec<String>,
    },
    /// Finds where a template texture appears inside a reference capture.
    Locate {
        /// Reference capture from the original game.
        reference: PathBuf,
        /// Template texture (an exported sprite sheet).
        template: PathBuf,
        /// Side of the square patch taken from the template center.
        #[arg(long, default_value_t = 48)]
        patch: u32,
        /// Coarse search step in pixels.
        #[arg(long, default_value_t = 2)]
        step: u32,
        /// Number of matches to report.
        #[arg(long, default_value_t = 3)]
        limit: usize,
        /// Scale the template before matching (the original scales some layers).
        #[arg(long, default_value_t = 1.0)]
        scale: f32,
    },
    /// Scores a known match position over the whole texture.
    Score {
        /// Reference capture from the original game.
        reference: PathBuf,
        /// Template texture (an exported sprite sheet).
        template: PathBuf,
        /// Patch position found by `locate`, as `x,y`.
        #[arg(long, conflicts_with = "left")]
        at: Option<String>,
        /// Template top-left position, as `x,y` (may be negative).
        #[arg(long)]
        left: Option<String>,
        /// Side of the square patch taken from the template.
        #[arg(long, default_value_t = 48)]
        patch: u32,
        /// Scale the template before scoring.
        #[arg(long, default_value_t = 1.0)]
        scale: f32,
    },
    /// Finds the shift of the actual frame that best matches the reference.
    Align {
        /// Reference capture from the original game.
        reference: PathBuf,
        /// Our rendered frame.
        actual: PathBuf,
        /// Region to compare as `x,y,width,height` (default: whole image).
        #[arg(long, default_value = "0,0,0,0")]
        region: String,
        /// Maximum horizontal shift.
        #[arg(long, default_value_t = 64)]
        max_shift_x: i32,
        /// Maximum vertical shift.
        #[arg(long, default_value_t = 64)]
        max_shift_y: i32,
        /// Optional mask PNG: only pixels opaque in the mask are compared.
        #[arg(long)]
        mask: Option<PathBuf>,
    },
    /// Compares the tiles of two .wld saves.
    World {
        /// Reference save from the original game.
        reference: PathBuf,
        /// Our save.
        actual: PathBuf,
        /// Number of differences to print.
        #[arg(long, default_value_t = 20)]
        samples: usize,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

/// Reports where `template` appears inside `reference`; true when confident.
fn run_locate(
    reference: &Path,
    template: &Path,
    patch: u32,
    step: u32,
    limit: usize,
    scale: f32,
) -> Result<bool, Box<dyn std::error::Error>> {
    let expected = RgbaImage::from_png(reference)?;
    let template = scale_image(&RgbaImage::from_png(template)?, scale);
    let matches = locate_template(&expected, &template, patch, step, limit);
    for found in &matches {
        println!("match {},{} score {:.4}", found.x, found.y, found.score);
    }
    let Some(best) = matches.first() else {
        return Ok(false);
    };
    let full = full_score(&expected, &template, best.x, best.y, patch);
    println!("full score {full:.4}");
    Ok(best.score > 0.8 && full > 0.5)
}

/// Scores a known patch position over the whole texture; true when confident.
fn run_score(
    reference: &Path,
    template: &Path,
    at: Option<&str>,
    left: Option<&str>,
    patch: u32,
    scale: f32,
) -> Result<bool, Box<dyn std::error::Error>> {
    let expected = RgbaImage::from_png(reference)?;
    let template = scale_image(&RgbaImage::from_png(template)?, scale);
    let full = if let Some(spec) = left {
        let (x, y) = spec.split_once(',').ok_or("expected --left x,y")?;
        let (x, y) = (x.trim().parse::<i64>()?, y.trim().parse::<i64>()?);
        full_score_at(&expected, &template, x, y)
    } else if let Some(spec) = at {
        let (x, y) = spec.split_once(',').ok_or("expected --at x,y")?;
        let (x, y) = (x.trim().parse::<u32>()?, y.trim().parse::<u32>()?);
        if let Some((placed_x, placed_y)) = placement(&template, x, y, patch) {
            println!(
                "placed at {placed_x},{placed_y} (template {}x{})",
                template.width(),
                template.height()
            );
        }
        full_score(&expected, &template, x, y, patch)
    } else {
        return Err("pass --at or --left".into());
    };
    println!("full score {full:.4}");
    Ok(full > 0.5)
}

/// Prints the comparison report for an image pair and writes the heatmap.
fn report_image(
    expected: &RgbaImage,
    rendered: &RgbaImage,
    diff: Option<&Path>,
    tolerance: Tolerance,
    bands: u32,
    regions: usize,
) -> Result<bool, Box<dyn std::error::Error>> {
    let difference = compare_images(expected, rendered)?;
    if bands > 0 {
        for band in band_diffs(expected, rendered, bands)? {
            println!(
                "  rows {}..{}: {}/{} pixels differ ({:.2}%), mean {:.3}",
                band.y,
                band.y + band.height,
                band.different_pixels,
                band.total_pixels,
                band.fraction() * 100.0,
                band.mean_channel_delta()
            );
        }
    }
    if regions > 0 {
        for region in diff_regions(expected, rendered, regions)? {
            println!("  {region}");
        }
    }
    if let Some(path) = diff {
        diff_image(expected, rendered)?.to_png(path)?;
        println!("diff heatmap: {}", path.display());
    }
    println!("{}", difference.summary());
    let passes = difference.passes(tolerance);
    println!("{}", if passes { "PASS" } else { "FAIL" });
    Ok(passes)
}

// One cohesive CLI dispatch; splitting it per subcommand would scatter the
// shared error plumbing.
#[allow(clippy::too_many_lines)]
fn run(cli: Cli) -> Result<bool, Box<dyn std::error::Error>> {
    match cli.command {
        Command::Image {
            reference,
            actual,
            diff,
            max_different_pixels,
            max_channel_delta,
            bands,
            regions,
            ignore,
        } => {
            let expected = RgbaImage::from_png(&reference)?;
            let mut rendered = RgbaImage::from_png(&actual)?;
            for spec in &ignore {
                let rect = Rect::parse(spec)
                    .ok_or_else(|| format!("invalid ignore region {spec}"))?;
                ignore_region(&expected, &mut rendered, rect);
                println!(
                    "ignoring {},{} {}x{}",
                    rect.x, rect.y, rect.width, rect.height
                );
            }
            let tolerance = Tolerance {
                max_different_pixels,
                max_channel_delta,
            };
            report_image(
                &expected,
                &rendered,
                diff.as_deref(),
                tolerance,
                bands,
                regions,
            )
        }
        Command::Locate {
            reference,
            template,
            patch,
            step,
            limit,
            scale,
        } => run_locate(&reference, &template, patch, step, limit, scale),
        Command::Score {
            reference,
            template,
            at,
            left,
            patch,
            scale,
        } => run_score(
            &reference,
            &template,
            at.as_deref(),
            left.as_deref(),
            patch,
            scale,
        ),
        Command::Align {
            reference,
            actual,
            region,
            max_shift_x,
            max_shift_y,
            mask,
        } => {
            let expected = RgbaImage::from_png(&reference)?;
            let rendered = RgbaImage::from_png(&actual)?;
            let mask = match mask {
                Some(path) => Some(RgbaImage::from_png(&path)?),
                None => None,
            };
            let values: Vec<u32> = region
                .split(',')
                .map(|part| part.trim().parse::<u32>())
                .collect::<Result<_, _>>()
                .map_err(|_| "region must be x,y,width,height")?;
            let [x, y, width, height] =
                <[u32; 4]>::try_from(values).map_err(|_| "region must be x,y,width,height")?;
            let region = if width == 0 || height == 0 {
                (0, 0, expected.width(), expected.height())
            } else {
                (x, y, width, height)
            };
            let alignment = best_alignment(
                &expected,
                &rendered,
                region,
                (max_shift_x, max_shift_y),
                mask.as_ref(),
            )?;
            println!(
                "best shift: dx={} dy={} (mean channel delta {:.3})",
                alignment.dx, alignment.dy, alignment.mean_delta
            );
            Ok(true)
        }
        Command::World {
            reference,
            actual,
            samples,
        } => {
            let difference = compare_worlds(&reference, &actual, samples)?;
            println!(
                "{} of {} tiles differ{}",
                difference.different_tiles,
                difference.tiles,
                if difference.truncated {
                    " (samples truncated)"
                } else {
                    ""
                }
            );
            for sample in &difference.samples {
                println!("  ({}, {}): {}", sample.x, sample.y, sample.describe());
            }
            let passes = difference.passes();
            println!("{}", if passes { "PASS" } else { "FAIL" });
            Ok(passes)
        }
    }
}
