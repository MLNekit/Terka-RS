//! Deterministic first-pass world generation.
//!
//! Same seed and config produce byte-identical tiles. The generator builds a
//! noise surface, dirt/stone layers, caves and a clear spawn pocket. It is not
//! yet a reproduction of Terraria's worldgen.

// Terrain is f32 noise mapped onto integer tiles.
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]

use terraria_core::{SplitMix64, Tile};

use crate::world::{World, WorldError};

/// Inputs for generation.
#[derive(Debug, Clone, Copy)]
pub struct WorldGenConfig {
    /// Width in tiles.
    pub width: usize,
    /// Height in tiles.
    pub height: usize,
    /// Deterministic seed.
    pub seed: u64,
    /// Dirt thickness under the surface.
    pub dirt_depth: usize,
    /// Cave noise threshold; higher means fewer caves.
    pub cave_threshold: f32,
}

impl Default for WorldGenConfig {
    fn default() -> Self {
        Self {
            width: 4200,
            height: 1200,
            seed: 0,
            dirt_depth: 8,
            cave_threshold: 0.63,
        }
    }
}

/// Generated world and its spawn point.
#[derive(Debug)]
pub struct GeneratedWorld {
    /// Chunked tiles.
    pub world: World,
    /// Spawn tile X.
    pub spawn_x: i32,
    /// Spawn tile Y.
    pub spawn_y: i32,
}

/// Generates a world from `config`.
pub fn generate(config: WorldGenConfig) -> Result<GeneratedWorld, WorldError> {
    let mut world = World::new(config.width, config.height)?;
    let mut surfaces = vec![0usize; config.width];
    for (x, slot) in surfaces.iter_mut().enumerate() {
        *slot = surface_height(config, x);
    }

    for (x, surface) in surfaces.iter().enumerate() {
        let surface = *surface;
        for y in 0..config.height {
            let mut tile = Tile::default();
            if y == surface {
                tile.active = true;
                tile.block = 2; // grass
            } else if y > surface && y <= surface + config.dirt_depth {
                tile.active = true;
                tile.block = 0; // dirt
            } else if y > surface + config.dirt_depth {
                tile.active = true;
                tile.block = 1; // stone
            }

            if y > surface + 6 {
                let cave = fbm(
                    config.seed ^ 0xD1B5_4A32_D192_ED03,
                    x as f32 * 0.025,
                    y as f32 * 0.025,
                    4,
                );
                if cave > config.cave_threshold {
                    tile = Tile::default();
                }
            }
            if y >= config.height.saturating_sub(2) {
                tile.active = true;
                tile.block = 1;
            }
            world.set_tile(x, y, tile);
        }
    }

    let spawn_x = (config.width / 2) as i32;
    let spawn_y = surfaces[config.width / 2] as i32 - 4;
    for dx in -1..=1 {
        for dy in 0..4 {
            let x = spawn_x + dx;
            let y = spawn_y + dy;
            if x >= 0 && y >= 0 {
                world.set_tile(x as usize, y as usize, Tile::default());
            }
        }
    }
    Ok(GeneratedWorld {
        world,
        spawn_x,
        spawn_y,
    })
}

fn surface_height(config: WorldGenConfig, x: usize) -> usize {
    let base = config.height as f32 * 0.35;
    let amplitude = config.height as f32 * 0.12;
    let noise = fbm(config.seed, x as f32 * 0.008, 0.0, 4);
    let height = base + (noise - 0.5) * 2.0 * amplitude;
    height.round().clamp(8.0, config.height as f32 - 16.0) as usize
}

fn fbm(seed: u64, x: f32, y: f32, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amplitude = 0.5;
    let mut frequency = 1.0;
    let mut normalizer = 0.0;
    for octave in 0..octaves {
        sum += value_noise(
            seed ^ (u64::from(octave).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
            x * frequency,
            y * frequency,
        ) * amplitude;
        normalizer += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    sum / normalizer
}

fn value_noise(seed: u64, x: f32, y: f32) -> f32 {
    let x0 = x.floor();
    let y0 = y.floor();
    let tx = smooth(x - x0);
    let ty = smooth(y - y0);
    let x0 = x0 as i32;
    let y0 = y0 as i32;
    let top_left = lattice(seed, x0, y0);
    let top_right = lattice(seed, x0 + 1, y0);
    let bottom_left = lattice(seed, x0, y0 + 1);
    let bottom_right = lattice(seed, x0 + 1, y0 + 1);
    let top = top_left + (top_right - top_left) * tx;
    let bottom = bottom_left + (bottom_right - bottom_left) * tx;
    top + (bottom - top) * ty
}

fn lattice(seed: u64, x: i32, y: i32) -> f32 {
    let mixed = seed
        ^ (u64::from(x as u32) << 32)
        ^ u64::from(y as u32).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    let value = SplitMix64::new(mixed).next_u64() >> 40;
    (value as f32) / ((1u32 << 24) as f32)
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
