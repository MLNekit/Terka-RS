//! Default player sprite composition and animation.
//!
//! Part textures, the 40x56 cell, the frame tables and the layer order follow
//! `docs/specs/player_sprites.md`. The walk cycle, jump pose, hair lag and both
//! arms are wired; shoulder sleeves and the held item are not.

// Sprite cells are small pixel counts converted to world f32 positions.
#![allow(clippy::cast_precision_loss)]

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
/// Front hand center inside the 40x56 cell, from the alpha bounds of the
/// `Player_0_9` cell (2,0): x 8..17, y 36..43.
const HAND: (f32, f32) = (12.5, 39.5);
/// Horizontal offset of the front arm layer in the cell.
const FRONT_ARM_X: f32 = -5.0;
/// Jump and fall pose frame.
const JUMP_FRAME: u32 = 5;
/// First walk-cycle frame.
const WALK_START: u32 = 7;
/// Last walk-cycle frame.
const WALK_END: u32 = 19;
/// Pixels travelled per walk frame.
const WALK_PIXELS_PER_FRAME: f32 = 5.0;
/// Atlas column of the front arm, indexed by body frame.
const ARM_X: [u32; 20] = [
    2, 3, 4, 5, 6, 2, 3, 4, 4, 4, 4, 3, 3, 3, 5, 6, 6, 5, 3, 3,
];

/// Animation frames of one player pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pose {
    /// Head, eyes, torso and arms.
    body: u32,
    /// Legs, pants and shoes.
    legs: u32,
    /// Hair, lagging behind the body.
    hair: u32,
}

impl Pose {
    /// Pose of a player standing, walking or airborne.
    fn new(on_ground: bool, vx: f32, x: f32) -> Self {
        let body = if !on_ground {
            JUMP_FRAME
        } else if vx.abs() > 1.0 {
            let span = WALK_END - WALK_START + 1;
            WALK_START + ((x.abs() / WALK_PIXELS_PER_FRAME) as u32 % span)
        } else {
            0
        };
        Self {
            body,
            legs: body,
            hair: hair_frame(body),
        }
    }
}

/// Hair frame lags the body frame: `clamp(bodyFrame − 6, 0, 13)`.
#[must_use]
fn hair_frame(body: u32) -> u32 {
    body.saturating_sub(6).min(13)
}

/// Atlas cell of the front arm at `body`.
#[must_use]
fn arm_cell(body: u32) -> (u32, u32) {
    let column = ARM_X[body as usize % ARM_X.len()];
    let row = u32::from(body > 4);
    (column, row)
}

/// Atlas cell of the torso at `body`.
#[must_use]
fn torso_cell(body: u32) -> (u32, u32) {
    if body == JUMP_FRAME { (1, 0) } else { (0, 0) }
}

/// One textured layer of the player sprite.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layer {
    /// Texture stem.
    stem: &'static str,
    /// Atlas cell in 40x56 cells.
    cell: (u32, u32),
    /// Offset from the cell's top-left when facing right, in pixels.
    offset: (f32, f32),
}

impl Layer {
    fn new(stem: &'static str, cell: (u32, u32), offset: (f32, f32)) -> Self {
        Self { stem, cell, offset }
    }
}

/// Layers of one pose, back to front.
///
/// Arm offsets change sign with the facing direction; the shoulder sleeve
/// pass and the held item are not included yet.
fn layers(pose: Pose, facing: f32) -> Vec<Layer> {
    let arm = arm_cell(pose.body);
    let back_arm = (arm.0, arm.1 + 2);
    let torso = torso_cell(pose.body);
    let back = (6.0 * facing, 2.0);
    let front = (-5.0 * facing, 0.0);
    vec![
        Layer::new("Player_Hair_1", (0, pose.hair), (0.0, 0.0)),
        Layer::new("Player_0_7", back_arm, back),
        Layer::new("Player_0_5", back_arm, back),
        Layer::new("Player_0_10", (0, pose.legs), (0.0, 0.0)),
        Layer::new("Player_0_11", (0, pose.legs), (0.0, 0.0)),
        Layer::new("Player_0_12", (0, pose.legs), (0.0, 0.0)),
        Layer::new("Player_0_3", torso, (0.0, 0.0)),
        Layer::new("Player_0_4", torso, (0.0, 0.0)),
        Layer::new("Player_0_6", torso, (0.0, 0.0)),
        Layer::new("Player_0_0", (0, pose.body), (0.0, 0.0)),
        Layer::new("Player_0_1", (0, pose.body), (0.0, 0.0)),
        Layer::new("Player_0_2", (0, pose.body), (0.0, 0.0)),
        Layer::new("Player_Hair_1", (0, pose.hair), (0.0, 0.0)),
        Layer::new("Player_0_7", arm, front),
        Layer::new("Player_0_9", arm, front),
    ]
}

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

/// Source rectangle of an atlas cell.
#[must_use]
fn source(cell: (u32, u32)) -> Rect {
    Rect::new(
        cell.0 as f32 * CELL,
        cell.1 as f32 * CELL_HEIGHT,
        CELL,
        CELL_HEIGHT,
    )
}

