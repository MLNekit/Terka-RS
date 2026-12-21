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
    /// Animation frames, in order from 0.
    pub frames: u32,
    /// Whether the animation also plays while standing still.
    pub animate_when_idle: bool,
}

impl SpriteInfo {
    const fn new(
        texture_id: u16,
        frame_width: u32,
        frame_height: u32,
        frames_per_row: u32,
        frames: u32,
        animate_when_idle: bool,
    ) -> Self {
        Self {
            texture_id,
            frame_width,
            frame_height,
            frames_per_row,
            frames,
            animate_when_idle,
        }
    }
}

/// Verified layouts, one entry per NPC in the spec.
///
/// Sheets are mostly a single column of frames; frame `n` then sits at row
/// `n`. Which frame means walking, idling or attacking is not confirmed by a
/// source, so the whole sequence cycles.
static LAYOUTS: &[(NpcType, SpriteInfo)] = &[
    (NpcType::Slime, SpriteInfo::new(1, 32, 26, 1, 2, true)),
    (NpcType::DemonEye, SpriteInfo::new(2, 38, 24, 1, 2, true)),
    (NpcType::Zombie, SpriteInfo::new(3, 38, 48, 1, 3, false)),
    // Five frames exist; the game cycles 0-3 and never shows frame 4.
    (NpcType::CaveBat, SpriteInfo::new(49, 44, 32, 1, 4, true)),
    (NpcType::Harpy, SpriteInfo::new(48, 100, 86, 1, 6, true)),
    (NpcType::Hornet, SpriteInfo::new(42, 48, 40, 1, 3, true)),
    (NpcType::Skeleton, SpriteInfo::new(21, 40, 56, 1, 15, false)),
    (NpcType::SkeletonArcher, SpriteInfo::new(110, 60, 60, 1, 20, false)),
    (NpcType::DarkCaster, SpriteInfo::new(32, 40, 56, 1, 6, false)),
    (NpcType::EyeOfCthulhu, SpriteInfo::new(4, 110, 166, 1, 6, true)),
    (NpcType::KingSlime, SpriteInfo::new(50, 174, 120, 1, 6, true)),
    (NpcType::QueenBee, SpriteInfo::new(222, 172, 152, 1, 12, true)),
    (NpcType::Skeletron, SpriteInfo::new(35, 114, 132, 1, 2, true)),
    (NpcType::EaterOfWorlds, SpriteInfo::new(13, 46, 90, 1, 1, false)),
    (NpcType::EaterOfWorldsSegment, SpriteInfo::new(14, 46, 90, 1, 1, false)),
    (NpcType::BrainOfCthulhu, SpriteInfo::new(266, 200, 182, 1, 8, true)),
    (NpcType::Creeper, SpriteInfo::new(267, 34, 34, 1, 1, false)),
    (NpcType::Vulture, SpriteInfo::new(61, 78, 60, 1, 6, true)),
    (NpcType::WallOfFlesh, SpriteInfo::new(113, 142, 106, 1, 2, true)),
    (NpcType::DukeFishron, SpriteInfo::new(370, 202, 162, 1, 8, true)),
    // Two columns; the right one is only half filled. Frame order across
    // columns is unconfirmed, row-major for now.
    (NpcType::QueenSlime, SpriteInfo::new(657, 180, 122, 2, 24, true)),
    (NpcType::TheDestroyer, SpriteInfo::new(134, 50, 102, 1, 1, false)),
    (NpcType::Plantera, SpriteInfo::new(262, 116, 154, 1, 8, true)),
    (NpcType::Golem, SpriteInfo::new(245, 186, 174, 1, 7, true)),
    (NpcType::MoonLord, SpriteInfo::new(398, 60, 82, 1, 5, true)),
    (NpcType::EmpressOfLight, SpriteInfo::new(636, 166, 176, 1, 2, true)),
    (NpcType::SkeletronPrime, SpriteInfo::new(127, 140, 156, 1, 6, true)),
    (NpcType::Retinazer, SpriteInfo::new(125, 110, 200, 1, 6, true)),
    (NpcType::Spazmatism, SpriteInfo::new(126, 110, 200, 1, 6, true)),
    (NpcType::LunaticCultist, SpriteInfo::new(439, 46, 64, 1, 16, true)),
    (NpcType::Deerclops, SpriteInfo::new(668, 218, 240, 5, 25, true)),
    (NpcType::MartianSaucer, SpriteInfo::new(392, 210, 96, 1, 4, true)),
    (NpcType::PrimeArm, SpriteInfo::new(128, 38, 76, 1, 1, false)),
    (NpcType::Goblin, SpriteInfo::new(26, 40, 56, 1, 16, false)),
    (NpcType::BloodZombie, SpriteInfo::new(489, 40, 46, 1, 9, false)),
    (NpcType::Drippler, SpriteInfo::new(490, 34, 44, 1, 8, true)),
    (NpcType::Mothron, SpriteInfo::new(477, 156, 120, 1, 6, true)),
    (NpcType::Vampire, SpriteInfo::new(159, 40, 56, 1, 15, false)),
    (NpcType::Pumpking, SpriteInfo::new(327, 102, 114, 1, 12, true)),
    (NpcType::Scarecrow, SpriteInfo::new(305, 44, 70, 1, 6, false)),
    (NpcType::Hellhound, SpriteInfo::new(329, 68, 44, 1, 10, true)),
    (NpcType::Poltergeist, SpriteInfo::new(330, 72, 82, 1, 8, true)),
    (NpcType::ZombieElf, SpriteInfo::new(338, 46, 48, 1, 15, false)),
    (NpcType::IceQueen, SpriteInfo::new(345, 250, 210, 1, 6, true)),
    (NpcType::GingerbreadMan, SpriteInfo::new(342, 36, 48, 1, 3, false)),
    (NpcType::PirateDeckhand, SpriteInfo::new(212, 40, 56, 1, 16, false)),
    (NpcType::PirateCorsair, SpriteInfo::new(213, 60, 56, 1, 16, false)),
    (NpcType::FlyingDutchman, SpriteInfo::new(491, 590, 534, 1, 1, false)),
    (NpcType::MartianDrone, SpriteInfo::new(388, 66, 36, 1, 2, true)),
    (NpcType::Everscream, SpriteInfo::new(344, 240, 190, 1, 10, true)),
    (NpcType::IceSlime, SpriteInfo::new(147, 32, 26, 1, 2, true)),
    (NpcType::Frankenstein, SpriteInfo::new(162, 40, 56, 1, 15, false)),
    (NpcType::SwampThing, SpriteInfo::new(166, 40, 50, 1, 13, false)),
];

