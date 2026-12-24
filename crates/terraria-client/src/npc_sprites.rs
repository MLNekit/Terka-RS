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
    (
        NpcType::SkeletonArcher,
        SpriteInfo::new(110, 60, 60, 1, 20, false),
    ),
    (
        NpcType::DarkCaster,
        SpriteInfo::new(32, 40, 56, 1, 6, false),
    ),
    (
        NpcType::EyeOfCthulhu,
        SpriteInfo::new(4, 110, 166, 1, 6, true),
    ),
    (
        NpcType::KingSlime,
        SpriteInfo::new(50, 174, 120, 1, 6, true),
    ),
    (
        NpcType::QueenBee,
        SpriteInfo::new(222, 172, 152, 1, 12, true),
    ),
    (
        NpcType::Skeletron,
        SpriteInfo::new(35, 114, 132, 1, 2, true),
    ),
    (
        NpcType::EaterOfWorlds,
        SpriteInfo::new(13, 46, 90, 1, 1, false),
    ),
    (
        NpcType::EaterOfWorldsSegment,
        SpriteInfo::new(14, 46, 90, 1, 1, false),
    ),
    (
        NpcType::BrainOfCthulhu,
        SpriteInfo::new(266, 200, 182, 1, 8, true),
    ),
    (NpcType::Creeper, SpriteInfo::new(267, 34, 34, 1, 1, false)),
    (NpcType::Vulture, SpriteInfo::new(61, 78, 60, 1, 6, true)),
    (
        NpcType::WallOfFlesh,
        SpriteInfo::new(113, 142, 106, 1, 2, true),
    ),
    (
        NpcType::DukeFishron,
        SpriteInfo::new(370, 202, 162, 1, 8, true),
    ),
    // Two columns; the right one is only half filled. Frame order across
    // columns is unconfirmed, row-major for now.
    (
        NpcType::QueenSlime,
        SpriteInfo::new(657, 180, 122, 2, 24, true),
    ),
    (
        NpcType::TheDestroyer,
        SpriteInfo::new(134, 50, 102, 1, 1, false),
    ),
    (
        NpcType::Plantera,
        SpriteInfo::new(262, 116, 154, 1, 8, true),
    ),
    (NpcType::Golem, SpriteInfo::new(245, 186, 174, 1, 7, true)),
    (NpcType::MoonLord, SpriteInfo::new(398, 60, 82, 1, 5, true)),
    (
        NpcType::EmpressOfLight,
        SpriteInfo::new(636, 166, 176, 1, 2, true),
    ),
    (
        NpcType::SkeletronPrime,
        SpriteInfo::new(127, 140, 156, 1, 6, true),
    ),
    (
        NpcType::Retinazer,
        SpriteInfo::new(125, 110, 200, 1, 6, true),
    ),
    (
        NpcType::Spazmatism,
        SpriteInfo::new(126, 110, 200, 1, 6, true),
    ),
    (
        NpcType::LunaticCultist,
        SpriteInfo::new(439, 46, 64, 1, 16, true),
    ),
    (
        NpcType::Deerclops,
        SpriteInfo::new(668, 218, 240, 5, 25, true),
    ),
    (
        NpcType::MartianSaucer,
        SpriteInfo::new(392, 210, 96, 1, 4, true),
    ),
    (NpcType::PrimeArm, SpriteInfo::new(128, 38, 76, 1, 1, false)),
    (NpcType::Goblin, SpriteInfo::new(26, 40, 56, 1, 16, false)),
    (
        NpcType::BloodZombie,
        SpriteInfo::new(489, 40, 46, 1, 9, false),
    ),
    (NpcType::Drippler, SpriteInfo::new(490, 34, 44, 1, 8, true)),
    (NpcType::Mothron, SpriteInfo::new(477, 156, 120, 1, 6, true)),
    (NpcType::Vampire, SpriteInfo::new(159, 40, 56, 1, 15, false)),
    (
        NpcType::Pumpking,
        SpriteInfo::new(327, 102, 114, 1, 12, true),
    ),
    (
        NpcType::Scarecrow,
        SpriteInfo::new(305, 44, 70, 1, 6, false),
    ),
    (
        NpcType::Hellhound,
        SpriteInfo::new(329, 68, 44, 1, 10, true),
    ),
    (
        NpcType::Poltergeist,
        SpriteInfo::new(330, 72, 82, 1, 8, true),
    ),
    (
        NpcType::ZombieElf,
        SpriteInfo::new(338, 46, 48, 1, 15, false),
    ),
    (
        NpcType::IceQueen,
        SpriteInfo::new(345, 250, 210, 1, 6, true),
    ),
    (
        NpcType::GingerbreadMan,
        SpriteInfo::new(342, 36, 48, 1, 3, false),
    ),
    (
        NpcType::PirateDeckhand,
        SpriteInfo::new(212, 40, 56, 1, 16, false),
    ),
    (
        NpcType::PirateCorsair,
        SpriteInfo::new(213, 60, 56, 1, 16, false),
    ),
    (
        NpcType::FlyingDutchman,
        SpriteInfo::new(491, 590, 534, 1, 1, false),
    ),
    (
        NpcType::MartianDrone,
        SpriteInfo::new(388, 66, 36, 1, 2, true),
    ),
    (
        NpcType::Everscream,
        SpriteInfo::new(344, 240, 190, 1, 10, true),
    ),
    (NpcType::IceSlime, SpriteInfo::new(147, 32, 26, 1, 2, true)),
    (
        NpcType::Frankenstein,
        SpriteInfo::new(162, 40, 56, 1, 15, false),
    ),
    (
        NpcType::SwampThing,
        SpriteInfo::new(166, 40, 50, 1, 13, false),
    ),
    (NpcType::Wraith, SpriteInfo::new(82, 26, 50, 1, 4, true)),
    (
        NpcType::GiantWormHead,
        SpriteInfo::new(10, 18, 30, 1, 1, false),
    ),
    (
        NpcType::GiantWormBody,
        SpriteInfo::new(11, 18, 30, 1, 1, false),
    ),
    (
        NpcType::GiantWormTail,
        SpriteInfo::new(12, 18, 30, 1, 1, false),
    ),
    (
        NpcType::FaceMonster,
        SpriteInfo::new(181, 34, 66, 1, 16, false),
    ),
    // Frame 0 at rest; frames 2-4 cycle while climbing. Frame 1 is unused.
    (NpcType::Antlion, SpriteInfo::new(69, 36, 40, 1, 5, false)),
    (
        NpcType::WallCreeper,
        SpriteInfo::new(164, 70, 30, 1, 5, true),
    ),
    (
        NpcType::BloodCrawler,
        SpriteInfo::new(239, 72, 34, 1, 5, true),
    ),
    (NpcType::ManEater, SpriteInfo::new(43, 52, 36, 1, 3, false)),
    (
        NpcType::DevourerHead,
        SpriteInfo::new(7, 30, 48, 1, 1, false),
    ),
    (
        NpcType::DevourerBody,
        SpriteInfo::new(8, 30, 48, 1, 1, false),
    ),
    (
        NpcType::DevourerTail,
        SpriteInfo::new(9, 30, 48, 1, 1, false),
    ),
    (
        NpcType::EaterOfSouls,
        SpriteInfo::new(6, 42, 80, 1, 2, true),
    ),
    (
        NpcType::WorldFeederHead,
        SpriteInfo::new(98, 34, 48, 1, 1, false),
    ),
    (
        NpcType::WorldFeederBody,
        SpriteInfo::new(99, 34, 48, 1, 1, false),
    ),
    (
        NpcType::WorldFeederTail,
        SpriteInfo::new(100, 34, 48, 1, 1, false),
    ),
    (NpcType::Corruptor, SpriteInfo::new(94, 64, 94, 1, 3, true)),
    (
        NpcType::MotherSlime,
        SpriteInfo::new(16, 44, 34, 1, 2, true),
    ),
    // No standalone Baby Slime asset exists; the small slime sheet is reused.
    (NpcType::BabySlime, SpriteInfo::new(1, 32, 26, 1, 2, true)),
    (NpcType::Piranha, SpriteInfo::new(58, 38, 28, 1, 6, true)),
    (
        NpcType::BoneSerpentHead,
        SpriteInfo::new(39, 42, 90, 1, 1, false),
    ),
    (
        NpcType::BoneSerpentBody,
        SpriteInfo::new(40, 42, 90, 1, 1, false),
    ),
    (
        NpcType::BoneSerpentTail,
        SpriteInfo::new(41, 42, 90, 1, 1, false),
    ),
    (NpcType::Crimera, SpriteInfo::new(173, 42, 80, 1, 2, true)),
    // The Lost Girl sheet is seven identical static frames.
    (NpcType::LostGirl, SpriteInfo::new(195, 20, 46, 1, 1, false)),
    (NpcType::Nymph, SpriteInfo::new(196, 38, 56, 1, 12, true)),
    (
        NpcType::GiantTortoise,
        SpriteInfo::new(153, 72, 48, 1, 8, true),
    ),
    (
        NpcType::IceTortoise,
        SpriteInfo::new(154, 72, 48, 1, 8, true),
    ),
    (NpcType::Mimic, SpriteInfo::new(85, 32, 46, 1, 18, false)),
    (
        NpcType::BlueJellyfish,
        SpriteInfo::new(63, 56, 46, 1, 7, true),
    ),
    (
        NpcType::GreenJellyfish,
        SpriteInfo::new(103, 56, 46, 1, 7, true),
    ),
    (NpcType::FireImp, SpriteInfo::new(24, 54, 56, 1, 10, true)),
    (NpcType::Shark, SpriteInfo::new(65, 120, 48, 1, 4, true)),
    (NpcType::GiantBat, SpriteInfo::new(93, 44, 32, 1, 4, true)),
    (
        NpcType::GiantFlyingFox,
        SpriteInfo::new(152, 80, 46, 1, 4, true),
    ),
    (NpcType::LavaSlime, SpriteInfo::new(59, 32, 26, 1, 2, true)),
    (NpcType::Medusa, SpriteInfo::new(480, 46, 62, 1, 25, true)),
    (
        NpcType::WyvernHead,
        SpriteInfo::new(87, 76, 156, 1, 1, false),
    ),
    (
        NpcType::WyvernBody,
        SpriteInfo::new(89, 76, 156, 1, 1, false),
    ),
    (
        NpcType::WyvernTail,
        SpriteInfo::new(92, 76, 156, 1, 1, false),
    ),
    (NpcType::Bunny, SpriteInfo::new(46, 48, 40, 1, 7, true)),
    (
        NpcType::GoblinSorcerer,
        SpriteInfo::new(29, 40, 56, 1, 3, true),
    ),
    (NpcType::Clown, SpriteInfo::new(109, 84, 126, 1, 12, true)),
    (
        NpcType::Necromancer,
        SpriteInfo::new(283, 40, 56, 1, 3, false),
    ),
    (NpcType::Hoplite, SpriteInfo::new(481, 40, 66, 1, 19, false)),
    (
        NpcType::GraniteElemental,
        SpriteInfo::new(483, 60, 60, 1, 22, false),
    ),
    (
        NpcType::CursedSkull,
        SpriteInfo::new(34, 28, 30, 1, 3, false),
    ),
    (
        NpcType::IceElemental,
        SpriteInfo::new(169, 22, 54, 1, 4, false),
    ),
    (
        NpcType::PigronCorruption,
        SpriteInfo::new(170, 90, 66, 1, 14, false),
    ),
    (
        NpcType::PigronHallow,
        SpriteInfo::new(171, 90, 66, 1, 14, false),
    ),
    (
        NpcType::PigronCrimson,
        SpriteInfo::new(180, 90, 66, 1, 14, false),
    ),
    (NpcType::Paladin, SpriteInfo::new(290, 66, 68, 1, 12, false)),
    (NpcType::BoneLee, SpriteInfo::new(287, 44, 56, 1, 16, false)),
    (
        NpcType::GiantShelly,
        SpriteInfo::new(496, 40, 30, 1, 12, false),
    ),
    (
        NpcType::GiantShellyOrange,
        SpriteInfo::new(497, 40, 30, 1, 12, false),
    ),
    (
        NpcType::DiabolistRed,
        SpriteInfo::new(285, 42, 56, 1, 3, false),
    ),
    (
        NpcType::DiabolistWhite,
        SpriteInfo::new(286, 40, 56, 1, 3, false),
    ),
    (
        NpcType::AngryBones,
        SpriteInfo::new(31, 40, 56, 1, 15, false),
    ),
    (
        NpcType::BigAngryBones,
        SpriteInfo::new(294, 40, 56, 1, 16, false),
    ),
    (
        NpcType::BigMuscleBones,
        SpriteInfo::new(295, 40, 56, 1, 15, false),
    ),
    (
        NpcType::BigHelmetBones,
        SpriteInfo::new(296, 40, 56, 1, 15, false),
    ),
    (
        NpcType::DesertSpirit,
        SpriteInfo::new(533, 44, 64, 1, 16, false),
    ),
    (
        NpcType::LamiaLight,
        SpriteInfo::new(528, 50, 62, 1, 9, false),
    ),
    (
        NpcType::LamiaDark,
        SpriteInfo::new(529, 50, 62, 1, 9, false),
    ),
    (NpcType::Ghoul, SpriteInfo::new(524, 36, 52, 1, 8, false)),
    (
        NpcType::VileGhoul,
        SpriteInfo::new(525, 36, 52, 1, 8, false),
    ),
    (
        NpcType::TaintedGhoul,
        SpriteInfo::new(526, 36, 52, 1, 8, false),
    ),
    (
        NpcType::DreamerGhoul,
        SpriteInfo::new(527, 36, 52, 1, 8, false),
    ),
    (
        NpcType::MeteorHead,
        SpriteInfo::new(23, 26, 28, 1, 2, false),
    ),
    (NpcType::Mummy, SpriteInfo::new(78, 40, 56, 1, 16, false)),
    (
        NpcType::DarkMummy,
        SpriteInfo::new(79, 40, 56, 1, 16, false),
    ),
    (
        NpcType::LightMummy,
        SpriteInfo::new(80, 40, 56, 1, 16, false),
    ),
    (
        NpcType::BloodMummy,
        SpriteInfo::new(630, 40, 56, 1, 16, false),
    ),
    (
        NpcType::IceGolem,
        SpriteInfo::new(243, 78, 128, 1, 15, false),
    ),
    (NpcType::Crawdad, SpriteInfo::new(494, 62, 32, 1, 8, false)),
    (
        NpcType::CrawdadBlue,
        SpriteInfo::new(495, 54, 32, 1, 8, false),
    ),
    (
        NpcType::SandPoacher,
        SpriteInfo::new(530, 64, 46, 1, 5, false),
    ),
    (
        NpcType::SandElemental,
        SpriteInfo::new(541, 78, 122, 1, 13, false),
    ),
    (
        NpcType::RaggedCaster,
        SpriteInfo::new(281, 40, 56, 1, 3, false),
    ),
    (
        NpcType::RaggedCasterOpenCoat,
        SpriteInfo::new(282, 40, 56, 1, 3, false),
    ),
    (
        NpcType::SkeletonCommando,
        SpriteInfo::new(293, 60, 60, 1, 20, false),
    ),
    (
        NpcType::SkeletonSniper,
        SpriteInfo::new(291, 68, 63, 1, 20, false),
    ),
    (
        NpcType::TacticalSkeleton,
        SpriteInfo::new(292, 60, 60, 1, 21, false),
    ),
    (
        NpcType::AntlionCharger,
        SpriteInfo::new(580, 66, 32, 1, 6, false),
    ),
    (
        NpcType::GiantAntlionCharger,
        SpriteInfo::new(508, 84, 40, 1, 6, false),
    ),
    (
        NpcType::Salamander,
        SpriteInfo::new(498, 40, 54, 1, 11, false),
    ),
    (
        NpcType::GiantCursedSkull,
        SpriteInfo::new(289, 52, 64, 1, 6, false),
    ),
    (NpcType::Basilisk, SpriteInfo::new(532, 80, 40, 1, 8, false)),
    (
        NpcType::DuneSplicerHead,
        SpriteInfo::new(510, 50, 24, 1, 2, false),
    ),
    (
        NpcType::DuneSplicerBody,
        SpriteInfo::new(511, 50, 24, 1, 2, false),
    ),
    (
        NpcType::DuneSplicerTail,
        SpriteInfo::new(512, 50, 24, 1, 2, false),
    ),
    (
        NpcType::AntlionSwarmer,
        SpriteInfo::new(581, 100, 42, 1, 9, false),
    ),
    (
        NpcType::GiantAntlionSwarmer,
        SpriteInfo::new(509, 138, 58, 1, 9, false),
    ),
    (
        NpcType::TombCrawlerHead,
        SpriteInfo::new(513, 26, 32, 1, 1, false),
    ),
    (
        NpcType::TombCrawlerBody,
        SpriteInfo::new(514, 26, 32, 1, 1, false),
    ),
    (
        NpcType::TombCrawlerTail,
        SpriteInfo::new(515, 26, 32, 1, 1, false),
    ),
    (NpcType::Derpling, SpriteInfo::new(177, 76, 76, 1, 3, false)),
    (NpcType::Herpling, SpriteInfo::new(174, 70, 46, 1, 5, false)),
    (NpcType::Moth, SpriteInfo::new(205, 80, 66, 1, 3, false)),
    (NpcType::Bee, SpriteInfo::new(210, 16, 18, 1, 4, false)),
    (NpcType::SmallBee, SpriteInfo::new(211, 10, 12, 1, 4, false)),
    (
        NpcType::BlackRecluse,
        SpriteInfo::new(163, 88, 30, 1, 8, false),
    ),
    (
        NpcType::JungleCreeper,
        SpriteInfo::new(236, 84, 28, 1, 5, false),
    ),
    (
        NpcType::MossHornet,
        SpriteInfo::new(176, 48, 47, 1, 2, false),
    ),
    (
        NpcType::AngryTrapper,
        SpriteInfo::new(175, 56, 47, 1, 3, false),
    ),
    (NpcType::Arapaima, SpriteInfo::new(157, 84, 28, 1, 6, false)),
    (NpcType::Goldfish, SpriteInfo::new(55, 38, 28, 1, 6, false)),
    (
        NpcType::CorruptGoldfish,
        SpriteInfo::new(57, 38, 28, 1, 6, false),
    ),
    (
        NpcType::ViciousGoldfish,
        SpriteInfo::new(465, 38, 28, 1, 6, false),
    ),
    (
        NpcType::RuneWizard,
        SpriteInfo::new(172, 40, 70, 1, 3, false),
    ),
    (NpcType::Tim, SpriteInfo::new(45, 40, 70, 1, 3, false)),
    (
        NpcType::Pufferfish,
        SpriteInfo::new(688, 46, 42, 1, 6, false),
    ),
    (
        NpcType::AnglerFish,
        SpriteInfo::new(102, 48, 28, 1, 6, false),
    ),
    (
        NpcType::PinkJellyfish,
        SpriteInfo::new(64, 56, 46, 1, 7, false),
    ),
    (
        NpcType::FungoFish,
        SpriteInfo::new(256, 34, 43, 1, 4, false),
    ),
    (
        NpcType::BloodJelly,
        SpriteInfo::new(242, 50, 56, 1, 7, false),
    ),
    (NpcType::Orca, SpriteInfo::new(692, 136, 62, 1, 16, false)),
    (NpcType::Demon, SpriteInfo::new(62, 86, 62, 1, 5, false)),
    (
        NpcType::VoodooDemon,
        SpriteInfo::new(66, 86, 88, 1, 5, false),
    ),
    (
        NpcType::RedDevil,
        SpriteInfo::new(156, 104, 100, 1, 5, false),
    ),
    (NpcType::Hellbat, SpriteInfo::new(60, 44, 32, 1, 5, false)),
    (NpcType::LavaBat, SpriteInfo::new(151, 52, 48, 1, 4, false)),
    (NpcType::IceBat, SpriteInfo::new(150, 52, 48, 1, 4, false)),
    (NpcType::JungleBat, SpriteInfo::new(51, 44, 32, 1, 5, false)),
    (NpcType::SporeBat, SpriteInfo::new(634, 44, 32, 1, 5, false)),
    (
        NpcType::UndeadMiner,
        SpriteInfo::new(44, 40, 56, 1, 15, false),
    ),
    (
        NpcType::Werewolf,
        SpriteInfo::new(104, 40, 56, 1, 16, false),
    ),
    (
        NpcType::PossessedArmor,
        SpriteInfo::new(140, 40, 56, 1, 15, false),
    ),
    (
        NpcType::ArmoredSkeleton,
        SpriteInfo::new(77, 40, 56, 1, 15, false),
    ),
    (
        NpcType::WanderingEye,
        SpriteInfo::new(133, 56, 44, 1, 4, false),
    ),
    (
        NpcType::BloodSquid,
        SpriteInfo::new(619, 48, 74, 1, 6, false),
    ),
    (
        NpcType::BloodFeeder,
        SpriteInfo::new(241, 36, 30, 1, 6, false),
    ),
    (
        NpcType::Nailhead,
        SpriteInfo::new(463, 32, 50, 1, 16, false),
    ),
    (NpcType::Psycho, SpriteInfo::new(466, 64, 46, 1, 18, false)),
    (NpcType::Reaper, SpriteInfo::new(253, 34, 78, 1, 3, false)),
    (NpcType::Butcher, SpriteInfo::new(460, 48, 52, 1, 16, false)),
    (
        NpcType::DeadlySphere,
        SpriteInfo::new(467, 46, 46, 1, 13, false),
    ),
    (
        NpcType::DrManFly,
        SpriteInfo::new(468, 40, 52, 1, 20, false),
    ),
    (
        NpcType::Possessed,
        SpriteInfo::new(469, 52, 60, 1, 12, false),
    ),
    (NpcType::Eyezor, SpriteInfo::new(251, 34, 48, 1, 3, false)),
    (NpcType::Fritz, SpriteInfo::new(462, 34, 38, 1, 9, false)),
    (
        NpcType::CreatureFromTheDeep,
        SpriteInfo::new(461, 46, 50, 1, 21, false),
    ),
    (
        NpcType::BlueArmoredBones,
        SpriteInfo::new(273, 40, 56, 1, 15, false),
    ),
    (
        NpcType::MaceBlueArmoredBones,
        SpriteInfo::new(274, 40, 58, 1, 15, false),
    ),
    (
        NpcType::SwordBlueArmoredBones,
        SpriteInfo::new(276, 50, 56, 1, 15, false),
    ),
    (
        NpcType::NoPantsBlueArmoredBones,
        SpriteInfo::new(275, 46, 62, 1, 16, false),
    ),
    (
        NpcType::DungeonSpirit,
        SpriteInfo::new(288, 28, 34, 1, 3, false),
    ),
    (
        NpcType::RustyArmoredBonesAxe,
        SpriteInfo::new(269, 46, 56, 1, 15, false),
    ),
    (
        NpcType::RustyArmoredBonesFlail,
        SpriteInfo::new(270, 46, 56, 1, 15, false),
    ),
    (
        NpcType::RustyArmoredBonesSword,
        SpriteInfo::new(271, 40, 58, 1, 15, false),
    ),
    (
        NpcType::RustyArmoredBonesNoArmor,
        SpriteInfo::new(272, 46, 58, 1, 15, false),
    ),
    (
        NpcType::HellArmoredBones,
        SpriteInfo::new(277, 50, 56, 1, 15, false),
    ),
    (
        NpcType::HellArmoredBonesSpikeShield,
        SpriteInfo::new(278, 46, 58, 1, 15, false),
    ),
    (
        NpcType::HellArmoredBonesMace,
        SpriteInfo::new(279, 52, 58, 1, 15, false),
    ),
    (
        NpcType::HellArmoredBonesSword,
        SpriteInfo::new(280, 44, 58, 1, 15, false),
    ),
    (
        NpcType::AngryNimbus,
        SpriteInfo::new(250, 48, 42, 1, 4, false),
    ),
    (
        NpcType::IchorSticker,
        SpriteInfo::new(268, 72, 86, 1, 4, false),
    ),
    (
        NpcType::FloatyGross,
        SpriteInfo::new(182, 34, 88, 1, 5, false),
    ),
    (
        NpcType::FungiBulb,
        SpriteInfo::new(259, 28, 32, 1, 4, false),
    ),
    (
        NpcType::CorruptSlime,
        SpriteInfo::new(81, 44, 34, 1, 2, false),
    ),
    // The original draws the Slimeling with the parent sheet at scale 0.6.
    (NpcType::Slimeling, SpriteInfo::new(81, 44, 34, 1, 2, false)),
    (
        NpcType::Crimslime,
        SpriteInfo::new(183, 44, 34, 1, 2, false),
    ),
    (
        NpcType::ToxicSludge,
        SpriteInfo::new(141, 60, 36, 1, 3, false),
    ),
    // Sheet 48×120; the 2×4 grid is inferred by analogy, not published.
    (
        NpcType::UmbrellaSlime,
        SpriteInfo::new(225, 24, 30, 2, 8, false),
    ),
    (
        NpcType::GoblinArcher,
        SpriteInfo::new(111, 56, 56, 1, 21, false),
    ),
    (
        NpcType::SnowmanGangsta,
        SpriteInfo::new(143, 32, 58, 2, 8, false),
    ),
    (
        NpcType::MisterStabby,
        SpriteInfo::new(144, 70, 58, 1, 5, false),
    ),
    (
        NpcType::SnowBalla,
        SpriteInfo::new(145, 28, 58, 2, 14, false),
    ),
    (
        NpcType::MartianOfficer,
        SpriteInfo::new(383, 32, 46, 1, 9, false),
    ),
    (
        NpcType::Gigazapper,
        SpriteInfo::new(389, 42, 46, 1, 9, false),
    ),
    (
        NpcType::MartianWalker,
        SpriteInfo::new(520, 100, 114, 1, 8, false),
    ),
    (NpcType::Scutlix, SpriteInfo::new(391, 90, 81, 1, 4, false)),
    (
        NpcType::ScutlixGunner,
        SpriteInfo::new(390, 32, 52, 1, 5, false),
    ),
    (
        NpcType::TeslaTurret,
        SpriteInfo::new(387, 32, 52, 1, 2, false),
    ),
    (
        NpcType::GrayGrunt,
        SpriteInfo::new(385, 28, 44, 1, 9, false),
    ),
    (
        NpcType::MartianEngineer,
        SpriteInfo::new(386, 32, 46, 1, 11, false),
    ),
    (
        NpcType::MartianProbe,
        SpriteInfo::new(399, 42, 80, 1, 8, false),
    ),
    (
        NpcType::RayGunner,
        SpriteInfo::new(382, 40, 46, 1, 9, false),
    ),
    (
        NpcType::BrainScrambler,
        SpriteInfo::new(381, 40, 48, 1, 9, false),
    ),
    // Sheet 40×1334: 23 frames of 40×58 is arithmetic, not published.
    (NpcType::Angler, SpriteInfo::new(369, 40, 58, 1, 23, false)),
    (
        NpcType::GoblinThief,
        SpriteInfo::new(27, 40, 56, 1, 16, false),
    ),
    (
        NpcType::GoblinScout,
        SpriteInfo::new(73, 40, 56, 1, 16, false),
    ),
    (
        NpcType::GoblinWarrior,
        SpriteInfo::new(28, 40, 56, 1, 16, false),
    ),
    (
        NpcType::PiratesCurse,
        SpriteInfo::new(662, 50, 58, 1, 4, false),
    ),
    (
        NpcType::PirateCrossbower,
        SpriteInfo::new(215, 60, 60, 1, 20, false),
    ),
    (
        NpcType::PirateDeadeye,
        SpriteInfo::new(214, 60, 60, 1, 20, false),
    ),
    (
        NpcType::SpikedIceSlime,
        SpriteInfo::new(184, 48, 32, 1, 2, false),
    ),
    (NpcType::Wolf, SpriteInfo::new(155, 90, 52, 1, 13, false)),
    (
        NpcType::SnowFlinx,
        SpriteInfo::new(185, 34, 36, 1, 12, false),
    ),
    (NpcType::IceMimic, SpriteInfo::new(629, 32, 46, 1, 6, false)),
    (NpcType::Pixie, SpriteInfo::new(75, 54, 34, 1, 4, false)),
    (
        NpcType::ChaosElemental,
        SpriteInfo::new(120, 38, 48, 1, 15, false),
    ),
    (NpcType::Unicorn, SpriteInfo::new(86, 126, 82, 1, 16, false)),
    (
        NpcType::RainbowSlime,
        SpriteInfo::new(244, 74, 52, 1, 4, false),
    ),
    (NpcType::Ghost, SpriteInfo::new(316, 40, 56, 1, 4, false)),
    (NpcType::Raven, SpriteInfo::new(301, 44, 54, 1, 5, false)),
    (
        NpcType::HoppinJack,
        SpriteInfo::new(304, 48, 40, 1, 2, false),
    ),
    (
        NpcType::MaggotZombie,
        SpriteInfo::new(632, 36, 50, 1, 16, false),
    ),
    (NpcType::Merchant, SpriteInfo::new(17, 40, 56, 1, 25, false)),
    (NpcType::Nurse, SpriteInfo::new(18, 40, 56, 1, 23, false)),
    (
        NpcType::Demolitionist,
        SpriteInfo::new(38, 52, 56, 1, 25, false),
    ),
    (NpcType::Guide, SpriteInfo::new(22, 40, 56, 1, 26, false)),
    (
        NpcType::ArmsDealer,
        SpriteInfo::new(19, 40, 56, 1, 25, false),
    ),
    (NpcType::Dryad, SpriteInfo::new(20, 40, 56, 1, 21, false)),
    // Sheet 40×1472: alpha rows confirm 23 frames of 40×64.
    (NpcType::Wizard, SpriteInfo::new(108, 40, 64, 1, 23, false)),
    // Sheet 40×1334: alpha rows confirm 23 frames of 40×58.
    (
        NpcType::Mechanic,
        SpriteInfo::new(124, 40, 58, 1, 23, false),
    ),
    (
        NpcType::Steampunker,
        SpriteInfo::new(178, 40, 58, 1, 23, false),
    ),
    (
        NpcType::PartyGirl,
        SpriteInfo::new(208, 40, 56, 1, 23, false),
    ),
    (
        NpcType::Tavernkeep,
        SpriteInfo::new(550, 46, 54, 1, 25, false),
    ),
    // Sheet 50×1456: alpha rows confirm 26 frames of 50×56.
    (
        NpcType::WitchDoctor,
        SpriteInfo::new(228, 50, 56, 1, 26, false),
    ),
    (NpcType::Clothier, SpriteInfo::new(54, 48, 58, 1, 23, false)),
    (NpcType::Painter, SpriteInfo::new(227, 46, 56, 1, 25, false)),
    (NpcType::Stylist, SpriteInfo::new(353, 40, 56, 1, 23, false)),
    // Sheet 40×1600: 25 frames of 40×64 (frame boundaries verified by the research).
    (
        NpcType::DyeTrader,
        SpriteInfo::new(207, 40, 64, 1, 25, false),
    ),
    (
        NpcType::Princess,
        SpriteInfo::new(663, 40, 56, 1, 23, false),
    ),
    // Sheet 42×1400: alpha rows confirm 25 frames of 42×56.
    (NpcType::Golfer, SpriteInfo::new(588, 42, 56, 1, 25, false)),
    (NpcType::Cyborg, SpriteInfo::new(209, 40, 56, 1, 26, false)),
    (
        NpcType::Zoologist,
        SpriteInfo::new(633, 42, 58, 1, 23, false),
    ),
    (
        NpcType::SantaClaus,
        SpriteInfo::new(142, 42, 56, 1, 25, false),
    ),
    (
        NpcType::TaxCollector,
        SpriteInfo::new(441, 42, 56, 1, 25, false),
    ),
    (
        NpcType::TravelingMerchant,
        SpriteInfo::new(368, 40, 64, 1, 26, false),
    ),
    (
        NpcType::SkeletonMerchant,
        SpriteInfo::new(453, 44, 56, 1, 26, false),
    ),
    (NpcType::Bird, SpriteInfo::new(74, 30, 30, 1, 4, false)),
    (NpcType::Squirrel, SpriteInfo::new(299, 50, 32, 1, 6, false)),
    (NpcType::Mouse, SpriteInfo::new(300, 20, 16, 1, 6, false)),
    (NpcType::Frog, SpriteInfo::new(361, 26, 22, 1, 13, false)),
    (NpcType::TheGroom, SpriteInfo::new(53, 34, 54, 1, 3, false)),
    (
        NpcType::DoctorBones,
        SpriteInfo::new(52, 34, 52, 1, 3, false),
    ),
    (NpcType::TheBride, SpriteInfo::new(536, 34, 52, 1, 3, false)),
    (
        NpcType::RaincoatZombie,
        SpriteInfo::new(223, 34, 48, 1, 3, false),
    ),
    (
        NpcType::SeaTurtle,
        SpriteInfo::new(625, 56, 30, 1, 12, false),
    ),
    (NpcType::Dolphin, SpriteInfo::new(615, 66, 42, 1, 5, false)),
    (NpcType::Crab, SpriteInfo::new(67, 44, 34, 1, 8, false)),
    (NpcType::Seahorse, SpriteInfo::new(626, 20, 22, 1, 6, false)),
    (
        NpcType::EnchantedSword,
        SpriteInfo::new(84, 82, 82, 1, 6, false),
    ),
    (
        NpcType::BlazingWheel,
        SpriteInfo::new(72, 34, 36, 1, 4, false),
    ),
    (
        NpcType::CrimsonAxe,
        SpriteInfo::new(179, 68, 66, 1, 5, false),
    ),
    (
        NpcType::NebulaFloater,
        SpriteInfo::new(420, 44, 52, 1, 6, false),
    ),
    (
        NpcType::AlienQueen,
        SpriteInfo::new(426, 66, 70, 1, 15, false),
    ),
    (
        NpcType::CrawltipedeHead,
        SpriteInfo::new(412, 44, 60, 1, 1, false),
    ),
    (
        NpcType::CrawltipedeBody,
        SpriteInfo::new(413, 44, 60, 1, 1, false),
    ),
    (
        NpcType::CrawltipedeTail,
        SpriteInfo::new(414, 44, 60, 1, 1, false),
    ),
    (NpcType::StarCell, SpriteInfo::new(405, 52, 54, 1, 4, false)),
    (
        NpcType::MiniStarCell,
        SpriteInfo::new(406, 30, 30, 1, 2, false),
    ),
    (
        NpcType::Stargazer,
        SpriteInfo::new(411, 46, 66, 1, 11, false),
    ),
    // Sheet 76×1224: alpha rows confirm 17 frames of 76×72.
    (
        NpcType::Selenian,
        SpriteInfo::new(419, 76, 72, 1, 17, false),
    ),
    // Sheet 128×680: alpha rows confirm 10 frames of 128×68.
    (
        NpcType::Drakanian,
        SpriteInfo::new(518, 128, 68, 1, 10, false),
    ),
    (NpcType::Corite, SpriteInfo::new(418, 52, 52, 1, 8, false)),
    (
        NpcType::Predictor,
        SpriteInfo::new(424, 50, 66, 1, 12, false),
    ),
    (
        NpcType::Vortexian,
        SpriteInfo::new(429, 46, 66, 1, 10, false),
    ),
    // Sheet 52×910: alpha rows confirm 13 frames of 52×70.
    (
        NpcType::StormDiver,
        SpriteInfo::new(425, 52, 70, 1, 13, false),
    ),
    (
        NpcType::TwinklePopper,
        SpriteInfo::new(409, 46, 38, 1, 11, false),
    ),
    (NpcType::Twinkle, SpriteInfo::new(410, 26, 20, 1, 5, false)),
    (
        NpcType::AlienLarva,
        SpriteInfo::new(428, 44, 34, 1, 5, false),
    ),
    (
        NpcType::AlienHornet,
        SpriteInfo::new(427, 48, 44, 1, 9, false),
    ),
    (
        NpcType::BrainSuckler,
        SpriteInfo::new(421, 50, 42, 1, 6, false),
    ),
    (
        NpcType::EvolutionBeast,
        SpriteInfo::new(423, 68, 54, 1, 12, false),
    ),
    (
        NpcType::RockGolem,
        SpriteInfo::new(631, 60, 74, 1, 21, false),
    ),
    (
        NpcType::FlowInvader,
        SpriteInfo::new(407, 70, 74, 1, 5, false),
    ),
    (NpcType::Gnome, SpriteInfo::new(624, 32, 33, 1, 14, false)),
    (
        NpcType::MilkywayWeaverHead,
        SpriteInfo::new(402, 20, 18, 1, 1, false),
    ),
    (
        NpcType::MilkywayWeaverBody,
        SpriteInfo::new(403, 20, 18, 1, 1, false),
    ),
    (
        NpcType::MilkywayWeaverTail,
        SpriteInfo::new(404, 20, 22, 1, 1, false),
    ),
    (
        NpcType::SolarPillar,
        SpriteInfo::new(517, 174, 364, 1, 1, false),
    ),
    (
        NpcType::NebulaPillar,
        SpriteInfo::new(507, 174, 364, 1, 1, false),
    ),
    (
        NpcType::VortexPillar,
        SpriteInfo::new(422, 174, 364, 1, 1, false),
    ),
    (
        NpcType::StardustPillar,
        SpriteInfo::new(493, 174, 364, 1, 1, false),
    ),
    (
        NpcType::EterniaCrystal,
        SpriteInfo::new(548, 58, 44, 1, 1, false),
    ),
    (NpcType::Betsy, SpriteInfo::new(551, 302, 170, 1, 11, false)),
    // 600×972 sheets; the 5×9 frame grid is inferred, not published.
    (
        NpcType::DarkMageT1,
        SpriteInfo::new(564, 120, 108, 5, 45, false),
    ),
    (
        NpcType::DarkMageT3,
        SpriteInfo::new(565, 120, 108, 5, 45, false),
    ),
    // 1162×1740 sheets, 5 columns × 10 rows.
    (
        NpcType::OgreT2,
        SpriteInfo::new(576, 232, 174, 5, 50, false),
    ),
    (
        NpcType::OgreT3,
        SpriteInfo::new(577, 232, 174, 5, 50, false),
    ),
    (NpcType::Penguin, SpriteInfo::new(148, 28, 28, 1, 18, false)),
    (NpcType::Duck, SpriteInfo::new(362, 52, 40, 1, 15, false)),
    (NpcType::Owl, SpriteInfo::new(611, 40, 40, 1, 13, false)),
    (NpcType::Turtle, SpriteInfo::new(616, 50, 26, 1, 14, false)),
    (
        NpcType::GoldenSlime,
        SpriteInfo::new(667, 32, 26, 1, 2, true),
    ),
    // Bestiary dummy: a torch with 10 inferred frames.
    (
        NpcType::TorchGod,
        SpriteInfo::new(664, 14, 18, 1, 10, false),
    ),
    (NpcType::Slimer, SpriteInfo::new(121, 90, 42, 1, 4, false)),
    // The original tints the shared slime sheet at runtime.
    (NpcType::Pinky, SpriteInfo::new(1, 32, 26, 1, 2, true)),
    (
        NpcType::ServantOfCthulhu,
        SpriteInfo::new(5, 20, 32, 1, 2, false),
    ),
    (
        NpcType::GolemFistLeft,
        SpriteInfo::new(247, 50, 40, 1, 1, false),
    ),
    (
        NpcType::GolemFistRight,
        SpriteInfo::new(248, 50, 40, 1, 1, false),
    ),
    (
        NpcType::SkeletronHand,
        SpriteInfo::new(36, 58, 78, 1, 2, false),
    ),
    (
        NpcType::LightningBug,
        SpriteInfo::new(358, 14, 16, 1, 4, false),
    ),
    (
        NpcType::GlowingSnail,
        SpriteInfo::new(360, 42, 24, 1, 6, false),
    ),
    (
        NpcType::JungleTurtle,
        SpriteInfo::new(617, 50, 52, 1, 7, false),
    ),
    (NpcType::Firefly, SpriteInfo::new(355, 10, 8, 1, 4, false)),
    (
        NpcType::HallowedMimic,
        SpriteInfo::new(475, 60, 60, 1, 14, false),
    ),
    (
        NpcType::CrimsonMimic,
        SpriteInfo::new(474, 60, 60, 1, 14, false),
    ),
    (
        NpcType::CorruptMimic,
        SpriteInfo::new(473, 60, 60, 1, 14, false),
    ),
    (
        NpcType::JungleMimic,
        SpriteInfo::new(476, 60, 60, 1, 14, false),
    ),
    (NpcType::Sroller, SpriteInfo::new(417, 56, 72, 1, 15, false)),
    (
        NpcType::Drakomire,
        SpriteInfo::new(415, 102, 56, 1, 10, false),
    ),
    (
        NpcType::DrakomireRider,
        SpriteInfo::new(416, 138, 80, 1, 10, false),
    ),
    (NpcType::Snatcher, SpriteInfo::new(56, 52, 36, 1, 3, false)),
    // Green variant; all seven colors share the geometry.
    (
        NpcType::Dragonfly,
        SpriteInfo::new(597, 20, 12, 1, 4, false),
    ),
    // The original tints the shared slime sheet at runtime.
    (NpcType::JungleSlime, SpriteInfo::new(1, 32, 26, 1, 2, true)),
    (NpcType::SandSlime, SpriteInfo::new(537, 38, 42, 1, 2, true)),
    (
        NpcType::AngryTumbler,
        SpriteInfo::new(546, 42, 42, 1, 1, false),
    ),
    (
        NpcType::FleshReaver,
        SpriteInfo::new(544, 120, 74, 1, 4, false),
    ),
    (
        NpcType::CursedHammer,
        SpriteInfo::new(83, 82, 82, 1, 6, false),
    ),
    (
        NpcType::HellButterfly,
        SpriteInfo::new(653, 24, 24, 1, 3, false),
    ),
    (
        NpcType::TruffleWorm,
        SpriteInfo::new(374, 38, 36, 1, 4, false),
    ),
    (
        NpcType::MagmaSnail,
        SpriteInfo::new(655, 42, 24, 1, 6, false),
    ),
    (NpcType::Lavafly, SpriteInfo::new(654, 14, 16, 1, 4, false)),
    (
        NpcType::MushiLadybug,
        SpriteInfo::new(258, 46, 38, 1, 6, false),
    ),
    (
        NpcType::AnomuraFungus,
        SpriteInfo::new(257, 54, 42, 1, 5, false),
    ),
    (
        NpcType::GiantFungiBulb,
        SpriteInfo::new(260, 46, 46, 1, 2, false),
    ),
    (NpcType::Clinger, SpriteInfo::new(101, 62, 42, 1, 5, false)),
    (
        NpcType::SporeZombie,
        SpriteInfo::new(254, 42, 46, 1, 3, false),
    ),
    (
        NpcType::HatSporeZombie,
        SpriteInfo::new(255, 38, 52, 1, 3, false),
    ),
    (
        NpcType::Lihzahrd,
        SpriteInfo::new(198, 40, 56, 1, 16, false),
    ),
    (
        NpcType::LihzahrdCrawler,
        SpriteInfo::new(199, 66, 50, 1, 8, false),
    ),
    (
        NpcType::SandShark,
        SpriteInfo::new(542, 120, 74, 1, 4, false),
    ),
    (
        NpcType::Dreadnautilus,
        SpriteInfo::new(618, 150, 132, 1, 4, false),
    ),
    (
        NpcType::BloodEelHead,
        SpriteInfo::new(621, 38, 74, 1, 1, false),
    ),
    (
        NpcType::BloodEelBody,
        SpriteInfo::new(622, 38, 74, 1, 1, false),
    ),
    (
        NpcType::BloodEelTail,
        SpriteInfo::new(623, 38, 74, 1, 1, false),
    ),
    (
        NpcType::HemogoblinShark,
        SpriteInfo::new(620, 102, 84, 1, 21, false),
    ),
    // Frame split is inferred from the 60x840 sheet (14 frames of 60x60).
    (
        NpcType::ZombieMerman,
        SpriteInfo::new(586, 60, 60, 1, 14, false),
    ),
    // Frame split is inferred from the 48x1120 sheet (20 frames of 48x56).
    (
        NpcType::GraniteGolem,
        SpriteInfo::new(482, 48, 56, 1, 20, false),
    ),
    (
        NpcType::Gastropod,
        SpriteInfo::new(122, 48, 42, 1, 11, false),
    ),
    (
        NpcType::WanderingEyeFish,
        SpriteInfo::new(587, 40, 32, 1, 4, false),
    ),
    // Frame split is inferred from the 40x352 sheet (8 frames of 40x44).
    (NpcType::Squid, SpriteInfo::new(221, 40, 44, 1, 8, false)),
    (NpcType::SeaSnail, SpriteInfo::new(220, 46, 28, 1, 2, false)),
    (
        NpcType::FlyingSnake,
        SpriteInfo::new(226, 64, 62, 1, 4, false),
    ),
    (
        NpcType::AntlionLarva,
        SpriteInfo::new(582, 34, 36, 1, 4, false),
    ),
    (
        NpcType::AngryDandelion,
        SpriteInfo::new(628, 70, 46, 1, 17, false),
    ),
    (
        NpcType::CochinealBeetle,
        SpriteInfo::new(217, 34, 24, 1, 2, false),
    ),
    (
        NpcType::CyanBeetle,
        SpriteInfo::new(218, 34, 22, 1, 2, false),
    ),
    (
        NpcType::LacBeetle,
        SpriteInfo::new(219, 32, 28, 1, 2, false),
    ),
    (NpcType::Yeti, SpriteInfo::new(343, 82, 90, 1, 10, false)),
    (
        NpcType::Nutcracker,
        SpriteInfo::new(348, 66, 98, 1, 9, false),
    ),
    (
        NpcType::SpinningNutcracker,
        SpriteInfo::new(349, 66, 98, 1, 8, false),
    ),
    (
        NpcType::Krampus,
        SpriteInfo::new(351, 82, 134, 1, 10, false),
    ),
    (
        NpcType::ElfArcher,
        SpriteInfo::new(350, 46, 48, 1, 20, false),
    ),
    (
        NpcType::PresentMimic,
        SpriteInfo::new(341, 32, 32, 1, 9, false),
    ),
    // Frame split is a hypothesis: 1440 divides by 180 (8 frames) or 144 (10).
    (
        NpcType::SantaNK1,
        SpriteInfo::new(346, 126, 180, 1, 8, false),
    ),
    (NpcType::Flocko, SpriteInfo::new(352, 58, 58, 1, 6, false)),
    // Frame split is a hypothesis: 1880 divides into 8 frames of 248x235.
    (
        NpcType::MourningWood,
        SpriteInfo::new(325, 248, 235, 1, 8, false),
    ),
    (
        NpcType::HeadlessHorseman,
        SpriteInfo::new(315, 116, 90, 1, 11, false),
    ),
    (
        NpcType::ElfCopter,
        SpriteInfo::new(347, 84, 60, 1, 8, false),
    ),
    (
        NpcType::PirateCaptain,
        SpriteInfo::new(216, 60, 60, 1, 20, false),
    ),
    (NpcType::Parrot, SpriteInfo::new(252, 44, 44, 1, 5, false)),
    (NpcType::Truffle, SpriteInfo::new(160, 32, 60, 1, 23, false)),
    (
        NpcType::GoblinWarlock,
        SpriteInfo::new(471, 44, 56, 1, 20, false),
    ),
    (
        NpcType::ShadowflameApparition,
        SpriteInfo::new(472, 52, 42, 1, 6, false),
    ),
    (
        NpcType::SpikedJungleSlime,
        SpriteInfo::new(204, 40, 32, 1, 2, false),
    ),
];

