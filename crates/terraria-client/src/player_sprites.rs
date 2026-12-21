//! Default player sprite composition.
//!
//! Part textures, the 40x56 cell and the layer order follow
//! `docs/specs/player_sprites.md`. Only the standing frame is wired so far:
//! every part samples frame 0 of its sheet.

use terraria_core::Rect;
use terraria_entities::player::Player;
use terraria_world::lighting::Lighting;

use crate::render::{EntitySprite, SpriteKey};

/// Sprite cell width in pixels.
const CELL: f32 = 40.0;
/// Sprite cell height in pixels.
const CELL_HEIGHT: f32 = 56.0;
/// Horizontal offset of the cell from the hitbox's left edge.
const OFFSET_X: f32 = -10.0;
/// Vertical offset of the cell from the hitbox's top edge.
const OFFSET_Y: f32 = -10.0;

/// Standing-frame layers, back to front, as texture stems.
const LAYERS: &[&str] = &[
    "Player_0_10",  // leg skin
    "Player_0_11",  // pants
    "Player_0_12",  // shoes
    "Player_0_3",   // torso skin
    "Player_0_4",   // undershirt
    "Player_0_6",   // shirt
    "Player_0_0",   // head
    "Player_0_1",   // eye whites
    "Player_0_2",   // eyes
    "Player_Hair_1", // hair in front of the face
];

/// Sprite cell of a player with `bounds` as its hitbox.
#[must_use]
fn cell(bounds: Rect) -> Rect {
    Rect::new(
        bounds.x + OFFSET_X,
        bounds.y + OFFSET_Y,
        CELL,
        CELL_HEIGHT,
    )
}

/// Sprites of the player's standing frame, lit at the player's position.
#[must_use]
pub fn player_sprites(player: &Player, lighting: &Lighting) -> Vec<EntitySprite> {
    let bounds = player.bounds();
    let cell = cell(bounds);
    let tint = lighting.tint(
        (bounds.x / 16.0).max(0.0) as usize,
        (bounds.y / 16.0).max(0.0) as usize,
    );
    let flip_x = player.facing() < 0.0;
    LAYERS
        .iter()
        .map(|stem| EntitySprite {
            texture: SpriteKey::PlayerPart(stem),
            bounds: cell,
            source: Rect::new(0.0, 0.0, CELL, CELL_HEIGHT),
            flip_x,
            tint,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cell_overhangs_the_hitbox() {
        let bounds = Rect::new(100.0, 50.0, 20.0, 42.0);
        assert_eq!(cell(bounds), Rect::new(90.0, 40.0, 40.0, 56.0));
    }

    #[test]
    fn layers_are_unique_and_ordered() {
        let mut seen = Vec::new();
        for stem in LAYERS {
            assert!(!seen.contains(stem), "duplicate {stem}");
            seen.push(*stem);
        }
        // Legs first, then torso, then face, hair last.
        assert_eq!(LAYERS[0], "Player_0_10");
        assert!(LAYERS.iter().position(|s| *s == "Player_0_0").unwrap()
            < LAYERS.iter().position(|s| *s == "Player_0_2").unwrap());
        assert_eq!(LAYERS[LAYERS.len() - 1], "Player_Hair_1");
    }
}
