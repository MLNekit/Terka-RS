//! Deterministic first-pass world generation.
//!
//! Same seed and config produce byte-identical tiles. The generator builds a
//! noise surface, dirt/stone layers, caves and a clear spawn pocket. It is not
//! yet a reproduction of Terraria's worldgen.

// Terrain is f32 noise mapped onto integer tiles.
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]

use terraria_core::{LiquidKind, SplitMix64, Tile};

use crate::chest::Chest;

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
        let desert = x < config.width / 10 || x >= config.width - config.width / 10;
        for y in 0..config.height {
            let mut tile = Tile::default();
            if y == surface {
                tile.active = true;
                tile.block = if desert { 53 } else { 2 }; // sand or grass
            } else if y > surface && y <= surface + config.dirt_depth {
                tile.active = true;
                tile.block = if desert { 53 } else { 0 }; // sand or dirt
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

    place_trees(&mut world, &config, &surfaces);
    place_water(&mut world, &config, &surfaces);
    place_ores(&mut world, &config, &surfaces);
    place_ruins(&mut world, &config, &surfaces);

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

fn next_range(rng: &mut SplitMix64, min: usize, max: usize) -> usize {
    if max <= min {
        return min;
    }
    min + (rng.next_u64() as usize) % (max - min)
}

fn place_trees(world: &mut World, config: &WorldGenConfig, surfaces: &[usize]) {
    let mut rng = SplitMix64::new(config.seed ^ 0x7E33_5A11_0C0F_FEE1);
    let mut x = 10;
    while x < config.width.saturating_sub(10) {
        x += next_range(&mut rng, 16, 40);
        if x >= config.width - 10 {
            break;
        }
        let surface = surfaces[x];
        if surface < 10 || surface + 2 >= config.height {
            continue;
        }
        if world
            .tile(x, surface)
            .is_none_or(|tile| !tile.is_active() || tile.block != 2)
        {
            continue;
        }
        let height = next_range(&mut rng, 4, 9);
        let top = surface.saturating_sub(height);
        let clear = (top..surface).all(|y| world.tile(x, y).is_none_or(|tile| !tile.is_active()));
        if !clear {
            continue;
        }
        for y in top..surface {
            world.set_tile(
                x,
                y,
                Tile {
                    active: true,
                    block: 5,
                    ..Tile::default()
                },
            );
        }
        for dx in -2i32..=2 {
            for dy in -1i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let tx = x as i32 + dx;
                let ty = top as i32 + dy;
                if tx < 0 || ty < 0 || tx as usize >= config.width || ty as usize >= config.height {
                    continue;
                }
                let (tx, ty) = (tx as usize, ty as usize);
                if world.tile(tx, ty).is_some_and(|tile| !tile.is_active()) {
                    world.set_tile(
                        tx,
                        ty,
                        Tile {
                            active: true,
                            block: 5,
                            ..Tile::default()
                        },
                    );
                }
            }
        }
    }
}

fn place_water(world: &mut World, config: &WorldGenConfig, surfaces: &[usize]) {
    let mut rng = SplitMix64::new(config.seed ^ 0x1A2B_3C4D_5E6F_7081);
    let pools = (config.width / 48).max(4);
    for _ in 0..pools {
        let x = next_range(&mut rng, 2, config.width - 2);
        let start = surfaces[x] + 10;
        if start + 3 >= config.height {
            continue;
        }
        for y in start..config.height - 3 {
            let Some(tile) = world.tile(x, y).copied() else {
                continue;
            };
            let floor = world.tile(x, y + 1).is_some_and(Tile::is_active);
            if tile.is_active() || tile.liquid != 0 || !floor {
                continue;
            }
            let mut filled = tile;
            filled.liquid = 255;
            filled.liquid_kind = LiquidKind::Water;
            world.set_tile(x, y, filled);
            if let Some(above) = world.tile(x, y - 1).copied()
                && !above.is_active()
                && above.liquid == 0
            {
                let mut filled = above;
                filled.liquid = 255;
                filled.liquid_kind = LiquidKind::Water;
                world.set_tile(x, y - 1, filled);
            }
            break;
        }
    }
}

fn place_ores(world: &mut World, config: &WorldGenConfig, surfaces: &[usize]) {
    let mut rng = SplitMix64::new(config.seed ^ 0x0A11_0E5E_ED00_1234);
    let veins = (config.width * config.height / 4000).max(1);
    for _ in 0..veins {
        let x = next_range(&mut rng, 1, config.width - 1);
        let surface = surfaces[x];
        let min_y = surface + config.dirt_depth + 2;
        if min_y + 4 >= config.height {
            continue;
        }
        let y = next_range(&mut rng, min_y, config.height - 3);
        let radius = next_range(&mut rng, 2, 4) as i32;
        let depth = (y - surface) as f32 / (config.height - surface) as f32;
        let ore = if depth < 0.25 {
            7
        } else if depth < 0.5 {
            6
        } else if depth < 0.75 {
            9
        } else {
            8
        };
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy > radius * radius {
                    continue;
                }
                let tx = x as i32 + dx;
                let ty = y as i32 + dy;
                if tx < 0 || ty < 0 {
                    continue;
                }
                if let Some(tile) = world.tile_mut(tx as usize, ty as usize)
                    && tile.is_active()
                    && tile.block == 1
                {
                    tile.block = ore;
                }
            }
        }
    }
}

fn place_ruins(world: &mut World, config: &WorldGenConfig, surfaces: &[usize]) {
    let mut rng = SplitMix64::new(config.seed ^ 0xB0B5_7E12_3456_789A);
    let count = (config.width / 512).max(1);
    for _ in 0..count {
        let x = next_range(&mut rng, 10, config.width - 10);
        let surface = surfaces[x];
        let min_y = surface + 20;
        if min_y + 8 >= config.height {
            continue;
        }
        let y = next_range(&mut rng, min_y, config.height - 8);
        for dx in 0..7 {
            for dy in 0..5 {
                let tile = if dy == 4 {
                    Tile {
                        active: true,
                        block: 1,
                        ..Tile::default()
                    }
                } else {
                    Tile::default()
                };
                world.set_tile(x + dx, y + dy, tile);
            }
        }
        world.set_tile(
            x + 3,
            y + 3,
            Tile {
                active: true,
                block: 4,
                ..Tile::default()
            },
        );
        world.set_tile(
            x + 1,
            y + 3,
            Tile {
                active: true,
                block: 21,
                ..Tile::default()
            },
        );
        world.set_chest(x + 1, y + 3, Chest::new());
    }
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