/// State-based animation for NPCs whose sheet mixes poses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anim {
    /// Frame shown at rest.
    pub idle: u32,
    /// Frame shown in the air.
    pub air: u32,
    /// First walk frame; the walk runs to `walk_end` (or the last frame).
    pub walk_start: Option<u32>,
    /// Last walk frame, when the cycle must stop before the sheet ends.
    pub walk_end: Option<u32>,
    /// Ticks per frame.
    pub ticks: u32,
    /// Bounce the walk cycle (`0,1,2,1`) instead of wrapping.
    pub ping_pong: bool,
    /// Cycle even while airborne (floating enemies).
    pub flying: bool,
}

impl Anim {
    const fn new(idle: u32, air: u32, walk_start: Option<u32>, ticks: u32) -> Self {
        Self {
            idle,
            air,
            walk_start,
            walk_end: None,
            ticks,
            ping_pong: false,
            flying: false,
        }
    }

    const fn bouncing(idle: u32, air: u32, walk_start: Option<u32>, ticks: u32) -> Self {
        Self {
            idle,
            air,
            walk_start,
            walk_end: None,
            ticks,
            ping_pong: true,
            flying: false,
        }
    }

    /// Floating animation: cycles `start..=end` regardless of ground state.
    const fn flying(start: u32, end: u32, ticks: u32) -> Self {
        Self {
            idle: start,
            air: start,
            walk_start: Some(start),
            walk_end: Some(end),
            ticks,
            ping_pong: false,
            flying: true,
        }
    }

