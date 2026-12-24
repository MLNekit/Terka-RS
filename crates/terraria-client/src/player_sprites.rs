//! Default player sprite composition and animation.
//!
//! Part textures, the 40x56 cell, the frame tables and the layer order follow
//! `docs/specs/player_sprites.md`. The walk cycle, jump pose, hair lag and both
//! arms are wired; shoulder sleeves and the held item are not.

// Sprite cells are small pixel counts converted to world f32 positions.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_entities::buffs::BuffKind;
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
/// Front hand center inside the 40x56 cell for body frames 0..=4, matching
/// the original's hand offset table: neutral, up, up-forward, forward, down.
const HAND_POSITIONS: [(f32, f32); 5] = [
    (12.0, 39.0),
    (10.0, 20.0),
    (25.0, 20.0),
    (27.0, 34.0),
    (25.0, 39.0),
];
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
const ARM_X: [u32; 20] = [2, 3, 4, 5, 6, 2, 3, 4, 4, 4, 4, 3, 3, 3, 5, 6, 6, 5, 3, 3];

/// Pose of an item-use animation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UsePose {
    /// Swing or shoot: the body frame comes from the item style.
    #[default]
    Standard,
    /// Potion drink: neutral body, composite front arm.
    Drink,
    /// Food: body frame 3, both arms composite.
    Eat,
}

/// Item-use animation of the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemAnimation {
    /// Remaining fraction: `1.0` right after use, `0.0` at the end.
    pub phase: f32,
    /// Aim direction from the player to the cursor.
    pub aim: (f32, f32),
    /// Whether the item shoots (bows, guns) instead of swinging.
    pub shoot: bool,
    /// Which special pose the item uses.
    pub pose: UsePose,
}

impl ItemAnimation {
    /// Body frame of the use pose (0..=4).
    #[must_use]
    fn frame(&self, facing: f32) -> u32 {
        match self.pose {
            UsePose::Drink => 0,
            UsePose::Standard if self.shoot => {
                let rotation = self.aim.1.atan2(self.aim.0 * facing);
                if rotation < -0.75 {
                    2
                } else if rotation > 0.6 {
                    4
                } else {
                    3
                }
            }
            UsePose::Standard if self.phase > 2.0 / 3.0 => 1,
            UsePose::Standard if self.phase > 1.0 / 3.0 => 2,
            // Eat and the end of the swing share the forward pose.
            UsePose::Eat | UsePose::Standard => 3,
        }
    }

    /// Rotation of the held item in world radians.
    #[must_use]
    fn item_rotation(&self, facing: f32) -> f32 {
        match self.pose {
            UsePose::Drink => {
                let t = ((1.0 - self.phase) / 0.7).clamp(0.0, 1.0);
                t * -facing * 2.0 + 0.7 * facing
            }
            UsePose::Eat => 0.0,
            UsePose::Standard if self.shoot => self.aim.1.atan2(self.aim.0),
            UsePose::Standard => facing * ((self.phase - 0.5) * -3.5 - 0.3),
        }
    }

    /// Rotation of the composite arm in radians.
    ///
    /// For a drink, `t` runs 0..=1 over the first 70% of the animation.
    #[must_use]
    fn arm_rotation(&self, facing: f32) -> f32 {
        match self.pose {
            UsePose::Drink => {
                let t = ((1.0 - self.phase) / 0.7).clamp(0.0, 1.0);
                facing * (-std::f32::consts::PI / 5.0 - 2.0 * std::f32::consts::PI / 5.0 * t)
            }
            UsePose::Eat => -std::f32::consts::FRAC_PI_2 * facing,
            UsePose::Standard => 0.0,
        }
    }

    /// Atlas row of the arm in the eat pose: the stretch stages.
    #[must_use]
    fn eat_stretch_row(&self) -> u32 {
        let progress = 1.0 - self.phase;
        if progress <= 0.25 {
            0
        } else if progress <= 0.5 {
            1
        } else if progress <= 0.75 {
            2
        } else {
            3
        }
    }

