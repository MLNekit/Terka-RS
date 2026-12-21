//! Tile collision properties: solid blocks, one-way platforms and slopes.
//!
//! The registry is deliberately data-driven. The initial Terraria table is a
//! heuristic built from the world's frame-important bitset plus verified
//! platform ids; it must be extended as real tile properties are established.

// Geometry is f32 in world pixels; tile indices are bounded by the world.
#![allow(clippy::cast_precision_loss)]

use std::collections::HashMap;

use terraria_core::Tile;
use terraria_world::world::World;

const TILE: f32 = 16.0;
const EPSILON: f32 = 0.001;

/// Base collision properties of a block type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileProperties {
    /// Blocks movement from every direction.
    pub solid: bool,
    /// One-way platform: only lands on from above.
    pub platform: bool,
}

impl TileProperties {
    /// Fully solid block.
    pub const SOLID: Self = Self {
        solid: true,
        platform: false,
    };
    /// Pass-through block.
    pub const NON_SOLID: Self = Self {
        solid: false,
        platform: false,
    };
    /// One-way platform.
    pub const PLATFORM: Self = Self {
        solid: false,
        platform: true,
    };
}

/// Per-block collision properties with a default for unknown ids.
#[derive(Debug, Clone)]
pub struct TileRegistry {
    default_solid: bool,
    overrides: HashMap<u16, TileProperties>,
}

impl TileRegistry {
    /// Creates a registry with `default_solid` for every unknown block.
    #[must_use]
    pub fn new(default_solid: bool) -> Self {
        Self {
            default_solid,
            overrides: HashMap::new(),
        }
    }

    /// Sets properties for one block id.
    pub fn set(&mut self, block: u16, properties: TileProperties) {
        self.overrides.insert(block, properties);
    }

    /// Properties of a block id.
    #[must_use]
    pub fn properties(&self, block: u16) -> TileProperties {
        self.overrides
            .get(&block)
            .copied()
            .unwrap_or(TileProperties {
                solid: self.default_solid,
                platform: false,
            })
    }

    /// Builds a first-pass table from the world's frame-important bitset.
    ///
    /// Frame-important tiles are mostly furniture, plants and multi-tiles, so
    /// they default to pass-through; ordinary terrain defaults to solid. Wood
    /// platform is seeded as a platform. This is a heuristic, not parity.
    #[must_use]
    pub fn heuristic_from_frame_important(bitset: &[u8]) -> Self {
        let mut registry = Self::new(true);
        for block in 0..bitset.len() * 8 {
            if bitset
                .get(block / 8)
                .is_some_and(|byte| byte & (1 << (block % 8)) != 0)
            {
                registry.set(block as u16, TileProperties::NON_SOLID);
            }
        }
        for block in [3, 4, 5] {
            registry.set(block, TileProperties::NON_SOLID);
        }
        // Platform ids from the public tModLoader TileID.Sets documentation:
        // 19, 427, 435, 436, 437, 438, 439.
        for block in [19, 427, 435, 436, 437, 438, 439] {
            registry.set(block, TileProperties::PLATFORM);
        }
        // Doors: the closed door blocks movement, the open one does not.
        registry.set(10, TileProperties::SOLID);
        registry.set(11, TileProperties::NON_SOLID);
        registry
    }
}

/// Slope stored in a tile's flag bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slope {
    /// Full square.
    None,
    /// Bottom and left sides solid.
    DownLeft,
    /// Bottom and right sides solid.
    DownRight,
    /// Top and left sides solid.
    UpLeft,
    /// Top and right sides solid.
    UpRight,
}

impl Slope {
    /// Decodes slope bits from the raw flag word.
    ///
    /// The shape field is `0` full, `1` half block, `2..=5` slopes 1..4.
    #[must_use]
    pub fn from_flags(flags: u32) -> Self {
        match (flags >> 20) & 0x7 {
            2 => Self::DownLeft,
            3 => Self::DownRight,
            4 => Self::UpLeft,
            5 => Self::UpRight,
            _ => Self::None,
        }
    }

