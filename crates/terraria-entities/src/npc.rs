//! Hostile NPC entities.
//!
//! The first implementation is a grounded walker: gravity, horizontal patrol,
//! wall reversal, life and contact damage. Specific Terraria NPC AI is added
//! per NPC type later.

// Physics coordinates are f32; tile indices are bounded by the world.
#![allow(clippy::cast_precision_loss)]

use terraria_core::{LiquidKind, Rect, SplitMix64};
use terraria_world::door::DOOR_CLOSED;
use terraria_world::world::World;

use crate::collision::{
    CollisionKind, TileRegistry, collision_kind, line_of_sight, rect_collision,
};
use crate::item::ItemStack;
use crate::loot::{LootEntry, LootTable};
use crate::player::Player;

const GRAVITY: f32 = 1500.0;
const MAX_FALL: f32 = 900.0;
const TILE: f32 = 16.0;
const WALK_SPEED: f32 = 60.0;
const MAX_SUBSTEP: f32 = 8.0;
const SLIME_HOP_SPEED: f32 = 90.0;
const SLIME_JUMP_SPEED: f32 = 300.0;
const SLIME_HOP_INTERVAL: f32 = 1.2;
const FLY_SPEED: f32 = 80.0;
const BAT_FLY_SPEED: f32 = 110.0;
const ZOMBIE_JUMP_SPEED: f32 = 320.0;
/// Skeleton acceleration (the original's 0.07 px/tick²).
const SKELETON_ACCEL: f32 = 252.0;
/// Skeleton walk speed (the original's 1 px/tick).
const SKELETON_MAX_SPEED: f32 = 60.0;
/// Skeleton jump speed (the original's 8 px/tick).
const SKELETON_JUMP_SPEED: f32 = 480.0;
/// Lower jump when there is a ceiling (the original's 7 px/tick).
const SKELETON_LOW_JUMP_SPEED: f32 = 420.0;
/// Face Monster walk speed (the original's 8 mph, about 1.5 px/tick).
const FACE_MONSTER_MAX_SPEED: f32 = 90.0;
/// Face Monster acceleration: not published, using the fighter default.
const FACE_MONSTER_ACCEL: f32 = 252.0;
/// Seconds between Antlion sand balls (the original's 200 ticks).
const ANTLION_INTERVAL: f32 = 200.0 / 60.0;
/// Antlion shooting range in pixels.
const ANTLION_RANGE: f32 = 30.0 * TILE;
/// Climbing speed along walls, in pixels per second.
const CLIMB_SPEED: f32 = 90.0;
/// Seconds between Corruptor Vile Spit shots (the original's 180 ticks).
const CORRUPTOR_INTERVAL: f32 = 3.0;
/// Swimming speed of fish, in pixels per second (not documented).
const SWIM_SPEED: f32 = 90.0;
/// Blue/Pink Jellyfish burst speed (the original's 7 px/tick).
const JELLYFISH_BURST: f32 = 420.0;
/// Green Jellyfish burst speed (the original's 9 px/tick).
const GREEN_JELLYFISH_BURST: f32 = 540.0;
/// Speed below which a Jellyfish bursts again.
const JELLYFISH_THRESHOLD: f32 = 12.0;
/// Shark swimming speed: faster than most players (exact value not published).
const SHARK_SWIM_SPEED: f32 = 150.0;
/// First Fire Imp teleport delay after spawning.
const IMP_FIRST_TELEPORT: f32 = 150.0 / 60.0;
/// Delay between later Fire Imp teleports.
const IMP_TELEPORT: f32 = 650.0 / 60.0;
/// Teleport delay forced by a hit.
const IMP_HIT_TELEPORT: f32 = 250.0 / 60.0;
/// Windup before the first burning sphere.
const IMP_FIRST_WINDUP: f32 = 120.0 / 60.0;
/// Windup before later burning spheres.
const IMP_WINDUP: f32 = 100.0 / 60.0;
/// Distance at which a Lost Girl reveals herself (the original's 12.5 tiles).
const LOST_GIRL_RANGE: f32 = 200.0;
/// Nymph walk speed (the original's 10 mph).
const NYMPH_MAX_SPEED: f32 = 120.0;
/// First Mimic jump's upward speed (the original's 4 px/tick).
const MIMIC_JUMP: f32 = 240.0;
/// Second Mimic jump's upward speed (the original's 8 px/tick).
const MIMIC_BIG_JUMP: f32 = 480.0;
/// Mimic disguise frame for the underground (Gold Chest) look.
const MIMIC_DISGUISE_FRAME: u32 = 6;
/// Mimic frame after the disguise in the underground group.
const MIMIC_ACTIVE_FRAME: u32 = 7;
/// Tortoise crawl speed in pixels per second (not documented).
const TORTOISE_WALK: f32 = 60.0;
/// Tortoise crawl acceleration.
const TORTOISE_ACCEL: f32 = 252.0;
/// Tortoise leap speed in pixels per second (not documented).
const TORTOISE_CHARGE_SPEED: f32 = 240.0;
/// Shell-in time before the leap.
const TORTOISE_RETRACT: f32 = 0.5;
/// Leap duration.
const TORTOISE_CHARGE_TIME: f32 = 1.5;
/// Time spent slowing down after the leap.
const TORTOISE_RECOVER: f32 = 0.5;
/// Default cooldown between leaps.
const TORTOISE_COOLDOWN: f32 = 6.67;
/// Cooldown with the target more than 12.5 tiles away and visible.
const TORTOISE_SHORT_COOLDOWN: f32 = 1.33;
/// Cooldown with the target more than 37.5 tiles away.
const TORTOISE_SHORTER_COOLDOWN: f32 = 0.61;
/// Giant Shelly walk speed.
const SHELLY_WALK: f32 = 60.0;
/// Giant Shelly walk acceleration.
const SHELLY_ACCEL: f32 = 252.0;
/// Giant Shelly rolling speed.
const SHELLY_CHARGE_SPEED: f32 = 240.0;
/// Seconds to pull into the shell.
const SHELLY_RETRACT: f32 = 1.0;
/// Seconds of rolling.
const SHELLY_CHARGE_TIME: f32 = 1.5;
/// Seconds to come out of the shell.
const SHELLY_RECOVER: f32 = 1.0;
/// Default cooldown between rolls.
const SHELLY_COOLDOWN: f32 = 6.67;
/// Cooldown with the target far away and visible.
const SHELLY_SHORT_COOLDOWN: f32 = 2.22;
/// Cooldown with the target very far away.
const SHELLY_SHORTER_COOLDOWN: f32 = 1.33;
/// Contact damage while walking.
const SHELLY_DAMAGE: i32 = 16;
/// Contact damage while rolling.
const SHELLY_ROLL_DAMAGE: i32 = 24;
/// Defense while walking.
const SHELLY_DEFENSE: i32 = 12;
/// Defense while rolling.
const SHELLY_ROLL_DEFENSE: i32 = 24;
/// Seconds between Diabolist teleports.
const DIABOLIST_TELEPORT_INTERVAL: f32 = 6.67;
/// Windup before each Inferno Bolt.
const DIABOLIST_BOLT_INTERVAL: f32 = 1.67;
/// Inferno Bolts per teleport.
const DIABOLIST_BOLTS: u8 = 3;
/// Seconds between Desert Spirit teleports.
const DESERT_SPIRIT_TELEPORT_INTERVAL: f32 = 6.0;
/// Windup before the first Desert Spirit's Curse.
const DESERT_SPIRIT_FIRST_SHOT: f32 = 4.0;
/// Windup between later curses.
const DESERT_SPIRIT_SHOT_INTERVAL: f32 = 0.5;
/// Curses per teleport.
const DESERT_SPIRIT_SHOTS: u8 = 5;
/// Teleport cooldown after a hit.
const DESERT_SPIRIT_HIT_COOLDOWN: f32 = 3.0;
/// Lamia walk speed (the original's 3 px/tick).
const LAMIA_MAX_SPEED: f32 = 180.0;
/// Lamia acceleration (the original's 0.07 px/tick²).
const LAMIA_ACCEL: f32 = 252.0;
/// Ice Golem walk speed (fighter default).
const ICE_GOLEM_MAX_SPEED: f32 = 60.0;
/// Ice Golem walk acceleration.
const ICE_GOLEM_ACCEL: f32 = 252.0;
/// Longest Frost Beam cooldown at full health.
const ICE_GOLEM_COOLDOWN: f32 = 15.0;
/// Shortest Frost Beam cooldown.
const ICE_GOLEM_MIN_COOLDOWN: f32 = 0.5;
/// Frost Beam range.
const ICE_GOLEM_RANGE: f32 = 700.0;
/// Crawdad fighter speed (somewhat faster than a Crab).
const CRAWDAD_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 90.0,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};
/// Base Crawdad contact damage.
const CRAWDAD_DAMAGE: i32 = 28;
/// Length of the claw attack (20 ticks).
const CRAWDAD_CLAW_TIME: f32 = 20.0 / 60.0;
/// Remaining time when the claw stretches (after the first 5 ticks).
const CRAWDAD_CLAW_STRETCH: f32 = 15.0 / 60.0;
/// Sand Elemental base flight speed.
const SAND_ELEMENTAL_SPEED: f32 = 100.0;
/// Extra flight speed at zero health.
const SAND_ELEMENTAL_RAGE: f32 = 150.0;
/// Seconds between Ancient Storm volleys.
const SAND_ELEMENTAL_INTERVAL: f32 = 4.0;
/// Seconds between Ragged Caster teleports.
const RAGGED_TELEPORT_INTERVAL: f32 = 9.0;
/// Delay before the first Ragged Caster teleport.
const RAGGED_FIRST_TELEPORT: f32 = 0.67;
/// Windup before the first Lost Soul volley.
const RAGGED_FIRST_SHOT: f32 = 1.67;
/// Gap between Lost Souls inside a volley.
const RAGGED_SHOT_INTERVAL: f32 = 0.33;
/// Gap between volleys.
const RAGGED_VOLLEY_GAP: f32 = 1.0;
/// Lost Souls per teleport (3 volleys of 3).
const RAGGED_SOULS: u8 = 9;
/// Teleport cooldown after a hit.
const RAGGED_HIT_COOLDOWN: f32 = 2.33;
/// Skeleton Commando rocket range.
const COMMANDO_RANGE: f32 = 700.0;
/// Cooldown between rockets.
const COMMANDO_COOLDOWN: f32 = 1.5;
/// First rocket delay.
const COMMANDO_FIRST_SHOT: f32 = 0.75;
/// Cooldown forced by a hit.
const COMMANDO_HIT_COOLDOWN: f32 = 1.25;
/// Skeleton Sniper rocket range.
const SNIPER_RANGE: f32 = 700.0;
/// Full Sniper cycle.
const SNIPER_CYCLE: f32 = 200.0 / 60.0;
/// First Sniper shot after entering range.
const SNIPER_FIRST_SHOT: f32 = 100.0 / 60.0;
/// Cooldown forced by a hit.
const SNIPER_HIT_COOLDOWN: f32 = 130.0 / 60.0;
/// Tactical Skeleton range.
const TACTICAL_RANGE: f32 = 700.0;
/// Tactical Skeleton full cycle.
const TACTICAL_CYCLE: f32 = 2.0;
/// Tactical Skeleton first-shot windup.
const TACTICAL_FIRST_SHOT: f32 = 1.0;
/// Tactical Skeleton cooldown after a hit.
const TACTICAL_HIT_COOLDOWN: f32 = 1.5;
/// Rune Wizard first teleport delay.
const RUNE_FIRST_TELEPORT: f32 = 2.5;
/// Seconds between Rune Wizard teleports.
const RUNE_TELEPORT_INTERVAL: f32 = 10.83;
/// Windup before each Rune Blast.
const RUNE_WINDUP: f32 = 1.25;
/// Rune Blasts per teleport.
const RUNE_SHOTS: u8 = 6;
/// Teleport cooldown after a hit.
const RUNE_HIT_COOLDOWN: f32 = 3.33;
/// Tim first teleport delay.
const TIM_FIRST_TELEPORT: f32 = 2.5;
/// Seconds between Tim teleports.
const TIM_TELEPORT_INTERVAL: f32 = 10.83;
/// Windup before each Chaos Ball.
const TIM_WINDUP: f32 = 1.67;
/// Chaos Balls per teleport.
const TIM_SHOTS: u8 = 3;
/// Teleport cooldown after a hit.
const TIM_HIT_COOLDOWN: f32 = 4.17;
/// Salamander spit range.
const SALAMANDER_RANGE: f32 = 190.0;
/// Length of the Salamander spit cycle.
const SALAMANDER_CYCLE: f32 = 70.0 / 60.0;
/// Point in the cycle where the spit leaves (35 ticks in).
const SALAMANDER_RELEASE: f32 = 35.0 / 60.0;

const NYMPH_FIGHTER: FighterSpec = FighterSpec {
    max_speed: NYMPH_MAX_SPEED,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Seconds between Clown bomb throws.
const CLOWN_INTERVAL: f32 = 1.0;

/// Clown movement (the original's 10 mph).
const CLOWN_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 120.0,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};
/// Plant head acceleration (the original's 0.035 px/tick²).
const PLANT_ACCEL: f32 = 126.0;
/// Extra plant acceleration while moving away from the target.
const PLANT_EXTRA_ACCEL: f32 = 189.0;
/// Plant head top speed (the original's 3 px/tick).
const PLANT_MAX_SPEED: f32 = 180.0;
/// Reach of the plant head in the normal phase.
const PLANT_RANGE: f32 = 250.0;
/// Reach of the plant head in the extended phase (normal × 1.3).
const PLANT_EXTENDED_RANGE: f32 = 325.0;
/// Length of the normal phase in seconds.
const PLANT_NORMAL_SECONDS: f32 = 5.0;
/// Length of one normal + extended cycle in seconds.
const PLANT_CYCLE: f32 = 7.5;
/// Angry Trapper reach during the normal phase, in pixels (31.2 tiles).
const ANGRY_TRAPPER_RANGE: f32 = 31.2 * TILE;
/// Angry Trapper reach while extended (40.6 tiles).
const ANGRY_TRAPPER_EXTENDED_RANGE: f32 = 40.6 * TILE;

/// Movement constants of a humanoid fighter AI.
#[derive(Debug, Clone, Copy)]
struct FighterSpec {
    max_speed: f32,
    accel: f32,
    jump_speed: f32,
    low_jump_speed: f32,
}