    /// Distance from the shoulder to the hand for a stretch row.
    #[must_use]
    fn stretch_length(row: u32) -> f32 {
        match row {
            0 => 10.0,
            1 => 8.0,
            2 => 6.0,
            _ => 4.0,
        }
    }
}

/// Front hand position of the composite arm, in world pixels.
///
/// `center` is the hitbox center, `rotation` the arm angle and `length` the
/// hand distance (10 for a full-length arm).
#[must_use]
fn composite_hand(center: (f32, f32), rotation: f32, facing: f32, length: f32) -> (f32, f32) {
    let phi = rotation + std::f32::consts::FRAC_PI_2;
    let (sin, cos) = phi.sin_cos();
    let (offset_x, extra) = if facing >= 0.0 {
        (-4.0, 3.0)
    } else {
        (4.0, -3.0)
    };
    (
        center.0 + cos * length + offset_x - sin * extra,
        center.1 + sin * length - 2.0 + cos * extra,
    )
}

/// Item position while drinking, from the hand and the hitbox center.
#[must_use]
fn drink_item_position(hand: (f32, f32), center: (f32, f32), facing: f32, t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let k = 1.5 + (1.2 - 1.5) * t;
    let s = 8.0 + (2.0 - 8.0) * t;
    (
        hand.0 + (k - 1.0) * (hand.0 - center.0) + facing * s,
        hand.1 + (k - 1.0) * (hand.1 - center.1),
    )
}

/// Visual state of a player, independent of its position.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerLook {
    /// Held item texture id, drawn in the front hand.
    pub held: Option<u16>,
    /// Item-use animation, when one is playing.
    pub animation: Option<ItemAnimation>,
    /// Elapsed animation ticks.
    pub ticks: u64,
    /// Whether debuffs strain the eyes.
    pub strained: bool,
    /// Hold style of the held item (`ItemHoldStyleID`).
    pub hold_style: u8,
}

/// Body frame of a hold style, when it changes the pose.
///
/// From the spec: `HoldFront`, `HoldHeavy` and `HoldGuitar` use frame 3,
/// `HoldUp` frame 2, `HoldGolfClub` frame 0 and `HoldRadio` frame 11.
/// `HoldLamp`, `HoldOrb` and `DrinkLiquid` use special composite arms that
/// are not modelled.
#[must_use]
fn hold_frame(style: u8) -> Option<u32> {
    match style {
        1 | 3 | 5 => Some(3),
        2 => Some(2),
        4 => Some(0),
        7 => Some(11),
        _ => None,
    }
}

/// Hold style of a prototype item.
///
/// Only the Torch is identified so far (`HoldFront`); everything else is
/// held with the default pose until the item table carries hold styles.
#[must_use]
fn hold_style(item: u16) -> u8 {
    match item {
        2 => 1, // Torch
        _ => 0,
    }
}

/// Eye blink frame of `ticks`: 0 open, 1 half, 2 closed.
///
/// The normal blink is a 240-tick cycle: open for 234 ticks, then half,
/// closed and half for two ticks each. While strained (poisoned, on fire and
/// related debuffs) the original uses a 120-tick cycle, closed for its first
/// 20 ticks and half-closed otherwise. Blindness is not modelled.
#[must_use]
fn blink_frame(ticks: u64, strained: bool) -> u32 {
    if strained {
        return if ticks % 120 < 20 { 2 } else { 1 };
    }
    match ticks % 240 {
        234..=235 | 238..=239 => 1,
        236..=237 => 2,
        _ => 0,
    }
}

/// Animation frames of one player pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pose {
    /// Head, eyes, torso and arms.
    body: u32,
    /// Legs, pants and shoes.
    legs: u32,
    /// Hair, lagging behind the body.
    hair: u32,
    /// Eye lid frame.
    blink: u32,
}

