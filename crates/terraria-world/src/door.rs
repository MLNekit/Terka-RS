//! Door tile rules shared by the client, entities and the server.
//!
//! A closed door is a solid 1x3 column; opening it writes a 2x3 pass-through
//! panel into the column beside it. Frames are pure data, so the same rules
//! serve player interaction, NPCs and the authoritative server.

use terraria_core::Tile;

/// Closed door tile id (1x3, solid).
pub const DOOR_CLOSED: u16 = 10;
/// Open door tile id (2x3, pass-through).
pub const DOOR_OPEN: u16 = 11;

/// Style and hinge of a closed door tile.
///
/// Closed doors are 1x3 with `frameY = 54*a + 18*row` and
/// `frameX = 54*b + hinge`; the style is `a + 36*b`.
#[must_use]
pub fn closed_door_style(tile: &Tile) -> Option<(u8, i16)> {
    if !tile.is_active() || tile.block != DOOR_CLOSED || tile.frame_x < 0 || tile.frame_y < 0 {
        return None;
    }
    let sheet = u8::try_from(tile.frame_x / 54).ok()?;
    let part = u8::try_from(tile.frame_y / 54).ok()?;
    let style = sheet.checked_mul(36)?.checked_add(part)?;
    Some((style, tile.frame_x % 54))
}

/// Style and side of an open door tile.
///
/// Open doors are 2x3 with `frameX = 72*b + side*36 + 18*col` and
/// `frameY = 54*a + 18*row`; the style is `a + 36*b` and `side` is `true` for
/// the left-opening panel.
#[must_use]
pub fn open_door_style(tile: &Tile) -> Option<(u8, bool)> {
    if !tile.is_active() || tile.block != DOOR_OPEN || tile.frame_x < 0 || tile.frame_y < 0 {
        return None;
    }
    let sheet = u8::try_from(tile.frame_x / 72).ok()?;
    let part = u8::try_from(tile.frame_y / 54).ok()?;
    let style = sheet.checked_mul(36)?.checked_add(part)?;
    Some((style, tile.frame_x % 72 >= 36))
}

/// Six open-door tiles replacing a closed 1x3 door.
///
/// Ordered column-major: left column top..bottom, then right column
/// top..bottom. `side` opens the panel to the left.
#[must_use]
pub fn open_door_tiles(closed: &[Tile; 3], side: bool) -> Option<[Tile; 6]> {
    let (style, _hinge) = closed_door_style(&closed[0])?;
    let part = i16::from(style % 36);
    let sheet = i16::from(style / 36);
    let side_offset = if side { 36 } else { 0 };
    let mut out = [closed[0]; 6];
    for row in 0..3usize {
        for col in 0..2usize {
            let mut tile = closed[row];
            tile.block = DOOR_OPEN;
            tile.frame_x = 72 * sheet + side_offset + 18 * i16::try_from(col).ok()?;
            tile.frame_y = 54 * part + 18 * i16::try_from(row).ok()?;
            out[col * 3 + row] = tile;
        }
    }
    Some(out)
}

/// Three closed-door tiles replacing an open 2x3 door, top..bottom.
///
/// `hinge` is 0, 18 or 36; the original picks it at random on closing.
#[must_use]
pub fn close_door_tiles(open: &[Tile; 6], hinge: i16) -> Option<[Tile; 3]> {
    if !(0..54).contains(&hinge) || hinge % 18 != 0 {
        return None;
    }
    let (style, _side) = open_door_style(&open[0])?;
    let part = i16::from(style % 36);
    let sheet = i16::from(style / 36);
    let mut out = [open[0]; 3];
    for row in 0..3usize {
        let mut tile = open[row];
        tile.block = DOOR_CLOSED;
        tile.frame_x = 54 * sheet + hinge;
        tile.frame_y = 54 * part + 18 * i16::try_from(row).ok()?;
        out[row] = tile;
    }
    Some(out)
}

/// Item dropped by a door tile, by its style.
///
/// The original maps every door style to an item; only the wooden door
/// (style 0) is identified so far.
#[must_use]
pub fn door_drop(tile: &Tile) -> Option<u16> {
    let style = match tile.block {
        DOOR_CLOSED => closed_door_style(tile)?.0,
        DOOR_OPEN => open_door_style(tile)?.0,
        _ => return None,
    };
    match style {
        0 => Some(25), // Wooden Door
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doors_convert_between_their_states() {
        let door = |frame_y| Tile {
            active: true,
            block: DOOR_CLOSED,
            frame_x: 18,
            frame_y,
            ..Tile::default()
        };
        let closed = [door(108), door(126), door(144)];
        // a = 2, b = 0, hinge = 18.
        assert_eq!(closed_door_style(&closed[0]), Some((2, 18)));
        let open = open_door_tiles(&closed, false).unwrap();
        assert_eq!((open[0].frame_x, open[0].frame_y), (0, 108));
        assert_eq!((open[3].frame_x, open[3].frame_y), (18, 108));
        assert_eq!(open_door_style(&open[0]), Some((2, false)));
        let back = close_door_tiles(&open, 18).unwrap();
        assert_eq!(back[0].frame_x, 18);
        assert_eq!(back[2].frame_y, 144);
        // Invalid hinges are rejected.
        assert_eq!(close_door_tiles(&open, 20), None);
    }

    #[test]
    fn wooden_doors_drop_their_item() {
        let door = |frame_x, frame_y| Tile {
            active: true,
            block: DOOR_CLOSED,
            frame_x,
            frame_y,
            ..Tile::default()
        };
        // Style 0 is the wooden door.
        assert_eq!(door_drop(&door(0, 0)), Some(25));
        assert_eq!(door_drop(&door(18, 18)), Some(25));
        // Other styles are not mapped yet.
        assert_eq!(door_drop(&door(18, 108)), None);
        assert_eq!(door_drop(&door(54, 0)), None);
        assert_eq!(door_drop(&Tile::default()), None);
    }
}
