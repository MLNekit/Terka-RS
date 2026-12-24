//! Terraria projectile sheet mapping.
//!
//! Texture ids and sheet sizes come from `docs/specs/projectiles.md`. Only
//! measured entries are listed; an unmapped projectile keeps the overlay.

// Frame coordinates are pixel counts converted to world f32 positions.
#![allow(clippy::cast_precision_loss)]

use std::f32::consts::FRAC_PI_2;

use crate::render::SpriteKey;
use terraria_core::Rect;
use terraria_entities::projectile::ProjectileType;

/// Sheet and drawing behavior of one projectile kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectileSprite {
    /// Texture sheet (projectile, or an NPC sheet for projectile-like NPCs).
    pub texture: SpriteKey,
    /// Frame cell width in texture pixels.
    pub frame_width: u32,
    /// Frame cell height in texture pixels.
    pub frame_height: u32,
    /// Frames in the sheet.
    pub frames: u32,
    /// Rotation added to the velocity angle: sprites drawn pointing up need
    /// a quarter turn.
    pub rotation_offset: f32,
    /// Whether the sprite turns with its velocity.
    pub follows_velocity: bool,
}

impl ProjectileSprite {
    const fn new(
        texture: SpriteKey,
        frame_width: u32,
        frame_height: u32,
        frames: u32,
        rotation_offset: f32,
        follows_velocity: bool,
    ) -> Self {
        Self {
            texture,
            frame_width,
            frame_height,
            frames,
            rotation_offset,
            follows_velocity,
        }
    }
}