impl Pose {
    /// Pose of a player standing, walking, airborne or using an item.
    fn new(on_ground: bool, vx: f32, x: f32, look: &PlayerLook, facing: f32) -> Self {
        let legs = if !on_ground {
            JUMP_FRAME
        } else if vx.abs() > 1.0 {
            let span = WALK_END - WALK_START + 1;
            WALK_START + ((x.abs() / WALK_PIXELS_PER_FRAME) as u32 % span)
        } else {
            0
        };
        let body = look
            .animation
            .map(|animation| animation.frame(facing))
            .or_else(|| hold_frame(look.hold_style))
            .unwrap_or(legs);
        Self {
            body,
            legs,
            hair: hair_frame(body),
            blink: blink_frame(look.ticks, look.strained),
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

/// Back-arm layers: skin and hand, offset away from the facing direction.
fn back_arm(pose: Pose, facing: f32) -> [Layer; 2] {
    let arm = arm_cell(pose.body);
    let cell = (arm.0, arm.1 + 2);
    let offset = (6.0 * facing, 2.0);
    [
        Layer::new("Player_0_7", cell, offset),
        Layer::new("Player_0_5", cell, offset),
    ]
}

/// Front-arm layers: skin, hand, then the shoulder sleeve over them.
fn front_arm(pose: Pose, facing: f32) -> [Layer; 5] {
    let cell = arm_cell(pose.body);
    let offset = (-5.0 * facing, 0.0);
    [
        Layer::new("Player_0_7", cell, offset),
        Layer::new("Player_0_9", cell, offset),
        Layer::new("Player_0_8", (0, 1), (0.0, 0.0)),
        Layer::new("Player_0_13", (0, 1), (0.0, 0.0)),
        Layer::new("Player_0_6", (0, 1), (0.0, 0.0)),
    ]
}

/// Body layers of one pose, back to front, without the arms.
fn layers(pose: Pose) -> Vec<Layer> {
    let torso = torso_cell(pose.body);
    vec![
        Layer::new("Player_Hair_1", (0, pose.hair), (0.0, 0.0)),
        Layer::new("Player_0_10", (0, pose.legs), (0.0, 0.0)),
        Layer::new("Player_0_11", (0, pose.legs), (0.0, 0.0)),
        Layer::new("Player_0_12", (0, pose.legs), (0.0, 0.0)),
        // Back shoulder sleeves share the torso layer and have no offset.
        Layer::new("Player_0_4", (1, 1), (0.0, 0.0)),
        Layer::new("Player_0_6", (1, 1), (0.0, 0.0)),
        Layer::new("Player_0_3", torso, (0.0, 0.0)),
        Layer::new("Player_0_4", torso, (0.0, 0.0)),
        Layer::new("Player_0_6", torso, (0.0, 0.0)),
        Layer::new("Player_0_0", (0, pose.body), (0.0, 0.0)),
        Layer::new("Player_0_1", (0, pose.body), (0.0, 0.0)),
        Layer::new("Player_0_2", (0, pose.body), (0.0, 0.0)),
        Layer::new("Player_0_15", (0, pose.blink), (0.0, 0.0)),
        Layer::new("Player_Hair_1", (0, pose.hair), (0.0, 0.0)),
    ]
}

/// Sprite cell of a player with `bounds` as its hitbox.
#[must_use]
fn cell(bounds: Rect) -> Rect {
    Rect::new(bounds.x + OFFSET_X, bounds.y + OFFSET_Y, CELL, CELL_HEIGHT)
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
#[must_use]
pub fn player_sprites(
    player: &Player,
    held: Option<u16>,
    animation: Option<ItemAnimation>,
    ticks: u64,
    lighting: &Lighting,
) -> Vec<EntitySprite> {
    let buffs = player.buffs();
    let look = PlayerLook {
        held,
        animation,
        ticks,
        strained: buffs.is_active(BuffKind::OnFire) || buffs.is_active(BuffKind::Poisoned),
        hold_style: held.map_or(0, hold_style),
    };
    sprites_for(
        player.bounds(),
        player.facing(),
        player.on_ground(),
        player.vx(),
        player.x(),
        &look,
        lighting,
    )
}

/// Sprites for any player-shaped entity, such as a remote player.
#[must_use]
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn sprites_for(
    bounds: Rect,
    facing: f32,
    on_ground: bool,
    vx: f32,
    x: f32,
    look: &PlayerLook,
    lighting: &Lighting,
) -> Vec<EntitySprite> {
    let cell = cell(bounds);
    let tint = lighting.tint(
        (bounds.x / 16.0).max(0.0) as usize,
        (bounds.y / 16.0).max(0.0) as usize,
    );
    let pose = Pose::new(on_ground, vx, x, look, facing);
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
        rotation: 0.0,
        pivot: (0.0, 0.0),
    };
    let center = (
        bounds.x + bounds.width / 2.0,
        bounds.y + bounds.height / 2.0,
    );
    let composite = look
        .animation
        .filter(|animation| animation.pose != UsePose::Standard);
    let stretch_row = composite.map(|animation| {
        if animation.pose == UsePose::Eat {
            animation.eat_stretch_row()
        } else {
            0
        }
    });
    // While eating, the back arm is a single turned frame; otherwise it is
    // the usual skin and hand.
    let mut sprites: Vec<EntitySprite> = Vec::new();
    if let Some(animation) = composite.filter(|animation| animation.pose == UsePose::Eat) {
        let row = stretch_row.unwrap_or(0);
        sprites.push(EntitySprite {
            texture: SpriteKey::PlayerPart("Player_0_7"),
            bounds: cell,
            source: Some(source((5, row))),
            flip_x: facing < 0.0,
            tint,
            natural_size: false,
            rotation: animation.arm_rotation(facing),
            pivot: (cell.x + 20.0 + 6.0 * facing, cell.y + 30.0),
        });
    } else {
        sprites.extend(back_arm(pose, facing).into_iter().map(sprite_of));
    }
    sprites.extend(layers(pose).into_iter().map(sprite_of));
    if let Some(icon) = look.held {
        let hand = if let Some(animation) = composite {
            composite_hand(
                center,
                animation.arm_rotation(facing),
                facing,
                stretch_row.map_or(10.0, ItemAnimation::stretch_length),
            )
        } else {
            let hand = HAND_POSITIONS
                .get(pose.body as usize)
                .copied()
                .unwrap_or(HAND_POSITIONS[0]);
            // The mirrored hand sits on the other side of the cell.
            let hand_x = if facing < 0.0 { CELL - hand.0 } else { hand.0 };
            (cell.x + FRONT_ARM_X * facing + hand_x, cell.y + hand.1)
        };
        let position = match composite {
            Some(animation) if animation.pose == UsePose::Drink => {
                let t = ((1.0 - animation.phase) / 0.7).clamp(0.0, 1.0);
                drink_item_position(hand, center, facing, t)
            }
            // Food is held just past the hand.
            Some(_) => (hand.0 + facing * 8.0, hand.1 - 4.0),
            None => hand,
        };
        sprites.push(EntitySprite {
            texture: SpriteKey::Item(icon),
            bounds: Rect::new(position.0, position.1, 0.0, 0.0),
            source: None,
            flip_x: false,
            tint,
            natural_size: true,
            rotation: look
                .animation
                .map_or(0.0, |animation| animation.item_rotation(facing)),
            pivot: position,
        });
    }
    if let Some(animation) = composite {
        // One composite arm frame, turned from the shoulder to the mouth.
        let row = stretch_row.unwrap_or(0);
        let cell_index = if animation.pose == UsePose::Eat {
            (5, row)
        } else {
            (2, 0)
        };
        sprites.push(EntitySprite {
            texture: SpriteKey::PlayerPart("Player_0_7"),
            bounds: cell,
            source: Some(source(cell_index)),
            flip_x: facing < 0.0,
            tint,
            natural_size: false,
            rotation: animation.arm_rotation(facing),
            pivot: (cell.x + 20.0 - 5.0 * facing, cell.y + 28.0),
        });
    } else {
        sprites.extend(front_arm(pose, facing).into_iter().map(sprite_of));
    }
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
            &PlayerLook {
                held: Some(39),
                ..PlayerLook::default()
            },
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
        let standing = Pose::new(true, 0.0, 0.0, &PlayerLook::default(), 1.0);
        assert_eq!(
            standing,
            Pose {
                body: 0,
                legs: 0,
                hair: 0,
                blink: 0
            }
        );
        let jumping = Pose::new(false, 0.0, 0.0, &PlayerLook::default(), 1.0);
        assert_eq!(jumping.body, JUMP_FRAME);
        assert_eq!(jumping.hair, 0);
        for x in [8.0, 80.0, 800.0] {
            let walking = Pose::new(true, 40.0, x, &PlayerLook::default(), 1.0);
            assert!((WALK_START..=WALK_END).contains(&walking.body));
            assert_eq!(walking.legs, walking.body);
        }
    }

    #[test]
    fn swing_poses_run_through_frames_one_to_three() {
        let swing = |phase| ItemAnimation {
            phase,
            aim: (1.0, 0.0),
            shoot: false,
            pose: UsePose::Standard,
        };
        assert_eq!(swing(1.0).frame(1.0), 1);
        assert_eq!(swing(0.5).frame(1.0), 2);
        assert_eq!(swing(0.1).frame(1.0), 3);
        // The item starts behind and ends in front of the player.
        assert!(swing(1.0).item_rotation(1.0) < -2.0);
        assert!(swing(0.0).item_rotation(1.0) > 1.4);
        // Legs keep their own pose while using an item.
        let pose = Pose::new(
            true,
            40.0,
            80.0,
            &PlayerLook {
                animation: Some(swing(0.5)),
                ..PlayerLook::default()
            },
            1.0,
        );
        assert_eq!(pose.body, 2);
        assert!((WALK_START..=WALK_END).contains(&pose.legs));
    }

    #[test]
    fn shoot_poses_follow_the_aim() {
        let shoot = |aim| ItemAnimation {
            phase: 0.5,
            aim,
            shoot: true,
            pose: UsePose::Standard,
        };
        assert_eq!(shoot((1.0, 0.0)).frame(1.0), 3);
        assert_eq!(shoot((0.0, -1.0)).frame(1.0), 2);
        assert_eq!(shoot((0.0, 1.0)).frame(1.0), 4);
        // A left-facing player aiming up still raises the arm.
        assert_eq!(shoot((0.0, -1.0)).frame(-1.0), 2);
    }

    #[test]
    fn the_eyes_blink_briefly() {
        assert_eq!(blink_frame(0, false), 0);
        assert_eq!(blink_frame(234, false), 1);
        assert_eq!(blink_frame(236, false), 2);
        assert_eq!(blink_frame(238, false), 1);
        assert_eq!(blink_frame(240, false), 0);
        // The cycle repeats every four seconds.
        assert_eq!(blink_frame(240 + 236, false), 2);
        // Strained eyes: closed for 20 of every 120 ticks, half otherwise.
        assert_eq!(blink_frame(0, true), 2);
        assert_eq!(blink_frame(19, true), 2);
        assert_eq!(blink_frame(20, true), 1);
        assert_eq!(blink_frame(120, true), 2);
    }

    #[test]
    fn the_drink_hand_follows_the_composite_arm() {
        let drink = ItemAnimation {
            phase: 1.0,
            aim: (1.0, 0.0),
            shoot: false,
            pose: UsePose::Drink,
        };
        // t = 0, facing right: the hand sits below-left of the center.
        let hand = composite_hand((0.0, 0.0), drink.arm_rotation(1.0), 1.0, 10.0);
        assert!((hand.0 - -0.55).abs() < 0.01, "{hand:?}");
        assert!((hand.1 - 7.85).abs() < 0.01, "{hand:?}");
        // The item is pushed out from the hand along the facing direction.
        let item = drink_item_position(hand, (0.0, 0.0), 1.0, 0.0);
        assert!((item.0 - hand.0 - 7.725).abs() < 0.01, "{item:?}");
        assert!((item.1 - hand.1 - 3.925).abs() < 0.01, "{item:?}");
        // Drinking keeps the neutral body frame and swings the item.
        assert_eq!(drink.frame(1.0), 0);
        assert!(drink.item_rotation(1.0) > 0.6);
        let done = ItemAnimation {
            phase: 0.0,
            ..drink
        };
        assert!(done.item_rotation(1.0) < -1.2);
    }

    #[test]
    fn the_eat_pose_shortens_the_arm() {
        let eat = |phase| ItemAnimation {
            phase,
            aim: (1.0, 0.0),
            shoot: false,
            pose: UsePose::Eat,
        };
        // Progress p = 1 - phase selects the stretch stage.
        assert_eq!(eat(1.0).eat_stretch_row(), 0);
        assert_eq!(eat(0.6).eat_stretch_row(), 1);
        assert_eq!(eat(0.4).eat_stretch_row(), 2);
        assert_eq!(eat(0.1).eat_stretch_row(), 3);
        assert_eq!(ItemAnimation::stretch_length(0), 10.0);
        assert_eq!(ItemAnimation::stretch_length(3), 4.0);
        assert_eq!(eat(0.5).frame(1.0), 3);
        assert!((eat(0.5).arm_rotation(1.0) + std::f32::consts::FRAC_PI_2).abs() < 0.001);
    }

    #[test]
    fn hold_styles_change_the_pose() {
        assert_eq!(hold_frame(1), Some(3)); // torch held forward
        assert_eq!(hold_frame(2), Some(2));
        assert_eq!(hold_frame(4), Some(0));
        assert_eq!(hold_frame(7), Some(11));
        assert_eq!(hold_frame(0), None);
        assert_eq!(hold_style(2), 1); // Torch
        assert_eq!(hold_style(1), 0);
        let torch = PlayerLook {
            hold_style: 1,
            ..PlayerLook::default()
        };
        assert_eq!(Pose::new(true, 0.0, 0.0, &torch, 1.0).body, 3);
        // An active item animation wins over the hold style.
        let swinging = PlayerLook {
            hold_style: 1,
            animation: Some(ItemAnimation {
                phase: 0.9,
                aim: (1.0, 0.0),
                shoot: false,
                pose: UsePose::Standard,
            }),
            ..PlayerLook::default()
        };
        assert_eq!(Pose::new(true, 0.0, 0.0, &swinging, 1.0).body, 1);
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
        let pose = Pose {
            body: 7,
            legs: 7,
            hair: 1,
            blink: 0,
        };
        let right = (back_arm(pose, 1.0), front_arm(pose, 1.0));
        let left = (back_arm(pose, -1.0), front_arm(pose, -1.0));
        assert_eq!(right.0[0].offset, (6.0, 2.0));
        assert_eq!(left.0[0].offset, (-6.0, 2.0));
        assert_eq!(right.1[0].offset, (-5.0, 0.0));
        assert_eq!(left.1[0].offset, (5.0, 0.0));
    }

    #[test]
    fn shoulder_sleeves_wrap_the_arms() {
        let pose = Pose {
            body: 0,
            legs: 0,
            hair: 0,
            blink: 0,
        };
        let list = layers(pose);
        let back_shoulder = list
            .iter()
            .position(|layer| layer.stem == "Player_0_4" && layer.cell == (1, 1))
            .expect("back shoulder sleeve");
        let torso = list
            .iter()
            .position(|layer| layer.stem == "Player_0_3")
            .expect("torso");
        assert!(back_shoulder < torso, "back shoulder under the torso");
        // The front sleeve belongs to the front arm and covers it.
        let front = front_arm(pose, 1.0);
        let hand = front
            .iter()
            .position(|layer| layer.stem == "Player_0_9")
            .expect("front hand");
        let sleeve = front
            .iter()
            .position(|layer| layer.stem == "Player_0_8")
            .expect("front shoulder sleeve");
        assert!(sleeve > hand, "front shoulder over the front arm");
    }

    #[test]
    fn hair_is_drawn_behind_and_in_front() {
        let list = layers(Pose {
            body: 0,
            legs: 0,
            hair: 0,
            blink: 0,
        });
        let is_hair = |layer: &Layer| layer.stem == "Player_Hair_1";
        assert_eq!(list.iter().position(is_hair), Some(0));
        assert!(
            list.iter()
                .rposition(is_hair)
                .is_some_and(|index| index > 5)
        );
    }
}