    /// Triangle vertices in tile-local `[0, 1]` coordinates, or `None` for a
    /// full square.
    fn triangle(self) -> Option<[[f32; 2]; 3]> {
        match self {
            Self::None => None,
            Self::DownLeft => Some([[0.0, 0.0], [0.0, 1.0], [1.0, 1.0]]),
            Self::DownRight => Some([[1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
            Self::UpLeft => Some([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
            Self::UpRight => Some([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]),
        }
    }
}

/// How a tile participates in movement collision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionKind {
    /// No collision.
    None,
    /// Full square.
    Solid,
    /// One-way platform.
    Platform,
    /// Solid triangle.
    Slope(Slope),
    /// Only the lower half of the tile is solid.
    HalfBlock,
}

/// Resolves a tile's collision kind through the registry and its slope bits.
#[must_use]
pub fn collision_kind(tile: &Tile, registry: &TileRegistry) -> CollisionKind {
    if !tile.is_active() {
        return CollisionKind::None;
    }
    let properties = registry.properties(tile.block);
    if properties.solid {
        // The half block wins over a slope in the shape field.
        if tile.is_half_block() {
            return CollisionKind::HalfBlock;
        }
        let slope = Slope::from_flags(tile.flags);
        if slope != Slope::None {
            return CollisionKind::Slope(slope);
        }
        return CollisionKind::Solid;
    }
    if properties.platform {
        return CollisionKind::Platform;
    }
    CollisionKind::None
}

/// Whether the straight segment between two points crosses no solid tile.
///
/// The segment is sampled every half tile. Platforms and empty tiles do not
/// block sight, matching the original's line-of-sight checks.
#[must_use]
pub fn line_of_sight(
    world: &World,
    registry: &TileRegistry,
    from: (f32, f32),
    to: (f32, f32),
) -> bool {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let distance = (dx * dx + dy * dy).sqrt();
    let steps = (distance / (TILE / 2.0)).ceil().max(1.0) as usize;
    for step in 1..steps {
        let t = step as f32 / steps as f32;
        let px = (from.0 + dx * t).max(0.0);
        let py = (from.1 + dy * t).max(0.0);
        let (tx, ty) = ((px / TILE) as usize, (py / TILE) as usize);
        let blocked = world.tile(tx, ty).is_some_and(|tile| {
            matches!(
                collision_kind(tile, registry),
                CollisionKind::Solid | CollisionKind::Slope(_) | CollisionKind::HalfBlock
            )
        });
        if blocked {
            return false;
        }
    }
    true
}

/// Collision summary for one axis-aligned rectangle.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RectCollision {
    /// A full-square tile overlaps.
    pub solid: bool,
    /// A sloped tile overlaps.
    pub slope: bool,
}

impl RectCollision {
    /// Whether any tile blocks movement.
    pub(crate) fn blocked(self) -> bool {
        self.solid || self.slope
    }
}

/// Queries solid and sloped tiles overlapping an AABB.
pub(crate) fn rect_collision(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    world: &World,
    registry: &TileRegistry,
) -> RectCollision {
    let mut collision = RectCollision::default();
    let min_x = (x / TILE).floor() as i32;
    let max_x = ((x + width - EPSILON) / TILE).floor() as i32;
    let min_y = (y / TILE).floor() as i32;
    let max_y = ((y + height - EPSILON) / TILE).floor() as i32;
    for ty in min_y..=max_y {
        for tx in min_x..=max_x {
            let (kind, tile_x, tile_y) = match (usize::try_from(tx), usize::try_from(ty)) {
                (Ok(ux), Ok(uy)) => (
                    world
                        .tile(ux, uy)
                        .map_or(CollisionKind::Solid, |tile| collision_kind(tile, registry)),
                    ux,
                    uy,
                ),
                _ if ty < 0 => (CollisionKind::None, 0, 0),
                _ => (CollisionKind::Solid, 0, 0),
            };
            match kind {
                CollisionKind::None | CollisionKind::Platform => {}
                CollisionKind::Solid => {
                    let tile_x = tx as f32 * TILE;
                    let tile_y = ty as f32 * TILE;
                    if x < tile_x + TILE
                        && x + width > tile_x
                        && y < tile_y + TILE
                        && y + height > tile_y
                    {
                        collision.solid = true;
                    }
                }
                CollisionKind::Slope(slope) => {
                    if slope_overlaps_rect(slope, tile_x, tile_y, x, y, width, height) {
                        collision.slope = true;
                    }
                }
                CollisionKind::HalfBlock => {
                    // Only the lower half of the tile blocks movement.
                    let tile_x = tx as f32 * TILE;
                    let tile_y = ty as f32 * TILE + TILE / 2.0;
                    if x < tile_x + TILE
                        && x + width > tile_x
                        && y < tile_y + TILE / 2.0
                        && y + height > tile_y
                    {
                        collision.solid = true;
                    }
                }
            }
        }
    }
    collision
}

/// Whether an axis-aligned rectangle overlaps a sloped tile's solid triangle.
#[must_use]
pub(crate) fn slope_overlaps_rect(
    slope: Slope,
    tile_x: usize,
    tile_y: usize,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> bool {
    let Some(triangle) = slope.triangle() else {
        return true;
    };
    let origin_x = tile_x as f32 * TILE;
    let origin_y = tile_y as f32 * TILE;
    let triangle = triangle.map(|[vx, vy]| [origin_x + vx * TILE, origin_y + vy * TILE]);
    let rect = [
        [x, y],
        [x + width, y],
        [x + width, y + height],
        [x, y + height],
    ];
    polygons_overlap(&rect, &triangle)
}

fn polygons_overlap(a: &[[f32; 2]], b: &[[f32; 2]]) -> bool {
    for polygon in [a, b] {
        for index in 0..polygon.len() {
            let p1 = polygon[index];
            let p2 = polygon[(index + 1) % polygon.len()];
            let axis = [-(p2[1] - p1[1]), p2[0] - p1[0]];
            if axis == [0.0, 0.0] {
                continue;
            }
            let (a_min, a_max) = project(a, axis);
            let (b_min, b_max) = project(b, axis);
            if a_max < b_min || b_max < a_min {
                return false;
            }
        }
    }
    true
}

fn project(points: &[[f32; 2]], axis: [f32; 2]) -> (f32, f32) {
    let mut min = f32::MAX;
    let mut max = f32::MIN;
    for point in points {
        let value = point[0] * axis[0] + point[1] * axis[1];
        min = min.min(value);
        max = max.max(value);
    }
    (min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slope_bits_map_to_orientations() {
        assert_eq!(Slope::from_flags(0), Slope::None);
        // Shape 1 is a half block, not a slope.
        assert_eq!(Slope::from_flags(1 << 20), Slope::None);
        assert_eq!(Slope::from_flags(2 << 20), Slope::DownLeft);
        assert_eq!(Slope::from_flags(3 << 20), Slope::DownRight);
        assert_eq!(Slope::from_flags(4 << 20), Slope::UpLeft);
        assert_eq!(Slope::from_flags(5 << 20), Slope::UpRight);
        assert_eq!(Slope::from_flags(6 << 20), Slope::None);
    }

    #[test]
    fn lower_left_slope_blocks_the_lower_left_corner() {
        assert!(slope_overlaps_rect(
            Slope::DownLeft,
            0,
            0,
            0.0,
            10.0,
            6.0,
            6.0
        ));
        assert!(!slope_overlaps_rect(
            Slope::DownLeft,
            0,
            0,
            10.0,
            0.0,
            6.0,
            6.0
        ));
    }

    #[test]
    fn upper_right_slope_blocks_the_upper_right_corner() {
        assert!(slope_overlaps_rect(
            Slope::UpRight,
            0,
            0,
            10.0,
            0.0,
            6.0,
            6.0
        ));
        assert!(!slope_overlaps_rect(
            Slope::UpRight,
            0,
            0,
            0.0,
            10.0,
            6.0,
            6.0
        ));
    }

    #[test]
    fn above_the_world_is_open_but_below_is_solid() {
        let world = World::new(10, 10).unwrap();
        let registry = TileRegistry::new(true);
        assert!(!rect_collision(0.0, -20.0, 16.0, 16.0, &world, &registry).blocked());
        assert!(rect_collision(0.0, 200.0, 16.0, 16.0, &world, &registry).blocked());
    }

    #[test]
    fn registry_overrides_defaults() {
        let mut registry = TileRegistry::new(true);
        registry.set(19, TileProperties::PLATFORM);
        assert_eq!(registry.properties(19), TileProperties::PLATFORM);
        assert_eq!(registry.properties(1), TileProperties::SOLID);
    }

    #[test]
    fn heuristic_marks_the_public_platform_ids() {
        let registry = TileRegistry::heuristic_from_frame_important(&[]);
        for block in [19, 427, 435, 436, 437, 438, 439] {
            assert_eq!(registry.properties(block), TileProperties::PLATFORM);
        }
    }

    #[test]
    fn closed_doors_block_and_open_doors_do_not() {
        let registry = TileRegistry::heuristic_from_frame_important(&[]);
        assert_eq!(registry.properties(10), TileProperties::SOLID);
        assert_eq!(registry.properties(11), TileProperties::NON_SOLID);
    }

    #[test]
    fn platforms_and_slopes_are_classified() {
        let mut registry = TileRegistry::new(true);
        registry.set(19, TileProperties::PLATFORM);
        let platform = Tile {
            block: 19,
            ..Tile::default()
        };
        assert_eq!(
            collision_kind(&platform, &registry),
            CollisionKind::Platform
        );
        let slope = Tile {
            block: 1,
            flags: 2 << 20,
            ..Tile::default()
        };
        assert_eq!(
            collision_kind(&slope, &registry),
            CollisionKind::Slope(Slope::DownLeft)
        );
    }

    #[test]
    fn half_blocks_only_block_their_lower_half() {
        let mut world = World::new(2, 2).unwrap();
        world.set_tile(
            0,
            0,
            Tile {
                active: true,
                block: 1,
                flags: 1 << 20,
                ..Tile::default()
            },
        );
        let registry = TileRegistry::new(true);
        assert_eq!(
            collision_kind(world.tile(0, 0).unwrap(), &registry),
            CollisionKind::HalfBlock
        );
        // Overlapping only the upper half: free.
        assert!(!rect_collision(2.0, 1.0, 8.0, 6.0, &world, &registry).blocked());
        // Reaching into the lower half: blocked.
        assert!(rect_collision(2.0, 9.0, 8.0, 4.0, &world, &registry).blocked());
    }

    #[test]
    fn solid_tiles_block_line_of_sight() {
        let registry = TileRegistry::new(true);
        let mut world = World::new(10, 10).unwrap();
        assert!(line_of_sight(&world, &registry, (8.0, 8.0), (150.0, 8.0)));
        world.set_tile(
            5,
            0,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
        assert!(!line_of_sight(&world, &registry, (8.0, 8.0), (150.0, 8.0)));
    }
}