const SKELETON_FIGHTER: FighterSpec = FighterSpec {
    max_speed: SKELETON_MAX_SPEED,
    accel: SKELETON_ACCEL,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Bone Lee runs at twice the ordinary fighter speed.
const BONE_LEE_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 120.0,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Lamia ground movement.
const LAMIA_FIGHTER: FighterSpec = FighterSpec {
    max_speed: LAMIA_MAX_SPEED,
    accel: LAMIA_ACCEL,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Antlion Charger ground movement; it accelerates into a charge.
const CHARGER_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 120.0,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Salamander ground movement.
const SALAMANDER_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 60.0,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

const FACE_MONSTER_FIGHTER: FighterSpec = FighterSpec {
    max_speed: FACE_MONSTER_MAX_SPEED,
    accel: FACE_MONSTER_ACCEL,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Ground movement of the spiders; their speeds are not documented.
const CLIMBER_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 90.0,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};
/// Dr. Man Fly ground movement: slower than most Solar Eclipse enemies.
const DR_MAN_FLY_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 70.0,
    accel: 180.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// The Possessed ground movement (about 17 mph, derived from the wiki).
const POSSESSED_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 200.0,
    accel: 300.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Fritz ground movement (about 20 mph, derived from the wiki).
const FRITZ_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 240.0,
    accel: 400.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Mushi Ladybug ground movement; it can also flutter briefly.
const MUSHI_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 150.0,
    accel: 300.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};

/// Creature from the Deep ground movement (about 10 mph).
const DEEP_FIGHTER: FighterSpec = FighterSpec {
    max_speed: 120.0,
    accel: 252.0,
    jump_speed: SKELETON_JUMP_SPEED,
    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
};
/// Terraria item id of the Hook (the grappling hook accessory).
const ITEM_HOOK: u16 = 118;
/// Skeleton Archer shooting range (the original's 43.75 tiles).
const ARCHER_RANGE: f32 = 700.0;
/// Seconds between Skeleton Archer arrows.
const ARCHER_SHOOT_INTERVAL: f32 = 1.17;
/// Windup before the archer's first arrow.
const ARCHER_FIRST_SHOT: f32 = 0.58;
/// Cooldown forced when the archer is hit (the original's stunlock window).
const ARCHER_HIT_COOLDOWN: f32 = 1.08;
/// Seconds between Dark Caster casts.
const CASTER_INTERVAL: f32 = 1.6;
/// Casts before the caster teleports.
const CASTER_CASTS: u8 = 3;
/// Dark Caster casting range (the original casts from off-screen).
const CASTER_RANGE: f32 = 640.0;
/// Half-size in tiles of the caster's teleport search square (41x41 total).
const CASTER_TELEPORT_HALF: i32 = 20;
/// Minimum distance in tiles between the target and a teleport destination.
const CASTER_TELEPORT_MIN: f32 = 4.0;
/// Free width in tiles required at a teleport destination.
const CASTER_FREE_WIDTH: i32 = 3;
/// Free height in tiles required at a teleport destination.
const CASTER_FREE_HEIGHT: i32 = 4;
/// Dungeon brick wall ids: unsafe 7-9 and safe 17-19 variants.
const DUNGEON_WALLS: [u16; 6] = [7, 8, 9, 17, 18, 19];
/// Seconds between Necromancer teleports.
const NECROMANCER_TELEPORT_INTERVAL: f32 = 7.5;
/// Windup before the Necromancer's first Shadow Beam.
const NECROMANCER_FIRST_SHOT: f32 = 1.67;
/// Windup between later Shadow Beams.
const NECROMANCER_SHOT_INTERVAL: f32 = 0.83;
/// Shadow Beams fired after each Necromancer teleport.
const NECROMANCER_SHOTS: u8 = 5;
/// Teleport cooldown after a hit interrupts the Necromancer.
const NECROMANCER_HIT_COOLDOWN: f32 = 1.0;
/// Minimum Necromancer teleport distance from the target in tiles.
const DUNGEON_CASTER_TELEPORT_MIN: f32 = 5.0;
/// Hoplite attack range (the original's 400 px).
const HOPLITE_RANGE: f32 = 400.0;
/// Length of the Hoplite throw animation (the original's 100 ticks).
const HOPLITE_ATTACK: f32 = 100.0 / 60.0;
/// Moment of the throw inside the animation (50 ticks in).
const HOPLITE_THROW: f32 = 50.0 / 60.0;
/// Hoplite walk speed (the original's 1 px/tick).
const HOPLITE_MAX_SPEED: f32 = 60.0;
/// Hoplite walk acceleration (the original's 0.07 px/tick²).
const HOPLITE_ACCEL: f32 = 252.0;
/// Stun after a hit (the original restarts the timer at 30 ticks).
const HOPLITE_HIT_STUN: f32 = 0.5;
/// Granite Elemental chase speed: base 2 px/tick plus distance/200.
const GRANITE_BASE_SPEED: f32 = 120.0;
/// Velocity smoothing of the Granite Elemental (1/50 per tick).
const GRANITE_SMOOTH: f32 = 1.2;
/// Bounce factor after hitting terrain.
const GRANITE_BOUNCE: f32 = -0.8;
/// Cursed Skull drift speed toward far targets.
const SKULL_DRIFT_SPEED: f32 = 90.0;
/// Cursed Skull orbit speed.
const SKULL_ORBIT_SPEED: f32 = 120.0;
/// Cursed Skull dash speed.
const SKULL_DASH_SPEED: f32 = 300.0;
/// Seconds of orbiting before a dash.
const SKULL_ORBIT_TIME: f32 = 2.0;
/// Seconds of dashing.
const SKULL_DASH_TIME: f32 = 0.6;
/// Velocity smoothing of the skull.
const SKULL_SMOOTH: f32 = 3.0;
/// Distance beyond which the skull just drifts toward the target.
const SKULL_CHASE_RANGE: f32 = 400.0;
/// Seconds between Demon sickle volleys.
const DEMON_INTERVAL: f32 = 3.0;
/// Demon volley range.
const DEMON_RANGE: f32 = 700.0;
/// Interval between Red Devil tridents.
const DEVIL_SHOT_INTERVAL: f32 = 20.0 / 60.0;
/// Tridents per Red Devil volley.
const DEVIL_SHOTS: u8 = 5;
/// Cooldown after a Red Devil volley.
const DEVIL_CYCLE: f32 = 6.0;
/// Red Devil volley range.
const DEVIL_RANGE: f32 = 700.0;
/// Deadly Sphere approach speed.
const DEADLY_APPROACH_SPEED: f32 = 100.0;
/// Deadly Sphere dash speed.
const DEADLY_DASH_SPEED: f32 = 400.0;
/// Distance at which the sphere switches to a dash.
const DEADLY_RANGE: f32 = 150.0;
/// Seconds of one dash.
const DEADLY_DASH_TIME: f32 = 0.5;
/// Seconds between dashes.
const DEADLY_APPROACH: f32 = 1.5;
/// Dr. Man Fly flask throw range.
const DR_MAN_FLY_RANGE: f32 = 400.0;
/// Seconds between Dr. Man Fly flask throws.
const DR_MAN_FLY_INTERVAL: f32 = 2.0;
/// Eyezor laser range (the original's 43.75 tiles).
const EYEZOR_RANGE: f32 = 700.0;
/// Creature from the Deep swimming speed (about 26 mph).
const DEEP_SWIM_SPEED: f32 = 312.0;
/// Dungeon Spirit steering acceleration.
const SPIRIT_ACCEL: f32 = 360.0;
/// Dungeon Spirit top speed.
const SPIRIT_MAX_SPEED: f32 = 240.0;
/// Height at which the Angry Nimbus hovers over the player (about 10 tiles).
const NIMBUS_HOVER: f32 = 160.0;
/// Angry Nimbus flight speed.
const NIMBUS_SPEED: f32 = 160.0;
/// Seconds between rain drops.
const NIMBUS_INTERVAL: f32 = 0.5;
/// Horizontal reach of the rain.
const NIMBUS_REACH: f32 = 40.0;
/// Ichor Sticker hover speed.
const HOVER_SPEED: f32 = 120.0;
/// Ichor Sticker throw range.
const ICHOR_RANGE: f32 = 500.0;
/// Seconds between ichor streams.
const ICHOR_INTERVAL: f32 = 2.0;
/// Spike range of the Spiked Jungle Slime.
const SPIKE_RANGE: f32 = 400.0;
/// Seconds between spikes.
const SPIKE_COOLDOWN: f32 = 65.0 / 60.0;
/// Ice Elemental hover speed.
const ICE_MAX_SPEED: f32 = 80.0;
/// Ice Elemental acceleration.
const ICE_ACCEL: f32 = 240.0;
/// Tiles above the ground the Ice Elemental hovers.
const ICE_HOVER: f32 = 3.0;
/// Seconds between Frost Blasts.
const ICE_SHOT_INTERVAL: f32 = 2.0;
/// Frost Blast range.
const ICE_RANGE: f32 = 600.0;
/// Pigron flight speed.
const PIGRON_SPEED: f32 = 110.0;
/// Velocity smoothing of the Pigron.
const PIGRON_SMOOTH: f32 = 2.0;
/// Seconds without line of sight before the Pigron phases through blocks.
const PIGRON_PHASE_DELAY: f32 = 1.5;
/// Paladin hammer range.
const PALADIN_RANGE: f32 = 600.0;
/// Seconds between Paladin hammer throws.
const PALADIN_INTERVAL: f32 = 2.0;
/// Paladin walk speed (fighter default).
const PALADIN_MAX_SPEED: f32 = 60.0;
/// Paladin walk acceleration.
const PALADIN_ACCEL: f32 = 252.0;
/// Wraith top speed (the original's 10 mph, about 7.5 tiles per second).
const WRAITH_MAX_SPEED: f32 = 120.0;
/// Wraith acceleration in pixels per second squared.
const WRAITH_ACCEL: f32 = 240.0;
/// Tiles the wraith hovers above the ground.
const WRAITH_HOVER: f32 = 2.0;
const BOSS_HOVER_HEIGHT: f32 = 160.0;
const BOSS_HOVER_SPEED: f32 = 100.0;
const BOSS_CHARGE_SPEED: f32 = 250.0;

#[derive(Debug, Clone, Copy)]
enum Ai {
    Walker,
    Slime {
        jump_timer: f32,
    },
    /// Slime that shoots spikes.
    SpikedSlime {
        jump_timer: f32,
        /// Seconds until the next spike.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    Flying,
    Bat {
        timer: f32,
    },
    /// Underworld flyer that hurls sickles.
    Demon {
        /// Bat movement timer.
        timer: f32,
        /// Seconds until the next volley.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Underworld fighter that hurls tridents.
    RedDevil {
        /// Bat movement timer.
        timer: f32,
        /// Seconds until the next trident.
        attack_timer: f32,
        /// Tridents left in the current volley.
        shots: u8,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    Zombie {
        jump_timer: f32,
    },
    Skeleton {
        jump_timer: f32,
    },
    FaceMonster {
        jump_timer: f32,
    },
    Antlion {
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Spider that climbs background walls and walks elsewhere.
    Climber {
        jump_timer: f32,
    },
    /// Fish that swims in water and flops on land.
    Swimmer {
        timer: f32,
    },
    /// Bomb-throwing Blood Moon fighter.
    Clown {
        jump_timer: f32,
        attack_timer: f32,
    },
    /// Disguised Nymph that stands still until triggered.
    LostGirl,
    /// Revealed Nymph, a fast fighter.
    Nymph {
        jump_timer: f32,
    },
    /// Shelled charger: walks, retracts, then leaps at the target.
    Tortoise(TortoisePhase),
    /// Chest disguise that hops at the target once revealed.
    Mimic {
        revealed: bool,
        /// Alternates the small and big jump.
        jumps: u8,
        timer: f32,
    },
    /// Floating water drifter that bursts toward the target.
    Jellyfish {
        drift: f32,
        vertical: f32,
    },
    /// Teleporting caster that volleys projectiles (Fire Imp, Goblin Sorcerer).
    Caster {
        /// Seconds until the next teleport.
        teleport: f32,
        /// Spheres left in the current volley.
        shots: u8,
        /// Seconds until the next sphere.
        windup: f32,
    },
    /// Marble-cave fighter that petrifies players with her gaze.
    Medusa {
        phase: MedusaPhase,
        timer: f32,
        cooldown: f32,
        /// Whether the gaze connected this tick.
        gaze: bool,
    },
    Corruptor {
        attack_timer: f32,
        /// Whether a target was in sight this tick.
        aiming: bool,
    },
    /// Harmless critter that hops around and flees from players.
    Critter {
        timer: f32,
    },
    /// Plant rooted to an anchor point.
    Plant {
        anchor_x: f32,
        anchor_y: f32,
        /// Seconds into the 7.5-second normal/extended cycle.
        timer: f32,
    },
    SkeletonArcher {
        jump_timer: f32,
        attack_timer: f32,
        /// Whether the archer had a target in range and sight this tick.
        aiming: bool,
    },
    DarkCaster {
        attack_timer: f32,
        /// Shots fired since the last teleport.
        casts: u8,
        /// Whether a target was in range this tick.
        aiming: bool,
    },
    /// Dungeon caster that fires ricocheting Shadow Beams.
    Necromancer {
        /// Seconds until the next beam.
        attack_timer: f32,
        /// Beams left after the current teleport.
        shots: u8,
        /// Seconds until the next teleport.
        teleport_timer: f32,
    },
    /// Marble-cave fighter that stops to hurl javelins.
    Hoplite {
        jump_timer: f32,
        /// Remaining throw animation; 0 when idle.
        attack_timer: f32,
        /// Whether the javelin already left during this animation.
        thrown: bool,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Floating Granite Cave elemental.
    GraniteElemental {
        /// Seconds left of the post-collision wander.
        wander: f32,
    },
    /// Flying Dungeon skull that orbits and dashes through blocks.
    CursedSkull {
        /// Seconds left in the current phase.
        timer: f32,
        /// Whether it is dashing rather than orbiting.
        dashing: bool,
        /// Seconds until the next Shadowflame (Giant Cursed Skull only).
        attack_timer: f32,
    },
    /// Hovering snow elemental that fires Frost Blasts.
    IceElemental {
        /// Seconds until the next Frost Blast.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Flying pig that phases through blocks when it loses sight.
    Pigron {
        /// Whether it is currently phasing through blocks.
        phasing: bool,
        /// Seconds without line of sight.
        blocked: f32,
    },
    /// Heavy Dungeon knight that hurls hammers.
    Paladin {
        jump_timer: f32,
        /// Seconds until the next hammer.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Fast Dungeon martial artist.
    BoneLee {
        jump_timer: f32,
    },
    /// Cavern shell critter that rolls at the target.
    GiantShelly {
        phase: TortoisePhase,
    },
    /// Dungeon caster that hurls Inferno Bolts.
    Diabolist {
        /// Seconds until the next bolt.
        attack_timer: f32,
        /// Bolts left after the current teleport.
        shots: u8,
        /// Seconds until the next teleport.
        teleport_timer: f32,
    },
    /// Desert caster that hurls homing curses.
    DesertSpirit {
        /// Seconds until the next curse.
        attack_timer: f32,
        /// Curses left after the current teleport.
        shots: u8,
        /// Seconds until the next teleport.
        teleport_timer: f32,
    },
    /// Desert serpent fighter that never opens doors.
    Lamia {
        jump_timer: f32,
    },
    /// Herpling-style hopper.
    Derpling {
        jump_timer: f32,
    },
    /// Blood Moon flyer that shoots blood.
    BloodSquid {
        /// Seconds until the next shot.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Solar Eclipse walker that fires nails when hurt.
    Nailhead {
        jump_timer: f32,
        /// Nails left to fire.
        shots: u8,
        /// Seconds until the next nail.
        attack_timer: f32,
    },
    /// Solar Eclipse chainsaw fighter that speeds up as it loses health.
    Butcher {
        jump_timer: f32,
    },
    /// Solar Eclipse sphere that approaches through blocks then dashes.
    DeadlySphere {
        /// Seconds left in the current phase.
        timer: f32,
        /// Whether it is dashing (with collision) rather than approaching.
        dashing: bool,
    },
    /// Solar Eclipse doctor that lobs toxic flasks.
    DrManFly {
        /// Jump cooldown shared with the fighter AI.
        jump_timer: f32,
        /// Seconds until the next flask.
        attack_timer: f32,
        /// Whether the player is in range with a clear line of sight.
        aiming: bool,
    },
    /// Solar Eclipse fighter that fires eye lasers.
    Eyezor {
        /// Jump cooldown shared with the fighter AI.
        jump_timer: f32,
        /// Seconds until the next laser.
        attack_timer: f32,
        /// Whether the player is in range with a clear line of sight.
        aiming: bool,
    },
    /// Solar Eclipse hunchback that leaps at the player.
    Fritz {
        jump_timer: f32,
    },
    /// Solar Eclipse aquatic fighter that swims in water.
    DeepCreature {
        jump_timer: f32,
    },
    /// Dungeon armored skeleton with a fighter AI.
    ArmoredBones {
        jump_timer: f32,
    },
    /// Glowing Mushroom ladybug fighter.
    MushiLadybug {
        jump_timer: f32,
    },
    /// Dungeon spirit that chases through blocks.
    DungeonSpirit,
    /// Rain cloud that hovers over the player.
    AngryNimbus {
        /// Seconds until the next rain drop.
        attack_timer: f32,
        /// Whether it hovers above the player.
        above: bool,
    },
    /// Crimson floating caster that spews ichor.
    IchorSticker {
        /// Seconds until the next ichor stream.
        attack_timer: f32,
        /// Whether the player is in range with a clear line of sight.
        aiming: bool,
    },
    /// Snow golem that hurls Frost Beams.
    IceGolem {
        jump_timer: f32,
        /// Seconds until the next beam.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Cavern crustacean with a claw attack.
    Crawdad {
        jump_timer: f32,
        /// Remaining claw attack time; 0 when idle.
        claw_timer: f32,
    },
    /// Sandstorm elemental that summons stationary sandnadoes.
    SandElemental {
        /// Seconds until the next storm volley.
        attack_timer: f32,
    },
    /// Dungeon caster that volleys homing Lost Souls.
    RaggedCaster {
        /// Seconds until the next Lost Soul.
        attack_timer: f32,
        /// Souls fired since the last teleport.
        shots: u8,
        /// Seconds until the next teleport.
        teleport_timer: f32,
    },
    /// Dungeon soldier with a rocket launcher.
    SkeletonCommando {
        jump_timer: f32,
        /// Seconds until the next rocket.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Dungeon marksman with a sniper rifle.
    SkeletonSniper {
        jump_timer: f32,
        /// Seconds until the next shot.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Dungeon trooper with a shotgun.
    TacticalSkeleton {
        jump_timer: f32,
        /// Seconds until the next fan.
        attack_timer: f32,
        /// Whether a target was in range and sight this tick.
        aiming: bool,
    },
    /// Cavern caster that fires Rune Blasts.
    RuneWizard {
        /// Seconds until the next blast.
        attack_timer: f32,
        /// Blasts left after the current teleport.
        shots: u8,
        /// Seconds until the next teleport.
        teleport_timer: f32,
    },
    /// Rare pre-Hardmode caster.
    Tim {
        /// Seconds until the next Chaos Ball.
        attack_timer: f32,
        /// Balls left after the current teleport.
        shots: u8,
        /// Seconds until the next teleport.
        teleport_timer: f32,
    },
    /// Desert antlion that charges the target.
    AntlionCharger {
        jump_timer: f32,
    },
    /// Cavern salamander that spits poison.
    Salamander {
        jump_timer: f32,
        /// Remaining spit cycle; 0 when walking.
        attack_timer: f32,
        /// Whether the spit already left in this cycle.
        fired: bool,
    },
    /// Ghost that hovers above the ground and passes through blocks.
    Wraith,
    EyeOfCthulhu {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    KingSlime {
        phase: u8,
        timer: f32,
    },
    QueenBee {
        phase: u8,
        timer: f32,
        charging: bool,
        charge_x: f32,
        charge_y: f32,
    },
    Skeletron {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    SkeletronPrime {
        phase: u8,
        timer: f32,
        spinning: bool,
    },
    Retinazer {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    Spazmatism {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    LunaticCultist {
        phase: u8,
        timer: f32,
        charging: bool,
        blinks: u8,
    },
    Deerclops {
        phase: u8,
        timer: f32,
    },
    MartianSaucer {
        phase: u8,
        timer: f32,
        direction: f32,
    },
    Pumpking {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    Everscream {
        phase: u8,
        timer: f32,
    },
    IceQueen {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    FlyingDutchman {
        phase: u8,
        timer: f32,
        direction: f32,
    },
    /// Arm attached to a multi-part boss; the server positions it.
    PrimeArm,
    EaterOfWorlds {
        phase: u8,
    },
    WormSegment,
    BrainOfCthulhu {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    Harpy {
        attack_timer: f32,
    },
    WallOfFlesh {
        phase: u8,
    },
    DukeFishron {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    Vulture {
        timer: f32,
    },
    Hornet {
        attack_timer: f32,
    },
    QueenSlime {
        phase: u8,
        timer: f32,
        diving: bool,
    },
    Plantera {
        phase: u8,
        timer: f32,
    },
    Golem {
        phase: u8,
        timer: f32,
    },
    MoonLord {
        phase: u8,
        timer: f32,
        charging: bool,
    },
    EmpressOfLight {
        phase: u8,
        timer: f32,
        charging: bool,
    },
}

/// Medusa windup before the gaze.
const MEDUSA_WINDUP: f32 = 20.0 / 60.0;
/// Gaze length at normal health.
const MEDUSA_GAZE: f32 = 3.0;
/// Gaze length below one third health.
const MEDUSA_GAZE_LOW: f32 = 4.0;
/// Cooldown after a gaze.
const MEDUSA_COOLDOWN: f32 = 5.0;
/// Cooldown after a hit.
const MEDUSA_HIT_COOLDOWN: f32 = 3.0;
/// Range at which Medusa starts her attack.
const MEDUSA_START: f32 = 900.0;
/// Range at which the gaze petrifies.
const MEDUSA_REACH: f32 = 700.0;

/// Phase of Medusa's petrifying gaze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MedusaPhase {
    /// Walking; looking for a target.
    Idle,
    /// 20-tick windup before the gaze.
    Windup,
    /// Active gaze window.
    Gaze,
}

/// Phase of the tortoise charge cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TortoiseState {
    /// Crawling toward the target.
    Walk,
    /// Pulled into the shell, aiming.
    Retract,
    /// Spinning leap in the frozen direction.
    Charge,
    /// Slowing down after the leap.
    Recover,
}

/// State of a tortoise's charge cycle.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TortoisePhase {
    state: TortoiseState,
    timer: f32,
    cooldown: f32,
    /// Frozen leap direction.
    charge: (f32, f32),
}

/// State of a Mimic's disguise and hopping.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MimicPhase {
    revealed: bool,
    /// Alternates the small and big jump.
    jumps: u8,
    timer: f32,
}

/// Known NPC type ids shared by client and server.
///
/// Type ids identify the kind of NPC; each spawned NPC additionally gets a
/// unique network identity ([`Npc::net_id`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcType {
    /// Hopping slime.
    Slime = 2,
    /// Flying demon eye.
    DemonEye = 3,
    /// Eye of Cthulhu boss.
    EyeOfCthulhu = 4,
    /// King Slime boss.
    KingSlime = 5,
    /// Queen Bee boss.
    QueenBee = 6,
    /// Cave bat.
    CaveBat = 7,
    /// Skeletron boss.
    Skeletron = 8,
    /// Eater of Worlds head.
    EaterOfWorlds = 9,
    /// Eater of Worlds body segment.
    EaterOfWorldsSegment = 10,
    /// Brain of Cthulhu boss.
    BrainOfCthulhu = 30,
    /// Brain of Cthulhu minion.
    Creeper = 31,
    /// Harpy.
    Harpy = 40,
    /// Zombie.
    Zombie = 41,
    /// Vulture.
    Vulture = 42,
    /// Hornet.
    Hornet = 43,
    /// Wall of Flesh boss.
    WallOfFlesh = 50,
    /// Duke Fishron boss.
    DukeFishron = 60,
    /// Queen Slime boss.
    QueenSlime = 61,
    /// The Destroyer boss head.
    TheDestroyer = 62,
    /// Plantera boss.
    Plantera = 63,
    /// Golem boss.
    Golem = 64,
    /// Moon Lord boss.
    MoonLord = 65,
    /// Empress of Light boss.
    EmpressOfLight = 66,
    /// Skeletron Prime boss.
    SkeletronPrime = 67,
    /// Retinazer, the laser eye of The Twins.
    Retinazer = 68,
    /// Spazmatism, the flame eye of The Twins.
    Spazmatism = 69,
    /// Lunatic Cultist boss.
    LunaticCultist = 70,
    /// Deerclops boss.
    Deerclops = 71,
    /// Martian Saucer mini-boss.
    MartianSaucer = 72,
    /// Skeletron Prime arm.
    PrimeArm = 73,
    /// Goblin invasion enemy.
    Goblin = 74,
    /// Blood Moon zombie.
    BloodZombie = 75,
    /// Blood Moon flying enemy.
    Drippler = 76,
    /// Solar Eclipse mini-boss.
    Mothron = 77,
    /// Solar Eclipse flying enemy.
    Vampire = 78,
    /// Pumpking boss.
    Pumpking = 79,
    /// Pumpkin Moon enemy.
    Scarecrow = 80,
    /// Pumpkin Moon fast ground enemy.
    Hellhound = 81,
    /// Pumpkin Moon flying enemy.
    Poltergeist = 82,
    /// Frost Moon ground enemy.
    ZombieElf = 83,
    /// Frost Moon boss.
    IceQueen = 84,
    /// Frost Moon ground enemy.
    GingerbreadMan = 85,
    /// Pirate Invasion ground enemy.
    PirateDeckhand = 86,
    /// Pirate Invasion ground enemy.
    PirateCorsair = 87,
    /// Pirate Invasion boss.
    FlyingDutchman = 88,
    /// Martian Madness flying enemy.
    MartianDrone = 89,
    /// Frost Moon boss.
    Everscream = 90,
    /// Snow biome slime.
    IceSlime = 91,
    /// Solar Eclipse ground enemy.
    Frankenstein = 92,
    /// Solar Eclipse ground enemy.
    SwampThing = 93,
    /// Underground skeleton fighter.
    Skeleton = 94,
    /// Underground skeleton that shoots flaming arrows.
    SkeletonArcher = 95,
    /// Underground mage that casts water spheres and teleports.
    DarkCaster = 96,
    /// Hardmode night ghost that hovers through blocks.
    Wraith = 97,
    /// Giant Worm head.
    GiantWormHead = 98,
    /// Giant Worm body segment.
    GiantWormBody = 99,
    /// Giant Worm tail segment.
    GiantWormTail = 100,
    /// Crimson fighter that opens doors.
    FaceMonster = 101,
    /// Stationary desert shooter.
    Antlion = 102,
    /// Spider that climbs background walls.
    WallCreeper = 103,
    /// Crimson spider variant.
    BloodCrawler = 104,
    /// Plant that reaches through blocks.
    ManEater = 105,
    /// Devourer head.
    DevourerHead = 106,
    /// Devourer body segment.
    DevourerBody = 107,
    /// Devourer tail segment.
    DevourerTail = 108,
    /// Flying Corrupt enemy.
    EaterOfSouls = 109,
    /// World Feeder head.
    WorldFeederHead = 110,
    /// World Feeder body segment.
    WorldFeederBody = 111,
    /// World Feeder tail segment.
    WorldFeederTail = 112,
    /// Hardmode flying Corrupt shooter.
    Corruptor = 113,
    /// Large slime that sheds babies on death.
    MotherSlime = 114,
    /// Small slime shed by a Mother Slime.
    BabySlime = 115,
    /// Water fish that flops on land.
    Piranha = 116,
    /// Bone Serpent head.
    BoneSerpentHead = 117,
    /// Bone Serpent body segment.
    BoneSerpentBody = 118,
    /// Bone Serpent tail segment.
    BoneSerpentTail = 119,
    /// Flying Crimson enemy.
    Crimera = 120,
    /// Disguised Nymph.
    LostGirl = 121,
    /// Revealed Nymph.
    Nymph = 122,
    /// Jungle shelled charger.
    GiantTortoise = 123,
    /// Ice shelled charger.
    IceTortoise = 124,
    /// Chest disguise that hops at players.
    Mimic = 125,
    /// Blue water drifter.
    BlueJellyfish = 126,
    /// Hardmode water drifter.
    GreenJellyfish = 127,
    /// Teleporting Underworld caster.
    FireImp = 128,
    /// Fast ocean predator.
    Shark = 129,
    /// Hardmode cavern bat.
    GiantBat = 130,
    /// Large Jungle night bat.
    GiantFlyingFox = 131,
    /// Underworld slime.
    LavaSlime = 132,
    /// Marble-cave gaze enemy.
    Medusa = 133,
    /// Wyvern head.
    WyvernHead = 134,
    /// Wyvern body segment.
    WyvernBody = 135,
    /// Wyvern tail segment.
    WyvernTail = 136,
    /// Harmless hopping critter.
    Bunny = 137,
    /// Goblin invasion caster.
    GoblinSorcerer = 138,
    /// Blood Moon bomb thrower.
    Clown = 139,
    /// Post-Plantera Dungeon caster.
    Necromancer = 140,
    /// Marble-cave javelin thrower.
    Hoplite = 141,
    /// Floating Granite Cave elemental.
    GraniteElemental = 142,
    /// Flying Dungeon skull.
    CursedSkull = 143,
    /// Hardmode Dungeon skull that casts Shadowflames.
    GiantCursedSkull = 183,
    /// Hovering snow elemental.
    IceElemental = 144,
    /// Flying pig (Corruption colors).
    PigronCorruption = 145,
    /// Flying pig (Hallow colors).
    PigronHallow = 146,
    /// Flying pig (Crimson colors).
    PigronCrimson = 147,
    /// Heavy Dungeon knight.
    Paladin = 148,
    /// Fast Dungeon martial artist.
    BoneLee = 149,
    /// Cavern shell critter (purple).
    GiantShelly = 150,
    /// Cavern shell critter (orange).
    GiantShellyOrange = 151,
    /// Dungeon caster (red).
    DiabolistRed = 152,
    /// Dungeon caster (white).
    DiabolistWhite = 153,
    /// Desert caster.
    DesertSpirit = 158,
    /// Desert serpent (light).
    LamiaLight = 159,
    /// Desert serpent (dark).
    LamiaDark = 160,
    /// Underground Desert ghoul.
    Ghoul = 161,
    /// Corruption ghoul.
    VileGhoul = 162,
    /// Crimson ghoul.
    TaintedGhoul = 163,
    /// Hallow ghoul.
    DreamerGhoul = 164,
    /// Flaming meteorite flyer.
    MeteorHead = 165,
    /// Underground Desert mummy.
    Mummy = 166,
    /// Corruption mummy.
    DarkMummy = 167,
    /// Hallow mummy.
    LightMummy = 168,
    /// Crimson mummy.
    BloodMummy = 169,
    /// Heavy Snow fighter.
    IceGolem = 170,
    /// Cavern crustacean (red).
    Crawdad = 171,
    /// Cavern crustacean (blue).
    CrawdadBlue = 172,
    /// Underground Desert scorpion.
    SandPoacher = 173,
    /// Sandstorm elemental.
    SandElemental = 174,
    /// Dungeon soul caster.
    RaggedCaster = 175,
    /// Dungeon soul caster (open coat).
    RaggedCasterOpenCoat = 176,
    /// Dungeon rocket soldier.
    SkeletonCommando = 177,
    /// Dungeon marksman.
    SkeletonSniper = 178,
    /// Dungeon trooper.
    TacticalSkeleton = 179,
    /// Small Antlion Charger.
    AntlionCharger = 180,
    /// Giant Antlion Charger.
    GiantAntlionCharger = 181,
    /// Cavern salamander.
    Salamander = 182,
    /// Hardmode Desert beast.
    Basilisk = 184,
    /// Dune Splicer head.
    DuneSplicerHead = 185,
    /// Dune Splicer body segment.
    DuneSplicerBody = 186,
    /// Dune Splicer tail segment.
    DuneSplicerTail = 187,
    /// Small desert flyer.
    AntlionSwarmer = 188,
    /// Large desert flyer.
    GiantAntlionSwarmer = 189,
    /// Tomb Crawler head.
    TombCrawlerHead = 190,
    /// Tomb Crawler body segment.
    TombCrawlerBody = 191,
    /// Tomb Crawler tail segment.
    TombCrawlerTail = 192,
    /// Jungle jumper.
    Derpling = 193,
    /// Crimson jumper.
    Herpling = 194,
    /// Jungle moth.
    Moth = 195,
    /// Jungle bee.
    Bee = 196,
    /// Small jungle bee.
    SmallBee = 197,
    /// Hardmode spider.
    BlackRecluse = 198,
    /// Hardmode jungle spider.
    JungleCreeper = 199,
    /// Hardmode jungle hornet.
    MossHornet = 200,
    /// Hardmode jungle plant.
    AngryTrapper = 201,
    /// Hardmode jungle fish.
    Arapaima = 202,
    /// Water critter.
    Goldfish = 203,
    /// Corruption fish.
    CorruptGoldfish = 204,
    /// Crimson fish.
    ViciousGoldfish = 205,
    /// Rare Cavern caster.
    RuneWizard = 206,
    /// Rare pre-Hardmode caster.
    Tim = 207,
    /// Ocean water critter.
    Pufferfish = 208,
    /// Hardmode water predator.
    AnglerFish = 209,
    /// Ocean jellyfish.
    PinkJellyfish = 210,
    /// Glowing Mushroom jellyfish.
    FungoFish = 211,
    /// Crimson jellyfish.
    BloodJelly = 212,
    /// Hardmode ocean predator.
    Orca = 213,
    /// Underworld sickle thrower.
    Demon = 214,
    /// Demon variant carrying a voodoo doll.
    VoodooDemon = 215,
    /// Hardmode Underworld fighter.
    RedDevil = 216,
    /// Underworld bat.
    Hellbat = 217,
    /// Hardmode Underworld bat.
    LavaBat = 219,
    /// Snow biome bat.
    IceBat = 220,
    /// Jungle bat.
    JungleBat = 221,
    /// Glowing Mushroom bat.
    SporeBat = 222,
    /// Cavern undead miner.
    UndeadMiner = 223,
    /// Night fighter under a full moon.
    Werewolf = 224,
    /// Hardmode armored walker.
    PossessedArmor = 225,
    /// Cavern armored skeleton.
    ArmoredSkeleton = 226,
    /// Hardmode night flyer.
    WanderingEye = 227,
    /// Blood Moon flying squid.
    BloodSquid = 228,
    /// Crimson water predator.
    BloodFeeder = 229,
    /// Solar Eclipse nail gunner.
    Nailhead = 230,
    /// Solar Eclipse knife fighter.
    Psycho = 231,
    /// Solar Eclipse hovering scythe ghost.
    Reaper = 232,
    /// Solar Eclipse chainsaw maniac.
    Butcher = 233,
    /// Solar Eclipse spiked sphere.
    DeadlySphere = 234,
    /// Solar Eclipse mad doctor that lobs flasks.
    DrManFly = 235,
    /// Solar Eclipse possessed girl.
    Possessed = 236,
    /// Solar Eclipse fighter that fires eye lasers.
    Eyezor = 237,
    /// Solar Eclipse fast hunchback fighter.
    Fritz = 238,
    /// Solar Eclipse aquatic fighter.
    CreatureFromTheDeep = 239,
    /// Post-Plantera Dungeon armored skeleton.
    BlueArmoredBones = 240,
    /// Post-Plantera Dungeon armored skeleton with a mace.
    MaceBlueArmoredBones = 241,
    /// Post-Plantera Dungeon armored skeleton with a sword.
    SwordBlueArmoredBones = 242,
    /// Post-Plantera Dungeon armored skeleton without leg armor.
    NoPantsBlueArmoredBones = 243,
    /// Dungeon spirit that flies through blocks.
    DungeonSpirit = 244,
    /// Dungeon armored skeleton with an axe (Rusty).
    RustyArmoredBonesAxe = 245,
    /// Dungeon armored skeleton with a flail (Rusty).
    RustyArmoredBonesFlail = 246,
    /// Dungeon armored skeleton with a sword (Rusty).
    RustyArmoredBonesSword = 247,
    /// Dungeon armored skeleton without armor (Rusty).
    RustyArmoredBonesNoArmor = 248,
    /// Dungeon armored skeleton (Hell).
    HellArmoredBones = 249,
    /// Dungeon armored skeleton with a spike shield (Hell).
    HellArmoredBonesSpikeShield = 250,
    /// Dungeon armored skeleton with a mace (Hell).
    HellArmoredBonesMace = 251,
    /// Dungeon armored skeleton with a sword (Hell).
    HellArmoredBonesSword = 252,
    /// Rain cloud that hovers over the player.
    AngryNimbus = 253,
    /// Crimson floating caster that spews ichor.
    IchorSticker = 254,
    /// Hovering blob that passes through blocks.
    FloatyGross = 255,
    /// Anchored mushroom plant.
    FungiBulb = 256,
    /// Corruption slime that splits on death.
    CorruptSlime = 257,
    /// Child shed by a Corrupt Slime.
    Slimeling = 258,
    /// Glowing Mushroom ladybug.
    MushiLadybug = 259,
    /// Jungle slime that shoots spikes.
    SpikedJungleSlime = 218,
    /// Dungeon skeleton fighter.
    AngryBones = 154,
    /// Large Dungeon skeleton.
    BigAngryBones = 155,
    /// Muscular Dungeon skeleton.
    BigMuscleBones = 156,
    /// Helmeted Dungeon skeleton.
    BigHelmetBones = 157,
}

impl NpcType {
    /// Raw type id stored in snapshots.
    #[must_use]
    pub fn id(self) -> u16 {
        self as u16
    }

    /// Display name of the type.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn name(self) -> &'static str {
        match self {
            Self::Slime => "Slime",
            Self::DemonEye => "Demon Eye",
            Self::EyeOfCthulhu => "Eye of Cthulhu",
            Self::KingSlime => "King Slime",
            Self::QueenBee => "Queen Bee",
            Self::CaveBat => "Cave Bat",
            Self::Skeletron => "Skeletron",
            Self::EaterOfWorlds => "Eater of Worlds",
            Self::EaterOfWorldsSegment => "Eater Segment",
            Self::BrainOfCthulhu => "Brain of Cthulhu",
            Self::Creeper => "Creeper",
            Self::Harpy => "Harpy",
            Self::Zombie => "Zombie",
            Self::Vulture => "Vulture",
            Self::Hornet => "Hornet",
            Self::WallOfFlesh => "Wall of Flesh",
            Self::DukeFishron => "Duke Fishron",
            Self::QueenSlime => "Queen Slime",
            Self::TheDestroyer => "The Destroyer",
            Self::Plantera => "Plantera",
            Self::Golem => "Golem",
            Self::MoonLord => "Moon Lord",
            Self::EmpressOfLight => "Empress of Light",
            Self::SkeletronPrime => "Skeletron Prime",
            Self::Retinazer => "Retinazer",
            Self::Spazmatism => "Spazmatism",
            Self::LunaticCultist => "Lunatic Cultist",
            Self::Deerclops => "Deerclops",
            Self::MartianSaucer => "Martian Saucer",
            Self::Pumpking => "Pumpking",
            Self::PrimeArm => "Prime Arm",
            Self::Goblin => "Goblin",
            Self::BloodZombie => "Blood Zombie",
            Self::Drippler => "Drippler",
            Self::Mothron => "Mothron",
            Self::Vampire => "Vampire",
            Self::Scarecrow => "Scarecrow",
            Self::Hellhound => "Hellhound",
            Self::Poltergeist => "Poltergeist",
            Self::ZombieElf => "Zombie Elf",
            Self::IceQueen => "Ice Queen",
            Self::GingerbreadMan => "Gingerbread Man",
            Self::PirateDeckhand => "Pirate Deckhand",
            Self::PirateCorsair => "Pirate Corsair",
            Self::FlyingDutchman => "Flying Dutchman",
            Self::MartianDrone => "Martian Drone",
            Self::Everscream => "Everscream",
            Self::IceSlime => "Ice Slime",
            Self::Frankenstein => "Frankenstein",
            Self::SwampThing => "Swamp Thing",
            Self::Skeleton => "Skeleton",
            Self::SkeletonArcher => "Skeleton Archer",
            Self::DarkCaster => "Dark Caster",
            Self::Wraith => "Wraith",
            Self::GiantWormHead => "Giant Worm",
            Self::GiantWormBody => "Giant Worm Body",
            Self::GiantWormTail => "Giant Worm Tail",
            Self::FaceMonster => "Face Monster",
            Self::Antlion => "Antlion",
            Self::WallCreeper => "Wall Creeper",
            Self::BloodCrawler => "Blood Crawler",
            Self::ManEater => "Man Eater",
            Self::DevourerHead => "Devourer",
            Self::DevourerBody => "Devourer Body",
            Self::DevourerTail => "Devourer Tail",
            Self::EaterOfSouls => "Eater of Souls",
            Self::WorldFeederHead => "World Feeder",
            Self::WorldFeederBody => "World Feeder Body",
            Self::WorldFeederTail => "World Feeder Tail",
            Self::Corruptor => "Corruptor",
            Self::MotherSlime => "Mother Slime",
            Self::BabySlime => "Baby Slime",
            Self::Piranha => "Piranha",
            Self::BoneSerpentHead => "Bone Serpent",
            Self::BoneSerpentBody => "Bone Serpent Body",
            Self::BoneSerpentTail => "Bone Serpent Tail",
            Self::Crimera => "Crimera",
            Self::LostGirl => "Lost Girl",
            Self::Nymph => "Nymph",
            Self::GiantTortoise => "Giant Tortoise",
            Self::IceTortoise => "Ice Tortoise",
            Self::Mimic => "Mimic",
            Self::BlueJellyfish => "Blue Jellyfish",
            Self::GreenJellyfish => "Green Jellyfish",
            Self::FireImp => "Fire Imp",
            Self::Shark => "Shark",
            Self::GiantBat => "Giant Bat",
            Self::GiantFlyingFox => "Giant Flying Fox",
            Self::LavaSlime => "Lava Slime",
            Self::Medusa => "Medusa",
            Self::WyvernHead => "Wyvern",
            Self::WyvernBody => "Wyvern Body",
            Self::WyvernTail => "Wyvern Tail",
            Self::Bunny => "Bunny",
            Self::GoblinSorcerer => "Goblin Sorcerer",
            Self::Clown => "Clown",
            Self::Necromancer => "Necromancer",
            Self::Hoplite => "Hoplite",
            Self::GraniteElemental => "Granite Elemental",
            Self::CursedSkull => "Cursed Skull",
            Self::GiantCursedSkull => "Giant Cursed Skull",
            Self::IceElemental => "Ice Elemental",
            Self::PigronCorruption => "Pigron (Corruption)",
            Self::PigronHallow => "Pigron (Hallow)",
            Self::PigronCrimson => "Pigron (Crimson)",
            Self::Paladin => "Paladin",
            Self::BoneLee => "Bone Lee",
            Self::GiantShelly => "Giant Shelly",
            Self::GiantShellyOrange => "Giant Shelly (orange)",
            Self::DiabolistRed => "Diabolist (red)",
            Self::DiabolistWhite => "Diabolist (white)",
            Self::DesertSpirit => "Desert Spirit",
            Self::LamiaLight => "Lamia (light)",
            Self::LamiaDark => "Lamia (dark)",
            Self::Ghoul => "Ghoul",
            Self::VileGhoul => "Vile Ghoul",
            Self::TaintedGhoul => "Tainted Ghoul",
            Self::DreamerGhoul => "Dreamer Ghoul",
            Self::MeteorHead => "Meteor Head",
            Self::Mummy => "Mummy",
            Self::DarkMummy => "Dark Mummy",
            Self::LightMummy => "Light Mummy",
            Self::BloodMummy => "Blood Mummy",
            Self::IceGolem => "Ice Golem",
            Self::Crawdad => "Crawdad",
            Self::CrawdadBlue => "Crawdad (blue)",
            Self::SandPoacher => "Sand Poacher",
            Self::SandElemental => "Sand Elemental",
            Self::RaggedCaster => "Ragged Caster",
            Self::RaggedCasterOpenCoat => "Open Coat Ragged Caster",
            Self::SkeletonCommando => "Skeleton Commando",
            Self::SkeletonSniper => "Skeleton Sniper",
            Self::TacticalSkeleton => "Tactical Skeleton",
            Self::AntlionCharger => "Antlion Charger",
            Self::GiantAntlionCharger => "Giant Antlion Charger",
            Self::Salamander => "Salamander",
            Self::Basilisk => "Basilisk",
            Self::DuneSplicerHead => "Dune Splicer",
            Self::DuneSplicerBody => "Dune Splicer Body",
            Self::DuneSplicerTail => "Dune Splicer Tail",
            Self::AntlionSwarmer => "Antlion Swarmer",
            Self::GiantAntlionSwarmer => "Giant Antlion Swarmer",
            Self::TombCrawlerHead => "Tomb Crawler",
            Self::TombCrawlerBody => "Tomb Crawler Body",
            Self::TombCrawlerTail => "Tomb Crawler Tail",
            Self::Derpling => "Derpling",
            Self::Herpling => "Herpling",
            Self::Moth => "Moth",
            Self::Bee => "Bee",
            Self::SmallBee => "Small Bee",
            Self::BlackRecluse => "Black Recluse",
            Self::JungleCreeper => "Jungle Creeper",
            Self::MossHornet => "Moss Hornet",
            Self::AngryTrapper => "Angry Trapper",
            Self::Arapaima => "Arapaima",
            Self::Goldfish => "Goldfish",
            Self::CorruptGoldfish => "Corrupt Goldfish",
            Self::ViciousGoldfish => "Vicious Goldfish",
            Self::RuneWizard => "Rune Wizard",
            Self::Tim => "Tim",
            Self::Pufferfish => "Pufferfish",
            Self::AnglerFish => "Angler Fish",
            Self::PinkJellyfish => "Pink Jellyfish",
            Self::FungoFish => "Fungo Fish",
            Self::BloodJelly => "Blood Jelly",
            Self::Orca => "Orca",
            Self::Demon => "Demon",
            Self::VoodooDemon => "Voodoo Demon",
            Self::RedDevil => "Red Devil",
            Self::Hellbat => "Hellbat",
            Self::LavaBat => "Lava Bat",
            Self::IceBat => "Ice Bat",
            Self::JungleBat => "Jungle Bat",
            Self::SporeBat => "Spore Bat",
            Self::UndeadMiner => "Undead Miner",
            Self::Werewolf => "Werewolf",
            Self::PossessedArmor => "Possessed Armor",
            Self::ArmoredSkeleton => "Armored Skeleton",
            Self::WanderingEye => "Wandering Eye",
            Self::BloodSquid => "Blood Squid",
            Self::BloodFeeder => "Blood Feeder",
            Self::Nailhead => "Nailhead",
            Self::Psycho => "Psycho",
            Self::Reaper => "Reaper",
            Self::Butcher => "Butcher",
            Self::DeadlySphere => "Deadly Sphere",
            Self::DrManFly => "Dr. Man Fly",
            Self::Possessed => "The Possessed",
            Self::Eyezor => "Eyezor",
            Self::Fritz => "Fritz",
            Self::CreatureFromTheDeep => "Creature from the Deep",
            Self::BlueArmoredBones => "Blue Armored Bones",
            Self::MaceBlueArmoredBones => "Mace Blue Armored Bones",
            Self::SwordBlueArmoredBones => "Sword Blue Armored Bones",
            Self::NoPantsBlueArmoredBones => "No Pants Blue Armored Bones",
            Self::DungeonSpirit => "Dungeon Spirit",
            Self::RustyArmoredBonesAxe => "Axe Rusty Armored Bones",
            Self::RustyArmoredBonesFlail => "Flail Rusty Armored Bones",
            Self::RustyArmoredBonesSword => "Sword Rusty Armored Bones",
            Self::RustyArmoredBonesNoArmor => "Sword No Armor Rusty Armored Bones",
            Self::HellArmoredBones => "Hell Armored Bones",
            Self::HellArmoredBonesSpikeShield => "Spike Shield Hell Armored Bones",
            Self::HellArmoredBonesMace => "Mace Hell Armored Bones",
            Self::HellArmoredBonesSword => "Sword Hell Armored Bones",
            Self::AngryNimbus => "Angry Nimbus",
            Self::IchorSticker => "Ichor Sticker",
            Self::FloatyGross => "Floaty Gross",
            Self::FungiBulb => "Fungi Bulb",
            Self::CorruptSlime => "Corrupt Slime",
            Self::Slimeling => "Slimeling",
            Self::MushiLadybug => "Mushi Ladybug",
            Self::SpikedJungleSlime => "Spiked Jungle Slime",
            Self::AngryBones => "Angry Bones",
            Self::BigAngryBones => "Big Angry Bones",
            Self::BigMuscleBones => "Big Muscle Angry Bones",
            Self::BigHelmetBones => "Big Helmet Angry Bones",
        }
    }

    /// Type for a raw id, if known.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn from_id(id: u16) -> Option<Self> {
        Some(match id {
            2 => Self::Slime,
            3 => Self::DemonEye,
            4 => Self::EyeOfCthulhu,
            5 => Self::KingSlime,
            6 => Self::QueenBee,
            7 => Self::CaveBat,
            8 => Self::Skeletron,
            9 => Self::EaterOfWorlds,
            10 => Self::EaterOfWorldsSegment,
            30 => Self::BrainOfCthulhu,
            31 => Self::Creeper,
            40 => Self::Harpy,
            41 => Self::Zombie,
            42 => Self::Vulture,
            43 => Self::Hornet,
            50 => Self::WallOfFlesh,
            60 => Self::DukeFishron,
            61 => Self::QueenSlime,
            62 => Self::TheDestroyer,
            63 => Self::Plantera,
            64 => Self::Golem,
            65 => Self::MoonLord,
            66 => Self::EmpressOfLight,
            67 => Self::SkeletronPrime,
            68 => Self::Retinazer,
            69 => Self::Spazmatism,
            70 => Self::LunaticCultist,
            71 => Self::Deerclops,
            72 => Self::MartianSaucer,
            73 => Self::PrimeArm,
            74 => Self::Goblin,
            75 => Self::BloodZombie,
            76 => Self::Drippler,
            77 => Self::Mothron,
            78 => Self::Vampire,
            79 => Self::Pumpking,
            80 => Self::Scarecrow,
            81 => Self::Hellhound,
            82 => Self::Poltergeist,
            83 => Self::ZombieElf,
            84 => Self::IceQueen,
            85 => Self::GingerbreadMan,
            86 => Self::PirateDeckhand,
            87 => Self::PirateCorsair,
            88 => Self::FlyingDutchman,
            89 => Self::MartianDrone,
            90 => Self::Everscream,
            91 => Self::IceSlime,
            92 => Self::Frankenstein,
            93 => Self::SwampThing,
            94 => Self::Skeleton,
            95 => Self::SkeletonArcher,
            96 => Self::DarkCaster,
            97 => Self::Wraith,
            98 => Self::GiantWormHead,
            99 => Self::GiantWormBody,
            100 => Self::GiantWormTail,
            101 => Self::FaceMonster,
            102 => Self::Antlion,
            103 => Self::WallCreeper,
            104 => Self::BloodCrawler,
            105 => Self::ManEater,
            106 => Self::DevourerHead,
            107 => Self::DevourerBody,
            108 => Self::DevourerTail,
            109 => Self::EaterOfSouls,
            110 => Self::WorldFeederHead,
            111 => Self::WorldFeederBody,
            112 => Self::WorldFeederTail,
            113 => Self::Corruptor,
            114 => Self::MotherSlime,
            115 => Self::BabySlime,
            116 => Self::Piranha,
            117 => Self::BoneSerpentHead,
            118 => Self::BoneSerpentBody,
            119 => Self::BoneSerpentTail,
            120 => Self::Crimera,
            121 => Self::LostGirl,
            122 => Self::Nymph,
            123 => Self::GiantTortoise,
            124 => Self::IceTortoise,
            125 => Self::Mimic,
            126 => Self::BlueJellyfish,
            127 => Self::GreenJellyfish,
            128 => Self::FireImp,
            129 => Self::Shark,
            130 => Self::GiantBat,
            131 => Self::GiantFlyingFox,
            132 => Self::LavaSlime,
            133 => Self::Medusa,
            134 => Self::WyvernHead,
            135 => Self::WyvernBody,
            136 => Self::WyvernTail,
            137 => Self::Bunny,
            138 => Self::GoblinSorcerer,
            139 => Self::Clown,
            140 => Self::Necromancer,
            141 => Self::Hoplite,
            142 => Self::GraniteElemental,
            143 => Self::CursedSkull,
            183 => Self::GiantCursedSkull,
            144 => Self::IceElemental,
            145 => Self::PigronCorruption,
            146 => Self::PigronHallow,
            147 => Self::PigronCrimson,
            148 => Self::Paladin,
            149 => Self::BoneLee,
            150 => Self::GiantShelly,
            151 => Self::GiantShellyOrange,
            152 => Self::DiabolistRed,
            153 => Self::DiabolistWhite,
            158 => Self::DesertSpirit,
            159 => Self::LamiaLight,
            160 => Self::LamiaDark,
            161 => Self::Ghoul,
            162 => Self::VileGhoul,
            163 => Self::TaintedGhoul,
            164 => Self::DreamerGhoul,
            165 => Self::MeteorHead,
            166 => Self::Mummy,
            167 => Self::DarkMummy,
            168 => Self::LightMummy,
            169 => Self::BloodMummy,
            170 => Self::IceGolem,
            171 => Self::Crawdad,
            172 => Self::CrawdadBlue,
            173 => Self::SandPoacher,
            174 => Self::SandElemental,
            175 => Self::RaggedCaster,
            176 => Self::RaggedCasterOpenCoat,
            177 => Self::SkeletonCommando,
            178 => Self::SkeletonSniper,
            179 => Self::TacticalSkeleton,
            180 => Self::AntlionCharger,
            181 => Self::GiantAntlionCharger,
            182 => Self::Salamander,
            184 => Self::Basilisk,
            185 => Self::DuneSplicerHead,
            186 => Self::DuneSplicerBody,
            187 => Self::DuneSplicerTail,
            188 => Self::AntlionSwarmer,
            189 => Self::GiantAntlionSwarmer,
            190 => Self::TombCrawlerHead,
            191 => Self::TombCrawlerBody,
            192 => Self::TombCrawlerTail,
            193 => Self::Derpling,
            194 => Self::Herpling,
            195 => Self::Moth,
            196 => Self::Bee,
            197 => Self::SmallBee,
            198 => Self::BlackRecluse,
            199 => Self::JungleCreeper,
            200 => Self::MossHornet,
            201 => Self::AngryTrapper,
            202 => Self::Arapaima,
            203 => Self::Goldfish,
            204 => Self::CorruptGoldfish,
            205 => Self::ViciousGoldfish,
            206 => Self::RuneWizard,
            207 => Self::Tim,
            208 => Self::Pufferfish,
            209 => Self::AnglerFish,
            210 => Self::PinkJellyfish,
            211 => Self::FungoFish,
            212 => Self::BloodJelly,
            213 => Self::Orca,
            214 => Self::Demon,
            215 => Self::VoodooDemon,
            216 => Self::RedDevil,
            217 => Self::Hellbat,
            219 => Self::LavaBat,
            220 => Self::IceBat,
            221 => Self::JungleBat,
            222 => Self::SporeBat,
            223 => Self::UndeadMiner,
            224 => Self::Werewolf,
            225 => Self::PossessedArmor,
            226 => Self::ArmoredSkeleton,
            227 => Self::WanderingEye,
            228 => Self::BloodSquid,
            229 => Self::BloodFeeder,
            230 => Self::Nailhead,
            231 => Self::Psycho,
            232 => Self::Reaper,
            233 => Self::Butcher,
            234 => Self::DeadlySphere,
            235 => Self::DrManFly,
            236 => Self::Possessed,
            237 => Self::Eyezor,
            238 => Self::Fritz,
            239 => Self::CreatureFromTheDeep,
            240 => Self::BlueArmoredBones,
            241 => Self::MaceBlueArmoredBones,
            242 => Self::SwordBlueArmoredBones,
            243 => Self::NoPantsBlueArmoredBones,
            244 => Self::DungeonSpirit,
            245 => Self::RustyArmoredBonesAxe,
            246 => Self::RustyArmoredBonesFlail,
            247 => Self::RustyArmoredBonesSword,
            248 => Self::RustyArmoredBonesNoArmor,
            249 => Self::HellArmoredBones,
            250 => Self::HellArmoredBonesSpikeShield,
            251 => Self::HellArmoredBonesMace,
            252 => Self::HellArmoredBonesSword,
            253 => Self::AngryNimbus,
            254 => Self::IchorSticker,
            255 => Self::FloatyGross,
            256 => Self::FungiBulb,
            257 => Self::CorruptSlime,
            258 => Self::Slimeling,
            259 => Self::MushiLadybug,
            218 => Self::SpikedJungleSlime,
            154 => Self::AngryBones,
            155 => Self::BigAngryBones,
            156 => Self::BigMuscleBones,
            157 => Self::BigHelmetBones,
            _ => return None,
        })
    }

    /// Creates a new NPC of this type at `(x, y)`.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn spawn(self, x: f32, y: f32) -> Npc {
        let id = self.id();
        match self {
            Self::Slime => Npc::slime(id, x, y),
            Self::DemonEye => Npc::demon_eye(id, x, y),
            Self::EyeOfCthulhu => Npc::eye_of_cthulhu(id, x, y),
            Self::KingSlime => Npc::king_slime(id, x, y),
            Self::QueenBee => Npc::queen_bee(id, x, y),
            Self::CaveBat => Npc::cave_bat(id, x, y),
            Self::Skeletron => Npc::skeletron(id, x, y),
            Self::EaterOfWorlds => Npc::eater_of_worlds(id, x, y),
            Self::EaterOfWorldsSegment => Npc::worm_segment(id, x, y),
            Self::BrainOfCthulhu => Npc::brain_of_cthulhu(id, x, y),
            Self::Creeper => Npc::creeper(id, x, y),
            Self::Harpy => Npc::harpy(id, x, y),
            Self::Zombie => Npc::zombie(id, x, y),
            Self::Skeleton => Npc::skeleton(id, x, y),
            Self::SkeletonArcher => Npc::skeleton_archer(id, x, y),
            Self::DarkCaster => Npc::dark_caster(id, x, y),
            Self::Wraith => Npc::wraith(id, x, y),
            Self::GiantWormHead => Npc::giant_worm_head(id, x, y),
            Self::GiantWormBody => Npc::giant_worm_body(id, x, y),
            Self::GiantWormTail => Npc::giant_worm_tail(id, x, y),
            Self::FaceMonster => Npc::face_monster(id, x, y),
            Self::Antlion => Npc::antlion(id, x, y),
            Self::WallCreeper => Npc::wall_creeper(id, x, y),
            Self::BloodCrawler => Npc::blood_crawler(id, x, y),
            Self::ManEater => Npc::man_eater(id, x, y),
            Self::DevourerHead => Npc::devourer_head(id, x, y),
            Self::DevourerBody => Npc::devourer_body(id, x, y),
            Self::DevourerTail => Npc::devourer_tail(id, x, y),
            Self::EaterOfSouls => Npc::eater_of_souls(id, x, y),
            Self::WorldFeederHead => Npc::world_feeder_head(id, x, y),
            Self::WorldFeederBody => Npc::world_feeder_body(id, x, y),
            Self::WorldFeederTail => Npc::world_feeder_tail(id, x, y),
            Self::Corruptor => Npc::corruptor(id, x, y),
            Self::MotherSlime => Npc::mother_slime(id, x, y),
            Self::BabySlime => Npc::baby_slime(id, x, y),
            Self::Piranha => Npc::piranha(id, x, y),
            Self::BoneSerpentHead => Npc::bone_serpent_head(id, x, y),
            Self::BoneSerpentBody => Npc::bone_serpent_body(id, x, y),
            Self::BoneSerpentTail => Npc::bone_serpent_tail(id, x, y),
            Self::Crimera => Npc::crimera(id, x, y),
            Self::LostGirl => Npc::lost_girl(id, x, y),
            Self::Nymph => Npc::nymph(id, x, y),
            Self::GiantTortoise => Npc::giant_tortoise(id, x, y),
            Self::IceTortoise => Npc::ice_tortoise(id, x, y),
            Self::Mimic => Npc::mimic(id, x, y),
            Self::BlueJellyfish => Npc::blue_jellyfish(id, x, y),
            Self::GreenJellyfish => Npc::green_jellyfish(id, x, y),
            Self::FireImp => Npc::fire_imp(id, x, y),
            Self::Shark => Npc::shark(id, x, y),
            Self::GiantBat => Npc::giant_bat(id, x, y),
            Self::GiantFlyingFox => Npc::giant_flying_fox(id, x, y),
            Self::LavaSlime => Npc::lava_slime(id, x, y),
            Self::Medusa => Npc::medusa(id, x, y),
            Self::WyvernHead => Npc::wyvern_head(id, x, y),
            Self::WyvernBody => Npc::wyvern_body(id, x, y),
            Self::WyvernTail => Npc::wyvern_tail(id, x, y),
            Self::Bunny => Npc::bunny(id, x, y),
            Self::GoblinSorcerer => Npc::goblin_sorcerer(id, x, y),
            Self::Clown => Npc::clown(id, x, y),
            Self::Necromancer => Npc::necromancer(id, x, y),
            Self::Hoplite => Npc::hoplite(id, x, y),
            Self::GraniteElemental => Npc::granite_elemental(id, x, y),
            Self::CursedSkull => Npc::cursed_skull(id, x, y),
            Self::GiantCursedSkull => Npc::giant_cursed_skull(id, x, y),
            Self::IceElemental => Npc::ice_elemental(id, x, y),
            Self::PigronCorruption | Self::PigronHallow | Self::PigronCrimson => {
                Npc::pigron(id, x, y)
            }
            Self::Paladin => Npc::paladin(id, x, y),
            Self::BoneLee => Npc::bone_lee(id, x, y),
            Self::GiantShelly | Self::GiantShellyOrange => Npc::giant_shelly(id, x, y),
            Self::DiabolistRed => Npc::diabolist(id, x, y, false),
            Self::DiabolistWhite => Npc::diabolist(id, x, y, true),
            Self::DesertSpirit => Npc::desert_spirit(id, x, y),
            Self::LamiaLight | Self::LamiaDark => Npc::lamia(id, x, y),
            Self::Ghoul => Npc::ghoul(id, x, y),
            Self::VileGhoul => Npc::vile_ghoul(id, x, y),
            Self::TaintedGhoul => Npc::tainted_ghoul(id, x, y),
            Self::DreamerGhoul => Npc::dreamer_ghoul(id, x, y),
            Self::MeteorHead => Npc::meteor_head(id, x, y),
            Self::Mummy => Npc::mummy(id, x, y),
            Self::DarkMummy => Npc::dark_mummy(id, x, y),
            Self::LightMummy => Npc::light_mummy(id, x, y),
            Self::BloodMummy => Npc::blood_mummy(id, x, y),
            Self::IceGolem => Npc::ice_golem(id, x, y),
            Self::Crawdad | Self::CrawdadBlue => Npc::crawdad(id, x, y),
            Self::SandPoacher => Npc::sand_poacher(id, x, y),
            Self::SandElemental => Npc::sand_elemental(id, x, y),
            Self::RaggedCaster => Npc::ragged_caster(id, x, y),
            Self::RaggedCasterOpenCoat => Npc::open_coat_ragged_caster(id, x, y),
            Self::SkeletonCommando => Npc::skeleton_commando(id, x, y),
            Self::SkeletonSniper => Npc::skeleton_sniper(id, x, y),
            Self::TacticalSkeleton => Npc::tactical_skeleton(id, x, y),
            Self::AntlionCharger => Npc::antlion_charger(id, x, y),
            Self::GiantAntlionCharger => Npc::giant_antlion_charger(id, x, y),
            Self::Salamander => Npc::salamander(id, x, y),
            Self::Basilisk => Npc::basilisk(id, x, y),
            Self::DuneSplicerHead => Npc::dune_splicer_head(id, x, y),
            Self::DuneSplicerBody => Npc::dune_splicer_body(id, x, y),
            Self::DuneSplicerTail => Npc::dune_splicer_tail(id, x, y),
            Self::AntlionSwarmer => Npc::antlion_swarmer(id, x, y),
            Self::GiantAntlionSwarmer => Npc::giant_antlion_swarmer(id, x, y),
            Self::TombCrawlerHead => Npc::tomb_crawler_head(id, x, y),
            Self::TombCrawlerBody => Npc::tomb_crawler_body(id, x, y),
            Self::TombCrawlerTail => Npc::tomb_crawler_tail(id, x, y),
            Self::Derpling => Npc::derpling(id, x, y),
            Self::Herpling => Npc::herpling(id, x, y),
            Self::Moth => Npc::moth(id, x, y),
            Self::Bee => Npc::bee(id, x, y),
            Self::SmallBee => Npc::small_bee(id, x, y),
            Self::BlackRecluse => Npc::black_recluse(id, x, y),
            Self::JungleCreeper => Npc::jungle_creeper(id, x, y),
            Self::MossHornet => Npc::moss_hornet(id, x, y),
            Self::AngryTrapper => Npc::angry_trapper(id, x, y),
            Self::Arapaima => Npc::arapaima(id, x, y),
            Self::Goldfish => Npc::goldfish(id, x, y),
            Self::CorruptGoldfish => Npc::corrupt_goldfish(id, x, y),
            Self::ViciousGoldfish => Npc::vicious_goldfish(id, x, y),
            Self::RuneWizard => Npc::rune_wizard(id, x, y),
            Self::Tim => Npc::tim(id, x, y),
            Self::Pufferfish => Npc::pufferfish(id, x, y),
            Self::AnglerFish => Npc::angler_fish(id, x, y),
            Self::PinkJellyfish => Npc::pink_jellyfish(id, x, y),
            Self::FungoFish => Npc::fungo_fish(id, x, y),
            Self::BloodJelly => Npc::blood_jelly(id, x, y),
            Self::Orca => Npc::orca(id, x, y),
            Self::Demon => Npc::demon(id, x, y),
            Self::VoodooDemon => Npc::voodoo_demon(id, x, y),
            Self::RedDevil => Npc::red_devil(id, x, y),
            Self::Hellbat => Npc::hellbat(id, x, y),
            Self::LavaBat => Npc::lava_bat(id, x, y),
            Self::IceBat => Npc::ice_bat(id, x, y),
            Self::JungleBat => Npc::jungle_bat(id, x, y),
            Self::SporeBat => Npc::spore_bat(id, x, y),
            Self::UndeadMiner => Npc::undead_miner(id, x, y),
            Self::Werewolf => Npc::werewolf(id, x, y),
            Self::PossessedArmor => Npc::possessed_armor(id, x, y),
            Self::ArmoredSkeleton => Npc::armored_skeleton(id, x, y),
            Self::WanderingEye => Npc::wandering_eye(id, x, y),
            Self::BloodSquid => Npc::blood_squid(id, x, y),
            Self::BloodFeeder => Npc::blood_feeder(id, x, y),
            Self::Nailhead => Npc::nailhead(id, x, y),
            Self::Psycho => Npc::psycho(id, x, y),
            Self::Reaper => Npc::reaper(id, x, y),
            Self::Butcher => Npc::butcher(id, x, y),
            Self::DeadlySphere => Npc::deadly_sphere(id, x, y),
            Self::DrManFly => Npc::dr_man_fly(id, x, y),
            Self::Possessed => Npc::possessed(id, x, y),
            Self::Eyezor => Npc::eyezor(id, x, y),
            Self::Fritz => Npc::fritz(id, x, y),
            Self::CreatureFromTheDeep => Npc::creature_from_the_deep(id, x, y),
            Self::BlueArmoredBones => Npc::blue_armored_bones(id, x, y),
            Self::MaceBlueArmoredBones => Npc::mace_blue_armored_bones(id, x, y),
            Self::SwordBlueArmoredBones => Npc::sword_blue_armored_bones(id, x, y),
            Self::NoPantsBlueArmoredBones => Npc::no_pants_blue_armored_bones(id, x, y),
            Self::DungeonSpirit => Npc::dungeon_spirit(id, x, y),
            Self::RustyArmoredBonesAxe => Npc::rusty_armored_bones_axe(id, x, y),
            Self::RustyArmoredBonesFlail => Npc::rusty_armored_bones_flail(id, x, y),
            Self::RustyArmoredBonesSword => Npc::rusty_armored_bones_sword(id, x, y),
            Self::RustyArmoredBonesNoArmor => Npc::rusty_armored_bones_no_armor(id, x, y),
            Self::HellArmoredBones => Npc::hell_armored_bones(id, x, y),
            Self::HellArmoredBonesSpikeShield => Npc::hell_armored_bones_spike_shield(id, x, y),
            Self::HellArmoredBonesMace => Npc::hell_armored_bones_mace(id, x, y),
            Self::HellArmoredBonesSword => Npc::hell_armored_bones_sword(id, x, y),
            Self::AngryNimbus => Npc::angry_nimbus(id, x, y),
            Self::IchorSticker => Npc::ichor_sticker(id, x, y),
            Self::FloatyGross => Npc::floaty_gross(id, x, y),
            Self::FungiBulb => Npc::fungi_bulb(id, x, y),
            Self::CorruptSlime => Npc::corrupt_slime(id, x, y),
            Self::Slimeling => Npc::slimeling(id, x, y),
            Self::MushiLadybug => Npc::mushi_ladybug(id, x, y),
            Self::SpikedJungleSlime => Npc::spiked_jungle_slime(id, x, y),
            Self::AngryBones => Npc::angry_bones(id, x, y),
            Self::BigAngryBones => Npc::big_angry_bones(id, x, y),
            Self::BigMuscleBones => Npc::big_muscle_bones(id, x, y),
            Self::BigHelmetBones => Npc::big_helmet_bones(id, x, y),
            Self::Vulture => Npc::vulture(id, x, y),
            Self::Hornet => Npc::hornet(id, x, y),
            Self::WallOfFlesh => Npc::wall_of_flesh(id, x, y),
            Self::DukeFishron => Npc::duke_fishron(id, x, y),
            Self::QueenSlime => Npc::queen_slime(id, x, y),
            Self::TheDestroyer => Npc::the_destroyer(id, x, y),
            Self::Plantera => Npc::plantera(id, x, y),
            Self::Golem => Npc::golem(id, x, y),
            Self::MoonLord => Npc::moon_lord(id, x, y),
            Self::EmpressOfLight => Npc::empress_of_light(id, x, y),
            Self::SkeletronPrime => Npc::skeletron_prime(id, x, y),
            Self::Retinazer => Npc::retinazer(id, x, y),
            Self::Spazmatism => Npc::spazmatism(id, x, y),
            Self::LunaticCultist => Npc::lunatic_cultist(id, x, y),
            Self::Deerclops => Npc::deerclops(id, x, y),
            Self::MartianSaucer => Npc::martian_saucer(id, x, y),
            Self::PrimeArm => Npc::prime_arm(id, x, y),
            Self::Goblin => Npc::goblin(id, x, y),
            Self::BloodZombie => Npc::blood_zombie(id, x, y),
            Self::Drippler => Npc::drippler(id, x, y),
            Self::Mothron => Npc::mothron(id, x, y),
            Self::Vampire => Npc::vampire(id, x, y),
            Self::Pumpking => Npc::pumpking(id, x, y),
            Self::Scarecrow => Npc::scarecrow(id, x, y),
            Self::Hellhound => Npc::hellhound(id, x, y),
            Self::Poltergeist => Npc::poltergeist(id, x, y),
            Self::ZombieElf => Npc::zombie_elf(id, x, y),
            Self::IceQueen => Npc::ice_queen(id, x, y),
            Self::GingerbreadMan => Npc::gingerbread_man(id, x, y),
            Self::PirateDeckhand => Npc::pirate_deckhand(id, x, y),
            Self::PirateCorsair => Npc::pirate_corsair(id, x, y),
            Self::FlyingDutchman => Npc::flying_dutchman(id, x, y),
            Self::MartianDrone => Npc::martian_drone(id, x, y),
            Self::Everscream => Npc::everscream(id, x, y),
            Self::IceSlime => Npc::ice_slime(id, x, y),
            Self::Frankenstein => Npc::frankenstein(id, x, y),
            Self::SwampThing => Npc::swamp_thing(id, x, y),
        }
    }

    /// Boss summoned by an item id, if any.
    ///
    /// Item ids follow the client item registry (15 = Slime Crown,
    /// 19 = Suspicious Looking Eye, 20 = Abeemination, 21 = Mechanical Skull,
    /// 22 = Lihzahrd Power Cell).
    #[must_use]
    pub fn from_summon_item(item: u16) -> Option<Self> {
        match item {
            15 => Some(Self::KingSlime),
            19 => Some(Self::EyeOfCthulhu),
            20 => Some(Self::QueenBee),
            21 => Some(Self::SkeletronPrime),
            22 => Some(Self::Golem),
            _ => None,
        }
    }
}

/// A hostile NPC with a hitbox, life and contact damage.
#[derive(Debug, Clone)]
// Independent flags: activity, ground contact, collision mode and climbing.
#[allow(clippy::struct_excessive_bools)]
pub struct Npc {
    id: u16,
    net_id: u16,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    width: f32,
    height: f32,
    life: i32,
    max_life: i32,
    contact_damage: i32,
    defense: i32,
    direction: f32,
    active: bool,
    on_ground: bool,
    ai: Ai,
    loot: Vec<ItemStack>,
    loot_table: Option<LootTable>,
    door_request: Option<(usize, usize, bool)>,
    knockback: f32,
    knockback_resist: f32,
    /// Whether the NPC ignores tile collision (ghosts, burrowers).
    no_collision: bool,
    /// Sprite rotation in radians.
    rotation: f32,
    /// Whether the NPC is currently climbing a background wall.
    climbing: bool,
}

impl Npc {
    /// Creates a walker with its top-left corner at `(x, y)`.
    #[must_use]
    pub fn new(
        id: u16,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        life: i32,
        contact_damage: i32,
    ) -> Self {
        Self {
            id,
            net_id: id,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            width: width.max(1.0),
            height: height.max(1.0),
            life: life.max(1),
            max_life: life.max(1),
            contact_damage: contact_damage.max(0),
            defense: 0,
            direction: 1.0,
            active: true,
            on_ground: false,
            ai: Ai::Walker,
            loot: Vec::new(),
            loot_table: None,
            door_request: None,
            knockback: 0.0,
            knockback_resist: 0.0,
            no_collision: false,
            rotation: 0.0,
            climbing: false,
        }
    }

    /// Creates a hopping slime that chases a target.
    #[must_use]
    pub fn slime(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 24.0, 18.0, 30, 8);
        slime.ai = Ai::Slime { jump_timer: 0.0 };
        slime.loot = vec![ItemStack { item: 3, stack: 1 }];
        slime
    }

    /// Creates a flying demon eye that chases a target through the air.
    #[must_use]
    pub fn demon_eye(id: u16, x: f32, y: f32) -> Self {
        let mut eye = Self::new(id, x, y, 20.0, 20.0, 25, 9);
        eye.ai = Ai::Flying;
        eye.loot = vec![ItemStack { item: 3, stack: 1 }];
        eye
    }

    /// Creates a skeleton: a fighter that accelerates toward a target and
    /// jumps over walls.
    #[must_use]
    pub fn skeleton(id: u16, x: f32, y: f32) -> Self {
        let mut skeleton = Self::new(id, x, y, 18.0, 40.0, 60, 20);
        skeleton.defense = 8;
        skeleton.ai = Ai::Skeleton { jump_timer: 0.0 };
        // The original rolls a chain of rare drops; the Hook at 1/25 is the
        // one confirmed by the spec.
        skeleton.loot_table = Some(LootTable::new(
            vec![LootEntry {
                item: ITEM_HOOK,
                stack: 1,
                chance: 1.0 / 25.0,
            }],
            Vec::new(),
        ));
        skeleton
    }

    /// Creates a skeleton archer: a fighter that stops and shoots arrows at
    /// targets in its line of sight.
    #[must_use]
    pub fn skeleton_archer(id: u16, x: f32, y: f32) -> Self {
        let mut archer = Self::new(id, x, y, 18.0, 40.0, 210, 45);
        archer.defense = 14;
        archer.knockback_resist = 0.45;
        archer.ai = Ai::SkeletonArcher {
            jump_timer: 0.0,
            attack_timer: ARCHER_FIRST_SHOT,
            aiming: false,
        };
        archer
    }

    /// Creates a dark caster: a mage that fires water spheres and blinks away
    /// after three casts.
    #[must_use]
    pub fn dark_caster(id: u16, x: f32, y: f32) -> Self {
        let mut caster = Self::new(id, x, y, 18.0, 40.0, 50, 20);
        caster.defense = 2;
        caster.knockback_resist = 0.40;
        caster.ai = Ai::DarkCaster {
            attack_timer: 1.0,
            casts: 0,
            aiming: false,
        };
        caster
    }

    /// Creates a necromancer: a Dungeon caster that fires ricocheting beams.
    #[must_use]
    pub fn necromancer(id: u16, x: f32, y: f32) -> Self {
        let mut mage = Self::new(id, x, y, 18.0, 40.0, 300, 50);
        mage.defense = 18;
        mage.knockback_resist = 0.45;
        mage.ai = Ai::Necromancer {
            attack_timer: NECROMANCER_FIRST_SHOT,
            shots: NECROMANCER_SHOTS,
            // The original blinks immediately on spawn.
            teleport_timer: 0.0,
        };
        mage
    }

    /// Creates a hoplite: a Marble-cave skeleton that hurls javelins.
    #[must_use]
    pub fn hoplite(id: u16, x: f32, y: f32) -> Self {
        let mut hoplite = Self::new(id, x, y, 18.0, 40.0, 70, 22);
        hoplite.defense = 10;
        hoplite.knockback_resist = 0.60;
        hoplite.ai = Ai::Hoplite {
            jump_timer: 0.0,
            attack_timer: 0.0,
            thrown: false,
            aiming: false,
        };
        hoplite
    }

    /// Creates a granite elemental: a floating Granite Cave enemy.
    #[must_use]
    pub fn granite_elemental(id: u16, x: f32, y: f32) -> Self {
        let mut elemental = Self::new(id, x, y, 20.0, 30.0, 40, 24);
        elemental.defense = 8;
        elemental.knockback_resist = 0.40;
        elemental.ai = Ai::GraniteElemental { wander: 0.0 };
        elemental
    }

    /// Creates a cursed skull: a flying Dungeon enemy that passes through
    /// blocks.
    ///
    /// The hitbox follows the visible sprite content; the original's is not
    /// published.
    #[must_use]
    pub fn cursed_skull(id: u16, x: f32, y: f32) -> Self {
        let mut skull = Self::new(id, x, y, 26.0, 28.0, 40, 35);
        skull.defense = 6;
        skull.knockback_resist = 0.80;
        skull.no_collision = true;
        skull.ai = Ai::CursedSkull {
            timer: SKULL_ORBIT_TIME,
            dashing: false,
            attack_timer: 2.0,
        };
        skull
    }

    /// Creates a Giant Cursed Skull: a Hardmode Dungeon skull that casts
    /// Shadowflames.
    ///
    /// The hitbox is the original's 44x44.
    #[must_use]
    pub fn giant_cursed_skull(id: u16, x: f32, y: f32) -> Self {
        let mut skull = Self::new(id, x, y, 44.0, 44.0, 400, 60);
        skull.defense = 20;
        skull.knockback_resist = 0.80;
        skull.no_collision = true;
        skull.ai = Ai::CursedSkull {
            timer: SKULL_ORBIT_TIME,
            dashing: false,
            attack_timer: 2.0,
        };
        skull
    }

    /// Creates an ice elemental: a hovering snow enemy that fires Frost
    /// Blasts.
    ///
    /// The hitbox follows the texture frame; the original's is not published.
    #[must_use]
    pub fn ice_elemental(id: u16, x: f32, y: f32) -> Self {
        let mut elemental = Self::new(id, x, y, 22.0, 54.0, 200, 55);
        elemental.defense = 20;
        elemental.knockback_resist = 0.40;
        elemental.ai = Ai::IceElemental {
            attack_timer: ICE_SHOT_INTERVAL,
            aiming: false,
        };
        elemental
    }

    /// Creates a Pigron: a flying Cavern enemy that phases through blocks.
    ///
    /// The hitbox follows the texture frame; the original's is not published.
    #[must_use]
    pub fn pigron(id: u16, x: f32, y: f32) -> Self {
        let mut pigron = Self::new(id, x, y, 90.0, 66.0, 210, 70);
        pigron.defense = 16;
        pigron.knockback_resist = 0.50;
        pigron.ai = Ai::Pigron {
            phasing: false,
            blocked: 0.0,
        };
        pigron
    }

    /// Creates a Paladin: a heavy Dungeon knight that hurls hammers.
    #[must_use]
    pub fn paladin(id: u16, x: f32, y: f32) -> Self {
        let mut paladin = Self::new(id, x, y, 34.0, 62.0, 5000, 100);
        paladin.defense = 50;
        paladin.knockback_resist = 1.0;
        paladin.ai = Ai::Paladin {
            jump_timer: 0.0,
            attack_timer: PALADIN_INTERVAL,
            aiming: false,
        };
        paladin
    }

    /// Creates a Bone Lee: a fast Dungeon martial artist.
    ///
    /// The hitbox follows the visible sprite content; the original's is not
    /// published.
    #[must_use]
    pub fn bone_lee(id: u16, x: f32, y: f32) -> Self {
        let mut lee = Self::new(id, x, y, 40.0, 48.0, 1000, 90);
        lee.defense = 42;
        lee.knockback_resist = 0.70;
        lee.ai = Ai::BoneLee { jump_timer: 0.0 };
        lee
    }

    /// Creates a Giant Shelly: a Cavern critter that rolls at the target.
    ///
    /// The hitbox follows the sprite frame; the original's is not published.
    #[must_use]
    pub fn giant_shelly(id: u16, x: f32, y: f32) -> Self {
        let mut shelly = Self::new(id, x, y, 40.0, 30.0, 50, SHELLY_DAMAGE);
        shelly.defense = SHELLY_DEFENSE;
        shelly.knockback_resist = 0.25;
        shelly.ai = Ai::GiantShelly {
            phase: TortoisePhase {
                state: TortoiseState::Walk,
                timer: 0.0,
                cooldown: SHELLY_COOLDOWN,
                charge: (1.0, 0.0),
            },
        };
        shelly
    }

    /// Creates a Diabolist: a Dungeon caster that hurls Inferno Bolts.
    ///
    /// `white` selects the stronger White Diabolist variant.
    #[must_use]
    pub fn diabolist(id: u16, x: f32, y: f32, white: bool) -> Self {
        let (life, damage, defense, resist) = if white {
            (250, 60, 10, 0.35)
        } else {
            (200, 50, 12, 0.30)
        };
        let mut mage = Self::new(id, x, y, 18.0, 40.0, life, damage);
        mage.defense = defense;
        mage.knockback_resist = resist;
        mage.ai = Ai::Diabolist {
            attack_timer: DIABOLIST_BOLT_INTERVAL,
            shots: DIABOLIST_BOLTS,
            // The original blinks immediately on spawn.
            teleport_timer: 0.0,
        };
        mage
    }

    /// Creates the Dungeon skeleton family: all four use the fighter AI.
    ///
    /// Hitboxes follow the humanoid skeleton convention; the original's are
    /// not published.
    fn dungeon_bones(
        id: u16,
        x: f32,
        y: f32,
        (life, damage, defense, resist): (i32, i32, i32, f32),
    ) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, life, damage);
        bones.defense = defense;
        bones.knockback_resist = resist;
        bones.ai = Ai::Skeleton { jump_timer: 0.0 };
        bones
    }

    /// Creates an Angry Bones (80 HP, 26 damage, 8 defense).
    #[must_use]
    pub fn angry_bones(id: u16, x: f32, y: f32) -> Self {
        Self::dungeon_bones(id, x, y, (80, 26, 8, 0.20))
    }

    /// Creates a Big Angry Bones (70 HP, 34 damage, 6 defense).
    #[must_use]
    pub fn big_angry_bones(id: u16, x: f32, y: f32) -> Self {
        Self::dungeon_bones(id, x, y, (70, 34, 6, 0.10))
    }

    /// Creates a Big Muscle Angry Bones (70 HP, 28 damage, 12 defense).
    #[must_use]
    pub fn big_muscle_bones(id: u16, x: f32, y: f32) -> Self {
        Self::dungeon_bones(id, x, y, (70, 28, 12, 0.30))
    }

    /// Creates a Big Helmet Angry Bones (120 HP, 24 damage, 14 defense).
    #[must_use]
    pub fn big_helmet_bones(id: u16, x: f32, y: f32) -> Self {
        Self::dungeon_bones(id, x, y, (120, 24, 14, 0.40))
    }

    /// Creates a Desert Spirit: a Desert caster with homing curses.
    #[must_use]
    pub fn desert_spirit(id: u16, x: f32, y: f32) -> Self {
        let mut spirit = Self::new(id, x, y, 18.0, 40.0, 220, 40);
        spirit.defense = 20;
        spirit.knockback_resist = 1.0;
        spirit.ai = Ai::DesertSpirit {
            attack_timer: DESERT_SPIRIT_FIRST_SHOT,
            shots: DESERT_SPIRIT_SHOTS,
            // The original blinks immediately on spawn.
            teleport_timer: 0.0,
        };
        spirit
    }

    /// Creates a Lamia: a Desert serpent fighter.
    ///
    /// The hitbox is the original's 24x44; the sprite is larger.
    #[must_use]
    pub fn lamia(id: u16, x: f32, y: f32) -> Self {
        let mut lamia = Self::new(id, x, y, 24.0, 44.0, 350, 52);
        lamia.defense = 28;
        lamia.knockback_resist = 0.65;
        lamia.ai = Ai::Lamia { jump_timer: 0.0 };
        lamia
    }

    /// Creates a Ghoul variant: an Underground Desert fighter.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    fn ghoul_with(
        id: u16,
        x: f32,
        y: f32,
        (life, damage, defense, resist): (i32, i32, i32, f32),
    ) -> Self {
        let mut ghoul = Self::new(id, x, y, 30.0, 48.0, life, damage);
        ghoul.defense = defense;
        ghoul.knockback_resist = resist;
        ghoul.ai = Ai::Skeleton { jump_timer: 0.0 };
        ghoul
    }

    /// Creates a Ghoul (180 HP, 50 damage, 26 defense).
    #[must_use]
    pub fn ghoul(id: u16, x: f32, y: f32) -> Self {
        Self::ghoul_with(id, x, y, (180, 50, 26, 0.40))
    }

    /// Creates a Vile Ghoul (250 HP, 60 damage, 30 defense).
    #[must_use]
    pub fn vile_ghoul(id: u16, x: f32, y: f32) -> Self {
        Self::ghoul_with(id, x, y, (250, 60, 30, 0.50))
    }

    /// Creates a Tainted Ghoul (220 HP, 64 damage, 32 defense).
    #[must_use]
    pub fn tainted_ghoul(id: u16, x: f32, y: f32) -> Self {
        Self::ghoul_with(id, x, y, (220, 64, 32, 0.50))
    }

    /// Creates a Dreamer Ghoul (300 HP, 54 damage, 32 defense).
    #[must_use]
    pub fn dreamer_ghoul(id: u16, x: f32, y: f32) -> Self {
        Self::ghoul_with(id, x, y, (300, 54, 32, 0.60))
    }

    /// Creates a meteor head: a flaming flyer that passes through blocks.
    ///
    /// The hitbox is a datamined estimate; the original's is not published.
    #[must_use]
    pub fn meteor_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 22.0, 22.0, 26, 40);
        head.defense = 6;
        head.knockback_resist = 0.60;
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a Mummy variant: an Underground Desert fighter.
    ///
    /// The hitbox is the original's 18x40.
    fn mummy_with(
        id: u16,
        x: f32,
        y: f32,
        (life, damage, defense, resist): (i32, i32, i32, f32),
    ) -> Self {
        let mut mummy = Self::new(id, x, y, 18.0, 40.0, life, damage);
        mummy.defense = defense;
        mummy.knockback_resist = resist;
        mummy.ai = Ai::Skeleton { jump_timer: 0.0 };
        mummy
    }

    /// Creates a Mummy (130 HP, 50 damage, 16 defense).
    #[must_use]
    pub fn mummy(id: u16, x: f32, y: f32) -> Self {
        Self::mummy_with(id, x, y, (130, 50, 16, 0.40))
    }

    /// Creates a Dark Mummy (180 HP, 60 damage, 18 defense).
    #[must_use]
    pub fn dark_mummy(id: u16, x: f32, y: f32) -> Self {
        Self::mummy_with(id, x, y, (180, 60, 18, 0.50))
    }

    /// Creates a Light Mummy (200 HP, 55 damage, 18 defense).
    #[must_use]
    pub fn light_mummy(id: u16, x: f32, y: f32) -> Self {
        Self::mummy_with(id, x, y, (200, 55, 18, 0.45))
    }

    /// Creates a Blood Mummy (180 HP, 60 damage, 18 defense).
    #[must_use]
    pub fn blood_mummy(id: u16, x: f32, y: f32) -> Self {
        Self::mummy_with(id, x, y, (180, 60, 18, 0.50))
    }

    /// Creates an Ice Golem: a heavy Snow fighter that fires Frost Beams.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn ice_golem(id: u16, x: f32, y: f32) -> Self {
        let mut golem = Self::new(id, x, y, 60.0, 126.0, 4000, 60);
        golem.defense = 32;
        golem.knockback_resist = 0.95;
        golem.ai = Ai::IceGolem {
            jump_timer: 0.0,
            attack_timer: 1.0,
            aiming: false,
        };
        golem
    }

    /// Creates a Crawdad: a Cavern crustacean with a claw attack.
    ///
    /// The hitbox is the datamined 28x22.
    #[must_use]
    pub fn crawdad(id: u16, x: f32, y: f32) -> Self {
        let mut crawdad = Self::new(id, x, y, 28.0, 22.0, 50, CRAWDAD_DAMAGE);
        crawdad.defense = 6;
        crawdad.ai = Ai::Crawdad {
            jump_timer: 0.0,
            claw_timer: 0.0,
        };
        crawdad
    }

    /// Creates a Sand Poacher: an Underground Desert scorpion that walks or
    /// climbs walls.
    ///
    /// The hitbox follows the ground sprite; the original's is not published.
    #[must_use]
    pub fn sand_poacher(id: u16, x: f32, y: f32) -> Self {
        let mut poacher = Self::new(id, x, y, 60.0, 40.0, 320, 66);
        poacher.defense = 24;
        poacher.knockback_resist = 0.50;
        poacher.ai = Ai::Climber { jump_timer: 0.0 };
        poacher
    }

    /// Creates a Sand Elemental: a Hardmode sandstorm flyer.
    ///
    /// The hitbox is the documented 30x76.
    #[must_use]
    pub fn sand_elemental(id: u16, x: f32, y: f32) -> Self {
        let mut elemental = Self::new(id, x, y, 30.0, 76.0, 5000, 40);
        elemental.defense = 30;
        elemental.knockback_resist = 0.95;
        elemental.ai = Ai::SandElemental {
            attack_timer: SAND_ELEMENTAL_INTERVAL,
        };
        elemental
    }

    /// Creates a Ragged Caster variant: a Dungeon soul caster.
    ///
    /// The hitbox is the documented 18x40.
    fn ragged_caster_with(
        id: u16,
        x: f32,
        y: f32,
        (life, damage, defense, resist): (i32, i32, i32, f32),
    ) -> Self {
        let mut mage = Self::new(id, x, y, 18.0, 40.0, life, damage);
        mage.defense = defense;
        mage.knockback_resist = resist;
        mage.ai = Ai::RaggedCaster {
            attack_timer: RAGGED_FIRST_SHOT,
            shots: 0,
            teleport_timer: RAGGED_FIRST_TELEPORT,
        };
        mage
    }

    /// Creates a Ragged Caster (400 HP, 40 damage, 20 defense).
    #[must_use]
    pub fn ragged_caster(id: u16, x: f32, y: f32) -> Self {
        Self::ragged_caster_with(id, x, y, (400, 40, 20, 0.40))
    }

    /// Creates an Open Coat Ragged Caster (450 HP, 35 damage, 28 defense).
    #[must_use]
    pub fn open_coat_ragged_caster(id: u16, x: f32, y: f32) -> Self {
        Self::ragged_caster_with(id, x, y, (450, 35, 28, 0.50))
    }

    /// Creates a Skeleton Commando: a Dungeon soldier with a rocket launcher.
    #[must_use]
    pub fn skeleton_commando(id: u16, x: f32, y: f32) -> Self {
        let mut commando = Self::new(id, x, y, 18.0, 40.0, 400, 60);
        commando.defense = 28;
        commando.knockback_resist = 0.60;
        commando.ai = Ai::SkeletonCommando {
            jump_timer: 0.0,
            attack_timer: COMMANDO_FIRST_SHOT,
            aiming: false,
        };
        commando
    }

    /// Creates a Skeleton Sniper: a Dungeon marksman.
    #[must_use]
    pub fn skeleton_sniper(id: u16, x: f32, y: f32) -> Self {
        let mut sniper = Self::new(id, x, y, 18.0, 40.0, 400, 60);
        sniper.defense = 28;
        sniper.knockback_resist = 0.60;
        sniper.ai = Ai::SkeletonSniper {
            jump_timer: 0.0,
            attack_timer: SNIPER_FIRST_SHOT,
            aiming: false,
        };
        sniper
    }

    /// Creates a Tactical Skeleton: a Dungeon trooper with a shotgun.
    #[must_use]
    pub fn tactical_skeleton(id: u16, x: f32, y: f32) -> Self {
        let mut tactical = Self::new(id, x, y, 18.0, 40.0, 400, 60);
        tactical.defense = 28;
        tactical.knockback_resist = 0.60;
        tactical.ai = Ai::TacticalSkeleton {
            jump_timer: 0.0,
            attack_timer: TACTICAL_FIRST_SHOT,
            aiming: false,
        };
        tactical
    }

    /// Creates an Antlion Charger (80 HP, 25 damage, 10 defense).
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn antlion_charger(id: u16, x: f32, y: f32) -> Self {
        let mut charger = Self::new(id, x, y, 62.0, 28.0, 80, 25);
        charger.defense = 10;
        charger.knockback_resist = 0.50;
        charger.ai = Ai::AntlionCharger { jump_timer: 0.0 };
        charger
    }

    /// Creates a Giant Antlion Charger (110 HP, 38 damage, 16 defense).
    #[must_use]
    pub fn giant_antlion_charger(id: u16, x: f32, y: f32) -> Self {
        let mut charger = Self::new(id, x, y, 80.0, 36.0, 110, 38);
        charger.defense = 16;
        charger.knockback_resist = 0.60;
        charger.ai = Ai::AntlionCharger { jump_timer: 0.0 };
        charger
    }

    /// Creates a Salamander: a Cavern fighter that spits poison.
    ///
    /// The nine original variants differ only in palette; this type uses the
    /// base one.
    #[must_use]
    pub fn salamander(id: u16, x: f32, y: f32) -> Self {
        let mut salamander = Self::new(id, x, y, 24.0, 44.0, 65, 18);
        salamander.defense = 10;
        salamander.knockback_resist = 0.55;
        salamander.ai = Ai::Salamander {
            jump_timer: 0.0,
            attack_timer: 0.0,
            fired: false,
        };
        salamander
    }

    /// Creates a Basilisk: a Hardmode Desert beast that charges.
    ///
    /// The hitbox is the published 32x31; the sprite is larger.
    #[must_use]
    pub fn basilisk(id: u16, x: f32, y: f32) -> Self {
        let mut basilisk = Self::new(id, x, y, 32.0, 31.0, 270, 65);
        basilisk.defense = 34;
        basilisk.knockback_resist = 0.70;
        // The charging ground fighter is shared with the Antlion Charger.
        basilisk.ai = Ai::AntlionCharger { jump_timer: 0.0 };
        basilisk
    }

    /// Creates a wraith: a hovering ghost that passes through blocks.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn wraith(id: u16, x: f32, y: f32) -> Self {
        let mut wraith = Self::new(id, x, y, 24.0, 40.0, 160, 65);
        wraith.defense = 16;
        wraith.knockback_resist = 0.30;
        wraith.no_collision = true;
        wraith.ai = Ai::Wraith;
        wraith
    }

    /// Creates a Giant Worm head: a burrowing leader that ignores tiles.
    #[must_use]
    pub fn giant_worm_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 18.0, 30.0, 30, 8);
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a Giant Worm body segment.
    #[must_use]
    pub fn giant_worm_body(id: u16, x: f32, y: f32) -> Self {
        let mut body = Self::new(id, x, y, 18.0, 30.0, 30, 4);
        body.defense = 4;
        body.no_collision = true;
        body.ai = Ai::WormSegment;
        body
    }

    /// Creates a Giant Worm tail segment.
    #[must_use]
    pub fn giant_worm_tail(id: u16, x: f32, y: f32) -> Self {
        let mut tail = Self::new(id, x, y, 18.0, 30.0, 30, 4);
        tail.defense = 6;
        tail.no_collision = true;
        tail.ai = Ai::WormSegment;
        tail
    }

    /// Creates a Face Monster: a heavy Crimson fighter that opens doors.
    ///
    /// The hitbox is a community figure (18×44), not an official one.
    #[must_use]
    pub fn face_monster(id: u16, x: f32, y: f32) -> Self {
        let mut monster = Self::new(id, x, y, 18.0, 44.0, 70, 25);
        monster.defense = 10;
        monster.knockback_resist = 0.60;
        monster.ai = Ai::FaceMonster { jump_timer: 0.0 };
        monster
    }

    /// Creates an Antlion: a stationary desert shooter.
    ///
    /// The hitbox matches its head frame; the original only damages and
    /// takes damage on the head.
    #[must_use]
    pub fn antlion(id: u16, x: f32, y: f32) -> Self {
        let mut antlion = Self::new(id, x, y, 24.0, 24.0, 45, 10);
        antlion.defense = 6;
        antlion.knockback_resist = 1.0;
        antlion.ai = Ai::Antlion {
            attack_timer: ANTLION_INTERVAL,
            aiming: false,
        };
        antlion
    }

    /// Creates a Wall Creeper: a spider that climbs background walls.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn wall_creeper(id: u16, x: f32, y: f32) -> Self {
        let mut spider = Self::new(id, x, y, 50.0, 20.0, 80, 30);
        spider.defense = 10;
        spider.knockback_resist = 0.75;
        spider.ai = Ai::Climber { jump_timer: 0.0 };
        spider
    }

    /// Creates a Blood Crawler: the Crimson spider variant.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn blood_crawler(id: u16, x: f32, y: f32) -> Self {
        let mut spider = Self::new(id, x, y, 50.0, 24.0, 60, 30);
        spider.defense = 8;
        spider.knockback_resist = 0.50;
        spider.ai = Ai::Climber { jump_timer: 0.0 };
        spider
    }

    /// Creates a Fire Imp: a teleporting caster.
    #[must_use]
    pub fn fire_imp(id: u16, x: f32, y: f32) -> Self {
        let mut imp = Self::new(id, x, y, 18.0, 40.0, 70, 30);
        imp.defense = 16;
        imp.knockback_resist = 0.50;
        imp.ai = Ai::Caster {
            teleport: IMP_FIRST_TELEPORT,
            shots: 0,
            windup: 0.0,
        };
        imp
    }

    /// Creates a Shark: a fast water predator.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn shark(id: u16, x: f32, y: f32) -> Self {
        let mut shark = Self::new(id, x, y, 100.0, 36.0, 300, 40);
        shark.defense = 2;
        shark.knockback_resist = 0.30;
        shark.ai = Ai::Swimmer { timer: 0.0 };
        shark
    }

    /// Creates a Blue Jellyfish: a slow water drifter.
    #[must_use]
    pub fn blue_jellyfish(id: u16, x: f32, y: f32) -> Self {
        Self::jellyfish(id, x, y, 34, 25, 4)
    }

    /// Creates a Green Jellyfish: the Hardmode variant with a faster burst.
    #[must_use]
    pub fn green_jellyfish(id: u16, x: f32, y: f32) -> Self {
        Self::jellyfish(id, x, y, 120, 80, 30)
    }

    /// Creates a Pink Jellyfish: the Ocean variant.
    #[must_use]
    pub fn pink_jellyfish(id: u16, x: f32, y: f32) -> Self {
        Self::jellyfish(id, x, y, 70, 30, 6)
    }

    /// Creates a Fungo Fish: the Glowing Mushroom jellyfish that never
    /// electrifies.
    #[must_use]
    pub fn fungo_fish(id: u16, x: f32, y: f32) -> Self {
        Self::jellyfish(id, x, y, 140, 90, 20)
    }

    /// Creates a Blood Jelly: the Crimson jellyfish.
    #[must_use]
    pub fn blood_jelly(id: u16, x: f32, y: f32) -> Self {
        Self::jellyfish(id, x, y, 150, 75, 20)
    }

    /// Creates an Orca: a large Hardmode Ocean predator.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn orca(id: u16, x: f32, y: f32) -> Self {
        let mut orca = Self::new(id, x, y, 120.0, 44.0, 400, 50);
        orca.defense = 20;
        orca.knockback_resist = 0.30;
        orca.ai = Ai::Swimmer { timer: 0.0 };
        orca
    }

    fn jellyfish(id: u16, x: f32, y: f32, life: i32, damage: i32, defense: i32) -> Self {
        let mut jelly = Self::new(id, x, y, 26.0, 26.0, life, damage);
        jelly.defense = defense;
        jelly.ai = Ai::Jellyfish {
            drift: 0.0,
            vertical: 0.0,
        };
        jelly
    }

    /// Creates a Mimic: a chest disguise that hops at the target.
    #[must_use]
    pub fn mimic(id: u16, x: f32, y: f32) -> Self {
        let mut mimic = Self::new(id, x, y, 24.0, 24.0, 500, 80);
        mimic.defense = 30;
        mimic.knockback_resist = 0.70;
        mimic.ai = Ai::Mimic {
            revealed: false,
            jumps: 0,
            timer: 0.0,
        };
        mimic
    }

    /// Frame chosen by the AI, when it overrides the sheet animation.
    #[must_use]
    pub fn frame_override(&self) -> Option<u32> {
        match self.ai {
            Ai::Mimic {
                revealed: false, ..
            } => Some(MIMIC_DISGUISE_FRAME),
            Ai::Mimic {
                revealed: true,
                timer,
                ..
            } => Some(MIMIC_ACTIVE_FRAME + (timer * 12.0) as u32 % 5),
            Ai::GiantShelly { phase } if matches!(phase.state, TortoiseState::Charge) => {
                let progress =
                    (SHELLY_CHARGE_TIME - phase.timer).max(0.0) / SHELLY_CHARGE_TIME;
                Some(5 + (progress * 6.0) as u32 % 6)
            }
            // The Wandering Eye shows its mouth form below half health.
            Ai::Flying
                if NpcType::from_id(self.id) == Some(NpcType::WanderingEye)
                    && self.life() * 2 < self.max_life() =>
            {
                Some(2)
            }
            _ => None,
        }
    }

    /// Creates a Giant Tortoise: a shelled charger of the Jungle.
    #[must_use]
    pub fn giant_tortoise(id: u16, x: f32, y: f32) -> Self {
        let mut tortoise = Self::new(id, x, y, 46.0, 32.0, 470, 80);
        tortoise.defense = 30;
        tortoise.knockback_resist = 0.70;
        tortoise.ai = Self::tortoise_ai();
        tortoise
    }

    /// Creates an Ice Tortoise: the snow variant of the charger.
    #[must_use]
    pub fn ice_tortoise(id: u16, x: f32, y: f32) -> Self {
        let mut tortoise = Self::new(id, x, y, 46.0, 32.0, 400, 55);
        tortoise.defense = 28;
        tortoise.knockback_resist = 0.70;
        tortoise.ai = Self::tortoise_ai();
        tortoise
    }

    fn tortoise_ai() -> Ai {
        Ai::Tortoise(TortoisePhase {
            state: TortoiseState::Walk,
            timer: 0.0,
            cooldown: TORTOISE_COOLDOWN,
            charge: (1.0, 0.0),
        })
    }

    /// Creates a Lost Girl: a disguised Nymph that stands still.
    #[must_use]
    pub fn lost_girl(id: u16, x: f32, y: f32) -> Self {
        let mut girl = Self::new(id, x, y, 20.0, 42.0, 250, 10);
        girl.defense = 30;
        girl.knockback_resist = 0.50;
        girl.ai = Ai::LostGirl;
        girl
    }

    /// Creates a revealed Nymph: a fast fighter.
    #[must_use]
    pub fn nymph(id: u16, x: f32, y: f32) -> Self {
        let mut nymph = Self::new(id, x, y, 20.0, 42.0, 300, 35);
        nymph.defense = 16;
        nymph.knockback_resist = 0.60;
        nymph.ai = Ai::Nymph { jump_timer: 0.0 };
        nymph
    }

    /// Turns the NPC into `kind`, keeping position, velocity, identity and life.
    pub fn transform(&mut self, kind: NpcType) {
        let mut next = kind.spawn(self.x, self.y);
        next.net_id = self.net_id;
        next.life = self.life.min(next.max_life);
        next.vx = self.vx;
        next.vy = self.vy;
        next.direction = self.direction;
        *self = next;
    }

    /// Creates a Crimera: a flying Crimson enemy.
    #[must_use]
    pub fn crimera(id: u16, x: f32, y: f32) -> Self {
        let mut crimera = Self::new(id, x, y, 30.0, 30.0, 40, 22);
        crimera.defense = 8;
        crimera.knockback_resist = 0.50;
        crimera.ai = Ai::Flying;
        crimera
    }

    /// Creates a Bone Serpent head: an Underworld burrowing worm leader.
    #[must_use]
    pub fn bone_serpent_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 42.0, 76.0, 300, 36);
        head.defense = 12;
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a Bone Serpent body segment.
    #[must_use]
    pub fn bone_serpent_body(id: u16, x: f32, y: f32) -> Self {
        let mut body = Self::new(id, x, y, 42.0, 24.0, 300, 20);
        body.defense = 18;
        body.no_collision = true;
        body.ai = Ai::WormSegment;
        body
    }

    /// Creates a Bone Serpent tail segment.
    #[must_use]
    pub fn bone_serpent_tail(id: u16, x: f32, y: f32) -> Self {
        let mut tail = Self::new(id, x, y, 22.0, 24.0, 300, 16);
        tail.defense = 18;
        tail.no_collision = true;
        tail.ai = Ai::WormSegment;
        tail
    }

    /// Creates a Wyvern head: a Hardmode sky worm leader.
    #[must_use]
    pub fn wyvern_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 36.0, 100.0, 4000, 80);
        head.defense = 10;
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a Wyvern body segment.
    #[must_use]
    pub fn wyvern_body(id: u16, x: f32, y: f32) -> Self {
        let mut body = Self::new(id, x, y, 32.0, 44.0, 4000, 40);
        body.defense = 20;
        body.no_collision = true;
        body.ai = Ai::WormSegment;
        body
    }

    /// Creates a Wyvern tail segment.
    #[must_use]
    pub fn wyvern_tail(id: u16, x: f32, y: f32) -> Self {
        let mut tail = Self::new(id, x, y, 18.0, 96.0, 4000, 40);
        tail.defense = 20;
        tail.no_collision = true;
        tail.ai = Ai::WormSegment;
        tail
    }

    /// Creates a Medusa: a marble-cave fighter with a petrifying gaze.
    #[must_use]
    pub fn medusa(id: u16, x: f32, y: f32) -> Self {
        let mut medusa = Self::new(id, x, y, 18.0, 40.0, 400, 30);
        medusa.defense = 20;
        medusa.knockback_resist = 0.85;
        medusa.ai = Ai::Medusa {
            phase: MedusaPhase::Idle,
            timer: 0.0,
            cooldown: 0.0,
            gaze: false,
        };
        medusa
    }

    /// Creates a Goblin Sorcerer: a caster that teleports and hurls Chaos Balls.
    #[must_use]
    pub fn goblin_sorcerer(id: u16, x: f32, y: f32) -> Self {
        let mut sorcerer = Self::new(id, x, y, 18.0, 38.0, 40, 20);
        sorcerer.defense = 2;
        sorcerer.knockback_resist = 0.40;
        sorcerer.ai = Ai::Caster {
            teleport: IMP_FIRST_TELEPORT,
            shots: 0,
            windup: 0.0,
        };
        sorcerer
    }

    /// Creates a Clown: a Blood Moon fighter that lobs bombs.
    ///
    /// The hitbox follows the visible sprite content; the original's is not
    /// published.
    #[must_use]
    pub fn clown(id: u16, x: f32, y: f32) -> Self {
        let mut clown = Self::new(id, x, y, 58.0, 98.0, 800, 60);
        clown.defense = 25;
        clown.knockback_resist = 0.80;
        clown.ai = Ai::Clown {
            jump_timer: 0.0,
            attack_timer: 1.0,
        };
        clown
    }

    /// Creates a Bunny: a harmless critter that flees from players.
    #[must_use]
    pub fn bunny(id: u16, x: f32, y: f32) -> Self {
        let mut bunny = Self::new(id, x, y, 18.0, 20.0, 5, 0);
        bunny.ai = Ai::Critter { timer: 0.0 };
        bunny
    }

    /// Creates a Piranha: a fish that swims in water and flops on land.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn piranha(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 28.0, 22.0, 30, 25);
        fish.defense = 2;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates an Arapaima: a large, fast Hardmode Jungle fish.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn arapaima(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 60.0, 24.0, 200, 75);
        fish.defense = 30;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates a Goldfish: a harmless water critter.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn goldfish(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 26.0, 22.0, 5, 0);
        fish.knockback_resist = 0.50;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates a Corrupt Goldfish: a hostile Corruption fish.
    #[must_use]
    pub fn corrupt_goldfish(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 26.0, 22.0, 100, 30);
        fish.defense = 6;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates a Vicious Goldfish: a hostile Crimson fish.
    #[must_use]
    pub fn vicious_goldfish(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 26.0, 22.0, 110, 31);
        fish.defense = 7;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates a Rune Wizard: a rare Cavern caster.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn rune_wizard(id: u16, x: f32, y: f32) -> Self {
        let mut mage = Self::new(id, x, y, 34.0, 56.0, 600, 200);
        mage.defense = 30;
        mage.knockback_resist = 0.70;
        mage.ai = Ai::RuneWizard {
            attack_timer: RUNE_WINDUP,
            shots: RUNE_SHOTS,
            teleport_timer: RUNE_FIRST_TELEPORT,
        };
        mage
    }

    /// Creates Tim: a rare pre-Hardmode Cavern caster.
    ///
    /// The hitbox follows the caster family; the original's is not published.
    #[must_use]
    pub fn tim(id: u16, x: f32, y: f32) -> Self {
        let mut mage = Self::new(id, x, y, 34.0, 56.0, 200, 20);
        mage.defense = 4;
        mage.knockback_resist = 0.40;
        mage.ai = Ai::Tim {
            attack_timer: TIM_WINDUP,
            shots: TIM_SHOTS,
            teleport_timer: TIM_FIRST_TELEPORT,
        };
        mage
    }

    /// Creates a Pufferfish: an Ocean water critter with a documented 32x16
    /// hitbox.
    #[must_use]
    pub fn pufferfish(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 32.0, 16.0, 5, 0);
        fish.knockback_resist = 0.50;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates an Angler Fish: a Hardmode water predator.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn angler_fish(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 38.0, 24.0, 90, 80);
        fish.defense = 22;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates a Mother Slime: a large slime that sheds babies on death.
    #[must_use]
    pub fn mother_slime(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 44.0, 34.0, 90, 20);
        slime.defense = 7;
        slime.knockback_resist = 0.40;
        slime.ai = Ai::Slime { jump_timer: 0.0 };
        slime
    }

    /// Creates a Baby Slime, the small slime shed by a Mother Slime.
    #[must_use]
    pub fn baby_slime(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 32.0, 24.0, 30, 13);
        slime.defense = 4;
        slime.knockback_resist = 0.05;
        slime.ai = Ai::Slime { jump_timer: 0.0 };
        slime
    }

    /// Creates a Corruptor: a Hardmode flyer that spits Vile Spit.
    #[must_use]
    pub fn corruptor(id: u16, x: f32, y: f32) -> Self {
        let mut corruptor = Self::new(id, x, y, 44.0, 44.0, 230, 60);
        corruptor.defense = 32;
        corruptor.knockback_resist = 0.45;
        corruptor.ai = Ai::Corruptor {
            attack_timer: CORRUPTOR_INTERVAL,
            aiming: false,
        };
        corruptor
    }

    /// Creates an Eater of Souls: a flying Corrupt enemy.
    #[must_use]
    pub fn eater_of_souls(id: u16, x: f32, y: f32) -> Self {
        let mut eater = Self::new(id, x, y, 30.0, 30.0, 40, 22);
        eater.defense = 8;
        eater.knockback_resist = 0.50;
        eater.ai = Ai::Flying;
        eater
    }

    /// Creates a World Feeder head: a Hardmode burrowing worm leader.
    #[must_use]
    pub fn world_feeder_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 34.0, 38.0, 500, 70);
        head.defense = 36;
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a World Feeder body segment.
    #[must_use]
    pub fn world_feeder_body(id: u16, x: f32, y: f32) -> Self {
        let mut body = Self::new(id, x, y, 26.0, 26.0, 500, 55);
        body.defense = 40;
        body.no_collision = true;
        body.ai = Ai::WormSegment;
        body
    }

    /// Creates a World Feeder tail segment.
    #[must_use]
    pub fn world_feeder_tail(id: u16, x: f32, y: f32) -> Self {
        let mut tail = Self::new(id, x, y, 22.0, 32.0, 500, 40);
        tail.defense = 44;
        tail.no_collision = true;
        tail.ai = Ai::WormSegment;
        tail
    }

    /// Creates a Dune Splicer head: a Hardmode desert burrower.
    ///
    /// Segment hitboxes follow the visible sprite content; the original's
    /// are not published.
    #[must_use]
    pub fn dune_splicer_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 46.0, 24.0, 500, 58);
        head.defense = 18;
        head.knockback_resist = 1.0;
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a Dune Splicer body segment.
    #[must_use]
    pub fn dune_splicer_body(id: u16, x: f32, y: f32) -> Self {
        let mut body = Self::new(id, x, y, 50.0, 18.0, 500, 54);
        body.defense = 28;
        body.knockback_resist = 1.0;
        body.no_collision = true;
        body.ai = Ai::WormSegment;
        body
    }

    /// Creates a Dune Splicer tail segment.
    #[must_use]
    pub fn dune_splicer_tail(id: u16, x: f32, y: f32) -> Self {
        let mut tail = Self::new(id, x, y, 46.0, 18.0, 500, 50);
        tail.defense = 34;
        tail.knockback_resist = 1.0;
        tail.no_collision = true;
        tail.ai = Ai::WormSegment;
        tail
    }

    /// Creates a small Antlion Swarmer: a desert flyer.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn antlion_swarmer(id: u16, x: f32, y: f32) -> Self {
        let mut swarmer = Self::new(id, x, y, 70.0, 36.0, 60, 29);
        swarmer.defense = 8;
        swarmer.knockback_resist = 0.50;
        swarmer.ai = Ai::Flying;
        swarmer
    }

    /// Creates a Giant Antlion Swarmer: a larger desert flyer.
    #[must_use]
    pub fn giant_antlion_swarmer(id: u16, x: f32, y: f32) -> Self {
        let mut swarmer = Self::new(id, x, y, 100.0, 52.0, 90, 34);
        swarmer.defense = 12;
        swarmer.knockback_resist = 0.70;
        swarmer.ai = Ai::Flying;
        swarmer
    }

    /// Creates a Tomb Crawler head: a pre-Hardmode desert burrower.
    ///
    /// Segment hitboxes follow the visible sprite content; the original's
    /// are not published.
    #[must_use]
    pub fn tomb_crawler_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 26.0, 28.0, 60, 18);
        head.knockback_resist = 1.0;
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a Tomb Crawler body segment.
    #[must_use]
    pub fn tomb_crawler_body(id: u16, x: f32, y: f32) -> Self {
        let mut body = Self::new(id, x, y, 26.0, 20.0, 60, 7);
        body.defense = 12;
        body.knockback_resist = 1.0;
        body.no_collision = true;
        body.ai = Ai::WormSegment;
        body
    }

    /// Creates a Tomb Crawler tail segment.
    #[must_use]
    pub fn tomb_crawler_tail(id: u16, x: f32, y: f32) -> Self {
        let mut tail = Self::new(id, x, y, 26.0, 20.0, 60, 7);
        tail.defense = 14;
        tail.knockback_resist = 1.0;
        tail.no_collision = true;
        tail.ai = Ai::WormSegment;
        tail
    }

    /// Creates a Derpling: a Jungle hopper that leaps at the target.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn derpling(id: u16, x: f32, y: f32) -> Self {
        let mut derpling = Self::new(id, x, y, 66.0, 62.0, 300, 80);
        derpling.defense = 26;
        derpling.knockback_resist = 0.50;
        derpling.ai = Ai::Derpling { jump_timer: 0.0 };
        derpling
    }

    /// Creates a Herpling: a Crimson hopper that shares the Herpling AI.
    ///
    /// The hitbox is the reference value 52x26; the original's is not
    /// published.
    #[must_use]
    pub fn herpling(id: u16, x: f32, y: f32) -> Self {
        let mut herpling = Self::new(id, x, y, 52.0, 26.0, 220, 65);
        herpling.defense = 26;
        herpling.knockback_resist = 0.70;
        herpling.ai = Ai::Derpling { jump_timer: 0.0 };
        herpling
    }

    /// Creates a Moth: a slow Jungle flyer.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn moth(id: u16, x: f32, y: f32) -> Self {
        let mut moth = Self::new(id, x, y, 78.0, 64.0, 1000, 70);
        moth.defense = 28;
        moth.knockback_resist = 0.60;
        moth.ai = Ai::Flying;
        moth
    }

    /// Creates a Bee: a tiny Jungle flyer.
    ///
    /// The hitbox follows the sprite; the original's is not published.
    #[must_use]
    pub fn bee(id: u16, x: f32, y: f32) -> Self {
        let mut bee = Self::new(id, x, y, 16.0, 16.0, 20, 20);
        bee.defense = 5;
        bee.knockback_resist = 0.50;
        bee.ai = Ai::Flying;
        bee
    }

    /// Creates a Small Bee: a smaller, weaker Jungle flyer.
    #[must_use]
    pub fn small_bee(id: u16, x: f32, y: f32) -> Self {
        let mut bee = Self::new(id, x, y, 10.0, 10.0, 10, 15);
        bee.defense = 2;
        bee.knockback_resist = 0.50;
        bee.ai = Ai::Flying;
        bee
    }

    /// Creates a Black Recluse: a Hardmode spider that climbs walls.
    ///
    /// The original has separate ground and wall ids with different stats;
    /// this type uses the ground stats and both sheets.
    #[must_use]
    pub fn black_recluse(id: u16, x: f32, y: f32) -> Self {
        let mut spider = Self::new(id, x, y, 50.0, 20.0, 350, 90);
        spider.defense = 40;
        spider.knockback_resist = 0.75;
        spider.ai = Ai::Climber { jump_timer: 0.0 };
        spider
    }

    /// Creates a Jungle Creeper: a Hardmode Underground Jungle spider.
    ///
    /// The original has ground and wall ids with separate sheets;
    /// the hitbox is unpublished (a family estimate is used).
    #[must_use]
    pub fn jungle_creeper(id: u16, x: f32, y: f32) -> Self {
        let mut spider = Self::new(id, x, y, 50.0, 20.0, 400, 100);
        spider.defense = 28;
        spider.knockback_resist = 0.75;
        spider.ai = Ai::Climber { jump_timer: 0.0 };
        spider
    }

    /// Creates a Moss Hornet: a Hardmode Jungle flyer.
    ///
    /// The five original size variants are keys of NPC 176, not separate
    /// ids; this is the main variant.
    #[must_use]
    pub fn moss_hornet(id: u16, x: f32, y: f32) -> Self {
        let mut hornet = Self::new(id, x, y, 34.0, 32.0, 220, 70);
        hornet.defense = 22;
        hornet.knockback_resist = 0.50;
        hornet.ai = Ai::Hornet {
            attack_timer: 1.0,
        };
        hornet
    }

    /// Creates a Devourer head: a burrowing worm leader with a shared pool.
    #[must_use]
    pub fn devourer_head(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 30.0, 36.0, 100, 31);
        head.defense = 2;
        head.no_collision = true;
        head.ai = Ai::Flying;
        head
    }

    /// Creates a Devourer body segment.
    #[must_use]
    pub fn devourer_body(id: u16, x: f32, y: f32) -> Self {
        let mut body = Self::new(id, x, y, 22.0, 26.0, 100, 16);
        body.defense = 6;
        body.no_collision = true;
        body.ai = Ai::WormSegment;
        body
    }

    /// Creates a Devourer tail segment.
    #[must_use]
    pub fn devourer_tail(id: u16, x: f32, y: f32) -> Self {
        let mut tail = Self::new(id, x, y, 22.0, 32.0, 100, 13);
        tail.defense = 10;
        tail.no_collision = true;
        tail.ai = Ai::WormSegment;
        tail
    }

    /// Creates a Man Eater: a plant rooted to the ground that reaches for
    /// players through blocks.
    #[must_use]
    pub fn man_eater(id: u16, x: f32, y: f32) -> Self {
        let mut plant = Self::new(id, x, y, 30.0, 30.0, 110, 34);
        plant.defense = 10;
        plant.knockback_resist = 1.0;
        plant.no_collision = true;
        plant.ai = Ai::Plant {
            anchor_x: x + 15.0,
            anchor_y: y + 30.0,
            timer: 0.0,
        };
        plant
    }

    /// Creates an Angry Trapper: the Hardmode Jungle plant with a long reach.
    ///
    /// The hitbox is a family estimate; the original's is not published.
    #[must_use]
    pub fn angry_trapper(id: u16, x: f32, y: f32) -> Self {
        let mut plant = Self::new(id, x, y, 40.0, 40.0, 300, 100);
        plant.defense = 30;
        // Unlike Man Eater it takes knockback (75% resist).
        plant.knockback_resist = 0.75;
        plant.no_collision = true;
        plant.ai = Ai::Plant {
            anchor_x: x + 20.0,
            anchor_y: y + 40.0,
            timer: 0.0,
        };
        plant
    }

    /// Defense value applied to incoming damage.
    #[must_use]
    pub fn defense(&self) -> i32 {
        self.defense
    }

    /// Creates a zombie: a grounded walker that chases a target.
    #[must_use]
    pub fn zombie(id: u16, x: f32, y: f32) -> Self {
        let mut zombie = Self::new(id, x, y, 18.0, 40.0, 45, 14);
        zombie.ai = Ai::Zombie { jump_timer: 0.0 };
        zombie
    }

    /// Creates a goblin invader: a tougher, faster grounded chaser.
    #[must_use]
    pub fn goblin(id: u16, x: f32, y: f32) -> Self {
        let mut goblin = Self::new(id, x, y, 20.0, 42.0, 80, 12);
        goblin.ai = Ai::Zombie { jump_timer: 0.0 };
        goblin.loot = vec![ItemStack { item: 3, stack: 1 }];
        goblin
    }

    /// Creates a blood zombie: a tougher zombie that only appears during a
    /// blood moon and drops gold ore.
    #[must_use]
    pub fn blood_zombie(id: u16, x: f32, y: f32) -> Self {
        let mut zombie = Self::new(id, x, y, 20.0, 44.0, 120, 16);
        zombie.ai = Ai::Zombie { jump_timer: 0.0 };
        zombie.loot = vec![ItemStack { item: 12, stack: 1 }];
        zombie
    }

    /// Creates a drippler: a flying blood-moon enemy.
    #[must_use]
    pub fn drippler(id: u16, x: f32, y: f32) -> Self {
        let mut drippler = Self::new(id, x, y, 18.0, 18.0, 60, 12);
        drippler.ai = Ai::Flying;
        drippler.loot = vec![ItemStack { item: 3, stack: 1 }];
        drippler
    }

    /// Creates a Pumpking boss prototype.
    #[must_use]
    pub fn pumpking(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 90.0, 90.0, 2200, 30);
        boss.ai = Ai::Pumpking {
            phase: 1,
            timer: 1.8,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 12, stack: 4 },
            ItemStack { item: 3, stack: 6 },
        ];
        boss
    }

    /// Creates a scarecrow: a Pumpkin Moon grounded chaser.
    #[must_use]
    pub fn scarecrow(id: u16, x: f32, y: f32) -> Self {
        let mut scarecrow = Self::new(id, x, y, 22.0, 44.0, 140, 14);
        scarecrow.ai = Ai::Zombie { jump_timer: 0.0 };
        scarecrow.loot = vec![ItemStack { item: 3, stack: 1 }];
        scarecrow
    }

    /// Creates a hellhound: a fast Pumpkin Moon ground chaser.
    #[must_use]
    pub fn hellhound(id: u16, x: f32, y: f32) -> Self {
        let mut hound = Self::new(id, x, y, 26.0, 26.0, 160, 16);
        hound.ai = Ai::Zombie { jump_timer: 0.0 };
        hound.loot = vec![ItemStack { item: 12, stack: 1 }];
        hound
    }

    /// Creates a poltergeist: a flying Pumpkin Moon enemy.
    #[must_use]
    pub fn poltergeist(id: u16, x: f32, y: f32) -> Self {
        let mut ghost = Self::new(id, x, y, 24.0, 28.0, 120, 14);
        ghost.ai = Ai::Flying;
        ghost.loot = vec![ItemStack { item: 3, stack: 1 }];
        ghost
    }

    /// Creates a zombie elf: a Frost Moon ground chaser.
    #[must_use]
    pub fn zombie_elf(id: u16, x: f32, y: f32) -> Self {
        let mut elf = Self::new(id, x, y, 20.0, 42.0, 150, 15);
        elf.ai = Ai::Zombie { jump_timer: 0.0 };
        elf.loot = vec![ItemStack { item: 3, stack: 1 }];
        elf
    }

    /// Creates a gingerbread man: another Frost Moon ground chaser.
    #[must_use]
    pub fn gingerbread_man(id: u16, x: f32, y: f32) -> Self {
        let mut man = Self::new(id, x, y, 22.0, 38.0, 130, 14);
        man.ai = Ai::Zombie { jump_timer: 0.0 };
        man.loot = vec![ItemStack { item: 12, stack: 1 }];
        man
    }

    /// Creates an Ice Queen boss prototype.
    #[must_use]
    pub fn ice_queen(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 100.0, 90.0, 2600, 28);
        boss.ai = Ai::IceQueen {
            phase: 1,
            timer: 1.6,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 12, stack: 5 },
            ItemStack { item: 3, stack: 5 },
        ];
        boss
    }

    /// Creates a pirate deckhand: a Pirate Invasion ground chaser.
    #[must_use]
    pub fn pirate_deckhand(id: u16, x: f32, y: f32) -> Self {
        let mut pirate = Self::new(id, x, y, 20.0, 42.0, 180, 16);
        pirate.ai = Ai::Zombie { jump_timer: 0.0 };
        pirate.loot = vec![ItemStack { item: 12, stack: 1 }];
        pirate
    }

    /// Creates a pirate corsair: the tougher invasion ground chaser.
    #[must_use]
    pub fn pirate_corsair(id: u16, x: f32, y: f32) -> Self {
        let mut pirate = Self::new(id, x, y, 22.0, 44.0, 200, 18);
        pirate.ai = Ai::Zombie { jump_timer: 0.0 };
        pirate.loot = vec![ItemStack { item: 12, stack: 2 }];
        pirate
    }

    /// Creates a Flying Dutchman boss prototype.
    #[must_use]
    pub fn flying_dutchman(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 140.0, 60.0, 3000, 30);
        boss.ai = Ai::FlyingDutchman {
            phase: 1,
            timer: 2.0,
            direction: 1.0,
        };
        boss.loot = vec![
            ItemStack { item: 12, stack: 6 },
            ItemStack { item: 3, stack: 6 },
        ];
        boss
    }

    /// Creates a martian drone: a Martian Madness flyer.
    #[must_use]
    pub fn martian_drone(id: u16, x: f32, y: f32) -> Self {
        let mut drone = Self::new(id, x, y, 22.0, 18.0, 70, 14);
        drone.ai = Ai::Flying;
        drone.loot = vec![ItemStack { item: 3, stack: 1 }];
        drone
    }

    /// Creates an Everscream boss prototype.
    ///
    /// It drifts around the target instead of charging.
    #[must_use]
    pub fn everscream(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 90.0, 100.0, 2600, 28);
        boss.ai = Ai::Everscream {
            phase: 1,
            timer: 0.0,
        };
        boss.loot = vec![
            ItemStack { item: 12, stack: 4 },
            ItemStack { item: 3, stack: 5 },
        ];
        boss
    }

    /// Creates an ice slime: a snow biome slime.
    #[must_use]
    pub fn ice_slime(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 26.0, 20.0, 40, 9);
        slime.ai = Ai::Slime { jump_timer: 0.0 };
        slime.loot = vec![ItemStack { item: 3, stack: 1 }];
        slime
    }

    /// Creates Frankenstein: a Solar Eclipse ground chaser.
    #[must_use]
    pub fn frankenstein(id: u16, x: f32, y: f32) -> Self {
        let mut monster = Self::new(id, x, y, 24.0, 46.0, 220, 18);
        monster.ai = Ai::Zombie { jump_timer: 0.0 };
        monster.loot = vec![ItemStack { item: 12, stack: 1 }];
        monster
    }

    /// Creates a Swamp Thing: a Solar Eclipse ground chaser.
    #[must_use]
    pub fn swamp_thing(id: u16, x: f32, y: f32) -> Self {
        let mut monster = Self::new(id, x, y, 26.0, 44.0, 200, 16);
        monster.ai = Ai::Zombie { jump_timer: 0.0 };
        monster.loot = vec![ItemStack { item: 3, stack: 1 }];
        monster
    }

    /// Creates a mothron: the tough solar-eclipse flyer.
    #[must_use]
    pub fn mothron(id: u16, x: f32, y: f32) -> Self {
        let mut mothron = Self::new(id, x, y, 70.0, 50.0, 300, 20);
        mothron.ai = Ai::Flying;
        mothron.loot = vec![ItemStack { item: 12, stack: 2 }];
        mothron
    }

    /// Creates a vampire: a flying solar-eclipse enemy.
    #[must_use]
    pub fn vampire(id: u16, x: f32, y: f32) -> Self {
        let mut vampire = Self::new(id, x, y, 20.0, 32.0, 90, 14);
        vampire.ai = Ai::Flying;
        vampire.loot = vec![ItemStack { item: 3, stack: 1 }];
        vampire
    }

    /// Creates a Lava Slime: an Underworld slime immune to lava.
    ///
    /// It only leaves lava on death in Expert/Master, which the project does
    /// not model yet.
    #[must_use]
    pub fn lava_slime(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 24.0, 18.0, 50, 15);
        slime.defense = 10;
        slime.ai = Ai::Slime { jump_timer: 0.0 };
        slime
    }

    /// Creates a cave bat: an erratic flyer.
    #[must_use]
    pub fn cave_bat(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 16.0, 12.0, 15, 6);
        bat.ai = Ai::Bat { timer: 0.0 };
        bat.loot = vec![ItemStack { item: 3, stack: 1 }];
        bat
    }

    /// Creates a Demon: an Underworld flyer that hurls sickles.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn demon(id: u16, x: f32, y: f32) -> Self {
        let mut demon = Self::new(id, x, y, 60.0, 48.0, 120, 32);
        demon.defense = 8;
        demon.knockback_resist = 0.20;
        demon.ai = Ai::Demon {
            timer: 0.0,
            attack_timer: DEMON_INTERVAL,
            aiming: false,
        };
        demon
    }

    /// Creates a Voodoo Demon: the tougher Demon variant.
    #[must_use]
    pub fn voodoo_demon(id: u16, x: f32, y: f32) -> Self {
        let mut demon = Self::new(id, x, y, 60.0, 48.0, 140, 32);
        demon.defense = 8;
        demon.knockback_resist = 0.20;
        demon.ai = Ai::Demon {
            timer: 0.0,
            attack_timer: DEMON_INTERVAL,
            aiming: false,
        };
        demon
    }

    /// Creates a Red Devil: a Hardmode Underworld fighter that hurls
    /// tridents.
    ///
    /// The hitbox is the documented 28x48.
    #[must_use]
    pub fn red_devil(id: u16, x: f32, y: f32) -> Self {
        let mut devil = Self::new(id, x, y, 28.0, 48.0, 600, 50);
        devil.defense = 40;
        devil.knockback_resist = 0.50;
        devil.ai = Ai::RedDevil {
            timer: 0.0,
            attack_timer: 0.0,
            shots: 0,
            aiming: false,
        };
        devil
    }

    /// Creates a Hellbat: an Underworld bat.
    ///
    /// The hitbox is the reference value 22x18.
    #[must_use]
    pub fn hellbat(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 22.0, 18.0, 46, 35);
        bat.defense = 8;
        bat.knockback_resist = 0.20;
        bat.ai = Ai::Bat { timer: 0.0 };
        bat
    }

    /// Creates a Lava Bat: the Hardmode Underworld bat.
    ///
    /// The hitbox is a family estimate; the original's is not published.
    #[must_use]
    pub fn lava_bat(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 22.0, 18.0, 160, 50);
        bat.defense = 16;
        bat.knockback_resist = 0.40;
        bat.ai = Ai::Bat { timer: 0.0 };
        bat
    }

    /// Creates an Ice Bat: the Snow biome bat that chills on contact.
    ///
    /// The hitbox is a family estimate; the original's is not published.
    #[must_use]
    pub fn ice_bat(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 22.0, 18.0, 30, 18);
        bat.defense = 6;
        bat.knockback_resist = 0.20;
        bat.ai = Ai::Bat { timer: 0.0 };
        bat
    }

    /// Creates a Jungle Bat: the Jungle bat.
    ///
    /// The hitbox is a family estimate; the original's is not published.
    #[must_use]
    pub fn jungle_bat(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 22.0, 18.0, 34, 20);
        bat.defense = 4;
        bat.knockback_resist = 0.20;
        bat.ai = Ai::Bat { timer: 0.0 };
        bat
    }

    /// Creates a Spore Bat: the Glowing Mushroom bat.
    ///
    /// The hitbox is a family estimate; the original's is not published.
    #[must_use]
    pub fn spore_bat(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 22.0, 18.0, 16, 13);
        bat.defense = 2;
        bat.knockback_resist = 0.20;
        bat.ai = Ai::Bat { timer: 0.0 };
        bat
    }

    /// Creates an Undead Miner: a Cavern fighter with a lit helmet.
    ///
    /// The hitbox follows the humanoid family; the original's is not
    /// published.
    #[must_use]
    pub fn undead_miner(id: u16, x: f32, y: f32) -> Self {
        let mut miner = Self::new(id, x, y, 18.0, 40.0, 70, 22);
        miner.defense = 9;
        miner.knockback_resist = 0.50;
        miner.ai = Ai::Skeleton { jump_timer: 0.0 };
        miner
    }

    /// Creates a Werewolf: a fast night fighter.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn werewolf(id: u16, x: f32, y: f32) -> Self {
        let mut wolf = Self::new(id, x, y, 38.0, 52.0, 350, 70);
        wolf.defense = 38;
        wolf.knockback_resist = 0.60;
        wolf.ai = Ai::Skeleton { jump_timer: 0.0 };
        wolf
    }

    /// Creates a Possessed Armor: a Hardmode armored walker.
    ///
    /// The hitbox is provisional; the original's is not published.
    #[must_use]
    pub fn possessed_armor(id: u16, x: f32, y: f32) -> Self {
        let mut armor = Self::new(id, x, y, 32.0, 48.0, 260, 55);
        armor.defense = 28;
        armor.knockback_resist = 0.60;
        armor.ai = Ai::Skeleton { jump_timer: 0.0 };
        armor
    }

    /// Creates an Armored Skeleton: a Cavern fighter that breaks armor.
    ///
    /// The hitbox follows the skeleton convention; the original's is not
    /// published.
    #[must_use]
    pub fn armored_skeleton(id: u16, x: f32, y: f32) -> Self {
        let mut skeleton = Self::new(id, x, y, 18.0, 40.0, 260, 40);
        skeleton.defense = 28;
        skeleton.knockback_resist = 0.60;
        skeleton.ai = Ai::Skeleton { jump_timer: 0.0 };
        skeleton
    }

    /// Creates a Wandering Eye: a Hardmode night flyer with two forms.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn wandering_eye(id: u16, x: f32, y: f32) -> Self {
        let mut eye = Self::new(id, x, y, 46.0, 32.0, 300, 40);
        eye.defense = 20;
        eye.knockback_resist = 0.20;
        eye.ai = Ai::Flying;
        eye
    }

    /// Creates a Blood Squid: a Blood Moon flyer that shoots blood.
    ///
    /// The hitbox is provisional; the original's is not published.
    #[must_use]
    pub fn blood_squid(id: u16, x: f32, y: f32) -> Self {
        let mut squid = Self::new(id, x, y, 40.0, 60.0, 750, 60);
        squid.defense = 16;
        squid.knockback_resist = 1.0;
        squid.ai = Ai::BloodSquid {
            attack_timer: 2.0,
            aiming: false,
        };
        squid
    }

    /// Creates a Blood Feeder: a Crimson water predator.
    ///
    /// The hitbox follows the visible sprite; the original's is not published.
    #[must_use]
    pub fn blood_feeder(id: u16, x: f32, y: f32) -> Self {
        let mut fish = Self::new(id, x, y, 32.0, 24.0, 150, 50);
        fish.defense = 20;
        fish.ai = Ai::Swimmer { timer: 0.0 };
        fish
    }

    /// Creates a Nailhead: a slow Solar Eclipse walker that fires nails when
    /// hurt.
    ///
    /// The hitbox is a community value; the original's is not published.
    #[must_use]
    pub fn nailhead(id: u16, x: f32, y: f32) -> Self {
        let mut head = Self::new(id, x, y, 18.0, 40.0, 4000, 100);
        head.defense = 34;
        head.knockback_resist = 0.90;
        head.ai = Ai::Nailhead {
            jump_timer: 0.0,
            shots: 0,
            attack_timer: 0.0,
        };
        head
    }

    /// Creates a Psycho: a fast Solar Eclipse knife fighter.
    #[must_use]
    pub fn psycho(id: u16, x: f32, y: f32) -> Self {
        let mut psycho = Self::new(id, x, y, 18.0, 40.0, 550, 70);
        psycho.defense = 40;
        psycho.knockback_resist = 0.50;
        // The charging ground fighter is shared with the Antlion Charger.
        psycho.ai = Ai::AntlionCharger { jump_timer: 0.0 };
        psycho
    }

    /// Creates a Reaper: a Solar Eclipse scythe ghost that hovers through
    /// blocks.
    ///
    /// The hitbox is a community value; the original's is not published.
    #[must_use]
    pub fn reaper(id: u16, x: f32, y: f32) -> Self {
        let mut reaper = Self::new(id, x, y, 24.0, 44.0, 700, 80);
        reaper.defense = 22;
        reaper.knockback_resist = 0.40;
        reaper.no_collision = true;
        // Hovering AI is shared with the Wraith.
        reaper.ai = Ai::Wraith;
        reaper
    }

    /// Creates a Butcher: a Solar Eclipse chainsaw fighter.
    ///
    /// The hitbox is the documented 18x40.
    #[must_use]
    pub fn butcher(id: u16, x: f32, y: f32) -> Self {
        let mut butcher = Self::new(id, x, y, 18.0, 40.0, 700, 70);
        butcher.defense = 30;
        butcher.knockback_resist = 0.75;
        butcher.ai = Ai::Butcher { jump_timer: 0.0 };
        butcher
    }

    /// Creates a Deadly Sphere: a Solar Eclipse flyer that dashes.
    #[must_use]
    pub fn deadly_sphere(id: u16, x: f32, y: f32) -> Self {
        let mut sphere = Self::new(id, x, y, 34.0, 34.0, 350, 100);
        sphere.defense = 80;
        sphere.knockback_resist = 0.30;
        sphere.no_collision = true;
        sphere.ai = Ai::DeadlySphere {
            timer: 0.0,
            dashing: false,
        };
        sphere
    }
    /// Creates Dr. Man Fly: a slow Solar Eclipse fighter that lobs flasks.
    #[must_use]
    pub fn dr_man_fly(id: u16, x: f32, y: f32) -> Self {
        let mut doctor = Self::new(id, x, y, 18.0, 40.0, 500, 65);
        doctor.defense = 24;
        doctor.knockback_resist = 0.40;
        doctor.ai = Ai::DrManFly {
            jump_timer: 0.0,
            attack_timer: DR_MAN_FLY_INTERVAL,
            aiming: false,
        };
        doctor
    }

    /// Creates The Possessed: a girl who walks and climbs walls like a spider.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn possessed(id: u16, x: f32, y: f32) -> Self {
        let mut girl = Self::new(id, x, y, 18.0, 40.0, 600, 68);
        girl.defense = 28;
        girl.knockback_resist = 0.55;
        girl.ai = Ai::Climber { jump_timer: 0.0 };
        girl
    }

    /// Creates Eyezor: a Solar Eclipse fighter that fires eye lasers.
    ///
    /// The hitbox is secondary wiki data.
    #[must_use]
    pub fn eyezor(id: u16, x: f32, y: f32) -> Self {
        let mut eyezor = Self::new(id, x, y, 18.0, 40.0, 1000, 50);
        eyezor.defense = 30;
        eyezor.knockback_resist = 0.70;
        eyezor.ai = Ai::Eyezor {
            jump_timer: 0.0,
            attack_timer: 0.25 + 15.5,
            aiming: false,
        };
        eyezor
    }

    /// Creates Fritz: a fast Solar Eclipse fighter that leaps at players.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn fritz(id: u16, x: f32, y: f32) -> Self {
        let mut fritz = Self::new(id, x, y, 18.0, 30.0, 270, 70);
        fritz.defense = 14;
        fritz.knockback_resist = 0.30;
        fritz.ai = Ai::Fritz { jump_timer: 0.0 };
        fritz
    }

    /// Creates Creature from the Deep: a fighter that swims fast in water.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn creature_from_the_deep(id: u16, x: f32, y: f32) -> Self {
        let mut creature = Self::new(id, x, y, 18.0, 40.0, 400, 60);
        creature.defense = 22;
        creature.knockback_resist = 0.60;
        creature.ai = Ai::DeepCreature { jump_timer: 0.0 };
        creature
    }

    /// Creates a Blue Armored Bones: a heavily armored Dungeon fighter.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn blue_armored_bones(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 500, 45);
        bones.defense = 50;
        bones.knockback_resist = 0.85;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Mace Blue Armored Bones: a Dungeon fighter with a mace.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn mace_blue_armored_bones(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 350, 65);
        bones.defense = 34;
        bones.knockback_resist = 0.60;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Sword Blue Armored Bones: the hardest-hitting Blue variant.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn sword_blue_armored_bones(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 500, 85);
        bones.defense = 54;
        bones.knockback_resist = 0.80;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a No Pants Blue Armored Bones: the toughest Blue variant.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn no_pants_blue_armored_bones(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 550, 45);
        bones.defense = 50;
        bones.knockback_resist = 0.85;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Dungeon Spirit: a ghost that chases through blocks.
    ///
    /// The hitbox is 20x20 from a secondary source.
    #[must_use]
    pub fn dungeon_spirit(id: u16, x: f32, y: f32) -> Self {
        let mut spirit = Self::new(id, x, y, 20.0, 20.0, 200, 70);
        spirit.defense = 30;
        spirit.knockback_resist = 0.80;
        spirit.no_collision = true;
        spirit.ai = Ai::DungeonSpirit;
        spirit
    }

    /// Creates an Axe Rusty Armored Bones: a Dungeon fighter with an axe.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn rusty_armored_bones_axe(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 550, 70);
        bones.defense = 34;
        bones.knockback_resist = 0.70;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Flail Rusty Armored Bones: a Dungeon fighter with a flail.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn rusty_armored_bones_flail(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 400, 55);
        bones.defense = 50;
        bones.knockback_resist = 0.80;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Sword Rusty Armored Bones: a Dungeon fighter with a sword.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn rusty_armored_bones_sword(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 450, 70);
        bones.defense = 40;
        bones.knockback_resist = 0.75;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Sword No Armor Rusty Armored Bones: the frailest Rusty
    /// variant, but it hits the hardest.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn rusty_armored_bones_no_armor(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 400, 75);
        bones.defense = 28;
        bones.knockback_resist = 0.65;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Hell Armored Bones: a Dungeon fighter that sets players
    /// on fire.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn hell_armored_bones(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 400, 70);
        bones.defense = 32;
        bones.knockback_resist = 0.60;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Spike Shield Hell Armored Bones: the most heavily armored
    /// Hell variant.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn hell_armored_bones_spike_shield(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 450, 65);
        bones.defense = 48;
        bones.knockback_resist = 0.70;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Mace Hell Armored Bones: the most defensive Hell variant,
    /// with a weak hit.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn hell_armored_bones_mace(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 500, 40);
        bones.defense = 54;
        bones.knockback_resist = 0.80;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates a Sword Hell Armored Bones: the hardest-hitting Hell variant.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn hell_armored_bones_sword(id: u16, x: f32, y: f32) -> Self {
        let mut bones = Self::new(id, x, y, 18.0, 40.0, 500, 75);
        bones.defense = 34;
        bones.knockback_resist = 0.60;
        bones.ai = Ai::ArmoredBones { jump_timer: 0.0 };
        bones
    }

    /// Creates an Angry Nimbus: a rain cloud that hovers over the player.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn angry_nimbus(id: u16, x: f32, y: f32) -> Self {
        let mut cloud = Self::new(id, x, y, 40.0, 24.0, 300, 50);
        cloud.defense = 24;
        cloud.knockback_resist = 0.70;
        cloud.ai = Ai::AngryNimbus {
            attack_timer: NIMBUS_INTERVAL,
            above: false,
        };
        cloud
    }

    /// Creates an Ichor Sticker: a hovering Crimson caster.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn ichor_sticker(id: u16, x: f32, y: f32) -> Self {
        let mut sticker = Self::new(id, x, y, 30.0, 30.0, 340, 55);
        sticker.defense = 20;
        sticker.knockback_resist = 0.40;
        sticker.ai = Ai::IchorSticker {
            attack_timer: ICHOR_INTERVAL,
            aiming: false,
        };
        sticker
    }

    /// Creates a Floaty Gross: a hovering blob that passes through blocks.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn floaty_gross(id: u16, x: f32, y: f32) -> Self {
        let mut gross = Self::new(id, x, y, 30.0, 50.0, 240, 65);
        gross.defense = 18;
        gross.knockback_resist = 0.30;
        gross.no_collision = true;
        gross.ai = Ai::Wraith;
        gross
    }

    /// Creates a Fungi Bulb: an anchored mushroom plant that reaches out.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn fungi_bulb(id: u16, x: f32, y: f32) -> Self {
        let mut bulb = Self::new(id, x, y, 26.0, 30.0, 90, 24);
        bulb.defense = 4;
        bulb.knockback_resist = 1.0;
        bulb.no_collision = true;
        bulb.ai = Ai::Plant {
            anchor_x: x + 13.0,
            anchor_y: y + 30.0,
            timer: 0.0,
        };
        bulb
    }

    /// Creates a Corrupt Slime: a Corruption slime that splits on death.
    ///
    /// The hitbox is secondary wiki data.
    #[must_use]
    pub fn corrupt_slime(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 44.0, 33.0, 170, 55);
        slime.defense = 20;
        slime.ai = Ai::Slime { jump_timer: 0.0 };
        slime
    }

    /// Creates a Slimeling: the child shed by a Corrupt Slime.
    ///
    /// The hitbox is secondary wiki data; the original draws it at scale 0.6.
    #[must_use]
    pub fn slimeling(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 24.0, 18.0, 90, 45);
        slime.defense = 10;
        slime.ai = Ai::Slime { jump_timer: 0.0 };
        slime
    }

    /// Creates a Mushi Ladybug: a Glowing Mushroom fighter that flutters.
    ///
    /// The hitbox is provisional: the official size is not published.
    #[must_use]
    pub fn mushi_ladybug(id: u16, x: f32, y: f32) -> Self {
        let mut bug = Self::new(id, x, y, 30.0, 24.0, 220, 60);
        bug.defense = 16;
        bug.knockback_resist = 0.70;
        bug.ai = Ai::MushiLadybug { jump_timer: 0.0 };
        bug
    }

    /// Creates a Spiked Jungle Slime: a slime that shoots spikes.
    ///
    /// The hitbox is the documented 24x18.
    #[must_use]
    pub fn spiked_jungle_slime(id: u16, x: f32, y: f32) -> Self {
        let mut slime = Self::new(id, x, y, 24.0, 18.0, 65, 28);
        slime.defense = 8;
        slime.ai = Ai::SpikedSlime {
            jump_timer: 0.0,
            attack_timer: 0.0,
            aiming: false,
        };
        slime
    }

    /// Creates a Giant Bat: the Hardmode cavern bat.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn giant_bat(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 40.0, 22.0, 100, 45);
        bat.defense = 16;
        bat.knockback_resist = 0.25;
        bat.ai = Ai::Bat { timer: 0.0 };
        bat
    }

    /// Creates a Giant Flying Fox: the large Jungle night bat.
    ///
    /// The hitbox is provisional: the original's is not published.
    #[must_use]
    pub fn giant_flying_fox(id: u16, x: f32, y: f32) -> Self {
        let mut bat = Self::new(id, x, y, 76.0, 40.0, 220, 80);
        bat.defense = 24;
        bat.knockback_resist = 0.35;
        bat.ai = Ai::Bat { timer: 0.0 };
        bat
    }

    /// Creates an Eye of Cthulhu boss prototype.
    #[must_use]
    pub fn eye_of_cthulhu(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 60.0, 60.0, 280, 20);
        boss.ai = Ai::EyeOfCthulhu {
            phase: 1,
            timer: 2.0,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 5 },
            ItemStack { item: 4, stack: 1 },
        ];
        boss
    }

    /// Creates a King Slime boss prototype.
    #[must_use]
    pub fn king_slime(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 120.0, 98.0, 2000, 20);
        boss.ai = Ai::KingSlime {
            phase: 1,
            timer: 1.5,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 10 },
            ItemStack { item: 4, stack: 3 },
        ];
        boss
    }

    /// Creates a Queen Bee boss prototype.
    #[must_use]
    pub fn queen_bee(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 80.0, 70.0, 1200, 18);
        boss.ai = Ai::QueenBee {
            phase: 1,
            timer: 1.5,
            charging: false,
            charge_x: 0.0,
            charge_y: 0.0,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 8 },
            ItemStack { item: 12, stack: 2 },
        ];
        boss
    }

    /// Creates a Skeletron boss prototype.
    #[must_use]
    pub fn skeletron(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 100.0, 110.0, 4400, 32);
        boss.ai = Ai::Skeletron {
            phase: 1,
            timer: 2.0,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 5 },
            ItemStack { item: 12, stack: 3 },
        ];
        boss
    }

    /// Creates a Skeletron Prime boss prototype.
    ///
    /// In its second phase it alternates between charging and spinning
    /// around the target instead of only charging faster.
    #[must_use]
    pub fn skeletron_prime(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 110.0, 120.0, 5500, 35);
        boss.ai = Ai::SkeletronPrime {
            phase: 1,
            timer: 2.0,
            spinning: false,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 8 },
            ItemStack { item: 12, stack: 4 },
        ];
        boss
    }

    /// Creates Retinazer, the laser eye of The Twins.
    ///
    /// It keeps its distance and charges in short bursts.
    #[must_use]
    pub fn retinazer(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 80.0, 80.0, 8000, 30);
        boss.ai = Ai::Retinazer {
            phase: 1,
            timer: 1.8,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 6 },
            ItemStack { item: 12, stack: 3 },
        ];
        boss
    }

    /// Creates Spazmatism, the flame eye of The Twins.
    ///
    /// It charges more often and hits harder than Retinazer.
    #[must_use]
    pub fn spazmatism(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 90.0, 90.0, 9000, 32);
        boss.ai = Ai::Spazmatism {
            phase: 1,
            timer: 1.4,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 6 },
            ItemStack { item: 12, stack: 3 },
        ];
        boss
    }

    /// Creates a Lunatic Cultist boss prototype.
    ///
    /// It blinks to a new vantage point after every dash.
    #[must_use]
    pub fn lunatic_cultist(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 80.0, 100.0, 3200, 28);
        boss.ai = Ai::LunaticCultist {
            phase: 1,
            timer: 1.5,
            charging: false,
            blinks: 0,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 5 },
            ItemStack { item: 12, stack: 2 },
        ];
        boss
    }

    /// Creates a Deerclops boss prototype.
    ///
    /// It is a grounded boss: it walks at the target and leaps to stomp.
    #[must_use]
    pub fn deerclops(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 100.0, 90.0, 5000, 30);
        boss.ai = Ai::Deerclops {
            phase: 1,
            timer: 1.0,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 7 },
            ItemStack { item: 12, stack: 3 },
        ];
        boss
    }

    /// Creates a Martian Saucer mini-boss prototype.
    ///
    /// It never dashes: it strafes above the target and drops bombs.
    #[must_use]
    pub fn martian_saucer(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 120.0, 60.0, 6000, 30);
        boss.ai = Ai::MartianSaucer {
            phase: 1,
            timer: 2.5,
            direction: 1.0,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 9 },
            ItemStack { item: 12, stack: 4 },
        ];
        boss
    }

    /// Creates one arm of Skeletron Prime.
    ///
    /// Arms have no AI of their own: the server keeps them on an orbit around
    /// the head and removes them with it.
    #[must_use]
    pub fn prime_arm(id: u16, x: f32, y: f32) -> Self {
        let mut arm = Self::new(id, x, y, 24.0, 24.0, 700, 20);
        arm.ai = Ai::PrimeArm;
        arm
    }

    /// Creates an Eater of Worlds head prototype.
    #[must_use]
    pub fn eater_of_worlds(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 40.0, 40.0, 1500, 20);
        boss.ai = Ai::EaterOfWorlds { phase: 1 };
        boss.loot = vec![
            ItemStack { item: 4, stack: 6 },
            ItemStack { item: 12, stack: 2 },
        ];
        boss
    }

    /// Creates one body segment of a worm boss.
    ///
    /// Segments have no AI of their own; the server keeps them spaced behind
    /// the head.
    #[must_use]
    pub fn worm_segment(id: u16, x: f32, y: f32) -> Self {
        let mut segment = Self::new(id, x, y, 24.0, 24.0, 200, 12);
        segment.ai = Ai::WormSegment;
        segment
    }

    /// Creates a Brain of Cthulhu boss prototype.
    #[must_use]
    pub fn brain_of_cthulhu(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 70.0, 70.0, 1000, 20);
        boss.ai = Ai::BrainOfCthulhu {
            phase: 1,
            timer: 1.5,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 6 },
            ItemStack { item: 4, stack: 2 },
        ];
        boss
    }

    /// Creates one of the Brain's creepers.
    #[must_use]
    pub fn creeper(id: u16, x: f32, y: f32) -> Self {
        let mut creeper = Self::new(id, x, y, 20.0, 20.0, 40, 12);
        creeper.ai = Ai::Flying;
        creeper.loot = vec![ItemStack { item: 3, stack: 1 }];
        creeper
    }

    /// Creates a harpy: a flyer that keeps its distance and shoots feathers.
    #[must_use]
    pub fn harpy(id: u16, x: f32, y: f32) -> Self {
        let mut harpy = Self::new(id, x, y, 24.0, 30.0, 60, 10);
        harpy.ai = Ai::Harpy { attack_timer: 1.5 };
        harpy.loot = vec![ItemStack { item: 3, stack: 1 }];
        harpy
    }

    /// Consumes a ranged attack when the NPC's cooldown has elapsed.
    ///
    /// The archer only fires while it has a target in range and sight.
    /// Other NPC kinds always return `false`.
    #[allow(clippy::too_many_lines)]
    pub fn take_ranged_attack(&mut self) -> bool {
        // Cooldowns that depend on remaining health (Ice Golem).
        let health = self.life() as f32 / self.max_life().max(1) as f32;
        // Only the Giant Cursed Skull casts from the skull AI.
        let giant_skull = NpcType::from_id(self.id) == Some(NpcType::GiantCursedSkull);
        match &mut self.ai {
            Ai::Harpy { attack_timer } | Ai::Hornet { attack_timer } => {
                if *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = 2.0;
                true
            }
            Ai::SkeletonArcher {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = ARCHER_SHOOT_INTERVAL;
                true
            }
            Ai::DarkCaster {
                attack_timer,
                casts,
                aiming,
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = CASTER_INTERVAL;
                *casts = casts.saturating_add(1);
                true
            }
            Ai::Necromancer {
                attack_timer,
                shots,
                ..
            } => {
                if *shots == 0 || *attack_timer > 0.0 {
                    return false;
                }
                *shots -= 1;
                *attack_timer = NECROMANCER_SHOT_INTERVAL;
                true
            }
            Ai::Diabolist {
                attack_timer,
                shots,
                ..
            } => {
                if *shots == 0 || *attack_timer > 0.0 {
                    return false;
                }
                *shots -= 1;
                *attack_timer = DIABOLIST_BOLT_INTERVAL;
                true
            }
            Ai::DesertSpirit {
                attack_timer,
                shots,
                ..
            } => {
                if *shots == 0 || *attack_timer > 0.0 {
                    return false;
                }
                *shots -= 1;
                *attack_timer = DESERT_SPIRIT_SHOT_INTERVAL;
                true
            }
            Ai::RuneWizard {
                attack_timer,
                shots,
                ..
            } => {
                if *shots == 0 || *attack_timer > 0.0 {
                    return false;
                }
                *shots -= 1;
                *attack_timer = RUNE_WINDUP;
                true
            }
            Ai::Tim {
                attack_timer,
                shots,
                ..
            } => {
                if *shots == 0 || *attack_timer > 0.0 {
                    return false;
                }
                *shots -= 1;
                *attack_timer = TIM_WINDUP;
                true
            }
            Ai::CursedSkull { attack_timer, .. } => {
                if !giant_skull || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = 2.0;
                true
            }
            Ai::SpikedSlime {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = SPIKE_COOLDOWN;
                true
            }
            Ai::Nailhead {
                shots,
                attack_timer,
                ..
            } => {
                if *shots == 0 || *attack_timer > 0.0 {
                    return false;
                }
                *shots -= 1;
                *attack_timer = 0.5;
                true
            }
            Ai::BloodSquid { attack_timer, aiming } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = 2.0;
                true
            }
            Ai::IceGolem {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                // The original's cooldown shrinks as the golem loses health.
                *attack_timer = (ICE_GOLEM_MIN_COOLDOWN + ICE_GOLEM_COOLDOWN * health).max(0.5);
                true
            }
            Ai::SandElemental { attack_timer } => {
                if *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = SAND_ELEMENTAL_INTERVAL;
                true
            }
            Ai::RaggedCaster {
                attack_timer,
                shots,
                ..
            } => {
                if *shots >= RAGGED_SOULS || *attack_timer > 0.0 {
                    return false;
                }
                *shots += 1;
                // Three souls per volley, then a longer gap.
                *attack_timer = if *shots % 3 == 0 {
                    RAGGED_VOLLEY_GAP
                } else {
                    RAGGED_SHOT_INTERVAL
                };
                true
            }
            Ai::SkeletonCommando {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = COMMANDO_COOLDOWN;
                true
            }
            Ai::SkeletonSniper {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = SNIPER_CYCLE;
                true
            }
            Ai::Demon { attack_timer, aiming, .. } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = DEMON_INTERVAL;
                true
            }
            Ai::RedDevil {
                attack_timer,
                shots,
                aiming,
                ..
            } => {
                if !*aiming || *shots == 0 || *attack_timer > 0.0 {
                    return false;
                }
                *shots -= 1;
                *attack_timer = if *shots == 0 {
                    DEVIL_CYCLE
                } else {
                    DEVIL_SHOT_INTERVAL
                };
                true
            }
            Ai::TacticalSkeleton {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = TACTICAL_CYCLE;
                true
            }
            Ai::Salamander {
                attack_timer,
                fired,
                ..
            } => {
                if *fired || *attack_timer > SALAMANDER_RELEASE || *attack_timer <= 0.0 {
                    return false;
                }
                *fired = true;
                true
            }
            Ai::Hoplite {
                attack_timer,
                thrown,
                aiming,
                ..
            } => {
                // The javelin leaves halfway through the throw animation.
                if !*aiming || *thrown || *attack_timer > HOPLITE_THROW || *attack_timer <= 0.0 {
                    return false;
                }
                *thrown = true;
                true
            }
            Ai::IceElemental {
                attack_timer,
                aiming,
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = ICE_SHOT_INTERVAL;
                true
            }
            Ai::Paladin {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = PALADIN_INTERVAL;
                true
            }
            Ai::Antlion {
                attack_timer,
                aiming,
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = ANTLION_INTERVAL;
                true
            }
            Ai::Corruptor {
                attack_timer,
                aiming,
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = CORRUPTOR_INTERVAL;
                true
            }
            Ai::DrManFly {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = DR_MAN_FLY_INTERVAL;
                true
            }
            Ai::Eyezor {
                attack_timer,
                aiming,
                ..
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                // Mean of the original's random 1.25-30.23 s at full health,
                // shrinking to 0.25 s near death.
                *attack_timer = 0.25 + 15.5 * health;
                true
            }
            Ai::AngryNimbus {
                attack_timer,
                above,
            } => {
                if !*above || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = NIMBUS_INTERVAL;
                true
            }
            Ai::IchorSticker {
                attack_timer,
                aiming,
            } => {
                if !*aiming || *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = ICHOR_INTERVAL;
                true
            }
            Ai::Clown { attack_timer, .. } => {
                if *attack_timer > 0.0 {
                    return false;
                }
                *attack_timer = CLOWN_INTERVAL;
                true
            }
            Ai::Caster { shots, windup, .. } => {
                if *shots == 0 || *windup > 0.0 {
                    return false;
                }
                *shots -= 1;
                *windup = IMP_WINDUP;
                true
            }
            _ => false,
        }
    }

    /// Creates a Wall of Flesh boss prototype.
    #[must_use]
    pub fn wall_of_flesh(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 60.0, 400.0, 8000, 50);
        boss.ai = Ai::WallOfFlesh { phase: 1 };
        boss.loot = vec![
            ItemStack { item: 4, stack: 10 },
            ItemStack { item: 12, stack: 5 },
        ];
        boss
    }

    /// Creates a Duke Fishron boss prototype.
    #[must_use]
    pub fn duke_fishron(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 80.0, 60.0, 3000, 30);
        boss.ai = Ai::DukeFishron {
            phase: 1,
            timer: 1.0,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 10 },
            ItemStack { item: 12, stack: 4 },
        ];
        boss
    }

    /// Creates a vulture: a flyer that circles and then dives at its target.
    #[must_use]
    pub fn vulture(id: u16, x: f32, y: f32) -> Self {
        let mut vulture = Self::new(id, x, y, 26.0, 20.0, 35, 10);
        vulture.ai = Ai::Vulture { timer: 1.2 };
        vulture
    }

    /// Creates a Queen Slime boss prototype.
    #[must_use]
    pub fn queen_slime(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 100.0, 80.0, 1500, 22);
        boss.ai = Ai::QueenSlime {
            phase: 1,
            timer: 2.0,
            diving: false,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 12 },
            ItemStack { item: 12, stack: 3 },
        ];
        boss
    }

    /// Creates a The Destroyer head prototype.
    ///
    /// It shares the burrowing worm-head AI; the server links its segments.
    #[must_use]
    pub fn the_destroyer(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 56.0, 56.0, 3000, 30);
        boss.ai = Ai::EaterOfWorlds { phase: 1 };
        boss.loot = vec![
            ItemStack { item: 4, stack: 8 },
            ItemStack { item: 12, stack: 4 },
        ];
        boss
    }

    /// Creates a Plantera boss prototype.
    #[must_use]
    pub fn plantera(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 90.0, 90.0, 3000, 30);
        boss.ai = Ai::Plantera {
            phase: 1,
            timer: 2.0,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 15 },
            ItemStack { item: 12, stack: 6 },
        ];
        boss
    }

    /// Creates a Golem boss prototype.
    #[must_use]
    pub fn golem(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 80.0, 110.0, 4000, 30);
        boss.ai = Ai::Golem {
            phase: 1,
            timer: 1.0,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 12 },
            ItemStack { item: 12, stack: 6 },
        ];
        boss
    }

    /// Creates a Moon Lord boss prototype.
    #[must_use]
    pub fn moon_lord(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 160.0, 140.0, 20000, 60);
        boss.ai = Ai::MoonLord {
            phase: 1,
            timer: 2.0,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 4, stack: 20 },
            ItemStack {
                item: 12,
                stack: 20,
            },
        ];
        boss
    }

    /// Creates an Empress of Light boss prototype.
    #[must_use]
    pub fn empress_of_light(id: u16, x: f32, y: f32) -> Self {
        let mut boss = Self::new(id, x, y, 100.0, 100.0, 5000, 30);
        boss.ai = Ai::EmpressOfLight {
            phase: 1,
            timer: 1.5,
            charging: false,
        };
        boss.loot = vec![
            ItemStack { item: 3, stack: 20 },
            ItemStack { item: 12, stack: 8 },
        ];
        boss
    }

    /// Creates a hornet: a fast flyer that shoots stingers.
    #[must_use]
    pub fn hornet(id: u16, x: f32, y: f32) -> Self {
        let mut hornet = Self::new(id, x, y, 22.0, 18.0, 30, 9);
        hornet.ai = Ai::Hornet { attack_timer: 1.0 };
        hornet.loot = vec![ItemStack { item: 3, stack: 1 }];
        hornet
    }

    /// Boss phase, when this NPC is a phase-driven boss.
    #[must_use]
    pub fn boss_phase(&self) -> Option<u8> {
        match self.ai {
            Ai::EyeOfCthulhu { phase, .. }
            | Ai::KingSlime { phase, .. }
            | Ai::QueenBee { phase, .. }
            | Ai::Skeletron { phase, .. }
            | Ai::EaterOfWorlds { phase }
            | Ai::BrainOfCthulhu { phase, .. }
            | Ai::WallOfFlesh { phase }
            | Ai::DukeFishron { phase, .. }
            | Ai::QueenSlime { phase, .. }
            | Ai::Plantera { phase, .. }
            | Ai::Golem { phase, .. }
            | Ai::MoonLord { phase, .. }
            | Ai::EmpressOfLight { phase, .. }
            | Ai::SkeletronPrime { phase, .. }
            | Ai::Retinazer { phase, .. }
            | Ai::Spazmatism { phase, .. }
            | Ai::LunaticCultist { phase, .. }
            | Ai::Deerclops { phase, .. }
            | Ai::MartianSaucer { phase, .. }
            | Ai::Pumpking { phase, .. }
            | Ai::IceQueen { phase, .. }
            | Ai::Everscream { phase, .. }
            | Ai::FlyingDutchman { phase, .. } => Some(phase),
            _ => None,
        }
    }

    /// Applies a boss phase received from the network.
    ///
    /// Non-phase AIs ignore it; phases are clamped to `1..=2`.
    pub fn set_boss_phase(&mut self, phase: u8) {
        let phase = phase.clamp(1, 2);
        match &mut self.ai {
            Ai::EyeOfCthulhu { phase: current, .. }
            | Ai::KingSlime { phase: current, .. }
            | Ai::QueenBee { phase: current, .. }
            | Ai::Skeletron { phase: current, .. }
            | Ai::EaterOfWorlds { phase: current }
            | Ai::BrainOfCthulhu { phase: current, .. }
            | Ai::WallOfFlesh { phase: current }
            | Ai::DukeFishron { phase: current, .. }
            | Ai::QueenSlime { phase: current, .. }
            | Ai::Plantera { phase: current, .. }
            | Ai::Golem { phase: current, .. }
            | Ai::MoonLord { phase: current, .. }
            | Ai::EmpressOfLight { phase: current, .. }
            | Ai::SkeletronPrime { phase: current, .. }
            | Ai::Retinazer { phase: current, .. }
            | Ai::Spazmatism { phase: current, .. }
            | Ai::LunaticCultist { phase: current, .. }
            | Ai::Deerclops { phase: current, .. }
            | Ai::MartianSaucer { phase: current, .. }
            | Ai::Pumpking { phase: current, .. }
            | Ai::IceQueen { phase: current, .. }
            | Ai::Everscream { phase: current, .. }
            | Ai::FlyingDutchman { phase: current, .. } => *current = phase,
            _ => {}
        }
    }

    /// Horizontal velocity.
    #[must_use]
    pub fn vx(&self) -> f32 {
        self.vx
    }

    /// Vertical velocity.
    #[must_use]
    pub fn vy(&self) -> f32 {
        self.vy
    }

    /// Facing: `1.0` right, `-1.0` left.
    #[must_use]
    pub fn direction(&self) -> f32 {
        self.direction
    }

    /// Makes the NPC ignore tile collision (ghosts, burrowers).
    #[must_use]
    pub fn with_no_collision(mut self) -> Self {
        self.no_collision = true;
        self
    }

    /// Whether the NPC ignores tile collision.
    #[must_use]
    pub fn no_collision(&self) -> bool {
        self.no_collision
    }

    /// Sprite rotation in radians (clockwise on screen).
    #[must_use]
    pub fn rotation(&self) -> f32 {
        self.rotation
    }

    /// Sets the sprite rotation.
    pub fn set_rotation(&mut self, rotation: f32) {
        self.rotation = rotation;
    }

    /// Whether the NPC is currently climbing a background wall.
    #[must_use]
    pub fn climbing(&self) -> bool {
        self.climbing
    }

    /// Anchor point of a rooted plant, if any.
    #[must_use]
    pub fn anchor(&self) -> Option<(f32, f32)> {
        match self.ai {
            Ai::Plant {
                anchor_x,
                anchor_y,
                ..
            } => Some((anchor_x, anchor_y)),
            _ => None,
        }
    }

    /// Whether the NPC is in an attack state with its own animation frames.
    #[must_use]
    pub fn attacking(&self) -> bool {
        matches!(
            self.ai,
            Ai::EyeOfCthulhu { charging: true, .. }
                | Ai::Retinazer { charging: true, .. }
                | Ai::Spazmatism { charging: true, .. }
                | Ai::Medusa {
                    phase: MedusaPhase::Gaze,
                    ..
                }
        )
    }

    /// Items dropped when this NPC dies.
    #[must_use]
    pub fn loot(&self) -> &[ItemStack] {
        &self.loot
    }

    /// Replaces the guaranteed loot list.
    pub fn set_loot(&mut self, loot: Vec<ItemStack>) {
        self.loot = loot;
    }

    /// Probabilistic loot table, if this NPC has one.
    #[must_use]
    pub fn loot_table(&self) -> Option<&LootTable> {
        self.loot_table.as_ref()
    }

    /// Guaranteed loot plus one roll of the probabilistic table.
    #[must_use]
    pub fn roll_loot(&self, rng: &mut SplitMix64) -> Vec<ItemStack> {
        let mut drops = self.loot.clone();
        if let Some(table) = &self.loot_table {
            drops.extend(table.roll(rng));
        }
        drops
    }

    /// NPC type id.
    #[must_use]
    pub fn id(&self) -> u16 {
        self.id
    }

    /// Unique network identity, distinct for every spawned NPC.
    #[must_use]
    pub fn net_id(&self) -> u16 {
        self.net_id
    }

    /// Assigns the network identity (the server does this on spawn).
    pub fn set_net_id(&mut self, net_id: u16) {
        self.net_id = net_id;
    }

    /// Left edge.
    #[must_use]
    pub fn x(&self) -> f32 {
        self.x
    }

    /// Top edge.
    #[must_use]
    pub fn y(&self) -> f32 {
        self.y
    }

    /// Hitbox width.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Hitbox height.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.height
    }

    /// Current life.
    #[must_use]
    pub fn life(&self) -> i32 {
        self.life
    }

    /// Maximum life.
    #[must_use]
    pub fn max_life(&self) -> i32 {
        self.max_life
    }

    /// Contact damage.
    #[must_use]
    pub fn contact_damage(&self) -> i32 {
        self.contact_damage
    }

    /// Whether the NPC is alive.
    #[must_use]
    pub fn active(&self) -> bool {
        self.active
    }

    /// Whether the NPC stands on a tile.
    #[must_use]
    pub fn on_ground(&self) -> bool {
        self.on_ground
    }

    /// Hitbox in world pixels.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    /// Overrides velocity.
    pub fn set_velocity(&mut self, vx: f32, vy: f32) {
        self.vx = vx;
        self.vy = vy;
    }

    /// Moves the hitbox (used by network sync, teleports and tests).
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    /// Overrides life and maximum life (used by shared worm health pools).
    ///
    /// Life is clamped to `0..=max_life`; a positive `max_life` replaces the
    /// maximum before clamping.
    pub fn sync_health(&mut self, life: i32, max_life: i32) {
        if max_life > 0 {
            self.max_life = max_life;
        }
        self.life = life.clamp(0, self.max_life);
    }

    /// Applies damage. Returns `true` when this hit killed the NPC.
    ///
    /// Defense halves the incoming damage, and at least one point gets
    /// through.
    #[allow(clippy::too_many_lines)]
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if !self.active || amount <= 0 {
            return false;
        }
        let reduced = (amount - self.defense / 2).max(1);
        self.life = (self.life - reduced).max(0);
        // A hit resets the archer's draw, opening a stunlock window.
        if let Ai::SkeletonArcher { attack_timer, .. } = &mut self.ai {
            *attack_timer = ARCHER_HIT_COOLDOWN;
        }
        // A hit also delays the Corruptor's next spit.
        if let Ai::Corruptor { attack_timer, .. } = &mut self.ai {
            *attack_timer = CORRUPTOR_INTERVAL;
        }
        // A hit cancels a tortoise leap and resets its cooldown.
        if let Ai::Tortoise(phase) = &mut self.ai {
            phase.state = TortoiseState::Walk;
            phase.cooldown = TORTOISE_COOLDOWN;
        }
        // A hit also delays the Fire Imp's next teleport.
        if let Ai::Caster { teleport, .. } = &mut self.ai {
            *teleport = IMP_HIT_TELEPORT;
        }
        // A hit resets the Clown's throw, opening a stunlock window.
        if let Ai::Clown { attack_timer, .. } = &mut self.ai {
            *attack_timer = CLOWN_INTERVAL;
        }
        // The original interrupts a Necromancer on half of all hits.
        if let Ai::Necromancer {
            shots,
            teleport_timer,
            ..
        } = &mut self.ai
        {
            let mut rng = SplitMix64::new(
                u64::from(self.id)
                    ^ (u64::from(self.x.to_bits()) << 16)
                    ^ u64::from(self.y.to_bits()),
            );
            if rng.next_u64().is_multiple_of(2) {
                *shots = 0;
                *teleport_timer = NECROMANCER_HIT_COOLDOWN;
            }
        }
        // A hit makes a Diabolist teleport at once and cancels the volley.
        if let Ai::Diabolist {
            shots,
            teleport_timer,
            ..
        } = &mut self.ai
        {
            *shots = 0;
            *teleport_timer = 0.0;
        }
        // Two thirds of hits interrupt a Desert Spirit.
        if let Ai::DesertSpirit {
            shots,
            teleport_timer,
            ..
        } = &mut self.ai
        {
            let mut rng = SplitMix64::new(
                u64::from(self.id)
                    ^ (u64::from(self.x.to_bits()) << 16)
                    ^ u64::from(self.y.to_bits()),
            );
            if !rng.next_u64().is_multiple_of(3) {
                *shots = 0;
                *teleport_timer = DESERT_SPIRIT_HIT_COOLDOWN;
            }
        }
        // A hit interrupts a Ragged Caster and delays its teleport.
        if let Ai::RaggedCaster {
            shots,
            teleport_timer,
            ..
        } = &mut self.ai
        {
            *shots = RAGGED_SOULS;
            *teleport_timer = RAGGED_HIT_COOLDOWN;
        }
        // A hit interrupts a Rune Wizard.
        if let Ai::RuneWizard {
            shots,
            teleport_timer,
            ..
        } = &mut self.ai
        {
            *shots = 0;
            *teleport_timer = RUNE_HIT_COOLDOWN;
        }
        // A hit interrupts Tim too.
        if let Ai::Tim {
            shots,
            teleport_timer,
            ..
        } = &mut self.ai
        {
            *shots = 0;
            *teleport_timer = TIM_HIT_COOLDOWN;
        }
        // A hit delays the next rocket.
        if let Ai::SkeletonCommando { attack_timer, .. } = &mut self.ai {
            *attack_timer = COMMANDO_HIT_COOLDOWN;
        }
        // A hit resets the sniper's aim.
        if let Ai::SkeletonSniper { attack_timer, .. } = &mut self.ai {
            *attack_timer = SNIPER_HIT_COOLDOWN;
        }
        // A hit resets the tactical skeleton's burst.
        if let Ai::TacticalSkeleton { attack_timer, .. } = &mut self.ai {
            *attack_timer = TACTICAL_HIT_COOLDOWN;
        }
        // Hits shorten a Blood Squid's shot cooldown.
        if let Ai::BloodSquid { attack_timer, .. } = &mut self.ai {
            *attack_timer = (*attack_timer - 0.17).max(0.0);
        }
        // A hit cancels a Salamander's spit.
        if let Ai::Salamander {
            attack_timer,
            fired,
            ..
        } = &mut self.ai
        {
            *attack_timer = 0.0;
            *fired = true;
        }
        // A hit can make a Nailhead fire a nail burst.
        let nail_seed = u64::from(self.id)
            ^ u64::from(self.x.to_bits())
            ^ (u64::from(self.y.to_bits()) << 32)
            ^ (u64::try_from(self.life()).unwrap_or(0) << 48);
        if let Ai::Nailhead { shots, attack_timer, .. } = &mut self.ai {
            let mut rng = SplitMix64::new(nail_seed);
            if rng.next_u64().is_multiple_of(3) {
                *shots = 3 + (rng.next_u64() % 3) as u8;
                *attack_timer = 0.0;
            }
        }
        // A hit restarts the Hoplite's throw animation and cancels the throw.
        if let Ai::Hoplite {
            attack_timer,
            thrown,
            ..
        } = &mut self.ai
        {
            *attack_timer = HOPLITE_HIT_STUN;
            *thrown = true;
        }
        // A hit cancels a Giant Shelly's roll.
        if let Ai::GiantShelly { phase } = &mut self.ai {
            phase.state = TortoiseState::Walk;
            phase.timer = 0.0;
        }
        // A hit interrupts Medusa's gaze.
        if let Ai::Medusa {
            phase, cooldown, ..
        } = &mut self.ai
        {
            *phase = MedusaPhase::Idle;
            *cooldown = MEDUSA_HIT_COOLDOWN;
        }
        if self.life == 0 {
            self.active = false;
            return true;
        }
        false
    }

    /// Remaining knockback time in seconds.
    #[must_use]
    pub fn knockback_timer(&self) -> f32 {
        self.knockback
    }

    /// Pushes the NPC for a short time, interrupting its AI.
    ///
    /// Bosses resist knockback entirely; other kinds scale it by their
    /// resistance (for example the archer's 45%).
    pub fn apply_knockback(&mut self, vx: f32, vy: f32, seconds: f32) {
        if !self.active || self.boss_phase().is_some() {
            return;
        }
        let scale = 1.0 - self.knockback_resist;
        self.vx = vx * scale;
        self.vy = vy * scale;
        self.knockback = self.knockback.max(seconds.clamp(0.0, 1.0));
    }

    /// Damages the player on contact, respecting the player's i-frames, and
    /// applies the NPC's contact debuffs.
    // One arm per NPC kind's contact debuff; splitting would scatter the table.
    #[allow(clippy::collapsible_match, clippy::too_many_lines)]
    pub fn damage_player(&self, player: &mut Player) -> bool {
        if !self.active || !self.bounds().intersects(&player.bounds()) {
            return false;
        }
        if !player.take_damage(self.contact_damage) {
            return false;
        }
        let spot = player.bounds();
        let mut rng = SplitMix64::new(
            u64::from(self.id)
                ^ u64::from(spot.x.to_bits())
                ^ (u64::from(spot.y.to_bits()) << 32),
        );
        let roll = |rng: &mut SplitMix64, one_in: u64| rng.next_u64().is_multiple_of(one_in);
        let buffs = player.buffs_mut();
        match NpcType::from_id(self.id) {
            Some(NpcType::Hornet) => buffs.apply(crate::buffs::BuffKind::Poisoned, 5.0),
            Some(NpcType::CursedSkull) => {
                if roll(&mut rng, 3) {
                    buffs.apply(crate::buffs::BuffKind::Cursed, 4.0);
                }
            }
            Some(NpcType::MeteorHead) => {
                if roll(&mut rng, 3) {
                    buffs.apply(crate::buffs::BuffKind::OnFire, 7.0);
                }
            }
            Some(NpcType::VileGhoul) => buffs.apply(crate::buffs::BuffKind::CursedInferno, 7.0),
            Some(NpcType::TaintedGhoul) => buffs.apply(crate::buffs::BuffKind::Ichor, 7.0),
            Some(NpcType::DreamerGhoul) => buffs.apply(crate::buffs::BuffKind::Confused, 14.0),
            Some(NpcType::Mummy) => {
                if roll(&mut rng, 8) {
                    buffs.apply(crate::buffs::BuffKind::Slow, 15.0);
                }
            }
            Some(NpcType::DarkMummy | NpcType::BloodMummy) => {
                if roll(&mut rng, 5) {
                    buffs.apply(crate::buffs::BuffKind::Silenced, 7.0);
                }
                if roll(&mut rng, 4) {
                    buffs.apply(crate::buffs::BuffKind::Darkness, 15.0);
                }
            }
            Some(NpcType::LightMummy) => {
                if roll(&mut rng, 14) {
                    buffs.apply(crate::buffs::BuffKind::Confused, 5.0);
                }
            }
            Some(NpcType::SandPoacher) => buffs.apply(crate::buffs::BuffKind::AcidVenom, 4.0),
            Some(NpcType::FloatyGross) => {
                // The original weakens a twenty-fifth of all hits.
                if roll(&mut rng, 25) {
                    buffs.apply(crate::buffs::BuffKind::Weak, 120.0);
                }
            }
            Some(NpcType::CorruptSlime | NpcType::Slimeling) => {
                // A quarter of all hits darken the player.
                if roll(&mut rng, 4) {
                    buffs.apply(crate::buffs::BuffKind::Darkness, 15.0);
                }
            }
            Some(NpcType::AnglerFish | NpcType::Werewolf) => {
                // The original bleeds a fifth of all hits.
                if roll(&mut rng, 5) {
                    buffs.apply(crate::buffs::BuffKind::Bleeding, 45.0);
                }
            }
            Some(NpcType::IceBat) => {
                // Half of all hits chill, a small fraction freeze.
                if roll(&mut rng, 2) {
                    buffs.apply(crate::buffs::BuffKind::Chilled, 15.0);
                }
                if roll(&mut rng, 35) {
                    buffs.apply(crate::buffs::BuffKind::Frozen, 1.0);
                }
            }
            Some(NpcType::ArmoredSkeleton) => {
                // The original breaks armor on a sixth of all hits.
                if roll(&mut rng, 6) {
                    buffs.apply(crate::buffs::BuffKind::BrokenArmor, 120.0);
                }
            }
            Some(
                NpcType::BlueArmoredBones
                | NpcType::MaceBlueArmoredBones
                | NpcType::SwordBlueArmoredBones
                | NpcType::NoPantsBlueArmoredBones,
            ) => {
                // The original breaks armor on half of all hits.
                if roll(&mut rng, 2) {
                    buffs.apply(crate::buffs::BuffKind::BrokenArmor, 10.0);
                }
            }
            Some(
                NpcType::RustyArmoredBonesAxe
                | NpcType::RustyArmoredBonesFlail
                | NpcType::RustyArmoredBonesSword
                | NpcType::RustyArmoredBonesNoArmor,
            ) => {
                // Bleeding or Slow, never both.
                if roll(&mut rng, 3) {
                    buffs.apply(crate::buffs::BuffKind::Bleeding, 20.0);
                } else if roll(&mut rng, 9) {
                    buffs.apply(crate::buffs::BuffKind::Slow, 5.0);
                }
            }
            Some(
                NpcType::HellArmoredBones
                | NpcType::HellArmoredBonesSpikeShield
                | NpcType::HellArmoredBonesMace
                | NpcType::HellArmoredBonesSword,
            ) => {
                // Every Hell Armored Bones hit sets the player on fire.
                buffs.apply(crate::buffs::BuffKind::OnFire, 10.0);
            }
            Some(NpcType::BlackRecluse) => {
                // The original envenoms a tenth of all hits.
                if roll(&mut rng, 10) {
                    buffs.apply(crate::buffs::BuffKind::AcidVenom, 4.0);
                }
            }
            Some(NpcType::JungleCreeper) => {
                if roll(&mut rng, 10) {
                    buffs.apply(crate::buffs::BuffKind::AcidVenom, 4.0);
                }
            }
            _ => {}
        }
        true
    }

    /// Advances the NPC without a target.
    pub fn update(&mut self, dt: f32, world: &World, registry: &TileRegistry) {
        self.update_toward(dt, world, registry, None);
    }

    /// Advances the NPC, optionally chasing a target in world pixels.
    // One arm per AI variant; splitting would scatter the dispatch.
    #[allow(clippy::too_many_lines)]
    pub fn update_toward(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        if !self.active {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);
        if self.knockback > 0.0 {
            // Knockback interrupts the AI and decays over its short duration.
            self.knockback = (self.knockback - dt).max(0.0);
            self.move_x(self.vx * dt, world, registry);
            self.move_y(self.vy * dt, world, registry);
            self.vx *= 0.85;
            self.vy *= 0.85;
            return;
        }
        match self.ai {
            Ai::Walker => self.update_walker(dt, world, registry),
            Ai::Slime { jump_timer } => {
                self.update_slime(dt, world, registry, target, jump_timer);
            }
            Ai::SpikedSlime {
                jump_timer,
                attack_timer,
                ..
            } => {
                self.update_spiked_slime(
                    dt,
                    world,
                    registry,
                    target,
                    (jump_timer, attack_timer),
                );
            }
            Ai::Flying => self.update_flying(dt, world, registry, target),
            Ai::BloodSquid { attack_timer, .. } => {
                self.update_blood_squid(dt, world, registry, target, attack_timer);
            }
            Ai::Nailhead {
                jump_timer,
                shots,
                attack_timer,
            } => {
                self.update_nailhead(
                    dt,
                    world,
                    registry,
                    target,
                    (jump_timer, shots, attack_timer),
                );
            }
            Ai::Butcher { jump_timer } => {
                self.update_butcher(dt, world, registry, target, jump_timer);
            }
            Ai::DeadlySphere { timer, dashing } => {
                self.update_deadly_sphere(dt, world, registry, target, (timer, dashing));
            }
            Ai::DrManFly {
                jump_timer,
                attack_timer,
                ..
            } => {
                self.update_dr_man_fly(dt, world, registry, target, jump_timer, attack_timer);
            }
            Ai::Eyezor {
                jump_timer,
                attack_timer,
                ..
            } => {
                self.update_eyezor(dt, world, registry, target, jump_timer, attack_timer);
            }
            Ai::Fritz { jump_timer } => {
                let timer = self.update_ground_fighter(
                    dt,
                    world,
                    registry,
                    target,
                    jump_timer,
                    FRITZ_FIGHTER,
                );
                self.ai = Ai::Fritz { jump_timer: timer };
            }
            Ai::DeepCreature { jump_timer } => {
                self.update_deep_creature(dt, world, registry, target, jump_timer);
            }
            Ai::ArmoredBones { jump_timer } => {
                let timer =
                    self.update_fighter(dt, world, registry, target, jump_timer, CHARGER_FIGHTER);
                self.ai = Ai::ArmoredBones { jump_timer: timer };
            }
            Ai::MushiLadybug { jump_timer } => {
                let timer =
                    self.update_fighter(dt, world, registry, target, jump_timer, MUSHI_FIGHTER);
                self.ai = Ai::MushiLadybug { jump_timer: timer };
            }
            Ai::DungeonSpirit => self.update_dungeon_spirit(dt, world, target),
            Ai::AngryNimbus { attack_timer, .. } => {
                self.update_angry_nimbus(dt, world, registry, target, attack_timer);
            }
            Ai::IchorSticker {
                attack_timer,
                ..
            } => {
                self.update_ichor_sticker(dt, world, registry, target, attack_timer);
            }
            Ai::Bat { timer } => self.update_bat(dt, world, registry, target, timer),
            Ai::Demon {
                timer,
                attack_timer,
                ..
            } => {
                self.update_demon(dt, world, registry, target, (timer, attack_timer));
            }
            Ai::RedDevil {
                timer,
                attack_timer,
                shots,
                ..
            } => {
                self.update_red_devil(
                    dt,
                    world,
                    registry,
                    target,
                    (timer, attack_timer, shots),
                );
            }
            Ai::Zombie { jump_timer } => {
                self.update_zombie(dt, world, registry, target, jump_timer);
            }
            Ai::Skeleton { jump_timer } => {
                let timer =
                    self.update_fighter(dt, world, registry, target, jump_timer, SKELETON_FIGHTER);
                self.ai = Ai::Skeleton { jump_timer: timer };
            }
            Ai::FaceMonster { jump_timer } => {
                let timer = self.update_fighter(
                    dt,
                    world,
                    registry,
                    target,
                    jump_timer,
                    FACE_MONSTER_FIGHTER,
                );
                self.ai = Ai::FaceMonster { jump_timer: timer };
            }
            Ai::SkeletonArcher {
                jump_timer,
                attack_timer,
                ..
            } => {
                self.update_skeleton_archer(
                    dt,
                    world,
                    registry,
                    target,
                    jump_timer,
                    attack_timer,
                );
            }
            Ai::DarkCaster {
                attack_timer,
                casts,
                ..
            } => {
                self.update_dark_caster(dt, world, registry, target, attack_timer, casts);
            }
            Ai::Necromancer {
                attack_timer,
                shots,
                teleport_timer,
            } => {
                self.update_necromancer(
                    dt,
                    world,
                    registry,
                    target,
                    (attack_timer, shots, teleport_timer),
                );
            }
            Ai::Hoplite {
                jump_timer,
                attack_timer,
                thrown,
                ..
            } => {
                self.update_hoplite(
                    dt,
                    world,
                    registry,
                    target,
                    (jump_timer, attack_timer, thrown),
                );
            }
            Ai::GraniteElemental { wander } => {
                self.update_granite_elemental(dt, world, registry, target, wander);
            }
            Ai::CursedSkull {
                timer,
                dashing,
                attack_timer,
            } => {
                self.update_cursed_skull(dt, world, target, (timer, dashing, attack_timer));
            }
            Ai::IceElemental { attack_timer, .. } => {
                self.update_ice_elemental(dt, world, registry, target, attack_timer);
            }
            Ai::Pigron { phasing, blocked } => {
                self.update_pigron(dt, world, registry, target, (phasing, blocked));
            }
            Ai::Paladin {
                jump_timer,
                attack_timer,
                ..
            } => {
                self.update_paladin(dt, world, registry, target, (jump_timer, attack_timer));
            }
            Ai::BoneLee { jump_timer } => {
                let timer =
                    self.update_fighter(dt, world, registry, target, jump_timer, BONE_LEE_FIGHTER);
                self.ai = Ai::BoneLee { jump_timer: timer };
            }
            Ai::GiantShelly { phase } => {
                self.update_giant_shelly(dt, world, registry, target, phase);
            }
            Ai::Diabolist {
                attack_timer,
                shots,
                teleport_timer,
            } => {
                self.update_diabolist(
                    dt,
                    world,
                    registry,
                    target,
                    (attack_timer, shots, teleport_timer),
                );
            }
            Ai::DesertSpirit {
                attack_timer,
                shots,
                teleport_timer,
            } => {
                self.update_desert_spirit(
                    dt,
                    world,
                    registry,
                    target,
                    (attack_timer, shots, teleport_timer),
                );
            }
            Ai::Lamia { jump_timer } => {
                let timer =
                    self.update_ground_fighter(dt, world, registry, target, jump_timer, LAMIA_FIGHTER);
                self.ai = Ai::Lamia { jump_timer: timer };
            }
            Ai::Derpling { jump_timer } => {
                self.update_derpling(dt, world, registry, target, jump_timer);
            }
            Ai::AntlionCharger { jump_timer } => {
                let timer =
                    self.update_ground_fighter(dt, world, registry, target, jump_timer, CHARGER_FIGHTER);
                self.ai = Ai::AntlionCharger { jump_timer: timer };
            }
            Ai::Salamander {
                jump_timer,
                attack_timer,
                fired,
            } => {
                self.update_salamander(
                    dt,
                    world,
                    registry,
                    target,
                    (jump_timer, attack_timer, fired),
                );
            }
            Ai::IceGolem {
                jump_timer,
                attack_timer,
                ..
            } => {
                self.update_ice_golem(dt, world, registry, target, (jump_timer, attack_timer));
            }
            Ai::Crawdad {
                jump_timer,
                claw_timer,
            } => {
                self.update_crawdad(dt, world, registry, target, jump_timer, claw_timer);
            }
            Ai::SandElemental { attack_timer } => {
                self.update_sand_elemental(dt, world, registry, target, attack_timer);
            }
            Ai::RaggedCaster {
                attack_timer,
                shots,
                teleport_timer,
            } => {
                self.update_ragged_caster(
                    dt,
                    world,
                    registry,
                    target,
                    (attack_timer, shots, teleport_timer),
                );
            }
            Ai::RuneWizard {
                attack_timer,
                shots,
                teleport_timer,
            } => {
                self.update_rune_wizard(
                    dt,
                    world,
                    registry,
                    target,
                    (attack_timer, shots, teleport_timer),
                );
            }
            Ai::Tim {
                attack_timer,
                shots,
                teleport_timer,
            } => {
                self.update_tim(
                    dt,
                    world,
                    registry,
                    target,
                    (attack_timer, shots, teleport_timer),
                );
            }
            Ai::SkeletonCommando {
                jump_timer,
                attack_timer,
                ..
            } => {
                let (jump, timer, aiming) = self.update_marksman(
                    dt,
                    world,
                    registry,
                    target,
                    (jump_timer, attack_timer),
                    COMMANDO_RANGE,
                );
                self.ai = Ai::SkeletonCommando {
                    jump_timer: jump,
                    attack_timer: timer,
                    aiming,
                };
            }
            Ai::SkeletonSniper {
                jump_timer,
                attack_timer,
                ..
            } => {
                let (jump, timer, aiming) = self.update_marksman(
                    dt,
                    world,
                    registry,
                    target,
                    (jump_timer, attack_timer),
                    SNIPER_RANGE,
                );
                self.ai = Ai::SkeletonSniper {
                    jump_timer: jump,
                    attack_timer: timer,
                    aiming,
                };
            }
            Ai::TacticalSkeleton {
                jump_timer,
                attack_timer,
                ..
            } => {
                let (jump, timer, aiming) = self.update_marksman(
                    dt,
                    world,
                    registry,
                    target,
                    (jump_timer, attack_timer),
                    TACTICAL_RANGE,
                );
                self.ai = Ai::TacticalSkeleton {
                    jump_timer: jump,
                    attack_timer: timer,
                    aiming,
                };
            }
            Ai::Wraith => self.update_wraith(dt, world, registry, target),
            Ai::Corruptor { attack_timer, .. } => {
                self.update_corruptor(dt, world, registry, target, attack_timer);
            }
            Ai::Swimmer { timer } => {
                self.update_swimmer(dt, world, registry, target, timer);
            }
            Ai::Clown {
                jump_timer,
                attack_timer,
            } => {
                let (jump, attack) =
                    self.update_clown(dt, world, registry, target, jump_timer, attack_timer);
                self.ai = Ai::Clown {
                    jump_timer: jump,
                    attack_timer: attack,
                };
            }
            Ai::LostGirl => self.update_lost_girl(dt, world, registry, target),
            Ai::Nymph { jump_timer } => {
                let timer =
                    self.update_fighter(dt, world, registry, target, jump_timer, NYMPH_FIGHTER);
                self.ai = Ai::Nymph { jump_timer: timer };
            }
            Ai::Tortoise(phase) => self.update_tortoise(dt, world, registry, target, phase),
            Ai::Jellyfish { drift, vertical } => {
                self.update_jellyfish(dt, world, registry, target, drift, vertical);
            }
            Ai::Caster {
                teleport,
                shots,
                windup,
            } => {
                self.update_caster(dt, world, registry, target, (teleport, shots, windup));
            }
            Ai::Medusa {
                phase,
                timer,
                cooldown,
                ..
            } => {
                self.update_medusa(dt, world, registry, target, (phase, timer, cooldown));
            }
            Ai::Mimic {
                revealed,
                jumps,
                timer,
            } => {
                self.update_mimic(
                    dt,
                    world,
                    registry,
                    target,
                    MimicPhase {
                        revealed,
                        jumps,
                        timer,
                    },
                );
            }
            Ai::Antlion { attack_timer, .. } => {
                self.update_antlion(dt, world, registry, target, attack_timer);
            }
            Ai::Climber { jump_timer } => {
                // The Possessed moves faster on the ground than the spiders.
                let spec = if NpcType::from_id(self.id) == Some(NpcType::Possessed) {
                    POSSESSED_FIGHTER
                } else {
                    CLIMBER_FIGHTER
                };
                let timer = self.update_climber(dt, world, registry, target, jump_timer, spec);
                self.ai = Ai::Climber { jump_timer: timer };
            }
            Ai::Critter { timer } => {
                self.update_critter(dt, world, registry, target, timer);
            }
            Ai::Plant {
                anchor_x,
                anchor_y,
                timer,
            } => {
                self.update_plant(
                    dt,
                    world,
                    registry,
                    target,
                    (anchor_x, anchor_y),
                    timer,
                );
            }
            Ai::EyeOfCthulhu { .. } => self.update_eye(dt, world, registry, target),
            Ai::KingSlime { .. } => self.update_king_slime(dt, world, registry, target),
            Ai::QueenBee { .. } => self.update_queen_bee(dt, world, registry, target),
            Ai::Skeletron { .. } => self.update_skeletron(dt, world, registry, target),
            Ai::SkeletronPrime { .. } => {
                self.update_skeletron_prime(dt, world, registry, target);
            }
            Ai::Retinazer { .. } => self.update_retinazer(dt, world, registry, target),
            Ai::Spazmatism { .. } => self.update_spazmatism(dt, world, registry, target),
            Ai::LunaticCultist { .. } => {
                self.update_lunatic_cultist(dt, world, registry, target);
            }
            Ai::Deerclops { .. } => self.update_deerclops(dt, world, registry, target),
            Ai::MartianSaucer { .. } => {
                self.update_martian_saucer(dt, world, registry, target);
            }
            Ai::Pumpking { .. } => self.update_pumpking(dt, world, registry, target),
            Ai::Everscream { .. } => self.update_everscream(dt, world, registry, target),
            Ai::IceQueen { .. } => self.update_ice_queen(dt, world, registry, target),
            Ai::FlyingDutchman { .. } => {
                self.update_flying_dutchman(dt, world, registry, target);
            }
            Ai::EaterOfWorlds { .. } => self.update_eater(dt, world, target),
            Ai::BrainOfCthulhu { .. } => self.update_brain(dt, world, registry, target),
            Ai::Harpy { attack_timer } => {
                self.update_harpy(dt, world, registry, target, attack_timer);
            }
            Ai::WallOfFlesh { .. } => self.update_wall_of_flesh(dt, world, target),
            Ai::DukeFishron { .. } => self.update_duke(dt, world, registry, target),
            Ai::QueenSlime { .. } => self.update_queen_slime(dt, world, registry, target),
            Ai::Plantera { .. } => self.update_plantera(dt, world, registry, target),
            Ai::Golem { .. } => self.update_golem(dt, world, registry, target),
            Ai::MoonLord { .. } => self.update_moon_lord(dt, world, registry, target),
            Ai::EmpressOfLight { .. } => {
                self.update_empress(dt, world, registry, target);
            }
            Ai::Vulture { timer } => self.update_vulture(dt, world, registry, target, timer),
            Ai::Hornet { attack_timer } => {
                self.update_hornet(dt, world, registry, target, attack_timer);
            }
            Ai::WormSegment | Ai::PrimeArm => {}
        }
    }

    fn update_eye(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::EyeOfCthulhu {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let (target_x, target_y) = target.unwrap_or((self.x, self.y));
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 1.0 } else { 2.0 };
            } else {
                charging = true;
                timer = 0.6;
            }
        }
        let speed = if charging {
            if phase >= 2 {
                BOSS_CHARGE_SPEED * 1.4
            } else {
                BOSS_CHARGE_SPEED
            }
        } else if phase >= 2 {
            BOSS_HOVER_SPEED * 1.4
        } else {
            BOSS_HOVER_SPEED
        };
        let goal_x = target_x;
        let goal_y = if charging {
            target_y
        } else {
            target_y - BOSS_HOVER_HEIGHT
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::EyeOfCthulhu {
            phase,
            timer,
            charging,
        };
    }

    fn update_flying(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        if let Some((target_x, target_y)) = target {
            let center_x = self.x + self.width / 2.0;
            let center_y = self.y + self.height / 2.0;
            let dx = target_x - center_x;
            let dy = target_y - center_y;
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            self.vx = dx / length * FLY_SPEED;
            self.vy = dy / length * FLY_SPEED;
        } else {
            self.vx = 0.0;
            self.vy = 0.0;
        }
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
    }

    /// Blood Squid AI: flying movement plus blood shots.
    fn update_blood_squid(        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        self.update_flying(dt, world, registry, target);
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= (25.0 * TILE).powi(2)
                && line_of_sight(world, registry, center, (tx, ty))
        });
        self.ai = Ai::BloodSquid {
            attack_timer,
            aiming,
        };
    }

    /// Nailhead AI: slow fighter plus the nail burst timer.
    fn update_nailhead(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (jump_timer, shots, mut attack_timer): (f32, u8, f32),
    ) {
        let jump_timer =
            self.update_fighter(dt, world, registry, target, jump_timer, SKELETON_FIGHTER);
        attack_timer = (attack_timer - dt).max(0.0);
        self.ai = Ai::Nailhead {
            jump_timer,
            shots,
            attack_timer,
        };
    }

    /// Butcher AI: fighter whose top speed grows as it loses health.
    fn update_butcher(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        jump_timer: f32,
    ) {
        let health = self.life() as f32 / self.max_life().max(1) as f32;
        // The original: 3 + 3·(1 − HP/max) px/tick.
        let speed = 180.0 + 180.0 * (1.0 - health);
        let spec = FighterSpec {
            max_speed: speed,
            ..CHARGER_FIGHTER
        };
        let timer = self.update_fighter(dt, world, registry, target, jump_timer, spec);
        self.ai = Ai::Butcher { jump_timer: timer };
    }

    /// Deadly Sphere AI: phase through blocks while approaching, then dash
    /// with collision.
    fn update_deadly_sphere(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut timer, mut dashing): (f32, bool),
    ) {
        timer = (timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let (tx, ty) = target.unwrap_or(center);
        let (dx, dy) = (tx - center.0, ty - center.1);
        let distance = (dx * dx + dy * dy).sqrt().max(1.0);
        if dashing {
            self.vx = dx / distance * DEADLY_DASH_SPEED;
            self.vy = dy / distance * DEADLY_DASH_SPEED;
            if timer <= 0.0 {
                dashing = false;
                timer = DEADLY_APPROACH;
            }
        } else if distance < DEADLY_RANGE && timer <= 0.0 {
            dashing = true;
            timer = DEADLY_DASH_TIME;
        } else {
            let desired = (
                dx / distance * DEADLY_APPROACH_SPEED,
                dy / distance * DEADLY_APPROACH_SPEED,
            );
            let smooth = (2.0 * dt).min(1.0);
            self.vx += (desired.0 - self.vx) * smooth;
            self.vy += (desired.1 - self.vy) * smooth;
        }
        // It phases through blocks while approaching, but not while dashing.
        self.no_collision = !dashing;
        if self.no_collision {
            self.x += self.vx * dt;
            self.y += self.vy * dt;
            let max_x = world.width() as f32 * TILE - self.width;
            let max_y = world.height() as f32 * TILE - self.height;
            self.x = self.x.clamp(0.0, max_x.max(0.0));
            self.y = self.y.clamp(0.0, max_y.max(0.0));
        } else {
            self.move_x(self.vx * dt, world, registry);
            self.move_y(self.vy * dt, world, registry);
        }
        self.on_ground = false;
        self.ai = Ai::DeadlySphere { timer, dashing };
    }

    /// Dr. Man Fly AI: slow fighter that plants and lobs a flask.
    fn update_dr_man_fly(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        jump_timer: f32,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= DR_MAN_FLY_RANGE * DR_MAN_FLY_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        let jump = if aiming {
            // It plants itself while lining up the throw.
            self.vx = 0.0;
            self.apply_gravity(dt, world, registry);
            jump_timer
        } else {
            self.update_fighter(dt, world, registry, target, jump_timer, DR_MAN_FLY_FIGHTER)
        };
        self.ai = Ai::DrManFly {
            jump_timer: jump,
            attack_timer,
            aiming,
        };
    }

    /// Eyezor AI: fighter that fires eye lasers and speeds up as it loses
    /// health.
    fn update_eyezor(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        jump_timer: f32,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let health = self.life() as f32 / self.max_life().max(1) as f32;
        // The original walks 5 mph at full health and up to 15 mph near death.
        let spec = FighterSpec {
            max_speed: 60.0 + 120.0 * (1.0 - health),
            ..CHARGER_FIGHTER
        };
        let jump = self.update_fighter(dt, world, registry, target, jump_timer, spec);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= EYEZOR_RANGE * EYEZOR_RANGE
                // It does not fire while jumping or falling.
                && self.vy.abs() < 1.0
                && line_of_sight(world, registry, center, (tx, ty))
        });
        self.ai = Ai::Eyezor {
            jump_timer: jump,
            attack_timer,
            aiming,
        };
    }

    /// Creature from the Deep AI: fast swimming in water, fighter on land.
    fn update_deep_creature(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        jump_timer: f32,
    ) {
        if self.in_water(world) {
            let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
            let (tx, ty) = target.unwrap_or(center);
            let (dx, dy) = (tx - center.0, ty - center.1);
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            self.vx = dx / length * DEEP_SWIM_SPEED;
            self.vy = dy / length * DEEP_SWIM_SPEED;
            if self.vx != 0.0 {
                self.direction = self.vx.signum();
            }
            self.move_x(self.vx * dt, world, registry);
            self.move_y(self.vy * dt, world, registry);
            self.on_ground = false;
            self.ai = Ai::DeepCreature { jump_timer };
        } else {
            let timer =
                self.update_ground_fighter(dt, world, registry, target, jump_timer, DEEP_FIGHTER);
            self.ai = Ai::DeepCreature { jump_timer: timer };
        }
    }

    /// Dungeon Spirit AI: chases the target with momentum, through blocks.
    fn update_dungeon_spirit(
        &mut self,
        dt: f32,
        world: &World,
        target: Option<(f32, f32)>,
    ) {
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let (tx, ty) = target.unwrap_or(center);
        let (dx, dy) = (tx - center.0, ty - center.1);
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let max_delta = SPIRIT_ACCEL * dt;
        self.vx += (dx / length * SPIRIT_MAX_SPEED - self.vx).clamp(-max_delta, max_delta);
        self.vy += (dy / length * SPIRIT_MAX_SPEED - self.vy).clamp(-max_delta, max_delta);
        if self.vx != 0.0 {
            self.direction = self.vx.signum();
        }
        // It ignores tiles, so only the world bounds constrain it.
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let max_x = world.width() as f32 * TILE - self.width;
        let max_y = world.height() as f32 * TILE - self.height;
        self.x = self.x.clamp(0.0, max_x.max(0.0));
        self.y = self.y.clamp(0.0, max_y.max(0.0));
        self.on_ground = false;
    }

    /// Angry Nimbus AI: hovers about ten tiles above the player and rains.
    fn update_angry_nimbus(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let (tx, ty) = target.unwrap_or(center);
        // It tries to stay directly above the player.
        let hover = (tx, ty - NIMBUS_HOVER);
        let (dx, dy) = (hover.0 - center.0, hover.1 - center.1);
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let smooth = (3.0 * dt).min(1.0);
        self.vx += (dx / length * NIMBUS_SPEED - self.vx) * smooth;
        self.vy += (dy / length * NIMBUS_SPEED - self.vy) * smooth;
        if self.vx != 0.0 {
            self.direction = self.vx.signum();
        }
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.on_ground = false;
        let above = (tx - center.0).abs() < NIMBUS_REACH;
        self.ai = Ai::AngryNimbus {
            attack_timer,
            above,
        };
    }

    /// Ichor Sticker AI: hovers toward the player and spews ichor.
    fn update_ichor_sticker(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let (tx, ty) = target.unwrap_or(center);
        let (dx, dy) = (tx - center.0, ty - center.1);
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        // Hovering AI: it glides toward the player instead of jumping.
        let smooth = (2.0 * dt).min(1.0);
        self.vx += (dx / length * HOVER_SPEED - self.vx) * smooth;
        self.vy += (dy / length * HOVER_SPEED * 0.5 - self.vy) * smooth;
        if self.vx != 0.0 {
            self.direction = self.vx.signum();
        }
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.on_ground = false;
        let aiming = target.is_some_and(|(px, py)| {
            let (cx, cy) = (self.x + self.width / 2.0, self.y + self.height / 2.0);
            let (ax, ay) = (px - cx, py - cy);
            ax * ax + ay * ay <= ICHOR_RANGE * ICHOR_RANGE
                && line_of_sight(world, registry, (cx, cy), (px, py))
        });
        self.ai = Ai::IchorSticker {
            attack_timer,
            aiming,
        };
    }

    /// Demon AI: bat movement plus sickle volleys.
    fn update_demon(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (timer, mut attack_timer): (f32, f32),
    ) {
        self.update_bat(dt, world, registry, target, timer);
        let Ai::Bat { timer } = self.ai else {
            return;
        };
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= DEMON_RANGE * DEMON_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        self.ai = Ai::Demon {
            timer,
            attack_timer,
            aiming,
        };
    }

    /// Red Devil AI: bat movement plus a trident volley.
    fn update_red_devil(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (timer, mut attack_timer, mut shots): (f32, f32, u8),
    ) {
        self.update_bat(dt, world, registry, target, timer);
        let Ai::Bat { timer } = self.ai else {
            return;
        };
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= DEVIL_RANGE * DEVIL_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if shots == 0 && aiming && attack_timer <= 0.0 {
            shots = DEVIL_SHOTS;
        }
        self.ai = Ai::RedDevil {
            timer,
            attack_timer,
            shots,
            aiming,
        };
    }

    fn update_bat(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut timer: f32,
    ) {
        timer -= dt;
        if timer <= 0.0 {
            self.direction = -self.direction;
            timer = 0.5;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        let dx = target_x - center_x;
        let dy = target_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let wobble = (center_x * 0.06 + center_y * 0.04).sin();
        self.vx = dx / length * BAT_FLY_SPEED + wobble * 60.0 * self.direction;
        self.vy = dy / length * BAT_FLY_SPEED + wobble.cos() * 60.0;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Bat { timer };
    }

    fn update_zombie(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut jump_timer: f32,
    ) {
        if let Some((target_x, _)) = target {
            let center_x = self.x + self.width / 2.0;
            if target_x > center_x + 4.0 {
                self.direction = 1.0;
            } else if target_x < center_x - 4.0 {
                self.direction = -1.0;
            }
        }
        jump_timer = (jump_timer - dt).max(0.0);
        self.vx = self.direction * WALK_SPEED * 0.9;
        if self.move_x(self.vx * dt, world, registry) {
            self.direction = -self.direction;
            if self.on_ground && jump_timer <= 0.0 {
                self.vy = -ZOMBIE_JUMP_SPEED;
                self.on_ground = false;
                jump_timer = 0.8;
            }
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Zombie { jump_timer };
    }

    /// Shared fighter AI: chase, jump over walls, open doors.
    ///
    /// Returns the updated jump timer; the caller keeps its AI variant.
    fn update_fighter(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut jump_timer: f32,
        spec: FighterSpec,
    ) -> f32 {
        let center_x = self.x + self.width / 2.0;
        if let Some((target_x, _)) = target {
            if target_x > center_x + 4.0 {
                self.direction = 1.0;
            } else if target_x < center_x - 4.0 {
                self.direction = -1.0;
            }
        }
        // Accelerate toward the walk direction, brake toward zero otherwise.
        let desired = self.direction * spec.max_speed;
        let delta = desired - self.vx;
        let max_delta = spec.accel * dt;
        self.vx += delta.clamp(-max_delta, max_delta);
        jump_timer = (jump_timer - dt).max(0.0);
        if self.move_x(self.vx * dt, world, registry) && self.on_ground {
            // A closed door is opened instead of jumped over.
            if let Some(door) = self.door_ahead(world) {
                self.door_request = Some(door);
            } else if jump_timer <= 0.0 {
                // Jump over the obstacle, lower when there is a ceiling.
                let probe_x = if self.direction > 0.0 {
                    self.x + self.width
                } else {
                    self.x - TILE
                };
                let above = rect_collision(probe_x, self.y - TILE, TILE, TILE, world, registry);
                self.vy = if above.blocked() {
                    -spec.low_jump_speed
                } else {
                    -spec.jump_speed
                };
                self.on_ground = false;
                jump_timer = 0.4;
            }
        }
        self.apply_gravity(dt, world, registry);
        jump_timer
    }

    fn update_skeleton_archer(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut jump_timer: f32,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        jump_timer = (jump_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let dx = tx - center.0;
            let dy = ty - center.1;
            dx * dx + dy * dy <= ARCHER_RANGE * ARCHER_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if aiming {
            if let Some((tx, _)) = target {
                self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
            }
            // Plant and draw the bow.
            self.vx = 0.0;
        } else {
            let desired = self.direction * SKELETON_MAX_SPEED;
            let delta = desired - self.vx;
            let max_delta = SKELETON_ACCEL * dt;
            self.vx += delta.clamp(-max_delta, max_delta);
            if self.move_x(self.vx * dt, world, registry) && self.on_ground {
                if let Some(door) = self.door_ahead(world) {
                    self.door_request = Some(door);
                } else if jump_timer <= 0.0 {
                    let probe_x = if self.direction > 0.0 {
                        self.x + self.width
                    } else {
                        self.x - TILE
                    };
                    let above =
                        rect_collision(probe_x, self.y - TILE, TILE, TILE, world, registry);
                    self.vy = if above.blocked() {
                        -SKELETON_LOW_JUMP_SPEED
                    } else {
                        -SKELETON_JUMP_SPEED
                    };
                    self.on_ground = false;
                    jump_timer = 0.4;
                }
            }
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::SkeletonArcher {
            jump_timer,
            attack_timer,
            aiming,
        };
    }

    fn update_dark_caster(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
        mut casts: u8,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center_x, ty - center_y);
            dx * dx + dy * dy <= CASTER_RANGE * CASTER_RANGE
        });
        if let Some((tx, _)) = target {
            self.direction = if tx >= center_x { 1.0 } else { -1.0 };
        }
        if casts >= CASTER_CASTS && attack_timer <= 0.0 {
            if let Some(target) = target {
                self.try_teleport(world, registry, target, CASTER_TELEPORT_MIN, true);
            }
            casts = 0;
            attack_timer = CASTER_INTERVAL;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::DarkCaster {
            attack_timer,
            casts,
            aiming,
        };
    }

    /// Necromancer AI: blink immediately, then fire five Shadow Beams before
    /// blinking again.
    fn update_necromancer(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut attack_timer, mut shots, mut teleport_timer): (f32, u8, f32),
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        teleport_timer = (teleport_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        if let Some((tx, _)) = target {
            self.direction = if tx >= center_x { 1.0 } else { -1.0 };
        }
        if teleport_timer <= 0.0 {
            // A failed search still resets the attack pattern, as in the
            // original.
            if let Some(target) = target {
                self.try_teleport(world, registry, target, DUNGEON_CASTER_TELEPORT_MIN, true);
            }
            teleport_timer = NECROMANCER_TELEPORT_INTERVAL;
            shots = NECROMANCER_SHOTS;
            attack_timer = NECROMANCER_FIRST_SHOT;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Necromancer {
            attack_timer,
            shots,
            teleport_timer,
        };
    }

    /// Diabolist AI: blink, then throw three Inferno Bolts before the next
    /// blink.
    fn update_diabolist(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut attack_timer, mut shots, mut teleport_timer): (f32, u8, f32),
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        teleport_timer = (teleport_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        if let Some((tx, _)) = target {
            self.direction = if tx >= center_x { 1.0 } else { -1.0 };
        }
        if teleport_timer <= 0.0 {
            // A failed search still resets the pattern, as in the original.
            if let Some(target) = target {
                self.try_teleport(world, registry, target, DUNGEON_CASTER_TELEPORT_MIN, true);
            }
            teleport_timer = DIABOLIST_TELEPORT_INTERVAL;
            shots = DIABOLIST_BOLTS;
            attack_timer = DIABOLIST_BOLT_INTERVAL;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Diabolist {
            attack_timer,
            shots,
            teleport_timer,
        };
    }

    /// Desert Spirit AI: blink, then throw five homing curses.
    fn update_desert_spirit(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut attack_timer, mut shots, mut teleport_timer): (f32, u8, f32),
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        teleport_timer = (teleport_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        if let Some((tx, _)) = target {
            self.direction = if tx >= center_x { 1.0 } else { -1.0 };
        }
        if teleport_timer <= 0.0 {
            if let Some(target) = target {
                // The Desert Spirit is not in the Dungeon: no wall requirement.
                self.try_teleport(world, registry, target, DUNGEON_CASTER_TELEPORT_MIN, false);
            }
            teleport_timer = DESERT_SPIRIT_TELEPORT_INTERVAL;
            shots = DESERT_SPIRIT_SHOTS;
            attack_timer = DESERT_SPIRIT_FIRST_SHOT;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::DesertSpirit {
            attack_timer,
            shots,
            teleport_timer,
        };
    }

    /// Lamia AI: fighter movement that never opens doors.
    /// Ground fighter movement that never opens doors (Lamia, Antlion
    /// Charger).
    ///
    /// Returns the updated jump timer.
    fn update_ground_fighter(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut jump_timer: f32,
        spec: FighterSpec,
    ) -> f32 {
        let center_x = self.x + self.width / 2.0;
        if let Some((target_x, _)) = target {
            if target_x > center_x + 4.0 {
                self.direction = 1.0;
            } else if target_x < center_x - 4.0 {
                self.direction = -1.0;
            }
        }
        let desired = self.direction * spec.max_speed;
        let delta = desired - self.vx;
        let max_delta = spec.accel * dt;
        self.vx += delta.clamp(-max_delta, max_delta);
        jump_timer = (jump_timer - dt).max(0.0);
        if self.move_x(self.vx * dt, world, registry) && self.on_ground && jump_timer <= 0.0 {
            // These kinds do not open doors: they jump at them.
            let probe_x = if self.direction > 0.0 {
                self.x + self.width
            } else {
                self.x - TILE
            };
            let above = rect_collision(probe_x, self.y - TILE, TILE, TILE, world, registry);
            self.vy = if above.blocked() {
                -spec.low_jump_speed
            } else {
                -spec.jump_speed
            };
            self.on_ground = false;
            jump_timer = 0.4;
        }
        self.apply_gravity(dt, world, registry);
        jump_timer
    }

    /// Hoplite AI: fighter movement, stopping to throw a javelin when a
    /// target is in range and sight.
    fn update_hoplite(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut jump_timer, mut attack_timer, mut thrown): (f32, f32, bool),
    ) {
        jump_timer = (jump_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let dx = tx - center.0;
            let dy = ty - center.1;
            dx * dx + dy * dy <= HOPLITE_RANGE * HOPLITE_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if aiming && let Some((tx, _)) = target {
            self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
        }
        if attack_timer <= 0.0 && aiming && self.on_ground {
            // Start the 100-tick throw animation.
            attack_timer = HOPLITE_ATTACK;
            thrown = false;
        }
        if attack_timer > 0.0 {
            attack_timer = (attack_timer - dt).max(0.0);
            // Brake to a stop while throwing.
            self.vx *= 0.9;
        } else {
            let desired = self.direction * HOPLITE_MAX_SPEED;
            let delta = desired - self.vx;
            let max_delta = HOPLITE_ACCEL * dt;
            self.vx += delta.clamp(-max_delta, max_delta);
            if self.move_x(self.vx * dt, world, registry) && self.on_ground {
                if let Some(door) = self.door_ahead(world) {
                    self.door_request = Some(door);
                } else if jump_timer <= 0.0 {
                    let probe_x = if self.direction > 0.0 {
                        self.x + self.width
                    } else {
                        self.x - TILE
                    };
                    let above = rect_collision(probe_x, self.y - TILE, TILE, TILE, world, registry);
                    self.vy = if above.blocked() {
                        -SKELETON_LOW_JUMP_SPEED
                    } else {
                        -SKELETON_JUMP_SPEED
                    };
                    self.on_ground = false;
                    jump_timer = 0.4;
                }
            }
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Hoplite {
            jump_timer,
            attack_timer,
            thrown,
            aiming,
        };
    }

    /// Granite Elemental AI: floats toward the target with smoothed velocity
    /// and bounces off terrain.
    fn update_granite_elemental(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut wander: f32,
    ) {
        wander = (wander - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let desired = if wander > 0.0 {
            (self.vx, self.vy)
        } else if let Some((tx, ty)) = target {
            let (dx, dy) = (tx - center.0, ty - center.1);
            let distance = (dx * dx + dy * dy).sqrt().max(1.0);
            // The original: 2 px/tick plus distance/200.
            let speed = GRANITE_BASE_SPEED + distance * 0.3;
            (dx / distance * speed, dy / distance * speed)
        } else {
            (0.0, 0.0)
        };
        let smooth = (GRANITE_SMOOTH * dt).min(1.0);
        self.vx += (desired.0 - self.vx) * smooth;
        self.vy += (desired.1 - self.vy) * smooth;
        if self.move_x(self.vx * dt, world, registry) {
            self.vx *= GRANITE_BOUNCE;
            wander = 0.5;
        }
        if self.move_y(self.vy * dt, world, registry) {
            self.vy *= GRANITE_BOUNCE;
            wander = 0.5;
        }
        // No gravity: it floats.
        self.on_ground = false;
        self.ai = Ai::GraniteElemental { wander };
    }

    /// Cursed Skull AI: drift in, orbit the target, then dash through blocks.
    fn update_cursed_skull(
        &mut self,
        dt: f32,
        world: &World,
        target: Option<(f32, f32)>,
        (mut timer, mut dashing, mut attack_timer): (f32, bool, f32),
    ) {
        timer = (timer - dt).max(0.0);
        attack_timer = (attack_timer - dt).max(0.0);
        if timer <= 0.0 {
            dashing = !dashing;
            timer = if dashing {
                SKULL_DASH_TIME
            } else {
                SKULL_ORBIT_TIME
            };
        }
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let (target_x, target_y) = target.unwrap_or(center);
        let (dx, dy) = (target_x - center.0, target_y - center.1);
        let distance = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / distance, dy / distance);
        let desired = if distance > SKULL_CHASE_RANGE {
            (ux * SKULL_DRIFT_SPEED, uy * SKULL_DRIFT_SPEED)
        } else if dashing {
            (ux * SKULL_DASH_SPEED, uy * SKULL_DASH_SPEED)
        } else {
            // Orbit sideways while easing toward the target.
            let side = if self.direction >= 0.0 { 1.0 } else { -1.0 };
            (
                -uy * side * SKULL_ORBIT_SPEED + ux * 20.0,
                ux * side * SKULL_ORBIT_SPEED + uy * 20.0,
            )
        };
        let smooth = (SKULL_SMOOTH * dt).min(1.0);
        self.vx += (desired.0 - self.vx) * smooth;
        self.vy += (desired.1 - self.vy) * smooth;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        // It passes through blocks but stays inside the world.
        let max_x = world.width() as f32 * TILE - self.width;
        let max_y = world.height() as f32 * TILE - self.height;
        self.x = self.x.clamp(0.0, max_x.max(0.0));
        self.y = self.y.clamp(0.0, max_y.max(0.0));
        if let Some((tx, _)) = target {
            self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
        }
        self.on_ground = false;
        self.ai = Ai::CursedSkull {
            timer,
            dashing,
            attack_timer,
        };
    }

    /// Ice Elemental AI: hovers toward the target and fires Frost Blasts.
    fn update_ice_elemental(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= ICE_RANGE * ICE_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if let Some((tx, _)) = target {
            self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
        }
        let desired_vx = self.direction * ICE_MAX_SPEED;
        let max_delta = ICE_ACCEL * dt;
        self.vx += (desired_vx - self.vx).clamp(-max_delta, max_delta);
        if self.move_x(self.vx * dt, world, registry) {
            self.vx *= -0.5;
        }
        // Hover a few tiles over the ground; level with the target without it.
        let hover_y = self
            .ground_below(world, registry)
            .map_or(center.1 - self.height / 2.0, |floor| {
                floor - ICE_HOVER * TILE - self.height
            });
        let hover_speed = ((hover_y - self.y) * 4.0).clamp(-ICE_MAX_SPEED, ICE_MAX_SPEED);
        self.vy += (hover_speed - self.vy).clamp(-max_delta, max_delta);
        self.move_y(self.vy * dt, world, registry);
        self.on_ground = false;
        self.ai = Ai::IceElemental {
            attack_timer,
            aiming,
        };
    }

    /// Pigron AI: flies at the target, bounces off walls, and phases through
    /// blocks after losing sight for a while.
    fn update_pigron(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut phasing, mut blocked): (bool, f32),
    ) {
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let (target_x, target_y) = target.unwrap_or(center);
        let visible = target.is_none() || line_of_sight(world, registry, center, (target_x, target_y));
        // Keep phasing until the body is fully out of the blocks: sight can
        // return while the hitbox still overlaps a wall.
        let inside_block = rect_collision(self.x, self.y, self.width, self.height, world, registry)
            .blocked();
        if visible && !inside_block {
            blocked = 0.0;
            phasing = false;
        } else {
            blocked += dt;
            if blocked >= PIGRON_PHASE_DELAY {
                phasing = true;
            }
        }
        self.no_collision = phasing;
        let (dx, dy) = (target_x - center.0, target_y - center.1);
        let distance = (dx * dx + dy * dy).sqrt().max(1.0);
        let desired = (
            dx / distance * PIGRON_SPEED,
            dy / distance * PIGRON_SPEED,
        );
        let smooth = (PIGRON_SMOOTH * dt).min(1.0);
        self.vx += (desired.0 - self.vx) * smooth;
        self.vy += (desired.1 - self.vy) * smooth;
        // Bounce off walls while solid.
        if self.move_x(self.vx * dt, world, registry) {
            self.vx = -self.vx;
        }
        if self.move_y(self.vy * dt, world, registry) {
            self.vy = -self.vy;
        }
        let max_x = world.width() as f32 * TILE - self.width;
        let max_y = world.height() as f32 * TILE - self.height;
        self.x = self.x.clamp(0.0, max_x.max(0.0));
        self.y = self.y.clamp(0.0, max_y.max(0.0));
        if let Some((tx, _)) = target {
            self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
        }
        self.ai = Ai::Pigron { phasing, blocked };
    }

    /// Paladin AI: walks like a fighter and stops to hurl hammers.
    fn update_paladin(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut jump_timer, mut attack_timer): (f32, f32),
    ) {
        jump_timer = (jump_timer - dt).max(0.0);
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= PALADIN_RANGE * PALADIN_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if aiming {
            // Stand still while throwing.
            self.vx = 0.0;
        } else {
            let desired = self.direction * PALADIN_MAX_SPEED;
            let delta = desired - self.vx;
            let max_delta = PALADIN_ACCEL * dt;
            self.vx += delta.clamp(-max_delta, max_delta);
            if self.move_x(self.vx * dt, world, registry) && self.on_ground {
                if let Some(door) = self.door_ahead(world) {
                    self.door_request = Some(door);
                } else if jump_timer <= 0.0 {
                    let probe_x = if self.direction > 0.0 {
                        self.x + self.width
                    } else {
                        self.x - TILE
                    };
                    let above = rect_collision(probe_x, self.y - TILE, TILE, TILE, world, registry);
                    self.vy = if above.blocked() {
                        -SKELETON_LOW_JUMP_SPEED
                    } else {
                        -SKELETON_JUMP_SPEED
                    };
                    self.on_ground = false;
                    jump_timer = 0.4;
                }
            }
        }
        if aiming && let Some((tx, _)) = target {
            self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Paladin {
            jump_timer,
            attack_timer,
            aiming,
        };
    }

    /// Ice Golem AI: walks like a fighter, stopping on the ground to fire.
    fn update_ice_golem(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut jump_timer, mut attack_timer): (f32, f32),
    ) {
        jump_timer = (jump_timer - dt).max(0.0);
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= ICE_GOLEM_RANGE * ICE_GOLEM_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if aiming && self.on_ground {
            self.vx = 0.0;
        } else {
            let desired = self.direction * ICE_GOLEM_MAX_SPEED;
            let delta = desired - self.vx;
            let max_delta = ICE_GOLEM_ACCEL * dt;
            self.vx += delta.clamp(-max_delta, max_delta);
            if self.move_x(self.vx * dt, world, registry) && self.on_ground {
                if let Some(door) = self.door_ahead(world) {
                    self.door_request = Some(door);
                } else if jump_timer <= 0.0 {
                    let probe_x = if self.direction > 0.0 {
                        self.x + self.width
                    } else {
                        self.x - TILE
                    };
                    let above = rect_collision(probe_x, self.y - TILE, TILE, TILE, world, registry);
                    self.vy = if above.blocked() {
                        -SKELETON_LOW_JUMP_SPEED
                    } else {
                        -SKELETON_JUMP_SPEED
                    };
                    self.on_ground = false;
                    jump_timer = 0.4;
                }
            }
        }
        if aiming && let Some((tx, _)) = target {
            self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::IceGolem {
            jump_timer,
            attack_timer,
            aiming,
        };
    }

    /// Crawdad AI: fighter movement plus a short claw attack at close range.
    fn update_crawdad(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        jump_timer: f32,
        mut claw_timer: f32,
    ) {
        claw_timer = (claw_timer - dt).max(0.0);
        let jump_timer = if claw_timer > 0.0 {
            // Stand still during the claw attack.
            self.vx = 0.0;
            self.apply_gravity(dt, world, registry);
            jump_timer
        } else {
            self.update_fighter(dt, world, registry, target, jump_timer, CRAWDAD_FIGHTER)
        };
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let adjacent = target.is_some_and(|(tx, ty)| {
            (tx - center.0).abs() <= 20.0 && (ty - center.1).abs() <= 20.0
        });
        if claw_timer <= 0.0 && adjacent && self.on_ground {
            claw_timer = CRAWDAD_CLAW_TIME;
        }
        self.contact_damage = if claw_timer > CRAWDAD_CLAW_STRETCH {
            // First five ticks: 1.5x.
            CRAWDAD_DAMAGE * 3 / 2
        } else if claw_timer > 0.0 {
            // Stretched claw: 1.875x.
            52
        } else {
            CRAWDAD_DAMAGE
        };
        self.ai = Ai::Crawdad {
            jump_timer,
            claw_timer,
        };
    }

    /// Sand Elemental AI: flies at the target, faster as it loses health.
    fn update_sand_elemental(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let health = self.life() as f32 / self.max_life().max(1) as f32;
        let speed = SAND_ELEMENTAL_SPEED + SAND_ELEMENTAL_RAGE * (1.0 - health);
        if let Some((tx, ty)) = target {
            let (dx, dy) = (tx - center.0, ty - center.1);
            let distance = (dx * dx + dy * dy).sqrt().max(1.0);
            let desired = (dx / distance * speed, dy / distance * speed);
            let smooth = (2.0 * dt).min(1.0);
            self.vx += (desired.0 - self.vx) * smooth;
            self.vy += (desired.1 - self.vy) * smooth;
            self.direction = if dx >= 0.0 { 1.0 } else { -1.0 };
        }
        if self.move_x(self.vx * dt, world, registry) {
            self.vx = -self.vx;
        }
        if self.move_y(self.vy * dt, world, registry) {
            self.vy = -self.vy;
        }
        // It flies: it is never standing on the ground.
        self.on_ground = false;
        self.ai = Ai::SandElemental { attack_timer };
    }

    /// Ragged Caster AI: blink, then fire three volleys of Lost Souls.
    fn update_ragged_caster(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut attack_timer, mut shots, mut teleport_timer): (f32, u8, f32),
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        teleport_timer = (teleport_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        if let Some((tx, _)) = target {
            self.direction = if tx >= center_x { 1.0 } else { -1.0 };
        }
        if teleport_timer <= 0.0 {
            // A failed search still resets the pattern, as in the original.
            if let Some(target) = target {
                self.try_teleport(world, registry, target, DUNGEON_CASTER_TELEPORT_MIN, true);
            }
            teleport_timer = RAGGED_TELEPORT_INTERVAL;
            shots = 0;
            attack_timer = RAGGED_FIRST_SHOT;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::RaggedCaster {
            attack_timer,
            shots,
            teleport_timer,
        };
    }

    /// Marksman AI shared by the Dungeon shooters: fighter movement,
    /// stopping to fire when a target is in `range` and in sight.
    ///
    /// Returns the updated jump timer, attack timer and aiming flag.
    fn update_marksman(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut jump_timer, mut attack_timer): (f32, f32),
        range: f32,
    ) -> (f32, f32, bool) {
        jump_timer = (jump_timer - dt).max(0.0);
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy <= range * range
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if aiming && self.on_ground {
            self.vx = 0.0;
        } else {
            let desired = self.direction * SKELETON_MAX_SPEED;
            let delta = desired - self.vx;
            let max_delta = SKELETON_ACCEL * dt;
            self.vx += delta.clamp(-max_delta, max_delta);
            if self.move_x(self.vx * dt, world, registry) && self.on_ground {
                if let Some(door) = self.door_ahead(world) {
                    self.door_request = Some(door);
                } else if jump_timer <= 0.0 {
                    let probe_x = if self.direction > 0.0 {
                        self.x + self.width
                    } else {
                        self.x - TILE
                    };
                    let above = rect_collision(probe_x, self.y - TILE, TILE, TILE, world, registry);
                    self.vy = if above.blocked() {
                        -SKELETON_LOW_JUMP_SPEED
                    } else {
                        -SKELETON_JUMP_SPEED
                    };
                    self.on_ground = false;
                    jump_timer = 0.4;
                }
            }
        }
        if aiming && let Some((tx, _)) = target {
            self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
        }
        self.apply_gravity(dt, world, registry);
        (jump_timer, attack_timer, aiming)
    }

    /// Salamander AI: fighter movement plus a periodic poison spit.
    fn update_salamander(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut jump_timer, mut attack_timer, mut fired): (f32, f32, bool),
    ) {
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|(tx, ty)| {
            let (dx, dy) = (tx - center.0, ty - center.1);
            dx * dx + dy * dy < SALAMANDER_RANGE * SALAMANDER_RANGE
                && line_of_sight(world, registry, center, (tx, ty))
        });
        if attack_timer > 0.0 {
            // Brake and face the target while spitting.
            attack_timer = (attack_timer - dt).max(0.0);
            self.vx *= 0.9;
            if let Some((tx, _)) = target {
                self.direction = if tx >= center.0 { 1.0 } else { -1.0 };
            }
            self.apply_gravity(dt, world, registry);
        } else {
            jump_timer = self.update_ground_fighter(
                dt,
                world,
                registry,
                target,
                jump_timer,
                SALAMANDER_FIGHTER,
            );
            if aiming && self.on_ground {
                attack_timer = SALAMANDER_CYCLE;
                fired = false;
            }
        }
        self.ai = Ai::Salamander {
            jump_timer,
            attack_timer,
            fired,
        };
    }

    /// Derpling AI: hop toward the target with mid-air steering.
    fn update_derpling(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut jump_timer: f32,
    ) {
        jump_timer = (jump_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        if let Some((target_x, _)) = target {
            if target_x > center_x + 4.0 {
                self.direction = 1.0;
            } else if target_x < center_x - 4.0 {
                self.direction = -1.0;
            }
        }
        // Air control toward the target.
        let desired = self.direction * 120.0;
        let max_delta = 252.0 * dt;
        self.vx += (desired - self.vx).clamp(-max_delta, max_delta);
        if self.on_ground && jump_timer <= 0.0 {
            // A high leap aimed at the target.
            self.vy = -520.0;
            self.on_ground = false;
            jump_timer = 0.8;
        }
        self.move_x(self.vx * dt, world, registry);
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Derpling { jump_timer };
    }

    /// Rune Wizard AI: blink, then fire six Rune Blasts.
    fn update_rune_wizard(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut attack_timer, mut shots, mut teleport_timer): (f32, u8, f32),
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        teleport_timer = (teleport_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        if let Some((tx, _)) = target {
            self.direction = if tx >= center_x { 1.0 } else { -1.0 };
        }
        if teleport_timer <= 0.0 {
            // A failed search still resets the pattern, as in the original.
            if let Some(target) = target {
                // The Rune Wizard lives in the Caverns, not the Dungeon.
                self.try_teleport(world, registry, target, DUNGEON_CASTER_TELEPORT_MIN, false);
            }
            teleport_timer = RUNE_TELEPORT_INTERVAL;
            shots = RUNE_SHOTS;
            attack_timer = RUNE_WINDUP;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::RuneWizard {
            attack_timer,
            shots,
            teleport_timer,
        };
    }

    /// Tim AI: blink, then fire three Chaos Balls.
    fn update_tim(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (mut attack_timer, mut shots, mut teleport_timer): (f32, u8, f32),
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        teleport_timer = (teleport_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        if let Some((tx, _)) = target {
            self.direction = if tx >= center_x { 1.0 } else { -1.0 };
        }
        if teleport_timer <= 0.0 {
            // A failed search still resets the pattern, as in the original.
            if let Some(target) = target {
                self.try_teleport(world, registry, target, DUNGEON_CASTER_TELEPORT_MIN, false);
            }
            teleport_timer = TIM_TELEPORT_INTERVAL;
            shots = TIM_SHOTS;
            attack_timer = TIM_WINDUP;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Tim {
            attack_timer,
            shots,
            teleport_timer,
        };
    }

    /// Blinks to a pseudo-random valid spot in the original's 41x41 tile
    /// square around `target`.
    ///
    /// A spot is valid when it is at least four tiles away, has a 3x4 free
    /// area over a solid support without lava, and lies inside the Dungeon.
    fn try_teleport(
        &mut self,
        world: &World,
        registry: &TileRegistry,
        target: (f32, f32),
        min_tiles: f32,
        require_dungeon_wall: bool,
    ) -> bool {
        let side = CASTER_TELEPORT_HALF * 2 + 1;
        let count = (side * side) as usize;
        // Deterministic pseudo-random visit order: shuffle the candidate
        // indices with a seed taken from this NPC's state.
        let mut order: Vec<usize> = (0..count).collect();
        let mut rng = SplitMix64::new(
            u64::from(self.id)
                ^ (u64::from(self.x.to_bits()) << 16)
                ^ u64::from(self.y.to_bits()),
        );
        for i in (1..count).rev() {
            let j = (rng.next_u64() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        let center = (
            (target.0 / TILE).floor() as i32,
            (target.1 / TILE).floor() as i32,
        );
        for index in order {
            let index = index as i32;
            let tx = center.0 - CASTER_TELEPORT_HALF + index % side;
            let ty = center.1 - CASTER_TELEPORT_HALF + index / side;
            if self.teleport_spot(world, registry, target, (tx, ty), min_tiles, require_dungeon_wall) {
                return true;
            }
        }
        false
    }

    /// Moves to the 3x4 area at `(tx, ty)` when it is a valid teleport spot.
    fn teleport_spot(
        &mut self,
        world: &World,
        registry: &TileRegistry,
        target: (f32, f32),
        (tx, ty): (i32, i32),
        min_tiles: f32,
        require_dungeon_wall: bool,
    ) -> bool {
        let spot_x = (tx as f32 + CASTER_FREE_WIDTH as f32 / 2.0) * TILE;
        let spot_y = (ty as f32 + CASTER_FREE_HEIGHT as f32 / 2.0) * TILE;
        let (dx, dy) = (spot_x - target.0, spot_y - target.1);
        if dx * dx + dy * dy < (min_tiles * TILE).powi(2) {
            return false;
        }
        // Rows 0..4 are the free area, row 4 is the support.
        for row in 0..=CASTER_FREE_HEIGHT {
            for column in 0..CASTER_FREE_WIDTH {
                let (x, y) = (tx + column, ty + row);
                if x < 0 || y < 0 {
                    return false;
                }
                let Some(tile) = world.tile(x as usize, y as usize) else {
                    return false;
                };
                let kind = collision_kind(tile, registry);
                if row == CASTER_FREE_HEIGHT {
                    if kind == CollisionKind::None {
                        return false;
                    }
                } else if kind != CollisionKind::None {
                    return false;
                } else if row == CASTER_FREE_HEIGHT - 1
                    && tile.liquid > 0
                    && tile.liquid_kind == LiquidKind::Lava
                {
                    // No lava directly above the support.
                    return false;
                } else if require_dungeon_wall && !DUNGEON_WALLS.contains(&tile.wall) {
                    return false;
                }
            }
        }
        self.x = (tx as f32 + CASTER_FREE_WIDTH as f32 / 2.0) * TILE - self.width / 2.0;
        self.y = (ty as f32 + CASTER_FREE_HEIGHT as f32) * TILE - self.height;
        self.vx = 0.0;
        self.vy = 0.0;
        true
    }

    fn update_wraith(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        // signum(0.0) is 1.0, so compare explicitly.
        let direction = if target_x > center_x {
            1.0
        } else if target_x < center_x {
            -1.0
        } else {
            0.0
        };
        if direction != 0.0 {
            self.direction = direction;
        }
        let max_delta = WRAITH_ACCEL * dt;
        self.vx += (direction * WRAITH_MAX_SPEED - self.vx).clamp(-max_delta, max_delta);
        // Hover two tiles over the ground; without ground, level with the target.
        let hover_y = self
            .ground_below(world, registry)
            .map_or(target_y - self.height / 2.0, |floor| {
                floor - WRAITH_HOVER * TILE - self.height
            });
        let desired_vy = ((hover_y - self.y) * 4.0).clamp(-WRAITH_MAX_SPEED, WRAITH_MAX_SPEED);
        self.vy += (desired_vy - self.vy).clamp(-max_delta, max_delta);
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        // Ghosts stay inside the world, where tile queries are defined.
        let max_x = world.width() as f32 * TILE - self.width;
        let max_y = world.height() as f32 * TILE - self.height;
        self.x = self.x.clamp(0.0, max_x.max(0.0));
        self.y = self.y.clamp(0.0, max_y.max(0.0));
        self.on_ground = false;
    }

    fn update_antlion(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let mut aiming = false;
        if let Some((target_x, target_y)) = target {
            self.direction = if target_x >= center.0 { 1.0 } else { -1.0 };
            // The head tilts toward a target above, clamped to ±0.8 rad;
            // otherwise its rotation is left frozen.
            if target_y < center.1 {
                let raw = (target_y - center.1).atan2(target_x - center.0)
                    + std::f32::consts::FRAC_PI_2;
                self.rotation = raw.clamp(-0.8, 0.8);
                // Sand only flies up, within range and line of sight.
                aiming = raw > -1.2
                    && raw < 1.2
                    && (target_x - center.0).abs() <= ANTLION_RANGE
                    && line_of_sight(world, registry, center, (target_x, target_y));
            }
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Antlion {
            attack_timer,
            aiming,
        };
    }

    /// Spider AI: climbs while a background wall covers it, walks otherwise.
    fn update_climber(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        jump_timer: f32,
        spec: FighterSpec,
    ) -> f32 {
        self.climbing = self.on_wall(world);
        if !self.climbing {
            return self.update_fighter(dt, world, registry, target, jump_timer, spec);
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        self.vx = ((target_x - center_x) * 2.0).clamp(-CLIMB_SPEED, CLIMB_SPEED);
        self.vy = ((target_y - center_y) * 2.0).clamp(-CLIMB_SPEED, CLIMB_SPEED);
        if self.vx != 0.0 {
            self.direction = self.vx.signum();
        }
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.on_ground = false;
        jump_timer
    }

    /// Whether a background wall covers the NPC's center.
    fn on_wall(&self, world: &World) -> bool {
        let x = ((self.x + self.width / 2.0) / TILE).max(0.0) as usize;
        let y = ((self.y + self.height / 2.0) / TILE).max(0.0) as usize;
        world.tile(x, y).is_some_and(|tile| tile.wall != 0)
    }

    /// Clown AI: fighter movement plus a bomb throw every second.
    ///
    /// Returns the updated jump and attack timers.
    fn update_clown(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        jump_timer: f32,
        mut attack_timer: f32,
    ) -> (f32, f32) {
        attack_timer = (attack_timer - dt).max(0.0);
        let jump = self.update_fighter(dt, world, registry, target, jump_timer, CLOWN_FIGHTER);
        (jump, attack_timer)
    }

    /// Critter AI: hops around, fleeing when a player is close.
    fn update_critter(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut timer: f32,
    ) {
        timer += dt;
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let flee_range = 8.0 * TILE;
        let fleeing = target.is_some_and(|(target_x, target_y)| {
            let (dx, dy) = (target_x - center.0, target_y - center.1);
            dx * dx + dy * dy < flee_range * flee_range
        });
        if fleeing && let Some((target_x, _)) = target {
            self.direction = if center.0 >= target_x { 1.0 } else { -1.0 };
        } else if self.on_ground && (timer * 1.3).fract() < dt {
            self.direction = if (timer * 3.0).sin() > 0.0 { 1.0 } else { -1.0 };
        }
        if self.on_ground {
            self.vy = -180.0;
            self.vx = self.direction * if fleeing { 90.0 } else { 40.0 };
            self.on_ground = false;
        }
        self.move_x(self.vx * dt, world, registry);
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Critter { timer };
    }

    /// Plant AI: reach for the target, capped by the anchor's phase reach.
    fn update_plant(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        anchor: (f32, f32),
        mut timer: f32,
    ) {
        let (anchor_x, anchor_y) = anchor;
        // A plant dies when its anchor tile is gone.
        let (ax, ay) = ((anchor_x / TILE).max(0.0) as usize, (anchor_y / TILE).max(0.0) as usize);
        if world.tile(ax, ay).is_none_or(|tile| !tile.is_active()) {
            self.active = false;
            return;
        }
        timer += dt;
        if timer >= PLANT_CYCLE {
            timer -= PLANT_CYCLE;
        }
        let limit = if NpcType::from_id(self.id) == Some(NpcType::AngryTrapper) {
            if timer > PLANT_NORMAL_SECONDS {
                ANGRY_TRAPPER_EXTENDED_RANGE
            } else {
                ANGRY_TRAPPER_RANGE
            }
        } else if timer > PLANT_NORMAL_SECONDS {
            PLANT_EXTENDED_RANGE
        } else {
            PLANT_RANGE
        };
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let (target_x, target_y) = target.unwrap_or(center);
        // The original aims at the player center minus half the NPC size.
        let aim = (target_x - self.width / 2.0, target_y - self.height / 2.0);
        let (ax, ay) = (aim.0 - anchor_x, aim.1 - anchor_y);
        let length = (ax * ax + ay * ay).sqrt();
        let aim = if length > limit {
            (
                anchor_x + ax / length * limit,
                anchor_y + ay / length * limit,
            )
        } else {
            aim
        };
        let accelerate = |velocity: &mut f32, delta: f32| {
            let direction = delta.signum();
            // Moving away from the target doubles the pull back.
            let acceleration = if *velocity * direction < 0.0 {
                PLANT_ACCEL + PLANT_EXTRA_ACCEL
            } else {
                PLANT_ACCEL
            };
            *velocity += direction * acceleration * dt;
            *velocity = velocity.clamp(-PLANT_MAX_SPEED, PLANT_MAX_SPEED);
        };
        accelerate(&mut self.vx, aim.0 - center.0);
        accelerate(&mut self.vy, aim.1 - center.1);
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Plant {
            anchor_x,
            anchor_y,
            timer,
        };
    }

    fn update_corruptor(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = target.is_some_and(|aim| line_of_sight(world, registry, center, aim));
        self.update_flying(dt, world, registry, target);
        self.ai = Ai::Corruptor {
            attack_timer,
            aiming,
        };
    }

    /// Fish AI: swims toward the target in water, flops with gravity on land.
    fn update_swimmer(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut timer: f32,
    ) {
        timer += dt;
        if self.in_water(world) {
            let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
            let (target_x, target_y) = target.unwrap_or(center);
            let dx = target_x - center.0;
            let dy = target_y - center.1;
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            // A slight zigzag from the tail beat.
            let zigzag = (timer * 6.0).sin() * 20.0;
            let speed = if self.id == NpcType::Shark.id() {
                SHARK_SWIM_SPEED
            } else {
                SWIM_SPEED
            };
            self.vx = dx / length * speed;
            self.vy = dy / length * speed * 0.5 + zigzag;
            if self.vx != 0.0 {
                self.direction = self.vx.signum();
            }
            self.move_x(self.vx * dt, world, registry);
            self.move_y(self.vy * dt, world, registry);
            self.on_ground = false;
        } else {
            // Out of water it flops on the floor.
            if self.on_ground {
                self.vy = -180.0;
                self.vx = self.direction * 40.0;
            }
            self.apply_gravity(dt, world, registry);
            self.move_x(self.vx * dt, world, registry);
        }
        self.ai = Ai::Swimmer { timer };
    }

    /// Whether the NPC's center is covered by water.
    fn in_water(&self, world: &World) -> bool {
        let x = ((self.x + self.width / 2.0) / TILE).max(0.0) as usize;
        let y = ((self.y + self.height / 2.0) / TILE).max(0.0) as usize;
        world
            .tile(x, y)
            .is_some_and(|tile| tile.liquid > 0 && tile.liquid_kind == LiquidKind::Water)
    }

    /// Fire Imp AI: teleports near the target, then volleys three spheres.
    fn update_caster(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        state: (f32, u8, f32),
    ) {
        let (mut teleport, mut shots, mut windup) = state;
        teleport -= dt;
        if teleport <= 0.0 {
            if let Some(target) = target {
                self.try_imp_teleport(world, registry, target);
            }
            teleport = IMP_TELEPORT;
            shots = 3;
            windup = IMP_FIRST_WINDUP;
        }
        if shots > 0 {
            windup -= dt;
        }
        // It does not chase on foot; friction slows any push.
        self.vx *= 0.93;
        self.move_x(self.vx * dt, world, registry);
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Caster {
            teleport,
            shots,
            windup,
        };
    }

    /// Blinks to a spot near `target` on solid ground, if one fits.
    fn try_imp_teleport(
        &mut self,
        world: &World,
        registry: &TileRegistry,
        target: (f32, f32),
    ) -> bool {
        let center_x = self.x + self.width / 2.0;
        let side = if center_x < target.0 { -1.0 } else { 1.0 };
        let max_x = world.width() as f32 * TILE - self.width;
        let max_y = world.height() as f32 * TILE - self.height;
        let x = (target.0 + side * 10.0 * TILE - self.width / 2.0).clamp(0.0, max_x.max(0.0));
        let y = (target.1 - 4.0 * TILE).clamp(0.0, max_y.max(0.0));
        if rect_collision(x, y, self.width, self.height, world, registry).blocked() {
            return false;
        }
        let grounded = (0..6).any(|row| {
            rect_collision(
                x,
                y + self.height + row as f32 * TILE,
                self.width,
                4.0,
                world,
                registry,
            )
            .blocked()
        });
        if !grounded {
            return false;
        }
        self.x = x;
        self.y = y;
        self.vx = 0.0;
        self.vy = 0.0;
        true
    }

    /// Jellyfish AI: bursts toward the target in water, falls on land.
    fn update_jellyfish(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        drift: f32,
        vertical: f32,
    ) {
        if self.in_water(world) {
            let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
            let speed = (self.vx * self.vx + self.vy * self.vy).sqrt();
            if let Some((target_x, target_y)) = target {
                if speed < JELLYFISH_THRESHOLD {
                    let dx = target_x - center.0;
                    let dy = target_y - center.1;
                    let length = (dx * dx + dy * dy).sqrt().max(1.0);
                    let burst = if self.id == NpcType::GreenJellyfish.id() {
                        GREEN_JELLYFISH_BURST
                    } else {
                        JELLYFISH_BURST
                    };
                    self.vx = dx / length * burst;
                    self.vy = dy / length * burst;
                }
            } else {
                self.vx = drift;
                self.vy = vertical;
            }
            let damping = 0.98f32.powf(dt * 60.0);
            self.vx *= damping;
            self.vy *= damping;
            self.move_x(self.vx * dt, world, registry);
            self.move_y(self.vy * dt, world, registry);
            self.on_ground = false;
        } else {
            self.apply_gravity(dt, world, registry);
            self.vx *= 0.95;
            self.move_x(self.vx * dt, world, registry);
        }
        self.ai = Ai::Jellyfish { drift, vertical };
    }

    /// Medusa AI: walk, wind up, then gaze to petrify.
    fn update_medusa(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        state: (MedusaPhase, f32, f32),
    ) {
        let (mut phase, mut timer, mut cooldown) = state;
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let low = self.life * 3 < self.max_life;
        cooldown = (cooldown - dt).max(0.0);
        let mut gaze = false;
        if phase == MedusaPhase::Idle {
            if let Some((target_x, target_y)) = target
                && self.on_ground
                && cooldown <= 0.0
            {
                let dx = target_x - center.0;
                let distance = ((target_x - center.0).powi(2) + (target_y - center.1).powi(2))
                    .sqrt();
                let facing_target = (dx > 0.0) == (self.direction > 0.0);
                if distance < MEDUSA_START
                    && facing_target
                    && line_of_sight(world, registry, center, (target_x, target_y))
                {
                    phase = MedusaPhase::Windup;
                    timer = MEDUSA_WINDUP;
                }
            }
            if phase == MedusaPhase::Idle {
                // She speeds up as her health drops.
                let missing = 1.0 - self.life as f32 / self.max_life.max(1) as f32;
                let spec = FighterSpec {
                    max_speed: 90.0 + missing * 120.0,
                    accel: 252.0,
                    jump_speed: SKELETON_JUMP_SPEED,
                    low_jump_speed: SKELETON_LOW_JUMP_SPEED,
                };
                let _ = self.update_fighter(dt, world, registry, target, 0.0, spec);
                self.ai = Ai::Medusa {
                    phase,
                    timer,
                    cooldown,
                    gaze,
                };
                return;
            }
        }
        // Windup and gaze: she brakes to a stop.
        self.vx *= 0.9;
        timer -= dt;
        if phase == MedusaPhase::Windup && timer <= 0.0 {
            phase = MedusaPhase::Gaze;
            timer = if low { MEDUSA_GAZE_LOW } else { MEDUSA_GAZE };
        } else if phase == MedusaPhase::Gaze {
            if let Some((target_x, target_y)) = target {
                let dx = target_x - center.0;
                let dy = target_y - center.1;
                let distance = (dx * dx + dy * dy).sqrt();
                // Within ±45° of horizontal, or very close.
                let angle = dy.atan2(dx.abs());
                let in_cone =
                    distance < MEDUSA_REACH && (angle.abs() <= std::f32::consts::FRAC_PI_4 || distance < 30.0);
                if in_cone && line_of_sight(world, registry, center, (target_x, target_y)) {
                    gaze = true;
                }
            }
            if timer <= 0.0 {
                phase = MedusaPhase::Idle;
                cooldown = MEDUSA_COOLDOWN;
            }
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Medusa {
            phase,
            timer,
            cooldown,
            gaze,
        };
    }

    /// Consumes a connected gaze, returning how long the player is petrified.
    #[must_use]
    pub fn take_gaze(&mut self) -> Option<f32> {
        let low = self.life * 3 < self.max_life;
        let Ai::Medusa { phase, timer, gaze, .. } = &mut self.ai else {
            return None;
        };
        if *phase != MedusaPhase::Gaze || !std::mem::take(gaze) {
            return None;
        }
        let base = if low { 90.0 } else { 60.0 };
        Some((base + timer.max(0.0) * 60.0) / 60.0)
    }

    /// Mimic AI: a chest disguise that hops once revealed.
    fn update_mimic(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut phase: MimicPhase,
    ) {
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        if !phase.revealed {
            let near = target.is_some_and(|(target_x, target_y)| {
                (target_x - center.0).abs() <= self.width / 2.0 + 100.0
                    && (target_y - center.1).abs() <= self.height / 2.0 + 100.0
            });
            // A nearby player, damage or any movement reveals the chest.
            if near
                || self.life < self.max_life
                || self.vx.abs() > 0.001
                || self.vy.abs() > 0.001
            {
                phase.revealed = true;
            }
        }
        if let Some((target_x, _)) = target {
            self.direction = if target_x >= center.0 { 1.0 } else { -1.0 };
        }
        if phase.revealed {
            if self.on_ground {
                phase.timer += dt;
                let threshold = if phase.jumps == 0 {
                    12.0 / 60.0
                } else {
                    20.0 / 60.0
                };
                if phase.timer >= threshold {
                    phase.timer = 0.0;
                    if phase.jumps == 0 {
                        self.vy = -MIMIC_JUMP;
                        self.vx = self.direction * 210.0;
                    } else {
                        self.vy = -MIMIC_BIG_JUMP;
                        self.vx = self.direction * 150.0;
                    }
                    phase.jumps = (phase.jumps + 1) % 2;
                    self.on_ground = false;
                } else {
                    self.vx *= 0.9;
                }
            } else {
                // Steer toward the target while airborne.
                let direction = if target.is_some_and(|(target_x, _)| target_x < center.0) {
                    -1.0
                } else {
                    1.0
                };
                self.vx += direction * 360.0 * dt;
                if self.vx.abs() < 60.0 {
                    self.vx = direction * 60.0;
                }
            }
        }
        self.move_x(self.vx * dt, world, registry);
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Mimic {
            revealed: phase.revealed,
            jumps: phase.jumps,
            timer: phase.timer,
        };
    }

    /// Tortoise AI: crawl, aim, leap, recover.
    fn update_tortoise(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut phase: TortoisePhase,
    ) {
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        match phase.state {
            TortoiseState::Walk => {
                phase.cooldown = (phase.cooldown - dt).max(0.0);
                if let Some((target_x, _)) = target {
                    self.direction = if target_x >= center.0 { 1.0 } else { -1.0 };
                }
                let max_delta = TORTOISE_ACCEL * dt;
                self.vx += (self.direction * TORTOISE_WALK - self.vx).clamp(-max_delta, max_delta);
                self.move_x(self.vx * dt, world, registry);
                self.apply_gravity(dt, world, registry);
                if phase.cooldown <= 0.0
                    && let Some((target_x, target_y)) = target
                {
                    let dx = target_x - center.0;
                    let dy = target_y - center.1;
                    let length = (dx * dx + dy * dy).sqrt().max(1.0);
                    phase.charge = (dx / length, dy / length);
                    let sight = line_of_sight(world, registry, center, (target_x, target_y));
                    phase.cooldown = tortoise_cooldown(length, sight);
                    phase.state = TortoiseState::Retract;
                    phase.timer = TORTOISE_RETRACT;
                }
            }
            TortoiseState::Retract => {
                self.vx = 0.0;
                self.apply_gravity(dt, world, registry);
                phase.timer -= dt;
                if phase.timer <= 0.0 {
                    phase.state = TortoiseState::Charge;
                    phase.timer = TORTOISE_CHARGE_TIME;
                }
            }
            TortoiseState::Charge => {
                self.vx = phase.charge.0 * TORTOISE_CHARGE_SPEED;
                self.vy = phase.charge.1 * TORTOISE_CHARGE_SPEED;
                self.move_x(self.vx * dt, world, registry);
                self.move_y(self.vy * dt, world, registry);
                phase.timer -= dt;
                if phase.timer <= 0.0 {
                    phase.state = TortoiseState::Recover;
                    phase.timer = TORTOISE_RECOVER;
                }
            }
            TortoiseState::Recover => {
                self.vx *= 0.9;
                self.apply_gravity(dt, world, registry);
                phase.timer -= dt;
                if phase.timer <= 0.0 {
                    phase.state = TortoiseState::Walk;
                }
            }
        }
        self.ai = Ai::Tortoise(phase);
    }

    /// Giant Shelly AI: the tortoise cycle with Shell timings; defense and
    /// contact damage double while rolling.
    fn update_giant_shelly(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut phase: TortoisePhase,
    ) {
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let rolling = matches!(phase.state, TortoiseState::Charge);
        self.defense = if rolling {
            SHELLY_ROLL_DEFENSE
        } else {
            SHELLY_DEFENSE
        };
        self.contact_damage = if rolling {
            SHELLY_ROLL_DAMAGE
        } else {
            SHELLY_DAMAGE
        };
        match phase.state {
            TortoiseState::Walk => {
                phase.cooldown = (phase.cooldown - dt).max(0.0);
                if let Some((target_x, _)) = target {
                    self.direction = if target_x >= center.0 { 1.0 } else { -1.0 };
                }
                let max_delta = SHELLY_ACCEL * dt;
                self.vx += (self.direction * SHELLY_WALK - self.vx).clamp(-max_delta, max_delta);
                self.move_x(self.vx * dt, world, registry);
                self.apply_gravity(dt, world, registry);
                if phase.cooldown <= 0.0
                    && let Some((target_x, target_y)) = target
                {
                    let dx = target_x - center.0;
                    let dy = target_y - center.1;
                    let length = (dx * dx + dy * dy).sqrt().max(1.0);
                    phase.charge = (dx / length, dy / length);
                    let sight = line_of_sight(world, registry, center, (target_x, target_y));
                    phase.cooldown = shelly_cooldown(length, sight);
                    phase.state = TortoiseState::Retract;
                    phase.timer = SHELLY_RETRACT;
                }
            }
            TortoiseState::Retract => {
                self.vx = 0.0;
                self.apply_gravity(dt, world, registry);
                phase.timer -= dt;
                if phase.timer <= 0.0 {
                    phase.state = TortoiseState::Charge;
                    phase.timer = SHELLY_CHARGE_TIME;
                }
            }
            TortoiseState::Charge => {
                self.vx = phase.charge.0 * SHELLY_CHARGE_SPEED;
                self.vy = phase.charge.1 * SHELLY_CHARGE_SPEED;
                self.move_x(self.vx * dt, world, registry);
                self.move_y(self.vy * dt, world, registry);
                phase.timer -= dt;
                if phase.timer <= 0.0 {
                    phase.state = TortoiseState::Recover;
                    phase.timer = SHELLY_RECOVER;
                }
            }
            TortoiseState::Recover => {
                self.vx *= 0.9;
                self.apply_gravity(dt, world, registry);
                phase.timer -= dt;
                if phase.timer <= 0.0 {
                    phase.state = TortoiseState::Walk;
                }
            }
        }
        self.ai = Ai::GiantShelly { phase };
    }

    /// Lost Girl AI: stands still until revealed.
    fn update_lost_girl(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let revealed = target.is_some_and(|(target_x, target_y)| {
            let (dx, dy) = (target_x - center.0, target_y - center.1);
            dx * dx + dy * dy < LOST_GIRL_RANGE * LOST_GIRL_RANGE
                && line_of_sight(world, registry, center, (target_x, target_y))
        });
        self.apply_gravity(dt, world, registry);
        // Damage, a nearby player or any movement reveals the Nymph.
        if revealed || self.life < self.max_life || self.vx.abs() > 0.001 || self.vy.abs() > 0.001 {
            self.transform(NpcType::Nymph);
        }
    }

    /// Top edge in pixels of the first solid tile below the NPC.
    fn ground_below(&self, world: &World, registry: &TileRegistry) -> Option<f32> {
        let center_x = self.x + self.width / 2.0;
        let first = ((self.y + self.height) / TILE).floor().max(0.0) as usize;
        for row in first..first + 20 {
            let top = row as f32 * TILE;
            if rect_collision(center_x, top, 2.0, TILE, world, registry).blocked() {
                return Some(top);
            }
        }
        None
    }

    /// Top-left tile of a closed door blocking the walk direction, plus the
    /// side the panel should swing to (`true` opens it to the left, away
    /// from an NPC standing on the left).
    ///
    /// Scans the column just ahead of the leading edge over the body's
    /// rows, then walks up to the top of the 1x3 door run.
    fn door_ahead(&self, world: &World) -> Option<(usize, usize, bool)> {
        let front = if self.direction > 0.0 {
            self.x + self.width + 1.0
        } else {
            self.x - 1.0
        };
        let column = (front / TILE).floor().max(0.0) as usize;
        let first = (self.y / TILE).floor().max(0.0) as usize;
        let last = ((self.y + self.height - 1.0) / TILE).floor().max(0.0) as usize;
        let door_at = |row: usize| {
            world
                .tile(column, row)
                .is_some_and(|tile| tile.is_active() && tile.block == DOOR_CLOSED)
        };
        let mut top = (first..=last).find(|row| door_at(*row))?;
        while top > 0 && door_at(top - 1) {
            top -= 1;
        }
        let side = self.x + self.width / 2.0 < (column as f32 + 0.5) * TILE;
        Some((column, top, side))
    }

    /// Takes the pending door-open request: the door's top-left tile and
    /// the side its panel should swing to.
    pub fn take_door_request(&mut self) -> Option<(usize, usize, bool)> {
        self.door_request.take()
    }

    fn update_walker(&mut self, dt: f32, world: &World, registry: &TileRegistry) {
        self.vx = self.direction * WALK_SPEED;
        if self.move_x(self.vx * dt, world, registry) {
            self.direction = -self.direction;
        }
        self.apply_gravity(dt, world, registry);
    }

    /// Spiked Slime AI: slime movement plus spike shots.
    fn update_spiked_slime(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        (jump_timer, mut attack_timer): (f32, f32),
    ) {
        self.update_slime(dt, world, registry, target, jump_timer);
        let Ai::Slime { jump_timer } = self.ai else {
            return;
        };
        attack_timer = (attack_timer - dt).max(0.0);
        let center = (self.x + self.width / 2.0, self.y + self.height / 2.0);
        let aiming = self.on_ground
            && target.is_some_and(|(tx, ty)| {
                let (dx, dy) = (tx - center.0, ty - center.1);
                dx * dx + dy * dy < SPIKE_RANGE * SPIKE_RANGE
                    && line_of_sight(world, registry, center, (tx, ty))
            });
        self.ai = Ai::SpikedSlime {
            jump_timer,
            attack_timer,
            aiming,
        };
    }

    fn update_slime(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut jump_timer: f32,
    ) {
        jump_timer = (jump_timer - dt).max(0.0);
        if self.on_ground {
            if jump_timer <= 0.0 {
                if let Some((target_x, _)) = target {
                    if target_x > self.x {
                        self.direction = 1.0;
                    } else if target_x < self.x {
                        self.direction = -1.0;
                    }
                }
                self.vy = -SLIME_JUMP_SPEED;
                self.vx = self.direction * SLIME_HOP_SPEED;
                self.on_ground = false;
                jump_timer = SLIME_HOP_INTERVAL;
            } else {
                self.vx *= 0.85;
            }
        }
        if self.move_x(self.vx * dt, world, registry) {
            self.vx = -self.vx * 0.5;
            self.direction = -self.direction;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Slime { jump_timer };
    }

    fn update_king_slime(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::KingSlime {
            mut phase,
            mut timer,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        timer -= dt;
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        let dx = target_x - center_x;
        if dx.abs() > 600.0 && timer <= 0.0 {
            self.x = (target_x - self.width / 2.0 - 180.0).max(0.0);
            self.y = (target_y - self.height - 80.0).max(0.0);
            self.vx = 0.0;
            self.vy = 0.0;
            timer = if phase >= 2 { 1.0 } else { 2.0 };
        }
        if self.on_ground && timer <= 0.0 {
            self.vy = if phase >= 2 { -480.0 } else { -400.0 };
            let direction = if dx >= 0.0 { 1.0 } else { -1.0 };
            self.vx = direction * if phase >= 2 { 200.0 } else { 130.0 };
            timer = if phase >= 2 { 0.9 } else { 1.5 };
        }
        if self.move_x(self.vx * dt, world, registry) {
            self.vx = 0.0;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::KingSlime { phase, timer };
    }

    fn update_queen_bee(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::QueenBee {
            mut phase,
            mut timer,
            mut charging,
            mut charge_x,
            mut charge_y,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.8 } else { 1.4 };
            } else {
                charging = true;
                timer = 0.7;
                let dx = target_x - center_x;
                let dy = target_y - center_y;
                let length = (dx * dx + dy * dy).sqrt().max(1.0);
                charge_x = dx / length;
                charge_y = dy / length;
            }
        }
        let speed = if charging {
            if phase >= 2 {
                BOSS_CHARGE_SPEED * 1.5
            } else {
                BOSS_CHARGE_SPEED * 1.1
            }
        } else if phase >= 2 {
            BOSS_HOVER_SPEED * 1.5
        } else {
            BOSS_HOVER_SPEED
        };
        if charging {
            self.vx = charge_x * speed;
            self.vy = charge_y * speed;
        } else {
            let goal_x = target_x;
            let goal_y = target_y - BOSS_HOVER_HEIGHT;
            let dx = goal_x - center_x;
            let dy = goal_y - center_y;
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            self.vx = dx / length * speed;
            self.vy = dy / length * speed;
        }
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::QueenBee {
            phase,
            timer,
            charging,
            charge_x,
            charge_y,
        };
    }

    fn update_skeletron(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Skeletron {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.9 } else { 1.6 };
            } else {
                charging = true;
                timer = if phase >= 2 { 0.8 } else { 1.1 };
            }
        }
        let speed = if charging {
            if phase >= 2 {
                BOSS_CHARGE_SPEED * 1.4
            } else {
                BOSS_CHARGE_SPEED
            }
        } else if phase >= 2 {
            BOSS_HOVER_SPEED * 1.3
        } else {
            BOSS_HOVER_SPEED
        };
        let (goal_x, goal_y) = if charging {
            (target_x, target_y)
        } else {
            // Orbit above the target while winding up.
            let angle = timer * 1.5;
            (
                target_x + angle.cos() * 60.0,
                target_y - BOSS_HOVER_HEIGHT + angle.sin() * 30.0,
            )
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Skeletron {
            phase,
            timer,
            charging,
        };
    }

    fn update_skeletron_prime(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::SkeletronPrime {
            mut phase,
            mut timer,
            mut spinning,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if phase >= 2 {
                spinning = !spinning;
                timer = if spinning { 1.2 } else { 0.8 };
            } else {
                spinning = false;
                timer = 1.4;
            }
        }
        let windup = if phase >= 2 { 0.4 } else { 0.7 };
        let (goal_x, goal_y, speed) = if spinning {
            // Phase two: orbit the target at high speed.
            let angle = timer * 6.0;
            (
                target_x + angle.cos() * 90.0,
                target_y - 60.0 + angle.sin() * 90.0,
                BOSS_CHARGE_SPEED * 1.1,
            )
        } else if timer > windup {
            // Wind up above the target.
            let angle = timer * 1.5;
            (
                target_x + angle.cos() * 60.0,
                target_y - BOSS_HOVER_HEIGHT + angle.sin() * 30.0,
                BOSS_HOVER_SPEED,
            )
        } else {
            (
                target_x,
                target_y,
                if phase >= 2 {
                    BOSS_CHARGE_SPEED * 1.5
                } else {
                    BOSS_CHARGE_SPEED
                },
            )
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::SkeletronPrime {
            phase,
            timer,
            spinning,
        };
    }

    fn update_retinazer(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Retinazer {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            charging = !charging;
            timer = if charging {
                0.5
            } else if phase >= 2 {
                0.8
            } else {
                1.3
            };
        }
        let speed = if charging {
            BOSS_CHARGE_SPEED * if phase >= 2 { 1.5 } else { 1.15 }
        } else {
            BOSS_HOVER_SPEED
        };
        let (goal_x, goal_y) = if charging {
            (target_x, target_y)
        } else {
            // Keep range while lining up the next laser volley.
            let angle = timer * 1.2;
            (
                target_x + angle.cos() * 220.0,
                target_y - BOSS_HOVER_HEIGHT - 60.0 + angle.sin() * 40.0,
            )
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Retinazer {
            phase,
            timer,
            charging,
        };
    }

    fn update_spazmatism(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Spazmatism {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            charging = !charging;
            timer = if charging {
                if phase >= 2 { 0.45 } else { 0.6 }
            } else if phase >= 2 {
                0.5
            } else {
                0.8
            };
        }
        let speed = if charging {
            BOSS_CHARGE_SPEED * if phase >= 2 { 1.7 } else { 1.3 }
        } else {
            BOSS_HOVER_SPEED * 1.2
        };
        let (goal_x, goal_y) = if charging {
            (target_x, target_y)
        } else {
            // Circles closer than Retinazer, preparing the flame breath.
            let angle = timer * 1.8;
            (
                target_x + angle.cos() * 100.0,
                target_y - 60.0 + angle.sin() * 60.0,
            )
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Spazmatism {
            phase,
            timer,
            charging,
        };
    }

    fn update_lunatic_cultist(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::LunaticCultist {
            mut phase,
            mut timer,
            mut charging,
            mut blinks,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.8 } else { 1.2 };
                // Blink to a fresh vantage point around the target.
                blinks = blinks.wrapping_add(1);
                let angle = f32::from(blinks) * 2.4;
                let x = target_x + angle.cos() * 140.0;
                let y = target_y - 120.0 + angle.sin() * 80.0;
                let max_x = world.width() as f32 * TILE - self.width - 1.0;
                let max_y = world.height() as f32 * TILE - self.height - 1.0;
                self.x = x.clamp(1.0, max_x.max(1.0));
                self.y = y.clamp(1.0, max_y.max(1.0));
                self.vx = 0.0;
                self.vy = 0.0;
            } else {
                charging = true;
                timer = if phase >= 2 { 0.5 } else { 0.7 };
            }
        }
        if charging {
            let speed = BOSS_CHARGE_SPEED * if phase >= 2 { 1.4 } else { 1.0 };
            let dx = target_x - center_x;
            let dy = target_y - center_y;
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            self.vx = dx / length * speed;
            self.vy = dy / length * speed;
            self.move_x(self.vx * dt, world, registry);
            self.move_y(self.vy * dt, world, registry);
        } else {
            // Drift slowly while winding up the next blink.
            self.vx *= 0.8;
            self.vy = -BOSS_HOVER_SPEED * 0.5;
            self.move_x(self.vx * dt, world, registry);
            self.move_y(self.vy * dt, world, registry);
        }
        self.ai = Ai::LunaticCultist {
            phase,
            timer,
            charging,
            blinks,
        };
    }

    fn update_deerclops(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Deerclops {
            mut phase,
            mut timer,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, self.y));
        if target_x > center_x + 4.0 {
            self.direction = 1.0;
        } else if target_x < center_x - 4.0 {
            self.direction = -1.0;
        }
        timer -= dt;
        self.vx = self.direction * WALK_SPEED * 1.3;
        if self.move_x(self.vx * dt, world, registry) {
            self.direction = -self.direction;
        }
        if self.on_ground && timer <= 0.0 {
            // Stomp leap; the server turns the landing into a shockwave.
            self.vy = -ZOMBIE_JUMP_SPEED * 1.1;
            self.on_ground = false;
            timer = if phase >= 2 { 1.8 } else { 2.8 };
        } else if self.on_ground && target_y < self.y - 8.0 {
            // Hop toward a target above the boss.
            self.vy = -ZOMBIE_JUMP_SPEED;
            self.on_ground = false;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Deerclops { phase, timer };
    }

    fn update_martian_saucer(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::MartianSaucer {
            mut phase,
            mut timer,
            mut direction,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            direction = -direction;
            timer = if phase >= 2 { 1.6 } else { 2.5 };
        }
        let speed = if phase >= 2 {
            BOSS_HOVER_SPEED * 1.6
        } else {
            BOSS_HOVER_SPEED * 1.1
        };
        // Strafe to one side of the target, easing back to a fixed altitude.
        let goal_x = target_x + direction * 160.0;
        let goal_y = target_y - BOSS_HOVER_HEIGHT - 40.0;
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::MartianSaucer {
            phase,
            timer,
            direction,
        };
    }

    fn update_pumpking(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Pumpking {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.9 } else { 1.5 };
            } else {
                charging = true;
                timer = if phase >= 2 { 0.7 } else { 1.0 };
            }
        }
        let (goal_x, goal_y, speed) = if charging {
            (
                target_x,
                target_y,
                if phase >= 2 {
                    BOSS_CHARGE_SPEED * 1.3
                } else {
                    BOSS_CHARGE_SPEED
                },
            )
        } else {
            // Sweep a wide arc while winding up.
            let angle = timer * 2.2;
            (
                target_x + angle.cos() * 180.0,
                target_y - BOSS_HOVER_HEIGHT + angle.sin() * 100.0,
                BOSS_HOVER_SPEED * 1.2,
            )
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Pumpking {
            phase,
            timer,
            charging,
        };
    }

    fn update_ice_queen(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::IceQueen {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 1.0 } else { 1.6 };
            } else {
                charging = true;
                timer = if phase >= 2 { 0.6 } else { 0.9 };
            }
        }
        let (goal_x, goal_y, speed) = if charging {
            (
                target_x,
                target_y,
                if phase >= 2 {
                    BOSS_CHARGE_SPEED * 1.2
                } else {
                    BOSS_CHARGE_SPEED * 0.9
                },
            )
        } else {
            // Circle wide above the target while winding up.
            let angle = timer * 1.4;
            (
                target_x + angle.cos() * 220.0,
                target_y - BOSS_HOVER_HEIGHT - 40.0 + angle.sin() * 60.0,
                BOSS_HOVER_SPEED,
            )
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::IceQueen {
            phase,
            timer,
            charging,
        };
    }

    fn update_flying_dutchman(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::FlyingDutchman {
            mut phase,
            mut timer,
            mut direction,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            direction = -direction;
            timer = if phase >= 2 { 2.0 } else { 3.2 };
        }
        let speed = if phase >= 2 {
            BOSS_HOVER_SPEED * 1.5
        } else {
            BOSS_HOVER_SPEED
        };
        // Broadside pass: strafe past the target at a low altitude.
        let goal_x = target_x + direction * 200.0;
        let goal_y = target_y - 90.0 + (timer * 2.0).sin() * 20.0;
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::FlyingDutchman {
            phase,
            timer,
            direction,
        };
    }

    fn update_everscream(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Everscream {
            mut phase,
            mut timer,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer = (timer + dt) % (std::f32::consts::TAU * 10.0);
        let radius = 150.0 + (timer * 0.8).sin() * 40.0;
        let angle = timer * 0.9;
        let goal_x = target_x + angle.cos() * radius;
        let goal_y = target_y - BOSS_HOVER_HEIGHT - 30.0 + angle.sin() * 50.0;
        let speed = if phase >= 2 {
            BOSS_HOVER_SPEED * 1.3
        } else {
            BOSS_HOVER_SPEED
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Everscream { phase, timer };
    }

    fn update_eater(&mut self, dt: f32, world: &World, target: Option<(f32, f32)>) {
        let Ai::EaterOfWorlds { mut phase } = self.ai else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        let dx = target_x - center_x;
        let dy = target_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let speed = if phase >= 2 {
            BOSS_CHARGE_SPEED * 1.2
        } else {
            BOSS_HOVER_SPEED * 1.6
        };
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        // The Eater of Worlds burrows through blocks, so tile collision is skipped.
        let max_x = (world.width() as f32 * TILE - self.width).max(0.0);
        let max_y = (world.height() as f32 * TILE - self.height).max(0.0);
        self.x = (self.x + self.vx * dt).clamp(0.0, max_x);
        self.y = (self.y + self.vy * dt).clamp(0.0, max_y);
        self.ai = Ai::EaterOfWorlds { phase };
    }

    fn update_brain(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::BrainOfCthulhu {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.7 } else { 1.2 };
            } else {
                // Blink near the target before charging.
                let offset = if phase >= 2 { 120.0 } else { 200.0 };
                self.x = (target_x - self.width / 2.0 + offset).max(0.0);
                self.y = (target_y - self.height - 80.0).max(0.0);
                charging = true;
                timer = if phase >= 2 { 0.9 } else { 1.2 };
            }
        }
        let speed = if charging {
            if phase >= 2 {
                BOSS_CHARGE_SPEED * 1.3
            } else {
                BOSS_CHARGE_SPEED * 0.9
            }
        } else {
            BOSS_HOVER_SPEED
        };
        let goal_x = target_x;
        let goal_y = if charging {
            target_y
        } else {
            target_y - BOSS_HOVER_HEIGHT
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::BrainOfCthulhu {
            phase,
            timer,
            charging,
        };
    }

    fn update_harpy(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        let dx = target_x - center_x;
        let dy = target_y - center_y;
        let distance = (dx * dx + dy * dy).sqrt().max(1.0);
        // Approach when far, back off when close, hover in between.
        let direction = if distance > 140.0 {
            1.0
        } else if distance < 90.0 {
            -1.0
        } else {
            0.0
        };
        let speed = FLY_SPEED * 0.9 * direction;
        self.vx = dx / distance * speed;
        self.vy = dy / distance * speed + (center_x * 0.02).sin() * 20.0;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Harpy { attack_timer };
    }

    fn update_wall_of_flesh(&mut self, dt: f32, world: &World, target: Option<(f32, f32)>) {
        let Ai::WallOfFlesh { mut phase } = self.ai else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        let direction = if target_x >= center_x { 1.0 } else { -1.0 };
        let speed = if phase >= 2 { 90.0 } else { 55.0 };
        self.vx = direction * speed;
        self.vy = (target_y - center_y).clamp(-120.0, 120.0);
        // The wall sweeps through terrain like the Eater of Worlds.
        let max_x = (world.width() as f32 * TILE - self.width).max(0.0);
        let max_y = (world.height() as f32 * TILE - self.height).max(0.0);
        self.x = (self.x + self.vx * dt).clamp(0.0, max_x);
        self.y = (self.y + self.vy * dt).clamp(0.0, max_y);
        self.ai = Ai::WallOfFlesh { phase };
    }

    fn update_duke(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::DukeFishron {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.6 } else { 1.0 };
            } else {
                charging = true;
                timer = if phase >= 2 { 0.7 } else { 0.9 };
            }
        }
        let speed = if charging {
            if phase >= 2 {
                BOSS_CHARGE_SPEED * 1.6
            } else {
                BOSS_CHARGE_SPEED * 1.2
            }
        } else {
            BOSS_HOVER_SPEED
        };
        let goal_y = if charging {
            target_y
        } else {
            target_y - BOSS_HOVER_HEIGHT * 0.5
        };
        let dx = target_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::DukeFishron {
            phase,
            timer,
            charging,
        };
    }

    fn update_vulture(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut timer: f32,
    ) {
        timer -= dt;
        if timer <= 0.0 {
            self.direction = -self.direction;
            timer = 1.2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        let diving = timer < 0.5;
        let (goal_x, goal_y) = if diving {
            (target_x, target_y)
        } else {
            (
                target_x + self.direction * 80.0,
                (target_y - BOSS_HOVER_HEIGHT * 0.5).max(0.0),
            )
        };
        let dx = goal_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let speed = if diving { FLY_SPEED * 2.0 } else { FLY_SPEED };
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Vulture { timer };
    }

    fn update_queen_slime(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::QueenSlime {
            mut phase,
            mut timer,
            mut diving,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if diving {
                diving = false;
                timer = if phase >= 2 { 1.0 } else { 1.6 };
            } else {
                diving = true;
                timer = if phase >= 2 { 0.8 } else { 1.2 };
            }
        }
        let speed = if diving {
            260.0
        } else if phase >= 2 {
            120.0
        } else {
            90.0
        };
        let goal_y = if diving {
            target_y
        } else {
            target_y - BOSS_HOVER_HEIGHT
        };
        let dx = target_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::QueenSlime {
            phase,
            timer,
            diving,
        };
    }

    fn update_plantera(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Plantera {
            mut phase,
            mut timer,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            timer = if phase >= 2 { 0.6 } else { 1.4 };
        }
        let speed = if phase >= 2 { 300.0 } else { 120.0 };
        let goal_y = if phase >= 2 {
            target_y
        } else {
            target_y - BOSS_HOVER_HEIGHT
        };
        let dx = target_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Plantera { phase, timer };
    }

    fn update_golem(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::Golem {
            mut phase,
            mut timer,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let (target_x, _) = target.unwrap_or((center_x, self.y));
        self.direction = if target_x >= center_x { 1.0 } else { -1.0 };
        timer -= dt;
        if self.on_ground && timer <= 0.0 {
            self.vy = if phase >= 2 { -460.0 } else { -380.0 };
            timer = if phase >= 2 { 0.9 } else { 1.5 };
        }
        self.vx = self.direction * if phase >= 2 { 120.0 } else { 80.0 };
        if self.move_x(self.vx * dt, world, registry) {
            self.direction = -self.direction;
        }
        self.apply_gravity(dt, world, registry);
        self.ai = Ai::Golem { phase, timer };
    }

    fn update_moon_lord(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::MoonLord {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.6 } else { 1.2 };
            } else {
                charging = true;
                timer = if phase >= 2 { 0.7 } else { 1.0 };
            }
        }
        let speed = if charging {
            if phase >= 2 {
                BOSS_CHARGE_SPEED * 1.8
            } else {
                BOSS_CHARGE_SPEED * 1.3
            }
        } else {
            BOSS_HOVER_SPEED * 1.2
        };
        let goal_y = if charging {
            target_y
        } else {
            target_y - BOSS_HOVER_HEIGHT
        };
        let dx = target_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::MoonLord {
            phase,
            timer,
            charging,
        };
    }

    fn update_empress(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
    ) {
        let Ai::EmpressOfLight {
            mut phase,
            mut timer,
            mut charging,
        } = self.ai
        else {
            return;
        };
        if self.life * 2 <= self.max_life {
            phase = 2;
        }
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        timer -= dt;
        if timer <= 0.0 {
            if charging {
                charging = false;
                timer = if phase >= 2 { 0.5 } else { 1.0 };
            } else {
                charging = true;
                timer = if phase >= 2 { 0.6 } else { 0.9 };
            }
        }
        let speed = if charging {
            if phase >= 2 {
                BOSS_CHARGE_SPEED * 1.7
            } else {
                BOSS_CHARGE_SPEED * 1.2
            }
        } else {
            BOSS_HOVER_SPEED * 1.4
        };
        let goal_y = if charging {
            target_y
        } else {
            target_y - BOSS_HOVER_HEIGHT
        };
        let dx = target_x - center_x;
        let dy = goal_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        self.vx = dx / length * speed;
        self.vy = dy / length * speed;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::EmpressOfLight {
            phase,
            timer,
            charging,
        };
    }

    fn update_hornet(
        &mut self,
        dt: f32,
        world: &World,
        registry: &TileRegistry,
        target: Option<(f32, f32)>,
        mut attack_timer: f32,
    ) {
        attack_timer = (attack_timer - dt).max(0.0);
        let center_x = self.x + self.width / 2.0;
        let center_y = self.y + self.height / 2.0;
        let (target_x, target_y) = target.unwrap_or((center_x, center_y));
        let dx = target_x - center_x;
        let dy = target_y - center_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let wobble = (attack_timer * 6.0).sin();
        let speed = FLY_SPEED * 1.4;
        self.vx = dx / length * speed;
        self.vy = dy / length * speed + wobble * 50.0;
        self.move_x(self.vx * dt, world, registry);
        self.move_y(self.vy * dt, world, registry);
        self.ai = Ai::Hornet { attack_timer };
    }

    fn move_x(&mut self, dx: f32, world: &World, registry: &TileRegistry) -> bool {
        self.x += dx;
        if self.no_collision {
            return false;
        }
        if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
            self.x -= dx;
            return true;
        }
        false
    }

    fn move_y(&mut self, dy: f32, world: &World, registry: &TileRegistry) -> bool {
        self.y += dy;
        if self.no_collision {
            return false;
        }
        if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
            self.y -= dy;
            return true;
        }
        false
    }

    fn apply_gravity(&mut self, dt: f32, world: &World, registry: &TileRegistry) {
        self.vy = (self.vy + GRAVITY * dt).min(MAX_FALL);
        if self.no_collision {
            self.y += self.vy * dt;
            self.on_ground = false;
            return;
        }
        let dy = self.vy * dt;
        let steps = (dy.abs() / MAX_SUBSTEP).ceil().max(1.0) as usize;
        let step = dy / steps as f32;
        self.on_ground = false;
        for _ in 0..steps {
            self.y += step;
            if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
                self.y -= step;
                self.vy = 0.0;
                if step > 0.0 {
                    self.on_ground = true;
                }
                break;
            }
        }
    }
}

/// Cooldown before the next tortoise leap, by distance and visibility.
fn tortoise_cooldown(distance: f32, sight: bool) -> f32 {
    if distance > 37.5 * TILE && sight {
        TORTOISE_SHORTER_COOLDOWN
    } else if distance > 12.5 * TILE && sight {
        TORTOISE_SHORT_COOLDOWN
    } else {
        TORTOISE_COOLDOWN
    }
}

/// Cooldown before the next Shelly roll, by distance and visibility.
fn shelly_cooldown(distance: f32, sight: bool) -> f32 {
    if distance > 37.5 * TILE && sight {
        SHELLY_SHORTER_COOLDOWN
    } else if distance > 12.5 * TILE && sight {
        SHELLY_SHORT_COOLDOWN
    } else {
        SHELLY_COOLDOWN
    }
}