    /// Walk cycle bounded to `start..=end`.
    const fn bounded(start: u32, end: u32, ticks: u32) -> Self {
        Self {
            idle: start,
            air: start,
            walk_start: Some(start),
            walk_end: Some(end),
            ticks,
            ping_pong: false,
            flying: false,
        }
    }

    /// Walk cycle with separate idle and air frames.
    const fn walking(idle: u32, air: u32, start: u32, end: u32, ticks: u32) -> Self {
        Self {
            idle,
            air,
            walk_start: Some(start),
            walk_end: Some(end),
            ticks,
            ping_pong: false,
            flying: false,
        }
    }
}

/// Verified state animations, from the semantics table in the spec.
static ANIMS: &[(NpcType, Anim)] = &[
    (NpcType::Skeleton, Anim::new(0, 0, Some(2), 6)),
    (NpcType::Goblin, Anim::new(0, 1, Some(2), 6)),
    (NpcType::Vampire, Anim::new(0, 0, Some(2), 6)),
    (NpcType::Frankenstein, Anim::new(0, 1, Some(2), 6)),
    (NpcType::PirateDeckhand, Anim::new(0, 1, Some(2), 6)),
    (NpcType::PirateCorsair, Anim::new(0, 1, Some(2), 6)),
    (NpcType::ZombieElf, Anim::new(0, 1, Some(2), 6)),
    (NpcType::BloodZombie, Anim::new(1, 1, Some(2), 6)),
    (NpcType::SkeletonArcher, Anim::new(0, 0, Some(6), 6)),
    (NpcType::DarkCaster, Anim::new(0, 2, None, 8)),
    // Rest/cast/air poses; the cast frame is not modelled yet.
    (NpcType::Necromancer, Anim::new(0, 2, None, 8)),
    // Idle 1, air 0, walk 2..14; attack frames 15-18 are not modelled.
    (NpcType::Hoplite, Anim::new(1, 0, Some(2), 4)),
    // Hover cycle 0..11; frame 12 is unused and 13..21 are the shield.
    (NpcType::GraniteElemental, Anim::flying(0, 11, 5)),
    // Three palette-swapped frames; semantics unconfirmed.
    (NpcType::CursedSkull, Anim::new(0, 0, Some(0), 8)),
    // Four-frame hover cycle; frame semantics unconfirmed.
    (NpcType::IceElemental, Anim::flying(0, 3, 8)),
    // Fourteen-frame wing cycle.
    (NpcType::PigronCorruption, Anim::flying(0, 13, 4)),
    (NpcType::PigronHallow, Anim::flying(0, 13, 4)),
    (NpcType::PigronCrimson, Anim::flying(0, 13, 4)),
    // Twelve-frame cycle; frame semantics unconfirmed.
    (NpcType::Paladin, Anim::new(0, 0, Some(0), 6)),
    // Idle 0, air 1, walk 2..15.
    (NpcType::BoneLee, Anim::new(0, 1, Some(2), 6)),
    // Walk cycle 0..3; the AI picks rolling frames 5..10 while charging.
    (NpcType::GiantShelly, Anim::bounded(0, 3, 6)),
    (NpcType::GiantShellyOrange, Anim::bounded(0, 3, 6)),
    // Frame 0 rest, 1-2 cast; the exact meaning is unconfirmed.
    (NpcType::DiabolistRed, Anim::new(0, 1, Some(1), 8)),
    (NpcType::DiabolistWhite, Anim::new(0, 1, Some(1), 8)),
    // Skeleton family: idle 0, air 1, walk from 2.
    (NpcType::AngryBones, Anim::new(0, 1, Some(2), 6)),
    (NpcType::BigAngryBones, Anim::new(0, 1, Some(2), 6)),
    (NpcType::BigMuscleBones, Anim::new(0, 1, Some(2), 6)),
    (NpcType::BigHelmetBones, Anim::new(0, 1, Some(2), 6)),
    // Sixteen-frame cycle; semantics unconfirmed.
    (NpcType::DesertSpirit, Anim::flying(0, 15, 8)),
    // Idle 0, walk 1..7, air 8.
    (NpcType::LamiaLight, Anim::walking(0, 8, 1, 7, 2)),
    (NpcType::LamiaDark, Anim::walking(0, 8, 1, 7, 2)),
    // Walk cycle; frame semantics unconfirmed.
    (NpcType::Ghoul, Anim::walking(0, 1, 2, 7, 6)),
    (NpcType::VileGhoul, Anim::walking(0, 1, 2, 7, 6)),
    (NpcType::TaintedGhoul, Anim::walking(0, 1, 2, 7, 6)),
    (NpcType::DreamerGhoul, Anim::walking(0, 1, 2, 7, 6)),
    // Two-frame flame flicker.
    (NpcType::MeteorHead, Anim::flying(0, 1, 6)),
    // Sixteen-frame walk cycle.
    (NpcType::Mummy, Anim::walking(0, 1, 2, 15, 6)),
    (NpcType::DarkMummy, Anim::walking(0, 1, 2, 15, 6)),
    (NpcType::LightMummy, Anim::walking(0, 1, 2, 15, 6)),
    (NpcType::BloodMummy, Anim::walking(0, 1, 2, 15, 6)),
    // Walk cycle 0..11; attack frames 12..14 are not modelled.
    (NpcType::IceGolem, Anim::bounded(0, 11, 6)),
    // Walk 0..4; claw frames 5..7 are not modelled.
    (NpcType::Crawdad, Anim::bounded(0, 4, 6)),
    (NpcType::CrawdadBlue, Anim::bounded(0, 4, 6)),
    // Ground cycle 0..4 (the wall sheet clips the end to its 4 frames).
    (NpcType::SandPoacher, Anim::bounded(0, 4, 6)),
    // Thirteen-frame cycle; semantics unconfirmed.
    (NpcType::SandElemental, Anim::bounded(0, 12, 6)),
    // Frames 1 and 2 are identical; the cast pose is not modelled.
    (NpcType::RaggedCaster, Anim::new(0, 1, Some(1), 8)),
    (NpcType::RaggedCasterOpenCoat, Anim::new(0, 1, Some(1), 8)),
    // Idle 0, air 1, walk 2..19.
    (NpcType::SkeletonCommando, Anim::walking(0, 1, 2, 19, 6)),
    (NpcType::SkeletonSniper, Anim::walking(0, 1, 2, 19, 6)),
    (NpcType::TacticalSkeleton, Anim::walking(0, 1, 2, 20, 6)),
    // Six-frame walk cycle.
    (NpcType::AntlionCharger, Anim::bounded(0, 5, 5)),
    (NpcType::GiantAntlionCharger, Anim::bounded(0, 5, 5)),
    // Slime squash/stretch.
    (NpcType::SpikedJungleSlime, Anim::bouncing(0, 1, None, 8)),
    // Idle 0, walk 0..7, air 10; spit frames 8-9 are not modelled.
    (NpcType::Salamander, Anim::walking(0, 10, 0, 7, 4)),
    // Six-frame cycle: mouth closed 0..2, open 3..5.
    (NpcType::GiantCursedSkull, Anim::bounded(0, 5, 6)),
    // Idle 0, air 1, walk 2..7 (convention).
    (NpcType::Basilisk, Anim::walking(0, 1, 2, 7, 6)),
    // Ground 0, air 1, hop cycle 1-2 bouncing.
    (NpcType::Derpling, Anim::bouncing(0, 1, Some(1), 8)),
    // Two frames per form; form 2 is chosen by the AI override.
    (NpcType::WanderingEye, Anim::bounded(0, 1, 6)),
    // Six-frame cycle; semantics unconfirmed.
    (NpcType::BloodSquid, Anim::bounded(0, 5, 6)),
    // Ground 0, rising 1, apex 2, falling 3; frame 4 is Bestiary-only.
    (NpcType::Herpling, Anim::walking(0, 2, 1, 3, 6)),
    // Zombie-like walk: 0, 1, 2, 1 with the frame-2 jump pose shared.
    (NpcType::Zombie, Anim::bouncing(0, 1, Some(0), 8)),
    (NpcType::GingerbreadMan, Anim::bouncing(0, 1, Some(0), 8)),
    // Antlion climbs through frames 2-4; the tempo is unconfirmed.
    (NpcType::Antlion, Anim::new(0, 0, Some(2), 5)),
    // Man Eater jaws: 0 -> 1 -> 2 -> 1, six ticks per frame.
    (NpcType::ManEater, Anim::bouncing(0, 0, Some(0), 6)),
    // Mouth ping-pong 0 -> 1 -> 2 -> 1.
    (NpcType::AngryTrapper, Anim::bouncing(0, 0, Some(0), 6)),
];

