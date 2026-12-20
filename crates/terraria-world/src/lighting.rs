//! Tile lighting.
//!
//! Light is stored per tile as RGB. Sky light fills every open column down to
//! the first opaque block, then a breadth-first pass propagates it and any
//! emissive sources through the world. Opaque blocks, walls and air use
//! different attenuation values.
//!
//! This is a first-pass model, not yet a pixel-exact reproduction of
//! Terraria's lighting engine.

use std::collections::VecDeque;

use terraria_core::Tile;

use crate::world::World;

/// Full daylight.
pub const DAYLIGHT: [u8; 3] = [255, 255, 255];
const OPAQUE_ATTENUATION: u8 = 64;
const WALL_ATTENUATION: u8 = 24;
const AIR_ATTENUATION: u8 = 12;

/// Per-tile RGB light field.
#[derive(Debug, Clone)]
pub struct Lighting {
    width: usize,
    height: usize,
    light: Vec<[u8; 3]>,
}

impl Lighting {
    /// Computes lighting for `world`.
    ///
    /// `is_opaque` decides how strongly a tile blocks light and `emission`
    /// returns a light color for emissive tiles.
    pub fn compute<O, E>(world: &World, is_opaque: O, emission: E) -> Self
    where
        O: Fn(&Tile) -> bool,
        E: Fn(&Tile) -> Option<[u8; 3]>,
    {
        let width = world.width();
        let height = world.height();
        let mut light = vec![[0u8; 3]; width * height];
        let mut queue = VecDeque::new();

        for x in 0..width {
            for y in 0..height {
                let Some(tile) = world.tile(x, y) else {
                    continue;
                };
                if is_opaque(tile) {
                    break;
                }
                let index = y * width + x;
                light[index] = DAYLIGHT;
                queue.push_back(index);
            }
        }
        for x in 0..width {
            for y in 0..height {
                let Some(tile) = world.tile(x, y) else {
                    continue;
                };
                if let Some(color) = emission(tile) {
                    let index = y * width + x;
                    if brighter(color, light[index]) {
                        light[index] = max_color(light[index], color);
                        queue.push_back(index);
                    }
                }
            }
        }

        while let Some(index) = queue.pop_front() {
            let x = index % width;
            let y = index / width;
            let current = light[index];
            for (nx, ny) in neighbors(x, y, width, height) {
                let attenuation = match world.tile(nx, ny) {
                    Some(tile) if is_opaque(tile) => OPAQUE_ATTENUATION,
                    Some(tile) if tile.wall != 0 => WALL_ATTENUATION,
                    _ => AIR_ATTENUATION,
                };
                let next = current.map(|channel| channel.saturating_sub(attenuation));
                let next_index = ny * width + nx;
                if brighter(next, light[next_index]) {
                    light[next_index] = max_color(light[next_index], next);
                    queue.push_back(next_index);
                }
            }
        }

        Self {
            width,
            height,
            light,
        }
    }

    /// Light at `(x, y)`, or `None` outside the world.
    #[must_use]
    pub fn at(&self, x: usize, y: usize) -> Option<[u8; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.light.get(y * self.width + x).copied()
    }

    /// Light as an RGBA multiplier.
    #[must_use]
    pub fn tint(&self, x: usize, y: usize) -> [f32; 4] {
        let Some([red, green, blue]) = self.at(x, y) else {
            return [0.0, 0.0, 0.0, 1.0];
        };
        [
            f32::from(red) / 255.0,
            f32::from(green) / 255.0,
            f32::from(blue) / 255.0,
            1.0,
        ]
    }
}

fn neighbors(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> impl Iterator<Item = (usize, usize)> {
    let mut out = [(0, 0); 4];
    let mut len = 0;
    if x > 0 {
        out[len] = (x - 1, y);
        len += 1;
    }
    if x + 1 < width {
        out[len] = (x + 1, y);
        len += 1;
    }
    if y > 0 {
        out[len] = (x, y - 1);
        len += 1;
    }
    if y + 1 < height {
        out[len] = (x, y + 1);
        len += 1;
    }
    out.into_iter().take(len)
}

fn brighter(candidate: [u8; 3], current: [u8; 3]) -> bool {
    candidate[0] > current[0] || candidate[1] > current[1] || candidate[2] > current[2]
}

fn max_color(a: [u8; 3], b: [u8; 3]) -> [u8; 3] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]
}
