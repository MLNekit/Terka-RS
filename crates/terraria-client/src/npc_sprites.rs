//! NPC sprite sheet metadata and frame selection.
//!
//! Layouts are specified in `docs/specs/npc_sprites.md`. Only verified
//! entries are listed; an NPC without one keeps the colored overlay.

// Frame coordinates are pixel counts converted to world f32 positions.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_entities::npc::NpcType;

/// Sheet layout of one NPC texture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteInfo {
    /// Terraria NPC texture id (`Images/NPC_<id>.xnb`).
    pub texture_id: u16,
    /// Frame cell width in texture pixels.
    pub frame_width: u32,
    /// Frame cell height in texture pixels.
    pub frame_height: u32,
    /// Frames per sheet row.
    pub frames_per_row: u32,
    /// Walk-cycle frames, in order.
    pub walk: &'static [u32],
    /// Standing frames, in order.
    pub idle: &'static [u32],
}

const SLIME: &[u32] = &[0, 1];
const EYE: &[u32] = &[0, 1];
const ZOMBIE: &[u32] = &[0, 1, 2];
const BAT: &[u32] = &[0, 1, 2, 3];
const HARPY: &[u32] = &[0, 1, 2, 3, 4, 5];
const HORNET: &[u32] = &[0, 1, 2];
const SKELETON: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
const ARCHER: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
];
const CASTER: &[u32] = &[0, 1, 2, 3, 4, 5];
const EYE_OF_CTHULHU: &[u32] = &[0, 1, 2, 3, 4, 5];
const KING_SLIME: &[u32] = &[0, 1, 2, 3, 4, 5];
const QUEEN_BEE: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

/// Verified layouts, one entry per NPC in the spec.
///
/// Sheets are a single column of frames, so frame `n` is row `n`. Which
/// frames belong to walking, idling or attacking is not confirmed by a
/// source; every frame of the sheet is cycled for now, and flying or
/// hovering types animate while idle too.
static LAYOUTS: &[(NpcType, SpriteInfo)] = &[
    (
        NpcType::Slime,
        SpriteInfo {
            texture_id: 1,
            frame_width: 32,
            frame_height: 26,
            frames_per_row: 1,
            walk: SLIME,
            idle: &[0],
        },
    ),
    (
        NpcType::DemonEye,
        SpriteInfo {
            texture_id: 2,
            frame_width: 38,
            frame_height: 24,
            frames_per_row: 1,
            walk: EYE,
            idle: EYE,
        },
    ),
    (
        NpcType::Zombie,
        SpriteInfo {
            texture_id: 3,
            frame_width: 38,
            frame_height: 48,
            frames_per_row: 1,
            walk: ZOMBIE,
            idle: &[0],
        },
    ),
    (
        NpcType::CaveBat,
        SpriteInfo {
            texture_id: 49,
            frame_width: 44,
            frame_height: 40,
            frames_per_row: 1,
            walk: BAT,
            idle: BAT,
        },
    ),
    (
        NpcType::Harpy,
        SpriteInfo {
            texture_id: 48,
            frame_width: 100,
            frame_height: 86,
            frames_per_row: 1,
            walk: HARPY,
            idle: HARPY,
        },
    ),
    (
        NpcType::Hornet,
        SpriteInfo {
            texture_id: 42,
            frame_width: 48,
            frame_height: 40,
            frames_per_row: 1,
            walk: HORNET,
            idle: HORNET,
        },
    ),
    (
        NpcType::Skeleton,
        SpriteInfo {
            texture_id: 21,
            frame_width: 40,
            frame_height: 56,
            frames_per_row: 1,
            walk: SKELETON,
            idle: &[0],
        },
    ),
    (
        NpcType::SkeletonArcher,
        SpriteInfo {
            texture_id: 110,
            frame_width: 60,
            frame_height: 60,
            frames_per_row: 1,
            walk: ARCHER,
            idle: &[0],
        },
    ),
    (
        NpcType::DarkCaster,
        SpriteInfo {
            texture_id: 32,
            frame_width: 40,
            frame_height: 56,
            frames_per_row: 1,
            walk: CASTER,
            idle: &[0],
        },
    ),
    (
        NpcType::EyeOfCthulhu,
        SpriteInfo {
            texture_id: 4,
            frame_width: 110,
            frame_height: 166,
            frames_per_row: 1,
            walk: EYE_OF_CTHULHU,
            idle: EYE_OF_CTHULHU,
        },
    ),
    (
        NpcType::KingSlime,
        SpriteInfo {
            texture_id: 50,
            frame_width: 174,
            frame_height: 120,
            frames_per_row: 1,
            walk: KING_SLIME,
            idle: KING_SLIME,
        },
    ),
    (
        NpcType::QueenBee,
        SpriteInfo {
            texture_id: 222,
            frame_width: 172,
            frame_height: 152,
            frames_per_row: 1,
            walk: QUEEN_BEE,
            idle: QUEEN_BEE,
        },
    ),
];

/// Verified sheet layout for `kind`, if the spec has one.
#[must_use]
pub fn sprite_info(kind: NpcType) -> Option<&'static SpriteInfo> {
    LAYOUTS
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, info)| info)
}

/// Frame picked from `frames` at `phase`.
#[must_use]
pub fn frame(frames: &[u32], phase: u32) -> u32 {
    if frames.is_empty() {
        return 0;
    }
    frames[phase as usize % frames.len()]
}

/// Source rectangle of `frame` inside the sheet.
#[must_use]
pub fn frame_rect(info: &SpriteInfo, frame: u32) -> Rect {
    let columns = info.frames_per_row.max(1);
    let row = frame / columns;
    let column = frame % columns;
    Rect::new(
        (column * info.frame_width) as f32,
        (row * info.frame_height) as f32,
        info.frame_width as f32,
        info.frame_height as f32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: SpriteInfo = SpriteInfo {
        texture_id: 1,
        frame_width: 24,
        frame_height: 18,
        frames_per_row: 4,
        walk: &[0, 1, 2, 1],
        idle: &[3],
    };

    #[test]
    fn layouts_are_well_formed() {
        let mut seen = Vec::new();
        for (kind, info) in LAYOUTS {
            assert!(!seen.contains(kind), "duplicate layout for {kind:?}");
            seen.push(*kind);
            assert!(info.texture_id > 0, "{kind:?}");
            assert!(info.frame_width > 0 && info.frame_height > 0, "{kind:?}");
            assert!(info.frames_per_row > 0, "{kind:?}");
            assert!(!info.walk.is_empty() && !info.idle.is_empty(), "{kind:?}");
            assert!(
                info.walk.iter().chain(info.idle).all(|frame| *frame < 64),
                "{kind:?}"
            );
        }
        // A layout exists for a type the renderer knows.
        assert!(sprite_info(NpcType::Skeleton).is_some());
        assert!(sprite_info(NpcType::Golem).is_none());
    }

    #[test]
    fn phases_cycle_through_the_frame_list() {
        assert_eq!(frame(INFO.walk, 0), 0);
        assert_eq!(frame(INFO.walk, 1), 1);
        assert_eq!(frame(INFO.walk, 4), 0);
        assert_eq!(frame(&[], 7), 0);
    }

    #[test]
    fn frames_map_onto_the_sheet_grid() {
        assert_eq!(frame_rect(&INFO, 0), Rect::new(0.0, 0.0, 24.0, 18.0));
        assert_eq!(frame_rect(&INFO, 3), Rect::new(72.0, 0.0, 24.0, 18.0));
        assert_eq!(frame_rect(&INFO, 5), Rect::new(24.0, 18.0, 24.0, 18.0));
    }
}
