//! One Terraria world tile.

/// Which liquid a tile holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LiquidKind {
    /// No liquid.
    #[default]
    None,
    /// Water.
    Water,
    /// Lava.
    Lava,
    /// Honey.
    Honey,
    /// Shimmer.
    Shimmer,
}

/// One world tile.
///
/// `flags` packs the second, third and fourth save-format flag bytes as
/// `(flag2 << 16) | (flag3 << 8) | flag4`. Keeping the raw bits preserves
/// wires, slope, actuator, echo and illumination information that later layers
/// decode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tile {
    /// Whether a block occupies the tile. Tile type 0 (Dirt) is still active.
    pub active: bool,
    /// Block (tile type) id.
    pub block: u16,
    /// Wall id, zero when absent.
    pub wall: u16,
    /// Horizontal frame coordinate for frame-important blocks.
    pub frame_x: i16,
    /// Vertical frame coordinate for frame-important blocks.
    pub frame_y: i16,
    /// Liquid amount, 0–255.
    pub liquid: u8,
    /// Liquid type.
    pub liquid_kind: LiquidKind,
    /// Block paint id, zero when unpainted.
    pub block_paint: u8,
    /// Wall paint id, zero when unpainted.
    pub wall_paint: u8,
    /// Extra byte stored with an extended wall id.
    pub wall_extra: u8,
    /// Raw packed flag bytes (`flag2 << 16 | flag3 << 8 | flag4`).
    pub flags: u32,
}

impl Tile {
    /// Whether a block is present.
    ///
    /// `active` is authoritative, but a non-zero block also implies activity
    /// so existing constructors and saves stay valid.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active || self.block != 0
    }

    /// Whether the tile has no block, wall, liquid or framing data.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.is_active()
            && self.wall == 0
            && self.liquid == 0
            && self.frame_x == 0
            && self.frame_y == 0
            && self.flags == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tile_is_empty() {
        assert!(Tile::default().is_empty());
    }

    #[test]
    fn a_block_makes_a_tile_non_empty() {
        let tile = Tile {
            block: 1,
            ..Tile::default()
        };
        assert!(!tile.is_empty());
    }

    #[test]
    fn dirt_is_active_even_though_its_type_is_zero() {
        let tile = Tile {
            active: true,
            block: 0,
            ..Tile::default()
        };
        assert!(tile.is_active());
        assert!(!tile.is_empty());
    }
}