/// Verified sheet layout for `kind`, if the spec has one.
#[must_use]
pub fn sprite_info(kind: NpcType) -> Option<&'static SpriteInfo> {
    LAYOUTS
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, info)| info)
}

/// Frame picked for animation `phase`.
#[must_use]
pub fn frame(info: &SpriteInfo, phase: u32) -> u32 {
    if info.frames == 0 {
        return 0;
    }
    phase % info.frames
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

    const INFO: SpriteInfo = SpriteInfo::new(1, 24, 18, 4, 4, false);

    #[test]
    fn layouts_are_well_formed() {
        let mut seen = Vec::new();
        for (kind, info) in LAYOUTS {
            assert!(!seen.contains(kind), "duplicate layout for {kind:?}");
            seen.push(*kind);
            assert!(info.texture_id > 0, "{kind:?}");
            assert!(info.frame_width > 0 && info.frame_height > 0, "{kind:?}");
            assert!(info.frames_per_row > 0, "{kind:?}");
            assert!(info.frames > 0, "{kind:?}");
        }
        assert!(sprite_info(NpcType::Skeleton).is_some());
    }

    #[test]
    fn phases_cycle_through_the_frames() {
        assert_eq!(frame(&INFO, 0), 0);
        assert_eq!(frame(&INFO, 3), 3);
        assert_eq!(frame(&INFO, 4), 0);
    }

    #[test]
    fn frames_map_onto_the_sheet_grid() {
        assert_eq!(frame_rect(&INFO, 0), Rect::new(0.0, 0.0, 24.0, 18.0));
        assert_eq!(frame_rect(&INFO, 3), Rect::new(72.0, 0.0, 24.0, 18.0));
        assert_eq!(frame_rect(&INFO, 5), Rect::new(24.0, 18.0, 24.0, 18.0));
    }
}