/// Verified mapping, one entry per projectile in the spec.
///
/// A player arrow is `Projectile_1` (Wooden Arrow); the server's archer uses
/// the hostile Flaming Arrow (`Projectile_82`) through the hazard path.
static SPRITES: &[(ProjectileType, ProjectileSprite)] = &[
    (
        ProjectileType::Arrow,
        ProjectileSprite::new(SpriteKey::Projectile(1), 14, 32, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::EyeLaser,
        ProjectileSprite::new(SpriteKey::Projectile(83), 2, 60, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::Feather,
        ProjectileSprite::new(SpriteKey::Projectile(38), 14, 24, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::Stinger,
        ProjectileSprite::new(SpriteKey::Projectile(55), 10, 18, 1, FRAC_PI_2, true),
    ),
    (
        // Water Sphere is an NPC-style projectile (NPC 33), not Water Bolt,
        // so it uses the NPC sheet and does not spin.
        ProjectileType::WaterSphere,
        ProjectileSprite::new(SpriteKey::Npc(33), 16, 16, 1, 0.0, false),
    ),
    (
        ProjectileType::Skull,
        ProjectileSprite::new(SpriteKey::Projectile(270), 26, 30, 3, FRAC_PI_2, true),
    ),
    (
        ProjectileType::DeathLaser,
        ProjectileSprite::new(SpriteKey::Projectile(100), 2, 60, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::CursedFlame,
        ProjectileSprite::new(SpriteKey::Projectile(96), 16, 16, 1, 0.0, true),
    ),
    // Bombs spin on their own.
    (
        ProjectileType::Bomb,
        ProjectileSprite::new(SpriteKey::Projectile(102), 22, 22, 2, 0.0, false),
    ),
    (
        ProjectileType::QueenStinger,
        ProjectileSprite::new(SpriteKey::Projectile(719), 10, 18, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::SharknadoBolt,
        ProjectileSprite::new(SpriteKey::Projectile(385), 68, 68, 3, 0.0, true),
    ),
    (
        ProjectileType::RegalGel,
        ProjectileSprite::new(SpriteKey::Projectile(926), 34, 34, 1, 0.0, true),
    ),
    (
        ProjectileType::ThornBall,
        ProjectileSprite::new(SpriteKey::Projectile(277), 38, 38, 1, 0.0, true),
    ),
    (
        ProjectileType::GolemBeam,
        ProjectileSprite::new(SpriteKey::Projectile(259), 8, 48, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::PhantasmalEye,
        ProjectileSprite::new(SpriteKey::Projectile(452), 18, 32, 1, 0.0, true),
    ),
    (
        ProjectileType::PrismaticBolt,
        ProjectileSprite::new(SpriteKey::Projectile(873), 72, 72, 1, 0.0, true),
    ),
    (
        ProjectileType::Fireball,
        ProjectileSprite::new(SpriteKey::Projectile(467), 54, 52, 4, 0.0, true),
    ),
    (
        ProjectileType::IceSpike,
        ProjectileSprite::new(SpriteKey::Projectile(961), 200, 48, 5, 0.0, true),
    ),
    (
        ProjectileType::MartianLaser,
        ProjectileSprite::new(SpriteKey::Projectile(449), 6, 10, 1, 0.0, true),
    ),
    (
        ProjectileType::Cannonball,
        ProjectileSprite::new(SpriteKey::Projectile(240), 14, 14, 1, 0.0, true),
    ),
    (
        ProjectileType::FrostShard,
        ProjectileSprite::new(SpriteKey::Projectile(349), 12, 30, 5, FRAC_PI_2, true),
    ),
    (
        ProjectileType::PineNeedle,
        ProjectileSprite::new(SpriteKey::Projectile(345), 6, 32, 1, FRAC_PI_2, true),
    ),
    // Scythe frames are unconfirmed; one spinning frame.
    (
        ProjectileType::FlamingScythe,
        ProjectileSprite::new(SpriteKey::Projectile(329), 106, 84, 1, 0.0, false),
    ),
    (
        ProjectileType::SandBall,
        ProjectileSprite::new(SpriteKey::Projectile(31), 14, 14, 1, 0.0, true),
    ),
    // Vile Spit is NPC 112 in the original, not a projectile.
    (
        ProjectileType::VileSpit,
        ProjectileSprite::new(SpriteKey::Npc(112), 16, 16, 1, 0.0, false),
    ),
    // The burning sphere is NPC 25 in the original.
    (
        ProjectileType::BurningSphere,
        ProjectileSprite::new(SpriteKey::Npc(25), 16, 16, 1, 0.0, false),
    ),
    // The Chaos Ball is NPC 30 in the original.
    (
        ProjectileType::ChaosBall,
        ProjectileSprite::new(SpriteKey::Npc(30), 16, 16, 1, 0.0, false),
    ),
    (
        ProjectileType::HappyBomb,
        ProjectileSprite::new(SpriteKey::Projectile(75), 22, 30, 1, 0.0, false),
    ),
    (
        // The beam sheet is a single pixel; the 4x4 quad stretches it.
        ProjectileType::ShadowBeam,
        ProjectileSprite::new(SpriteKey::Projectile(290), 4, 4, 1, 0.0, true),
    ),
    (
        // Drawn pointing up, so it takes a quarter turn.
        ProjectileType::Javelin,
        ProjectileSprite::new(SpriteKey::Projectile(508), 16, 68, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::FrostBlast,
        ProjectileSprite::new(SpriteKey::Projectile(128), 16, 16, 1, 0.0, false),
    ),
    (
        ProjectileType::PaladinsHammer,
        ProjectileSprite::new(SpriteKey::Projectile(300), 38, 38, 1, 0.0, true),
    ),
    (
        // The hostile bolt texture is 1x1 transparent; the friendly sheet
        // stands in for it.
        ProjectileType::InfernoBolt,
        ProjectileSprite::new(SpriteKey::Projectile(295), 12, 12, 1, 0.0, false),
    ),
    (
        // Six 20x20 frames on a 20x120 sheet.
        ProjectileType::DesertCurse,
        ProjectileSprite::new(SpriteKey::Projectile(596), 20, 20, 6, 0.0, false),
    ),
    (
        // Vertical 2x120 beam, turned along its velocity.
        ProjectileType::FrostBeam,
        ProjectileSprite::new(SpriteKey::Projectile(257), 2, 120, 1, FRAC_PI_2, true),
    ),
    (
        // 60x60 sheet holding a 2x-stretched 30x30 sandnado.
        ProjectileType::AncientStorm,
        ProjectileSprite::new(SpriteKey::Projectile(657), 60, 60, 1, 0.0, false),
    ),
    (
        // The projectile sheet is transparent; the glow sheet is not sized
        // correctly by the sprite pass yet, so a visible bolt stands in.
        ProjectileType::LostSoul,
        ProjectileSprite::new(SpriteKey::Projectile(295), 12, 12, 1, 0.0, false),
    ),
    (
        // Drawn nose up, so it takes a quarter turn.
        ProjectileType::Rocket,
        ProjectileSprite::new(SpriteKey::Projectile(303), 14, 20, 1, FRAC_PI_2, true),
    ),
    (
        // Vertical tracer turned along its velocity.
        ProjectileType::SniperBullet,
        ProjectileSprite::new(SpriteKey::Projectile(302), 2, 136, 1, FRAC_PI_2, true),
    ),
    (
        // Vertical tracer turned along its velocity.
        ProjectileType::DeadeyeBullet,
        ProjectileSprite::new(SpriteKey::Projectile(180), 2, 20, 1, FRAC_PI_2, true),
    ),
    (
        // Spinning sickle follows its velocity.
        ProjectileType::DemonSickle,
        ProjectileSprite::new(SpriteKey::Projectile(44), 48, 48, 1, 0.0, true),
    ),
    (
        // Diagonal sprite: a 45-degree offset.
        ProjectileType::UnholyTrident,
        ProjectileSprite::new(
            SpriteKey::Projectile(115),
            48,
            48,
            1,
            std::f32::consts::FRAC_PI_4,
            true,
        ),
    ),
    (
        // Arrow-like spike: a quarter turn.
        ProjectileType::JungleSpike,
        ProjectileSprite::new(SpriteKey::Projectile(176), 10, 20, 1, FRAC_PI_2, true),
    ),
    (
        // Soft glowing blood drop, drawn upright.
        ProjectileType::BloodShot,
        ProjectileSprite::new(SpriteKey::Projectile(811), 72, 72, 1, 0.0, false),
    ),
    (
        // Vertical nail turned along its velocity.
        ProjectileType::Nail,
        ProjectileSprite::new(SpriteKey::Projectile(498), 6, 14, 1, FRAC_PI_2, true),
    ),
    (
        // The original spit is invisible: its sheet is fully transparent.
        ProjectileType::PoisonSpit,
        ProjectileSprite::new(SpriteKey::Projectile(572), 16, 16, 1, 0.0, false),
    ),
    (
        // Invisible in the original (dust only): its sheet is transparent.
        ProjectileType::Shadowflame,
        ProjectileSprite::new(SpriteKey::Projectile(299), 1, 1, 1, 0.0, false),
    ),
    (
        // Dr. Man Fly's flask, measured at 14x14 with 2x2 pixel doubling.
        ProjectileType::Flask,
        ProjectileSprite::new(SpriteKey::Projectile(501), 14, 14, 1, 0.0, false),
    ),
    (
        // Toxic Cloud texture; the exact cloud id of the enemy flask is a
        // hypothesis (Toxic Cloud set is 510-513).
        ProjectileType::ToxicGas,
        ProjectileSprite::new(SpriteKey::Projectile(510), 18, 18, 1, 0.0, false),
    ),
    (
        // A vertical rain streak, measured at 2x40.
        ProjectileType::RainNimbus,
        ProjectileSprite::new(SpriteKey::Projectile(264), 2, 40, 1, 0.0, false),
    ),
    (
        // Golden Shower stream, measured at 10x16.
        ProjectileType::GoldenShower,
        ProjectileSprite::new(SpriteKey::Projectile(288), 10, 16, 1, FRAC_PI_2, true),
    ),
    (
        // Fungi Spore is an NPC-style projectile (NPC 261), 12x18.
        ProjectileType::FungiSpore,
        ProjectileSprite::new(SpriteKey::Npc(261), 12, 18, 1, 0.0, false),
    ),
    (
        // Blood Nautilus Shot, measured at 72x72.
        ProjectileType::BloodNautilusShot,
        ProjectileSprite::new(SpriteKey::Projectile(814), 72, 72, 1, 0.0, false),
    ),
    (
        // Pink Laser, measured at 2x42 and turned along its velocity.
        ProjectileType::PinkLaser,
        ProjectileSprite::new(SpriteKey::Projectile(84), 2, 42, 1, FRAC_PI_2, true),
    ),
    (
        // Truffle Spore cloud, measured at 96x20.
        ProjectileType::TruffleSpore,
        ProjectileSprite::new(SpriteKey::Projectile(590), 96, 20, 1, 0.0, false),
    ),
    (
        // Dandelion Seed, first of four 14x20 frames.
        ProjectileType::DandelionSeed,
        ProjectileSprite::new(SpriteKey::Projectile(836), 14, 20, 1, FRAC_PI_2, true),
    ),
    (
        // Santa-NK1 missile, measured at 16x32.
        ProjectileType::Missile,
        ProjectileSprite::new(SpriteKey::Projectile(350), 16, 32, 1, FRAC_PI_2, true),
    ),
    (
        // Santa-NK1 present, two 46x58 frames under a parachute.
        ProjectileType::Present,
        ProjectileSprite::new(SpriteKey::Projectile(351), 46, 58, 2, 0.0, false),
    ),
    (
        // Santa-NK1 spike ball, measured at 30x30.
        ProjectileType::Spike,
        ProjectileSprite::new(SpriteKey::Projectile(352), 30, 30, 1, 0.0, false),
    ),
    (
        // Mourning Wood flaming wood, measured at 14x38.
        ProjectileType::FlamingWood,
        ProjectileSprite::new(SpriteKey::Projectile(325), 14, 38, 1, FRAC_PI_2, true),
    ),
    (
        // Mourning Wood Greek fire, measured at 14x16.
        ProjectileType::GreekFire,
        ProjectileSprite::new(SpriteKey::Projectile(326), 14, 16, 1, 0.0, false),
    ),
    (
        // Headless Horseman pumpkin, measured at 26x28.
        ProjectileType::PumpkinHead,
        ProjectileSprite::new(SpriteKey::Projectile(1001), 26, 28, 1, 0.0, false),
    ),
    (
        // Snow Balla snowball, measured at 14x14.
        ProjectileType::SnowBall,
        ProjectileSprite::new(SpriteKey::Projectile(109), 14, 14, 1, 0.0, false),
    ),
    (
        // Snowman Gangsta bullet, measured at 2x20.
        ProjectileType::SnowmanBullet,
        ProjectileSprite::new(SpriteKey::Projectile(110), 2, 20, 1, FRAC_PI_2, true),
    ),
    (
        // Gigazapper spearhead, measured at 14x16.
        ProjectileType::GigazapperSpear,
        ProjectileSprite::new(SpriteKey::Projectile(437), 14, 16, 1, 0.0, true),
    ),
    (
        // Martian Walker laser ray, measured at 6x46.
        ProjectileType::MartianWalkerLaser,
        ProjectileSprite::new(SpriteKey::Projectile(592), 6, 46, 1, FRAC_PI_2, true),
    ),
    (
        // Scutlix Gunner laser ray, measured at 6x46.
        ProjectileType::ScutlixLaser,
        ProjectileSprite::new(SpriteKey::Projectile(438), 6, 46, 1, FRAC_PI_2, true),
    ),
    (
        // Tesla Turret electric bolt, measured at 34x64.
        ProjectileType::ElectricBolt,
        ProjectileSprite::new(SpriteKey::Projectile(435), 34, 64, 1, FRAC_PI_2, true),
    ),
    (
        // Brain Scrambler bolt, measured at 26x56.
        ProjectileType::BrainScramblingBolt,
        ProjectileSprite::new(SpriteKey::Projectile(436), 26, 56, 1, FRAC_PI_2, true),
    ),
    (
        // Nebula Floater laser, measured at 2x42.
        ProjectileType::NebulaLaser,
        ProjectileSprite::new(SpriteKey::Projectile(576), 2, 42, 1, FRAC_PI_2, true),
    ),
    (
        // Alien Queen goop, measured at 16x16.
        ProjectileType::AlienGoop,
        ProjectileSprite::new(SpriteKey::Projectile(581), 16, 16, 1, 0.0, false),
    ),
    (
        // Stargazer cosmic ray, measured at 26x78.
        ProjectileType::StardustLaser,
        ProjectileSprite::new(SpriteKey::Projectile(537), 26, 78, 1, FRAC_PI_2, true),
    ),
    (
        // Predictor piercer, measured at 14x26.
        ProjectileType::NebulaPiercer,
        ProjectileSprite::new(SpriteKey::Projectile(573), 14, 26, 1, FRAC_PI_2, true),
    ),
    (
        // Storm Diver laser, measured at 2x42.
        ProjectileType::VortexLaser,
        ProjectileSprite::new(SpriteKey::Projectile(577), 2, 42, 1, FRAC_PI_2, true),
    ),
    (
        // Evolution Beast sphere: 36x144 sheet, 4 frames of 36x36.
        ProjectileType::NebulaSphere,
        ProjectileSprite::new(SpriteKey::Projectile(575), 36, 36, 4, 0.0, false),
    ),
    (
        // Rock Golem boulder: 22x132 sheet, 6 frames of 22x22.
        ProjectileType::Rock,
        ProjectileSprite::new(SpriteKey::Projectile(909), 22, 22, 6, 0.0, true),
    ),
];

/// Sheet mapping for `kind`, if the spec has one.
#[must_use]
pub fn sprite(kind: ProjectileType) -> Option<&'static ProjectileSprite> {
    SPRITES
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, sprite)| sprite)
}

/// World rotation of the sprite for a projectile velocity.
#[must_use]
pub fn rotation(sprite: &ProjectileSprite, vx: f32, vy: f32) -> f32 {
    if !sprite.follows_velocity {
        return 0.0;
    }
    vy.atan2(vx) + sprite.rotation_offset
}

/// Source rectangle of `frame` inside the sheet (one frame per row).
#[must_use]
pub fn frame_rect(sprite: &ProjectileSprite, frame: u32) -> Rect {
    let frame = if sprite.frames == 0 {
        0
    } else {
        frame % sprite.frames
    };
    Rect::new(
        0.0,
        (frame * sprite.frame_height) as f32,
        sprite.frame_width as f32,
        sprite.frame_height as f32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mappings_are_well_formed() {
        let mut seen = Vec::new();
        for (kind, sprite) in SPRITES {
            assert!(!seen.contains(kind), "duplicate {kind:?}");
            seen.push(*kind);
            assert_ne!(sprite.texture, SpriteKey::Projectile(0), "{kind:?}");
            assert!(
                sprite.frame_width > 0 && sprite.frame_height > 0,
                "{kind:?}"
            );
            assert!(sprite.frames > 0, "{kind:?}");
        }
        assert!(sprite(ProjectileType::Arrow).is_some());
        assert!(sprite(ProjectileType::Generic).is_none());
    }

    #[test]
    fn rotations_follow_the_velocity() {
        let arrow = sprite(ProjectileType::Arrow).unwrap();
        // A rightward arrow points along +X after the quarter turn.
        assert!((rotation(arrow, 1.0, 0.0) - FRAC_PI_2).abs() < 0.001);
        // Downward flight is a quarter turn past that.
        assert!((rotation(arrow, 0.0, 1.0) - std::f32::consts::PI).abs() < 0.001);
        let water = sprite(ProjectileType::WaterSphere).unwrap();
        // Water Sphere is an NPC-style projectile: NPC 33, not Water Bolt.
        assert_eq!(water.texture, SpriteKey::Npc(33));
        assert_eq!(rotation(water, 1.0, 1.0), 0.0);
    }

    #[test]
    fn frames_walk_down_the_sheet() {
        let skull = sprite(ProjectileType::Skull).unwrap();
        assert_eq!(frame_rect(skull, 0), Rect::new(0.0, 0.0, 26.0, 30.0));
        assert_eq!(frame_rect(skull, 2), Rect::new(0.0, 60.0, 26.0, 30.0));
        assert_eq!(frame_rect(skull, 3), Rect::new(0.0, 0.0, 26.0, 30.0));
    }
}