/// State animation for `kind`, if the spec confirms one.
#[must_use]
pub fn anim(kind: NpcType) -> Option<&'static Anim> {
    ANIMS
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, anim)| anim)
}

/// Frame for the current state.
///
/// Falls back to the full-sheet cycle when the state has no rule.
#[must_use]
pub fn anim_frame(
    info: &SpriteInfo,
    anim: &Anim,
    on_ground: bool,
    moving: bool,
    phase: u32,
) -> u32 {
    if !on_ground && !anim.flying {
        return anim.air;
    }
    match anim.walk_start {
        Some(start) if moving || anim.flying => {
            let end = anim
                .walk_end
                .unwrap_or(info.frames.saturating_sub(1))
                .min(info.frames.saturating_sub(1));
            let span = (end.saturating_sub(start) + 1).max(1);
            let step = if anim.ping_pong {
                let period = (span * 2).saturating_sub(2).max(1);
                let index = phase % period;
                if index < span { index } else { period - index }
            } else {
                phase % span
            };
            start + step
        }
        _ => anim.idle,
    }
}

/// Extra texture part drawn with an NPC (decorative bodies and the like).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtraPart {
    /// Texture stem under `Images/`.
    pub stem: &'static str,
    /// Offset from the hitbox center in pixels.
    pub offset: (f32, f32),
    /// Rotation relative to the NPC's own rotation (the body counter-turns).
    pub rotation_factor: f32,
}

