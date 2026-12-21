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
    /// Sky light color seeded in open columns.
    sky: [u8; 3],
    light: Vec<[u8; 3]>,
}

/// How far light can travel from its source with the smallest attenuation
/// step (air): `255 / 12` rounded up.
pub const MAX_LIGHT_RADIUS: usize = 22;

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
        Self::compute_with_sky(world, DAYLIGHT, is_opaque, emission)
    }

    /// Computes lighting for `world` with an explicit sky light color.
    ///
    /// Dimming `sky` is how night darkens the world while emissive tiles keep
    /// their own brightness.
    pub fn compute_with_sky<O, E>(
        world: &World,
        sky: [u8; 3],
        is_opaque: O,
        emission: E,
    ) -> Self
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
                light[index] = sky;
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
            sky,
            light,
        }
    }

    /// Updates lighting after tiles in columns `x0..x1` changed.
    ///
    /// A tile edit can change sky light for the whole column below it, so the
    /// update recomputes full columns. The column range is expanded by
    /// [`MAX_LIGHT_RADIUS`] on both sides: light further away cannot have been
    /// influenced by the edit. The result matches a full [`Lighting::compute`].
    pub fn update_columns<O, E>(
        &mut self,
        world: &World,
        x0: usize,
        x1: usize,
        is_opaque: O,
        emission: E,
    ) where
        O: Fn(&Tile) -> bool,
        E: Fn(&Tile) -> Option<[u8; 3]>,
    {
        let width = self.width;
        let height = self.height;
        if width == 0 || height == 0 {
            return;
        }
        let rx0 = x0.saturating_sub(MAX_LIGHT_RADIUS).min(width);
        let rx1 = x1.saturating_add(MAX_LIGHT_RADIUS).min(width);
        if rx0 >= rx1 {
            return;
        }
        if rx0 == 0 && rx1 == width {
            *self = Self::compute_with_sky(world, self.sky, is_opaque, emission);
            return;
        }

        for y in 0..height {
            for x in rx0..rx1 {
                self.light[y * width + x] = [0; 3];
            }
        }
        let mut queue = VecDeque::new();
        // Sky light inside the columns: every cell above the first opaque tile.
        for x in rx0..rx1 {
            for y in 0..height {
                let Some(tile) = world.tile(x, y) else {
                    continue;
                };
                if is_opaque(tile) {
                    break;
                }
                let index = y * width + x;
                self.light[index] = self.sky;
                queue.push_back(index);
            }
        }
        // Emissive tiles inside the columns.
        for y in 0..height {
            for x in rx0..rx1 {
                let Some(tile) = world.tile(x, y) else {
                    continue;
                };
                if let Some(color) = emission(tile) {
                    let index = y * width + x;
                    if brighter(color, self.light[index]) {
                        self.light[index] = max_color(self.light[index], color);
                        queue.push_back(index);
                    }
                }
            }
        }
        // Light entering the columns from unchanged cells beside them.
        let mut seed = |x: usize, y: usize| {
            let index = y * width + x;
            if brighter(self.light[index], [0; 3]) {
                queue.push_back(index);
            }
        };
        for y in 0..height {
            if rx0 > 0 {
                seed(rx0 - 1, y);
            }
            if rx1 < width {
                seed(rx1, y);
            }
        }

        while let Some(index) = queue.pop_front() {
            let x = index % width;
            let y = index / width;
            let current = self.light[index];
            for (nx, ny) in neighbors(x, y, width, height) {
                if nx < rx0 || nx >= rx1 {
                    continue;
                }
                let attenuation = match world.tile(nx, ny) {
                    Some(tile) if is_opaque(tile) => OPAQUE_ATTENUATION,
                    Some(tile) if tile.wall != 0 => WALL_ATTENUATION,
                    _ => AIR_ATTENUATION,
                };
                let next = current.map(|channel| channel.saturating_sub(attenuation));
                let next_index = ny * width + nx;
                if brighter(next, self.light[next_index]) {
                    self.light[next_index] = max_color(self.light[next_index], next);
                    queue.push_back(next_index);
                }
            }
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