/// Sprites of the player's current pose, lit at the player's position.
///
/// `held` is the item texture id drawn in the front hand, if any.
#[must_use]
pub fn player_sprites(player: &Player, held: Option<u16>, lighting: &Lighting) -> Vec<EntitySprite> {
    sprites_for(
        player.bounds(),
        player.facing(),
        player.on_ground(),
        player.vx(),
        player.x(),
        held,
        lighting,
    )
}

/// Sprites for any player-shaped entity, such as a remote player.
#[must_use]
pub fn sprites_for(
    bounds: Rect,
    facing: f32,
    on_ground: bool,
    vx: f32,
    x: f32,
    held: Option<u16>,
    lighting: &Lighting,
) -> Vec<EntitySprite> {
    let cell = cell(bounds);
    let tint = lighting.tint(
        (bounds.x / 16.0).max(0.0) as usize,
        (bounds.y / 16.0).max(0.0) as usize,
    );
    let pose = Pose::new(on_ground, vx, x);
    let sprite_of = |layer: Layer| EntitySprite {
        texture: SpriteKey::PlayerPart(layer.stem),
        bounds: Rect::new(
            cell.x + layer.offset.0,
            cell.y + layer.offset.1,
            CELL,
            CELL_HEIGHT,
        ),
        source: Some(source(layer.cell)),
        flip_x: facing < 0.0,
        tint,
        natural_size: false,
    };
    // The original's default weapon order puts the item under the front arm.
    let mut ordered = layers(pose, facing);
    let front_arm = ordered.split_off(ordered.len() - 2);
    let mut sprites: Vec<EntitySprite> = ordered.into_iter().map(sprite_of).collect();
    if let Some(icon) = held {
        // The mirrored hand sits on the other side of the cell.
        let hand_x = if facing < 0.0 { CELL - HAND.0 } else { HAND.0 };
        sprites.push(EntitySprite {
            texture: SpriteKey::Item(icon),
            bounds: Rect::new(
                cell.x + FRONT_ARM_X * facing + hand_x,
                cell.y + HAND.1,
                0.0,
                0.0,
            ),
            source: None,
            flip_x: false,
            tint,
            natural_size: true,
        });
    }
    sprites.extend(front_arm.into_iter().map(sprite_of));
    sprites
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
    fn the_held_item_sits_under_the_front_arm() {
        let world = terraria_world::world::World::new(10, 10).unwrap();
        let lighting = Lighting::compute(&world, |_| false, |_| None);
        let sprites = sprites_for(
            Rect::new(0.0, 0.0, 20.0, 42.0),
            1.0,
            true,
            0.0,
            0.0,
            Some(39),
            &lighting,
        );
        let item = sprites
            .iter()
            .position(|sprite| sprite.texture == SpriteKey::Item(39))
            .expect("held item");
        let front_arm = sprites
            .iter()
            .rposition(|sprite| sprite.texture == SpriteKey::PlayerPart("Player_0_7"))
            .expect("front arm");
        assert!(front_arm > item, "the front arm covers the item");
    }

    #[test]
    fn poses_follow_movement() {
        let standing = Pose::new(true, 0.0, 0.0);
        assert_eq!(standing, Pose { body: 0, legs: 0, hair: 0 });
        let jumping = Pose::new(false, 0.0, 0.0);
        assert_eq!(jumping.body, JUMP_FRAME);
        assert_eq!(jumping.hair, 0);
        for x in [8.0, 80.0, 800.0] {
            let walking = Pose::new(true, 40.0, x);
            assert!((WALK_START..=WALK_END).contains(&walking.body));
            assert_eq!(walking.legs, walking.body);
        }
    }

    #[test]
    fn hair_clamps_the_lag() {
        assert_eq!(hair_frame(0), 0);
        assert_eq!(hair_frame(6), 0);
        assert_eq!(hair_frame(7), 1);
        assert_eq!(hair_frame(19), 13);
    }

    #[test]
    fn arm_cells_follow_the_atlas_table() {
        assert_eq!(arm_cell(0), (2, 0));
        assert_eq!(arm_cell(4), (6, 0));
        assert_eq!(arm_cell(5), (2, 1));
        assert_eq!(arm_cell(19), (3, 1));
        assert_eq!(torso_cell(5), (1, 0));
        assert_eq!(torso_cell(4), (0, 0));
    }

    #[test]
    fn layers_mirror_the_arm_offsets() {
        let pose = Pose { body: 7, legs: 7, hair: 1 };
        let right = layers(pose, 1.0);
        let left = layers(pose, -1.0);
        let back = |list: &[Layer]| list[1].offset;
        let front = |list: &[Layer]| list[list.len() - 1].offset;
        assert_eq!(back(&right), (6.0, 2.0));
        assert_eq!(back(&left), (-6.0, 2.0));
        assert_eq!(front(&right), (-5.0, 0.0));
        assert_eq!(front(&left), (5.0, 0.0));
    }

    #[test]
    fn hair_is_drawn_behind_and_in_front() {
        let list = layers(Pose { body: 0, legs: 0, hair: 0 }, 1.0);
        let is_hair = |layer: &Layer| layer.stem == "Player_Hair_1";
        assert_eq!(list.iter().position(is_hair), Some(0));
        assert!(list.iter().rposition(is_hair).is_some_and(|index| index > 5));
    }
}