/// Extra parts per NPC, drawn behind the main sprite.
static EXTRA_PARTS: &[(NpcType, &[ExtraPart])] = &[(
    NpcType::Antlion,
    &[ExtraPart {
        stem: "AntlionBody",
        offset: (0.0, 26.0),
        rotation_factor: -0.3,
    }],
)];

/// Extra parts drawn behind `kind`'s main sprite.
#[must_use]
pub fn extra_parts(kind: NpcType) -> &'static [ExtraPart] {
    EXTRA_PARTS
        .iter()
        .find(|(known, _)| *known == kind)
        .map_or(&[], |(_, parts)| parts)
}

/// Wall-climbing sheets, which differ from the ground variant.
static WALL_SPRITES: &[(NpcType, SpriteInfo)] = &[
    (
        NpcType::WallCreeper,
        SpriteInfo::new(165, 62, 62, 1, 4, true),
    ),
    (
        NpcType::BlackRecluse,
        SpriteInfo::new(238, 60, 62, 1, 4, false),
    ),
    (
        NpcType::JungleCreeper,
        SpriteInfo::new(237, 60, 62, 1, 4, false),
    ),
    (
        NpcType::SandPoacher,
        SpriteInfo::new(531, 58, 80, 1, 4, false),
    ),
    (
        NpcType::BloodCrawler,
        SpriteInfo::new(240, 68, 68, 1, 4, true),
    ),
];

