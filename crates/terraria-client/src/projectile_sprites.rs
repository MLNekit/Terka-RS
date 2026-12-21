//! Terraria projectile sheet mapping.
//!
//! Texture ids and sheet sizes come from `docs/specs/projectiles.md`. Only
//! measured entries are listed; an unmapped projectile keeps the overlay.

// Frame coordinates are pixel counts converted to world f32 positions.
#![allow(clippy::cast_precision_loss)]

use std::f32::consts::FRAC_PI_2;

use terraria_core::Rect;
use terraria_entities::projectile::ProjectileType;

/// Sheet and drawing behavior of one projectile kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectileSprite {
    /// Terraria texture id (`Images/Projectile_<id>.xnb`).
    pub texture_id: u16,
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
        texture_id: u16,
        frame_width: u32,
        frame_height: u32,
        frames: u32,
        rotation_offset: f32,
        follows_velocity: bool,
    ) -> Self {
        Self {
            texture_id,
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
        ProjectileSprite::new(1, 14, 32, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::EyeLaser,
        ProjectileSprite::new(83, 2, 60, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::Feather,
        ProjectileSprite::new(38, 14, 24, 1, FRAC_PI_2, true),
    ),
    (
        ProjectileType::Stinger,
        ProjectileSprite::new(55, 10, 18, 1, FRAC_PI_2, true),
    ),
    (
        // Water Bolt spins on its own rather than following its velocity.
        ProjectileType::WaterSphere,
        ProjectileSprite::new(27, 16, 16, 1, 0.0, false),
    ),
    (
        ProjectileType::Skull,
        ProjectileSprite::new(270, 26, 30, 3, FRAC_PI_2, true),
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
            assert!(sprite.texture_id > 0, "{kind:?}");
            assert!(sprite.frame_width > 0 && sprite.frame_height > 0, "{kind:?}");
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
