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
    /// Full wall id, zero when absent.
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
    /// Raw packed flag bytes (`flag2 << 16 | flag3 << 8 | flag4`).
    pub flags: u32,
}

impl Tile {
    /// Packed-flag bit for red wire (documented flag bit 9).
    pub const RED_WIRE: u32 = 1 << 17;
    /// Packed-flag bit for blue wire (documented flag bit 10).
    pub const BLUE_WIRE: u32 = 1 << 18;
    /// Packed-flag bit for green wire (documented flag bit 11).
    pub const GREEN_WIRE: u32 = 1 << 19;
    /// Packed-flag bit for yellow wire (documented flag bit 21).
    pub const YELLOW_WIRE: u32 = 1 << 13;
    /// Mask of the block shape field: `0` full, `1` half block, `2..=5`
    /// slopes 1..4.
    pub const SHAPE_MASK: u32 = 0x7 << 20;

    /// Block shape field: `0` full, `1` half block, `2..=5` slopes 1..4.
    #[must_use]
    pub fn block_shape(&self) -> u32 {
        (self.flags & Self::SHAPE_MASK) >> 20
    }

    /// Whether the tile is a half block: only the lower half is solid.
    #[must_use]
    pub fn is_half_block(&self) -> bool {
        self.block_shape() == 1
    }

    /// Wire bits as `1` red, `2` blue, `4` green, `8` yellow.
    #[must_use]
    pub fn wire_bits(&self) -> u8 {
        let mut wires = 0;
        if self.flags & Self::RED_WIRE != 0 {
            wires |= 1;
        }
        if self.flags & Self::BLUE_WIRE != 0 {
            wires |= 2;
        }
        if self.flags & Self::GREEN_WIRE != 0 {
            wires |= 4;
        }
        if self.flags & Self::YELLOW_WIRE != 0 {
            wires |= 8;
        }
        wires
    }

    /// Replaces the wire bits (`1` red, `2` blue, `4` green, `8` yellow).
    pub fn set_wire_bits(&mut self, wires: u8) {
        let mask = Self::RED_WIRE | Self::BLUE_WIRE | Self::GREEN_WIRE | Self::YELLOW_WIRE;
        self.flags &= !mask;
        if wires & 1 != 0 {
            self.flags |= Self::RED_WIRE;
        }
        if wires & 2 != 0 {
            self.flags |= Self::BLUE_WIRE;
        }
        if wires & 4 != 0 {
            self.flags |= Self::GREEN_WIRE;
        }
        if wires & 8 != 0 {
            self.flags |= Self::YELLOW_WIRE;
        }
    }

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
    fn wire_bits_roundtrip() {
        let mut tile = Tile::default();
        assert_eq!(tile.wire_bits(), 0);
        tile.set_wire_bits(0b1011);
        assert_eq!(tile.wire_bits(), 0b1011);
        tile.set_wire_bits(0);
        assert_eq!(tile.wire_bits(), 0);
    }

    #[test]
    fn the_shape_field_separates_half_blocks_from_slopes() {
        let shaped = |shape| Tile {
            flags: shape << 20,
            ..Tile::default()
        };
        assert_eq!(Tile::default().block_shape(), 0);
        assert!(!Tile::default().is_half_block());
        assert!(shaped(1).is_half_block());
        for slope in 2..=5 {
            assert_eq!(shaped(slope).block_shape(), slope);
            assert!(!shaped(slope).is_half_block());
        }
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