/// Climbing sheet for `kind`, if it has a separate wall variant.
#[must_use]
pub fn wall_sprite(kind: NpcType) -> Option<&'static SpriteInfo> {
    WALL_SPRITES
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, info)| info)
}

/// Sprite offset from the hitbox center for types whose art is not centered.
static OFFSETS: &[(NpcType, (f32, f32))] = &[
    // The Man Eater head's origin sits 1 px below the hitbox center.
    (NpcType::ManEater, (0.0, 1.0)),
];

/// Sprite offset from the hitbox center, in pixels.
#[must_use]
pub fn sprite_offset(kind: NpcType) -> (f32, f32) {
    OFFSETS
        .iter()
        .find(|(known, _)| *known == kind)
        .map_or((0.0, 0.0), |(_, offset)| *offset)
}

/// Verified sheet layout for `kind`, if the spec has one.
#[must_use]
pub fn sprite_info(kind: NpcType) -> Option<&'static SpriteInfo> {
    LAYOUTS
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, info)| info)
}

/// Attack frame ranges of the eye bosses (frames 3-5 on their sheets).
static ATTACKS: &[(NpcType, (u32, u32))] = &[
    (NpcType::EyeOfCthulhu, (3, 5)),
    (NpcType::Retinazer, (3, 5)),
    (NpcType::Spazmatism, (3, 5)),
    (NpcType::Medusa, (21, 24)),
];

/// Attack frame at `phase` for `kind`, if it has an attack animation.
#[must_use]
pub fn attack_frame(kind: NpcType, phase: u32) -> Option<u32> {
    let (start, end) = ATTACKS.iter().find(|(known, _)| *known == kind)?.1;
    let span = end.saturating_sub(start) + 1;
    Some(start + phase % span.max(1))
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
    fn sprite_offsets_are_listed() {
        assert_eq!(sprite_offset(NpcType::ManEater), (0.0, 1.0));
        assert_eq!(sprite_offset(NpcType::Slime), (0.0, 0.0));
    }

    #[test]
    fn wall_variants_are_listed() {
        let wall = wall_sprite(NpcType::WallCreeper).expect("wall creeper sheet");
        assert_eq!(wall.texture_id, 165);
        assert_eq!((wall.frame_width, wall.frame_height), (62, 62));
        assert!(wall_sprite(NpcType::BloodCrawler).is_some());
        assert!(wall_sprite(NpcType::Slime).is_none());
    }

    #[test]
    fn extra_parts_are_listed_per_type() {
        let parts = extra_parts(NpcType::Antlion);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].stem, "AntlionBody");
        assert_eq!(parts[0].offset, (0.0, 26.0));
        assert_eq!(parts[0].rotation_factor, -0.3);
        assert_eq!(extra_parts(NpcType::Slime).len(), 0);
    }

    #[test]
    fn attack_frames_stay_inside_their_range() {
        assert_eq!(attack_frame(NpcType::EyeOfCthulhu, 0), Some(3));
        assert_eq!(attack_frame(NpcType::EyeOfCthulhu, 1), Some(4));
        assert_eq!(attack_frame(NpcType::EyeOfCthulhu, 2), Some(5));
        assert_eq!(attack_frame(NpcType::EyeOfCthulhu, 3), Some(3));
        assert_eq!(attack_frame(NpcType::Slime, 0), None);
    }

    #[test]
    fn phases_cycle_through_the_frames() {
        assert_eq!(frame(&INFO, 0), 0);
        assert_eq!(frame(&INFO, 3), 3);
        assert_eq!(frame(&INFO, 4), 0);
    }

    #[test]
    fn state_animations_pick_idle_air_and_walk() {
        let info = SpriteInfo::new(21, 40, 56, 1, 15, false);
        let anim = Anim::new(0, 0, Some(2), 6);
        assert_eq!(anim_frame(&info, &anim, true, false, 0), 0);
        assert_eq!(anim_frame(&info, &anim, false, true, 0), 0);
        assert_eq!(anim_frame(&info, &anim, true, true, 0), 2);
        assert_eq!(anim_frame(&info, &anim, true, true, 12), 14);
        assert_eq!(anim_frame(&info, &anim, true, true, 13), 2);
    }

    #[test]
    fn zombie_like_walks_bounce() {
        let info = SpriteInfo::new(3, 38, 48, 1, 3, false);
        let anim = Anim::bouncing(0, 1, Some(0), 8);
        let frames: Vec<u32> = (0..5)
            .map(|phase| anim_frame(&info, &anim, true, true, phase))
            .collect();
        assert_eq!(frames, [0, 1, 2, 1, 0]);
    }

    #[test]
    fn static_casters_keep_their_idle_frame() {
        let info = SpriteInfo::new(32, 40, 56, 1, 6, false);
        let anim = Anim::new(0, 2, None, 8);
        assert_eq!(anim_frame(&info, &anim, true, true, 5), 0);
        assert_eq!(anim_frame(&info, &anim, false, false, 5), 2);
    }

    #[test]
    fn animations_reference_known_sheets() {
        let mut seen = Vec::new();
        for (kind, anim) in ANIMS {
            assert!(!seen.contains(kind), "duplicate animation for {kind:?}");
            seen.push(*kind);
            let info = sprite_info(*kind).expect("layout");
            assert!(anim.ticks > 0, "{kind:?}");
            assert!(anim.idle < info.frames, "{kind:?}");
            assert!(anim.air < info.frames, "{kind:?}");
            if let Some(start) = anim.walk_start {
                assert!(start < info.frames, "{kind:?}");
            }
            if let Some(end) = anim.walk_end {
                assert!(end < info.frames, "{kind:?}");
            }
        }
    }

    #[test]
    fn frames_map_onto_the_sheet_grid() {
        assert_eq!(frame_rect(&INFO, 0), Rect::new(0.0, 0.0, 24.0, 18.0));
        assert_eq!(frame_rect(&INFO, 3), Rect::new(72.0, 0.0, 24.0, 18.0));
        assert_eq!(frame_rect(&INFO, 5), Rect::new(24.0, 18.0, 24.0, 18.0));
    }
}
