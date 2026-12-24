//! Fishing power, bite math and water body measurement.
//!
//! Describes the original's fishing formulas from `docs/specs/fishing.md`.
//! The bobber state machine and item integration build on these pieces.

// Power sums are small integers converted to f32; world sizes are bounded.
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_sign_loss)]

use std::collections::VecDeque;

use terraria_core::LiquidKind;
use terraria_core::SplitMix64;
use terraria_core::time::day_fraction;
use terraria_world::world::World;

/// Largest water body counted, in tiles.
pub const MAX_WATER_TILES: usize = 4096;
/// Smallest fishable water body, in tiles.
pub const MIN_WATER_TILES: usize = 75;
/// Smallest fishable honey body, in tiles.
pub const MIN_HONEY_TILES: usize = 50;
/// Water tiles at which the size penalty disappears.
pub const OPTIMAL_WATER_TILES: usize = 300;
/// Honey tiles at which the size penalty disappears.
pub const OPTIMAL_HONEY_TILES: usize = 200;
/// Catch counter value that starts the bite check.
pub const BITE_THRESHOLD: f32 = 660.0;

/// Fishing rod and gear power.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FishingGear {
    /// Rod power.
    pub rod: u32,
    /// Bait power.
    pub bait: u32,
    /// Sum of item and potion bonuses.
    pub item_bonus: u32,
    /// Chum Bucket bonus (0, 11, 17 or 20).
    pub chum: u32,
}

/// World state that scales fishing power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishingContext {
    /// Cycle time in seconds.
    pub time: f32,
    /// Whether it is raining.
    pub raining: bool,
    /// Whether the sky is cloudy.
    pub cloudy: bool,
    /// Moon phase.
    pub moon: MoonPhase,
    /// Whether a Blood Moon is up.
    pub blood_moon: bool,
    /// Connected liquid tiles around the bobber.
    pub water_tiles: usize,
    /// Liquid under the bobber.
    pub liquid: LiquidKind,
}

/// Moon phase, in the original's eight-night cycle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MoonPhase {
    /// Full moon.
    #[default]
    Full,
    /// Waxing or waning gibbous.
    Gibbous,
    /// First or third quarter.
    Quarter,
    /// Waxing or waning crescent.
    Crescent,
    /// New moon.
    New,
}

impl MoonPhase {
    /// Phase of `day` in the eight-night cycle.
    #[must_use]
    pub fn of_day(day: u32) -> Self {
        match day % 8 {
            0 => Self::Full,
            1 | 7 => Self::Gibbous,
            2 | 6 => Self::Quarter,
            3 | 5 => Self::Crescent,
            _ => Self::New,
        }
    }

    /// Fishing power multiplier of the phase.
    #[must_use]
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Full => 1.1,
            Self::Gibbous => 1.05,
            Self::Quarter => 1.0,
            Self::Crescent => 0.95,
            Self::New => 0.9,
        }
    }
}

/// Clock hour (`4.5` is 4:30) for our compressed cycle.
///
/// Our cycle is symmetric while the original's day is longer than its night,
/// so the day spans 4:30–19:30 and the night 19:30–4:30.
#[must_use]
pub fn clock_hour(time: f32) -> f32 {
    let fraction = day_fraction(time);
    if fraction < 0.5 {
        4.5 + fraction * 30.0
    } else {
        (19.5 + (fraction - 0.5) * 18.0).rem_euclid(24.0)
    }
}

/// Time-of-day multiplier of fishing power.
#[must_use]
pub fn time_multiplier(hour: f32) -> f32 {
    let hour = hour.rem_euclid(24.0);
    if (4.5..6.0).contains(&hour) || (18.0..19.5).contains(&hour) {
        1.3
    } else if (9.0..15.0).contains(&hour) || hour >= 21.3 || hour < 2.7 {
        0.8
    } else {
        1.0
    }
}

/// Weather multiplier: cloudy and rain stack.
#[must_use]
pub fn weather_multiplier(raining: bool, cloudy: bool) -> f32 {
    let mut multiplier = 1.0;
    if cloudy {
        multiplier *= 1.1;
    }
    if raining {
        multiplier *= 1.2;
    }
    multiplier
}

/// Whether a body this size can be fished at all.
///
/// Shimmer and lava cancel fishing in the original; Ocean water needs more
/// tiles but the Ocean biome is not modelled.
#[must_use]
pub fn can_fish(tiles: usize, liquid: LiquidKind) -> bool {
    match liquid {
        LiquidKind::Water => tiles >= MIN_WATER_TILES,
        LiquidKind::Honey => tiles >= MIN_HONEY_TILES,
        _ => false,
    }
}

/// Size multiplier: a linear penalty from the minimum to the optimum.
#[must_use]
pub fn size_factor(tiles: usize, liquid: LiquidKind) -> f32 {
    let optimal = match liquid {
        LiquidKind::Honey => OPTIMAL_HONEY_TILES,
        _ => OPTIMAL_WATER_TILES,
    };
    (tiles as f32 / optimal as f32).min(1.0)
}

/// Fishing power for a rod, bait and world state.
///
/// Time, weather and moon scale the gear power; the Chum Bucket bonus is
/// added unscaled but still suffers the water size penalty.
#[must_use]
pub fn fishing_power(gear: FishingGear, context: FishingContext) -> u32 {
    if !can_fish(context.water_tiles, context.liquid) {
        return 0;
    }
    let base = (gear.rod + gear.bait + gear.item_bonus) as f32;
    let moon = if context.blood_moon {
        1.1
    } else {
        context.moon.multiplier()
    };
    let multiplier = time_multiplier(clock_hour(context.time))
        * weather_multiplier(context.raining, context.cloudy)
        * moon;
    let size = size_factor(context.water_tiles, context.liquid);
    (base * multiplier * size + gear.chum as f32 * size)
        .round()
        .max(0.0) as u32
}

/// Average catch-counter gain per tick.
#[must_use]
pub fn catch_counter_gain(fishing_power: u32) -> f32 {
    2.5 + 23.0 * fishing_power as f32 / 600.0
}

/// Percent chance of a bite once the counter passes [`BITE_THRESHOLD`].
///
/// The wiki notes it reaches 100% at FP 123; the formula gives 99% there and
/// 100% at FP 125, so the clamp keeps the documented ceiling.
#[must_use]
pub fn bite_chance(fishing_power: u32) -> f32 {
    75.0_f32.midpoint(fishing_power as f32).min(100.0)
}

/// Initial reel window in ticks: `FP + 91..240`.
#[must_use]
pub fn reel_time(fishing_power: u32, roll: u32) -> f32 {
    fishing_power as f32 + 91.0 + (roll % 150) as f32
}

/// Chance the bait is consumed on a successful reel.
#[must_use]
pub fn bait_loss_chance(bait_power: u32, tackle_box: bool) -> f32 {
    let base = if tackle_box { 2.0 } else { 1.0 };
    1.0 / (base + bait_power as f32 / 6.0)
}

/// Chance the line snaps while reeling.
#[must_use]
pub fn line_break_chance(high_test_fishing_line: bool) -> f32 {
    if high_test_fishing_line {
        0.0
    } else {
        1.0 / 7.0
    }
}

/// Item ids of the first fishing pass.
pub mod items {
    /// Wood Fishing Pole.
    pub const WOOD_FISHING_POLE: u16 = 130;
    /// Worm (bait).
    pub const WORM: u16 = 131;
    /// Bass.
    pub const BASS: u16 = 132;
    /// Trout.
    pub const TROUT: u16 = 133;
    /// Salmon.
    pub const SALMON: u16 = 134;
    /// Neon Tetra.
    pub const NEON_TETRA: u16 = 135;
    /// Ebonkoi.
    pub const EBONKOI: u16 = 136;
    /// Princess Fish.
    pub const PRINCESS_FISH: u16 = 137;
    /// Wooden Crate.
    pub const WOODEN_CRATE: u16 = 138;
    /// Old Shoe.
    pub const OLD_SHOE: u16 = 139;
    /// Golden Fishing Rod.
    pub const GOLDEN_FISHING_ROD: u16 = 140;
    /// Hotline Fishing Hook.
    pub const HOTLINE_FISHING_HOOK: u16 = 141;
    /// Fin Wings.
    pub const FIN_WINGS: u16 = 142;
    /// Bottomless Water Bucket.
    pub const BOTTOMLESS_WATER_BUCKET: u16 = 143;
    /// Super Absorbant Sponge.
    pub const SUPER_ABSORBANT_SPONGE: u16 = 144;
    /// Golden Bug Net.
    pub const GOLDEN_BUG_NET: u16 = 145;
    /// Fish Hook.
    pub const FISH_HOOK: u16 = 146;
    /// Minecarp.
    pub const MINECARP: u16 = 147;
    /// Mermaid set pieces.
    pub const MERMAID_SET: [u16; 3] = [148, 149, 150];
    /// Fish Costume set pieces.
    pub const FISH_COSTUME_SET: [u16; 3] = [151, 152, 153];
    /// High Test Fishing Line.
    pub const HIGH_TEST_FISHING_LINE: u16 = 154;
    /// Angler Earring.
    pub const ANGLER_EARRING: u16 = 155;
    /// Tackle Box.
    pub const TACKLE_BOX: u16 = 156;
    /// Fisherman's Pocket Guide.
    pub const FISHERMANS_POCKET_GUIDE: u16 = 157;
    /// Weather Radio.
    pub const WEATHER_RADIO: u16 = 158;
    /// Sextant.
    pub const SEXTANT: u16 = 159;
    /// Fishing Bobber.
    pub const FISHING_BOBBER: u16 = 160;
    /// Fishing Potion.
    pub const FISHING_POTION: u16 = 161;
    /// Sonar Potion.
    pub const SONAR_POTION: u16 = 162;
    /// Crate Potion.
    pub const CRATE_POTION: u16 = 163;
    /// Apprentice Bait.
    pub const APPRENTICE_BAIT: u16 = 205;
    /// Journeyman Bait.
    pub const JOURNEYMAN_BAIT: u16 = 206;
    /// Master Bait.
    pub const MASTER_BAIT: u16 = 207;
    /// Fuzzy Carrot.
    pub const FUZZY_CARROT: u16 = 208;
    /// Angler Hat.
    pub const ANGLER_HAT: u16 = 209;
    /// Angler Vest.
    pub const ANGLER_VEST: u16 = 210;
    /// Angler Pants.
    pub const ANGLER_PANTS: u16 = 211;
    /// Specular Fish.
    pub const SPECULAR_FISH: u16 = 212;
    /// Armored Cavefish.
    pub const ARMORED_CAVEFISH: u16 = 213;
    /// Rockfish.
    pub const ROCKFISH: u16 = 214;
    /// Stinkfish.
    pub const STINKFISH: u16 = 215;
    /// Golden Carp.
    pub const GOLDEN_CARP: u16 = 216;
    /// Green Jellyfish (bait).
    pub const GREEN_JELLYFISH: u16 = 217;
    /// Atlantic Cod.
    pub const ATLANTIC_COD: u16 = 218;
    /// Frost Daggerfish.
    pub const FROST_DAGGERFISH: u16 = 219;
    /// Frost Minnow.
    pub const FROST_MINNOW: u16 = 220;
    /// Double Cod.
    pub const DOUBLE_COD: u16 = 221;
    /// Variegated Lardfish.
    pub const VARIEGATED_LARDFISH: u16 = 222;
    /// Tuna.
    pub const TUNA: u16 = 223;
    /// Red Snapper.
    pub const RED_SNAPPER: u16 = 224;
    /// Shrimp.
    pub const SHRIMP: u16 = 225;
    /// Swordfish.
    pub const SWORDFISH: u16 = 226;
    /// Reaver Shark.
    pub const REAVER_SHARK: u16 = 227;
    /// Sawtooth Shark.
    pub const SAWTOOTH_SHARK: u16 = 228;
    /// Pink Jellyfish (bait).
    pub const PINK_JELLYFISH_BAIT: u16 = 229;
    /// Purple Clubberfish.
    pub const PURPLE_CLUBBERFISH: u16 = 230;
    /// Toxikarp.
    pub const TOXIKARP: u16 = 231;
    /// Crimson Tigerfish.
    pub const CRIMSON_TIGERFISH: u16 = 232;
    /// Hemopiranha.
    pub const HEMOPIRANHA: u16 = 233;
    /// Bladetongue.
    pub const BLADETONGUE: u16 = 234;
    /// Prismite.
    pub const PRISMITE: u16 = 235;
    /// Chaos Fish.
    pub const CHAOS_FISH: u16 = 236;
    /// Crystal Serpent.
    pub const CRYSTAL_SERPENT: u16 = 237;
    /// Lady of the Lake.
    pub const LADY_OF_THE_LAKE: u16 = 238;
    /// Honeyfin.
    pub const HONEYFIN: u16 = 239;
    /// Alchemy Table.
    pub const ALCHEMY_TABLE: u16 = 240;
    /// Bewitching Table.
    pub const BEWITCHING_TABLE: u16 = 241;
}

/// Fishing power of a pole item.
#[must_use]
pub fn pole_power(item: u16) -> Option<u32> {
    match item {
        items::WOOD_FISHING_POLE => Some(5),
        items::HOTLINE_FISHING_HOOK => Some(45),
        items::GOLDEN_FISHING_ROD => Some(50),
        _ => None,
    }
}

/// Bait power of a bait item.
#[must_use]
pub fn bait_power(item: u16) -> Option<u32> {
    match item {
        items::WORM => Some(25),
        items::APPRENTICE_BAIT => Some(15),
        items::JOURNEYMAN_BAIT => Some(30),
        items::MASTER_BAIT => Some(50),
        _ => None,
    }
}

/// Item given for a landed catch.
///
/// First pass: one fish per quality plus the crate and junk rows. The full
/// biome tables are documented in `docs/specs/fishing.md`.
#[must_use]
pub fn catch_item(kind: CatchKind) -> u16 {
    match kind {
        CatchKind::Junk => items::OLD_SHOE,
        CatchKind::Crate => items::WOODEN_CRATE,
        CatchKind::Fish(CatchQuality::Plentiful) => items::BASS,
        CatchKind::Fish(CatchQuality::Common) => items::TROUT,
        CatchKind::Fish(CatchQuality::Uncommon) => items::SALMON,
        CatchKind::Fish(CatchQuality::Rare) => items::NEON_TETRA,
        CatchKind::Fish(CatchQuality::VeryRare) => items::EBONKOI,
        CatchKind::Fish(CatchQuality::ExtremelyRare) => items::PRINCESS_FISH,
    }
}

/// Connected liquid tiles of the kind at `(x, y)`.
///
/// A flood fill approximates the original's top-row width times depth; the
/// result is capped at [`MAX_WATER_TILES`].
#[must_use]
pub fn water_body_tiles(world: &World, x: usize, y: usize) -> usize {
    let Some(start) = world.tile(x, y) else {
        return 0;
    };
    if start.liquid == 0 || start.liquid_kind == LiquidKind::None {
        return 0;
    }
    let kind = start.liquid_kind;
    let (width, height) = (world.width(), world.height());
    let mut seen = vec![false; width * height];
    let mut queue = VecDeque::from([(x, y)]);
    seen[y * width + x] = true;
    let mut count = 0;
    while let Some((cx, cy)) = queue.pop_front() {
        count += 1;
        if count >= MAX_WATER_TILES {
            break;
        }
        let neighbours = [
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
        ];
        for (nx, ny) in neighbours {
            if nx >= width || ny >= height {
                continue;
            }
            let index = ny * width + nx;
            if seen[index] {
                continue;
            }
            seen[index] = true;
            let Some(tile) = world.tile(nx, ny) else {
                continue;
            };
            if tile.liquid > 0 && tile.liquid_kind == kind {
                queue.push_back((nx, ny));
            }
        }
    }
    count
}

/// State of a cast bobber.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BobberState {
    /// Not cast.
    Idle,
    /// In the water, waiting for a bite.
    Waiting,
    /// A fish is biting: reel now.
    Biting,
    /// The fish was reeled in.
    Caught,
    /// The bite was missed or the line snapped.
    Lost,
}

/// What happened to a bobber this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BobberEvent {
    /// Nothing happened.
    None,
    /// A fish started biting.
    Bite,
    /// The fish was reeled in.
    Caught,
    /// The bite was missed or the line snapped.
    Lost,
}

/// One cast bobber with its catch counter and bite window.
#[derive(Debug, Clone)]
pub struct Bobber {
    power: u32,
    high_test_line: bool,
    state: BobberState,
    counter: f32,
    shakes: u8,
    reel_timer: f32,
    rng: SplitMix64,
}

impl Bobber {
    /// Creates a bobber at `power`, seeded for reproducible bites.
    #[must_use]
    pub fn new(power: u32, high_test_line: bool, seed: u64) -> Self {
        Self {
            power,
            high_test_line,
            state: BobberState::Idle,
            counter: 0.0,
            shakes: 0,
            reel_timer: 0.0,
            rng: SplitMix64::new(seed),
        }
    }

    /// Casts the bobber into already-checked water.
    pub fn cast(&mut self) {
        self.state = BobberState::Waiting;
        self.counter = 0.0;
        self.shakes = 0;
        self.reel_timer = 0.0;
    }

    /// State of the bobber.
    #[must_use]
    pub fn state(&self) -> BobberState {
        self.state
    }

    /// Catch counter of the current cast.
    #[must_use]
    pub fn counter(&self) -> f32 {
        self.counter
    }

    /// Shakes left in the bite animation (2 or 3 once biting).
    #[must_use]
    pub fn shakes(&self) -> u8 {
        self.shakes
    }

    /// Ticks left in the reel window.
    #[must_use]
    pub fn reel_timer(&self) -> f32 {
        self.reel_timer
    }

    /// Advances one tick.
    pub fn update(&mut self) -> BobberEvent {
        match self.state {
            BobberState::Waiting => {
                self.counter += catch_counter_gain(self.power);
                if self.counter > BITE_THRESHOLD {
                    self.counter = 0.0;
                    let roll = (self.rng.next_u64() % 100) as f32;
                    if roll < bite_chance(self.power) {
                        self.state = BobberState::Biting;
                        self.shakes = 2 + u8::try_from(self.rng.next_u64() % 2).unwrap_or(0);
                        self.reel_timer = reel_time(
                            self.power,
                            u32::try_from(self.rng.next_u64() % 150).unwrap_or(0),
                        );
                        return BobberEvent::Bite;
                    }
                }
                BobberEvent::None
            }
            BobberState::Biting => {
                // The window shrinks by one to three ticks each tick.
                self.reel_timer -= 1.0 + (self.rng.next_u64() % 3) as f32;
                if self.reel_timer <= 0.0 {
                    self.state = BobberState::Lost;
                    return BobberEvent::Lost;
                }
                BobberEvent::None
            }
            BobberState::Idle | BobberState::Caught | BobberState::Lost => BobberEvent::None,
        }
    }

    /// Presses Use/Attack: reels in a biting fish, one in seven snapping.
    pub fn reel(&mut self) -> BobberEvent {
        if self.state != BobberState::Biting {
            return BobberEvent::None;
        }
        if !self.high_test_line && self.rng.next_u64().is_multiple_of(7) {
            self.state = BobberState::Lost;
            return BobberEvent::Lost;
        }
        self.state = BobberState::Caught;
        BobberEvent::Caught
    }
}

/// One catch quality, from most to least common.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CatchQuality {
    /// Always possible.
    Plentiful,
    /// Common.
    Common,
    /// Uncommon.
    Uncommon,
    /// Rare.
    Rare,
    /// Very rare.
    VeryRare,
    /// Extremely rare.
    ExtremelyRare,
}

/// What a successful catch turns out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatchKind {
    /// Junk, only in small water with low power.
    Junk,
    /// A crate instead of a fish.
    Crate,
    /// A fish of one quality.
    Fish(CatchQuality),
}

/// Chance of junk: only with a size penalty and power below 49.
#[must_use]
pub fn junk_chance(fishing_power: u32, size_penalty: bool) -> f32 {
    if !size_penalty || fishing_power >= 49 {
        return 0.0;
    }
    let gap = (49 - fishing_power) as f32 / 50.0;
    gap * gap
}

/// Denominator of a quality's independent chance, zero when impossible.
///
/// Each slot is capped at 1/2, 1/3, 1/4, 1/5 and 1/6 as in the original.
#[must_use]
pub fn quality_denominator(quality: CatchQuality, fishing_power: u32) -> u32 {
    let (base, cap) = match quality {
        CatchQuality::Plentiful => return 1,
        CatchQuality::Common => (150, 2),
        CatchQuality::Uncommon => (300, 3),
        CatchQuality::Rare => (1050, 4),
        CatchQuality::VeryRare => (2250, 5),
        CatchQuality::ExtremelyRare => (4500, 6),
    };
    (base / fishing_power.max(1)).max(cap)
}

/// Crate chance denominator.
#[must_use]
pub fn crate_denominator(crate_potion: bool) -> u32 {
    if crate_potion { 4 } else { 10 }
}

/// Biome groups used by catch and crate tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatchBiome {
    /// Forest and other pure biomes.
    Pure,
    /// Desert, including hallowed desert.
    Desert,
    /// Snow and ice.
    Snow,
    /// Jungle.
    Jungle,
    /// Ocean.
    Ocean,
    /// Corruption.
    Corruption,
    /// Crimson.
    Crimson,
    /// Hallow.
    Hallow,
    /// Glowing Mushroom.
    Mushroom,
    /// Dungeon.
    Dungeon,
    /// Honey.
    Honey,
    /// Lava in the Underworld.
    Lava,
}

/// Crate families. Hardmode swaps each for its upgraded name
/// (Wooden/Pearlwood, Jungle/Bramble, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrateType {
    /// Wooden or Pearlwood.
    Wooden,
    /// Jungle or Bramble.
    Jungle,
    /// Sky or Azure.
    Sky,
    /// Corrupt or Defiled.
    Corrupt,
    /// Crimson or Hematic.
    Crimson,
    /// Hallowed or Divine.
    Hallowed,
    /// Dungeon or Stockade.
    Dungeon,
    /// Frozen or Boreal.
    Frozen,
    /// Oasis or Mirage.
    Oasis,
    /// Ocean or Seaside.
    Ocean,
    /// Obsidian or Hellstone.
    Obsidian,
}

/// Crate family of a biome.
///
/// The standard Wooden/Iron/Golden rarity tiers beyond the biome family are
/// not modelled.
#[must_use]
pub fn crate_type(biome: CatchBiome) -> CrateType {
    match biome {
        CatchBiome::Jungle => CrateType::Jungle,
        CatchBiome::Ocean => CrateType::Ocean,
        CatchBiome::Corruption => CrateType::Corrupt,
        CatchBiome::Crimson => CrateType::Crimson,
        CatchBiome::Hallow => CrateType::Hallowed,
        CatchBiome::Dungeon => CrateType::Dungeon,
        CatchBiome::Snow => CrateType::Frozen,
        CatchBiome::Desert => CrateType::Oasis,
        CatchBiome::Lava => CrateType::Obsidian,
        // Sky shares the Wooden family here; the Sky crate needs altitude.
        CatchBiome::Pure | CatchBiome::Mushroom | CatchBiome::Honey => CrateType::Wooden,
    }
}

/// Enemy hooked during a Blood Moon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BloodMoonCatch {
    /// Hardmode mini-boss.
    Dreadnautilus,
    /// Hardmode shark.
    HemogoblinShark,
    /// Hardmode worm.
    BloodEel,
    /// Zombie Merman.
    ZombieMerman,
    /// Wandering Eye Fish.
    WanderingEyeFish,
}

/// Picks the Blood Moon enemy, or `None` for an ordinary catch.
///
/// A sixth of catches become enemies (a third with the Chum Caster). In
/// Hardmode a tenth of those are Dreadnautilus, the rest split evenly.
pub fn blood_moon_catch(
    rng: &mut SplitMix64,
    hardmode: bool,
    chum_caster: bool,
) -> Option<BloodMoonCatch> {
    let denominator = if chum_caster { 3 } else { 6 };
    if !rng.next_u64().is_multiple_of(denominator) {
        return None;
    }
    if !hardmode {
        return Some(if rng.next_u64().is_multiple_of(2) {
            BloodMoonCatch::ZombieMerman
        } else {
            BloodMoonCatch::WanderingEyeFish
        });
    }
    if rng.next_u64().is_multiple_of(10) {
        return Some(BloodMoonCatch::Dreadnautilus);
    }
    Some(match rng.next_u64() % 4 {
        0 => BloodMoonCatch::HemogoblinShark,
        1 => BloodMoonCatch::BloodEel,
        2 => BloodMoonCatch::ZombieMerman,
        _ => BloodMoonCatch::WanderingEyeFish,
    })
}

/// Picks what a landed catch is.
///
/// Junk is checked first, then the crate, then the quality slots from rarest
/// to most common; a fish is at least Plentiful.
pub fn catch_kind(
    rng: &mut SplitMix64,
    fishing_power: u32,
    size_penalty: bool,
    crate_potion: bool,
) -> CatchKind {
    let junk = junk_chance(fishing_power, size_penalty);
    if junk > 0.0 && (rng.next_u64() % 10_000) as f32 / 100.0 < junk * 100.0 {
        return CatchKind::Junk;
    }
    let crates = crate_denominator(crate_potion);
    if rng.next_u64().is_multiple_of(u64::from(crates)) {
        return CatchKind::Crate;
    }
    for quality in [
        CatchQuality::ExtremelyRare,
        CatchQuality::VeryRare,
        CatchQuality::Rare,
        CatchQuality::Uncommon,
        CatchQuality::Common,
    ] {
        let denominator = quality_denominator(quality, fishing_power);
        if denominator > 0 && rng.next_u64().is_multiple_of(u64::from(denominator)) {
            return CatchKind::Fish(quality);
        }
    }
    CatchKind::Fish(CatchQuality::Plentiful)
}

/// Where an Angler quest fish is caught.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestPlace {
    /// Glowing Mushroom biome.
    Mushroom,
    /// Sky lakes.
    Sky,
    /// Sky and surface.
    SkySurface,
    /// Underground and Caverns, pure biome.
    Underground,
    /// Corruption.
    Corruption,
    /// Crimson.
    Crimson,
    /// Honey anywhere.
    Honey,
    /// Surface Forest.
    ForestSurface,
    /// Surface or underground, pure.
    Pure,
    /// Ocean.
    Ocean,
    /// Jungle surface.
    JungleSurface,
    /// Jungle anywhere.
    Jungle,
    /// Underground Tundra.
    UndergroundTundra,
    /// Surface Tundra.
    SurfaceTundra,
    /// Hallow surface.
    HallowSurface,
    /// Hallow underground.
    HallowUnderground,
    /// Hallow anywhere.
    Hallow,
    /// Desert.
    Desert,
}

/// One Angler quest fish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestFish {
    /// Display name.
    pub name: &'static str,
    /// Where it is caught.
    pub place: QuestPlace,
}

/// All 41 quest fish, in the original's table order.
pub const QUEST_FISH: [QuestFish; 41] = [
    QuestFish {
        name: "Amanita Fungifin",
        place: QuestPlace::Mushroom,
    },
    QuestFish {
        name: "Angelfish",
        place: QuestPlace::Sky,
    },
    QuestFish {
        name: "Cloudfish",
        place: QuestPlace::Sky,
    },
    QuestFish {
        name: "Wyverntail",
        place: QuestPlace::Sky,
    },
    QuestFish {
        name: "Fallen Starfish",
        place: QuestPlace::SkySurface,
    },
    QuestFish {
        name: "Harpyfish",
        place: QuestPlace::SkySurface,
    },
    QuestFish {
        name: "The Fish of Cthulhu",
        place: QuestPlace::SkySurface,
    },
    QuestFish {
        name: "Batfish",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Bonefish",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Demonic Hellfish",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Fishotron",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Guide Voodoo Fish",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Hungerfish",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Jewelfish",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Spiderfish",
        place: QuestPlace::Underground,
    },
    QuestFish {
        name: "Eater of Plankton",
        place: QuestPlace::Corruption,
    },
    QuestFish {
        name: "Infected Scabbardfish",
        place: QuestPlace::Corruption,
    },
    QuestFish {
        name: "Cursedfish",
        place: QuestPlace::Corruption,
    },
    QuestFish {
        name: "Bloody Manowar",
        place: QuestPlace::Crimson,
    },
    QuestFish {
        name: "Ichorfish",
        place: QuestPlace::Crimson,
    },
    QuestFish {
        name: "Bumblebee Tuna",
        place: QuestPlace::Honey,
    },
    QuestFish {
        name: "Bunnyfish",
        place: QuestPlace::ForestSurface,
    },
    QuestFish {
        name: "Dynamite Fish",
        place: QuestPlace::ForestSurface,
    },
    QuestFish {
        name: "Slimefish",
        place: QuestPlace::ForestSurface,
    },
    QuestFish {
        name: "Zombie Fish",
        place: QuestPlace::ForestSurface,
    },
    QuestFish {
        name: "Dirtfish",
        place: QuestPlace::Pure,
    },
    QuestFish {
        name: "Clownfish",
        place: QuestPlace::Ocean,
    },
    QuestFish {
        name: "Cap'n Tunabeard",
        place: QuestPlace::Ocean,
    },
    QuestFish {
        name: "Catfish",
        place: QuestPlace::JungleSurface,
    },
    QuestFish {
        name: "Derpfish",
        place: QuestPlace::JungleSurface,
    },
    QuestFish {
        name: "Tropical Barracuda",
        place: QuestPlace::JungleSurface,
    },
    QuestFish {
        name: "Mudfish",
        place: QuestPlace::Jungle,
    },
    QuestFish {
        name: "Mutant Flinxfin",
        place: QuestPlace::UndergroundTundra,
    },
    QuestFish {
        name: "Fishron",
        place: QuestPlace::UndergroundTundra,
    },
    QuestFish {
        name: "Pengfish",
        place: QuestPlace::SurfaceTundra,
    },
    QuestFish {
        name: "Tundra Trout",
        place: QuestPlace::SurfaceTundra,
    },
    QuestFish {
        name: "Pixiefish",
        place: QuestPlace::HallowSurface,
    },
    QuestFish {
        name: "Mirage Fish",
        place: QuestPlace::HallowUnderground,
    },
    QuestFish {
        name: "Unicorn Fish",
        place: QuestPlace::Hallow,
    },
    QuestFish {
        name: "Scarab Fish",
        place: QuestPlace::Desert,
    },
    QuestFish {
        name: "Scorpio Fish",
        place: QuestPlace::Desert,
    },
];

/// Item ids of [`QUEST_FISH`], in the same order.
pub const QUEST_FISH_ITEMS: [u16; 41] = [
    164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182,
    183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201,
    202, 203, 204,
];

/// Item id of a quest fish.
#[must_use]
pub fn quest_fish_item(fish: QuestFish) -> u16 {
    QUEST_FISH
        .iter()
        .position(|entry| entry.name == fish.name)
        .and_then(|index| QUEST_FISH_ITEMS.get(index).copied())
        .unwrap_or(0)
}

/// Picks the day's quest, skipping quests of the absent evil biome.
///
/// `corruption` is whether the world has Corruption (otherwise Crimson).
pub fn daily_quest(rng: &mut SplitMix64, corruption: bool) -> QuestFish {
    let pool: Vec<QuestFish> = QUEST_FISH
        .into_iter()
        .filter(|fish| match fish.place {
            QuestPlace::Corruption => corruption,
            QuestPlace::Crimson => !corruption,
            _ => true,
        })
        .collect();
    let index = (rng.next_u64() % pool.len() as u64) as usize;
    pool[index]
}

/// Daily Angler quest state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuestState {
    /// Day index the quest was rolled for.
    pub day: u32,
    /// Today's quest.
    pub fish: QuestFish,
    /// Whether the quest was delivered today.
    pub delivered: bool,
}

impl QuestState {
    /// Rolls the first quest for `day`.
    #[must_use]
    pub fn new(day: u32, rng: &mut SplitMix64, corruption: bool) -> Self {
        Self {
            day,
            fish: daily_quest(rng, corruption),
            delivered: false,
        }
    }

    /// Rolls a new quest when the day changes; returns whether it changed.
    pub fn advance(&mut self, day: u32, rng: &mut SplitMix64, corruption: bool) -> bool {
        if day == self.day {
            return false;
        }
        self.day = day;
        self.fish = daily_quest(rng, corruption);
        self.delivered = false;
        true
    }

    /// Whether today's fish can be caught: not delivered, not already held.
    #[must_use]
    pub fn can_catch(&self, held: &[u16]) -> bool {
        !self.delivered && !held.contains(&quest_fish_item(self.fish))
    }

    /// Hands the fish in; returns whether the quest was completed.
    pub fn deliver(&mut self, held: &[u16]) -> bool {
        if self.delivered || !held.contains(&quest_fish_item(self.fish)) {
            return false;
        }
        self.delivered = true;
        true
    }
}

/// Fixed main reward handed out at a quest milestone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedReward {
    /// Fifth quest.
    FuzzyCarrot,
    /// Tenth quest.
    AnglerHat,
    /// Fifteenth quest.
    AnglerVest,
    /// Twentieth quest.
    AnglerPants,
    /// Twenty-fifth quest.
    BottomlessWaterBucket,
    /// Thirtieth quest.
    GoldenFishingRod,
}

impl FixedReward {
    /// Item id of the reward.
    #[must_use]
    pub fn item(self) -> u16 {
        match self {
            Self::FuzzyCarrot => items::FUZZY_CARROT,
            Self::AnglerHat => items::ANGLER_HAT,
            Self::AnglerVest => items::ANGLER_VEST,
            Self::AnglerPants => items::ANGLER_PANTS,
            Self::BottomlessWaterBucket => items::BOTTOMLESS_WATER_BUCKET,
            Self::GoldenFishingRod => items::GOLDEN_FISHING_ROD,
        }
    }
}

/// Bait kind handed out with a quest reward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestBait {
    /// Apprentice Bait.
    Apprentice,
    /// Journeyman Bait.
    Journeyman,
    /// Master Bait.
    Master,
}

impl QuestBait {
    /// Item id of the bait.
    #[must_use]
    pub fn item(self) -> u16 {
        match self {
            Self::Apprentice => items::APPRENTICE_BAIT,
            Self::Journeyman => items::JOURNEYMAN_BAIT,
            Self::Master => items::MASTER_BAIT,
        }
    }
}

/// Fixed main reward for the number of completed quests.
#[must_use]
pub fn fixed_reward(completed: u32) -> Option<FixedReward> {
    match completed {
        5 => Some(FixedReward::FuzzyCarrot),
        10 => Some(FixedReward::AnglerHat),
        15 => Some(FixedReward::AnglerVest),
        20 => Some(FixedReward::AnglerPants),
        25 => Some(FixedReward::BottomlessWaterBucket),
        30 => Some(FixedReward::GoldenFishingRod),
        _ => None,
    }
}

/// Raw coin units of a quest reward, before mode scaling.
///
/// `floor(floor(floor((Quests + 50) / 2) * R * 0.0015) * 1.5)` with
/// `R = 50..200`.
#[must_use]
pub fn coin_units(completed: u32, roll: u32) -> u32 {
    let r = 50 + roll % 151;
    let half = completed.midpoint(50);
    let first = (half as f32 * r as f32 * 0.0015).floor();
    (first * 1.5).floor() as u32
}

/// Coin reward in copper, doubled in Hardmode and again in Expert.
///
/// The unit-to-copper conversion is not published; this treats one unit as
/// one silver, capping at 99 silver below 100 units and 10 gold above.
#[must_use]
pub fn coin_reward(completed: u32, roll: u32, hardmode: bool, expert: bool) -> u32 {
    let mut units = coin_units(completed, roll);
    if hardmode {
        units *= 2;
    }
    if expert {
        units *= 2;
    }
    let copper = units.saturating_mul(100);
    let cap = if units <= 100 {
        99 * 100
    } else {
        10 * 100 * 100
    };
    copper.min(cap)
}

/// Bait handed out with a quest reward: kind and 1–7 count.
#[must_use]
pub fn bait_reward(rng: &mut SplitMix64) -> (QuestBait, u16) {
    let kind = if rng.next_u64().is_multiple_of(15) {
        QuestBait::Master
    } else if rng.next_u64().is_multiple_of(5) {
        QuestBait::Journeyman
    } else {
        QuestBait::Apprentice
    };
    let count = 1 + u16::try_from(rng.next_u64() % 7).unwrap_or(0);
    (kind, count)
}

/// Fishing accessories from the Angler, in pool order.
pub const ACCESSORY_POOL: [u16; 7] = [
    items::HIGH_TEST_FISHING_LINE,
    items::ANGLER_EARRING,
    items::TACKLE_BOX,
    items::FISHERMANS_POCKET_GUIDE,
    items::WEATHER_RADIO,
    items::SEXTANT,
    items::FISHING_BOBBER,
];

/// Main reward of a delivered quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainReward {
    /// One item.
    Item(u16),
    /// All three pieces of a set.
    Set([u16; 3]),
    /// Two to five potions of one kind.
    Potions(u16, u16),
}

/// Picks the main reward of a delivered quest.
///
/// Conditional rewards are rolled in the original's table order with their
/// published base chances. The per-accessory chances are not published; this
/// gives the pool one shared 1/35 branch and a uniform pick among the
/// accessories the player does not own.
pub fn main_reward(
    completed: u32,
    hardmode: bool,
    owned: &[u16],
    rng: &mut SplitMix64,
) -> MainReward {
    if completed > 75 && rng.next_u64().is_multiple_of(250) {
        return MainReward::Item(items::GOLDEN_FISHING_ROD);
    }
    if hardmode && completed > 25 && rng.next_u64().is_multiple_of(100) {
        return MainReward::Item(items::HOTLINE_FISHING_HOOK);
    }
    if hardmode && completed > 10 && rng.next_u64().is_multiple_of(70) {
        return MainReward::Item(items::FIN_WINGS);
    }
    if completed > 10 && rng.next_u64().is_multiple_of(70) {
        return MainReward::Item(items::BOTTOMLESS_WATER_BUCKET);
    }
    if completed > 10 && rng.next_u64().is_multiple_of(70) {
        return MainReward::Item(items::SUPER_ABSORBANT_SPONGE);
    }
    if rng.next_u64().is_multiple_of(80) {
        return MainReward::Item(items::GOLDEN_BUG_NET);
    }
    if rng.next_u64().is_multiple_of(60) {
        return MainReward::Item(items::FISH_HOOK);
    }
    if rng.next_u64().is_multiple_of(60) {
        return MainReward::Item(items::MINECARP);
    }
    if rng.next_u64().is_multiple_of(80) {
        return MainReward::Set(items::MERMAID_SET);
    }
    if rng.next_u64().is_multiple_of(80) {
        return MainReward::Set(items::FISH_COSTUME_SET);
    }
    if rng.next_u64().is_multiple_of(35) {
        let available: Vec<u16> = ACCESSORY_POOL
            .into_iter()
            .filter(|item| !owned.contains(item))
            .collect();
        if !available.is_empty() {
            let index = (rng.next_u64() % available.len() as u64) as usize;
            return MainReward::Item(available[index]);
        }
    }
    let potion = match rng.next_u64() % 3 {
        0 => items::FISHING_POTION,
        1 => items::SONAR_POTION,
        _ => items::CRATE_POTION,
    };
    let count = 2 + u16::try_from(rng.next_u64() % 4).unwrap_or(0);
    MainReward::Potions(potion, count)
}

/// Layer a catch row belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatchLayer {
    /// Anywhere.
    Any,
    /// Underground and below.
    Underground,
}

/// One row of a biome catch group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatchEntry {
    /// Item caught.
    pub item: u16,
    /// Quality slot that must trigger.
    pub quality: CatchQuality,
    /// Chance within the group, in percent (100 = always).
    pub chance: u8,
    /// Layer restriction.
    pub layer: CatchLayer,
}

/// Shorthand for a catch row.
const fn catch(item: u16, quality: CatchQuality, chance: u8, layer: CatchLayer) -> CatchEntry {
    CatchEntry {
        item,
        quality,
        chance,
        layer,
    }
}

/// Pure biome rows, in priority order: underground rows come first.
pub const PURE_CATCHES: &[CatchEntry] = &[
    catch(
        items::SPECULAR_FISH,
        CatchQuality::Plentiful,
        33,
        CatchLayer::Underground,
    ),
    catch(
        items::SPECULAR_FISH,
        CatchQuality::Uncommon,
        25,
        CatchLayer::Underground,
    ),
    catch(
        items::ARMORED_CAVEFISH,
        CatchQuality::Uncommon,
        75,
        CatchLayer::Underground,
    ),
    catch(
        items::STINKFISH,
        CatchQuality::Rare,
        100,
        CatchLayer::Underground,
    ),
    catch(
        items::ROCKFISH,
        CatchQuality::VeryRare,
        50,
        CatchLayer::Underground,
    ),
    catch(
        items::GOLDEN_CARP,
        CatchQuality::ExtremelyRare,
        67,
        CatchLayer::Underground,
    ),
    catch(items::BASS, CatchQuality::Plentiful, 100, CatchLayer::Any),
    catch(items::SALMON, CatchQuality::Common, 50, CatchLayer::Any),
];

/// Snow biome rows.
pub const SNOW_CATCHES: &[CatchEntry] = &[
    catch(
        items::FROST_DAGGERFISH,
        CatchQuality::Uncommon,
        17,
        CatchLayer::Any,
    ),
    catch(
        items::FROST_MINNOW,
        CatchQuality::Uncommon,
        100,
        CatchLayer::Any,
    ),
    catch(
        items::FROST_DAGGERFISH,
        CatchQuality::Common,
        8,
        CatchLayer::Any,
    ),
    catch(
        items::ATLANTIC_COD,
        CatchQuality::Common,
        100,
        CatchLayer::Any,
    ),
];

/// Jungle biome rows.
pub const JUNGLE_CATCHES: &[CatchEntry] = &[
    catch(
        items::DOUBLE_COD,
        CatchQuality::Uncommon,
        100,
        CatchLayer::Any,
    ),
    catch(
        items::VARIEGATED_LARDFISH,
        CatchQuality::Uncommon,
        100,
        CatchLayer::Any,
    ),
    catch(
        items::NEON_TETRA,
        CatchQuality::Common,
        100,
        CatchLayer::Any,
    ),
];

/// Ocean biome rows.
pub const OCEAN_CATCHES: &[CatchEntry] = &[
    catch(
        items::REAVER_SHARK,
        CatchQuality::VeryRare,
        50,
        CatchLayer::Any,
    ),
    catch(
        items::SAWTOOTH_SHARK,
        CatchQuality::VeryRare,
        50,
        CatchLayer::Any,
    ),
    catch(
        items::PINK_JELLYFISH_BAIT,
        CatchQuality::Rare,
        20,
        CatchLayer::Any,
    ),
    catch(items::SWORDFISH, CatchQuality::Rare, 33, CatchLayer::Any),
    catch(items::SHRIMP, CatchQuality::Uncommon, 100, CatchLayer::Any),
    catch(items::TUNA, CatchQuality::Common, 100, CatchLayer::Any),
    catch(
        items::RED_SNAPPER,
        CatchQuality::Common,
        50,
        CatchLayer::Any,
    ),
    catch(items::TROUT, CatchQuality::Plentiful, 100, CatchLayer::Any),
];

/// Corruption biome rows.
pub const CORRUPTION_CATCHES: &[CatchEntry] = &[
    catch(
        items::TOXIKARP,
        CatchQuality::ExtremelyRare,
        50,
        CatchLayer::Any,
    ),
    catch(
        items::PURPLE_CLUBBERFISH,
        CatchQuality::Rare,
        100,
        CatchLayer::Any,
    ),
    catch(items::EBONKOI, CatchQuality::Uncommon, 100, CatchLayer::Any),
];

/// Crimson biome rows.
pub const CRIMSON_CATCHES: &[CatchEntry] = &[
    catch(
        items::BLADETONGUE,
        CatchQuality::ExtremelyRare,
        50,
        CatchLayer::Any,
    ),
    catch(
        items::HEMOPIRANHA,
        CatchQuality::Uncommon,
        100,
        CatchLayer::Any,
    ),
    catch(
        items::CRIMSON_TIGERFISH,
        CatchQuality::Common,
        100,
        CatchLayer::Any,
    ),
];

/// Hallow biome rows.
pub const HALLOW_CATCHES: &[CatchEntry] = &[
    catch(
        items::LADY_OF_THE_LAKE,
        CatchQuality::ExtremelyRare,
        67,
        CatchLayer::Any,
    ),
    catch(
        items::CRYSTAL_SERPENT,
        CatchQuality::ExtremelyRare,
        50,
        CatchLayer::Any,
    ),
    catch(
        items::CHAOS_FISH,
        CatchQuality::VeryRare,
        100,
        CatchLayer::Any,
    ),
    catch(items::PRISMITE, CatchQuality::Rare, 100, CatchLayer::Any),
    catch(
        items::PRINCESS_FISH,
        CatchQuality::Uncommon,
        100,
        CatchLayer::Any,
    ),
];

/// Honey rows.
pub const HONEY_CATCHES: &[CatchEntry] = &[
    catch(items::HONEYFIN, CatchQuality::Rare, 100, CatchLayer::Any),
    catch(items::HONEYFIN, CatchQuality::Uncommon, 50, CatchLayer::Any),
];

/// Dungeon rows.
pub const DUNGEON_CATCHES: &[CatchEntry] = &[
    catch(
        items::ALCHEMY_TABLE,
        CatchQuality::VeryRare,
        8,
        CatchLayer::Any,
    ),
    catch(
        items::BEWITCHING_TABLE,
        CatchQuality::VeryRare,
        8,
        CatchLayer::Any,
    ),
];

/// Catch rows of a biome, empty when not described yet.
#[must_use]
pub fn catch_table(biome: CatchBiome) -> &'static [CatchEntry] {
    match biome {
        CatchBiome::Pure => PURE_CATCHES,
        CatchBiome::Snow => SNOW_CATCHES,
        CatchBiome::Jungle => JUNGLE_CATCHES,
        CatchBiome::Ocean => OCEAN_CATCHES,
        CatchBiome::Corruption => CORRUPTION_CATCHES,
        CatchBiome::Crimson => CRIMSON_CATCHES,
        CatchBiome::Hallow => HALLOW_CATCHES,
        CatchBiome::Honey => HONEY_CATCHES,
        CatchBiome::Dungeon => DUNGEON_CATCHES,
        CatchBiome::Desert | CatchBiome::Mushroom | CatchBiome::Lava => &[],
    }
}

/// Picks one row for a successful catch, or `None` without a table.
///
/// Quality slots are rolled independently from rarest to most common; the
/// first triggered slot walks its rows in table order.
pub fn pick_catch(
    rng: &mut SplitMix64,
    fishing_power: u32,
    biome: CatchBiome,
    underground: bool,
) -> Option<u16> {
    let table = catch_table(biome);
    if table.is_empty() {
        return None;
    }
    for quality in [
        CatchQuality::ExtremelyRare,
        CatchQuality::VeryRare,
        CatchQuality::Rare,
        CatchQuality::Uncommon,
        CatchQuality::Common,
        CatchQuality::Plentiful,
    ] {
        let denominator = quality_denominator(quality, fishing_power);
        if denominator > 1 && !rng.next_u64().is_multiple_of(u64::from(denominator)) {
            continue;
        }
        for entry in table.iter().filter(|entry| entry.quality == quality) {
            if !underground && entry.layer == CatchLayer::Underground {
                continue;
            }
            if entry.chance >= 100 || (rng.next_u64() % 100) < u64::from(entry.chance) {
                return Some(entry.item);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::Tile;
    use terraria_core::time::DAY_LENGTH;

    fn context() -> FishingContext {
        FishingContext {
            time: DAY_LENGTH / 4.0,
            raining: false,
            cloudy: false,
            moon: MoonPhase::Full,
            blood_moon: false,
            water_tiles: OPTIMAL_WATER_TILES,
            liquid: LiquidKind::Water,
        }
    }

    #[test]
    fn the_clock_maps_day_and_night() {
        assert!((clock_hour(0.0) - 4.5).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH / 4.0) - 12.0).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH / 2.0) - 19.5).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH * 0.75) - 0.0).abs() < 0.001);
        assert!((clock_hour(DAY_LENGTH) - 4.5).abs() < 0.001);
    }

    #[test]
    fn time_multipliers_follow_the_windows() {
        assert!((time_multiplier(5.0) - 1.3).abs() < 0.001);
        assert!((time_multiplier(19.0) - 1.3).abs() < 0.001);
        assert!((time_multiplier(10.0) - 0.8).abs() < 0.001);
        assert!((time_multiplier(22.0) - 0.8).abs() < 0.001);
        assert!((time_multiplier(1.0) - 0.8).abs() < 0.001);
        assert!((time_multiplier(8.0) - 1.0).abs() < 0.001);
        assert!((time_multiplier(16.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn weather_multipliers_stack() {
        assert!((weather_multiplier(false, false) - 1.0).abs() < 0.001);
        assert!((weather_multiplier(true, false) - 1.2).abs() < 0.001);
        assert!((weather_multiplier(false, true) - 1.1).abs() < 0.001);
        assert!((weather_multiplier(true, true) - 1.32).abs() < 0.001);
    }

    #[test]
    fn moon_phases_cycle_every_eight_nights() {
        assert_eq!(MoonPhase::of_day(0), MoonPhase::Full);
        assert_eq!(MoonPhase::of_day(1), MoonPhase::Gibbous);
        assert_eq!(MoonPhase::of_day(2), MoonPhase::Quarter);
        assert_eq!(MoonPhase::of_day(3), MoonPhase::Crescent);
        assert_eq!(MoonPhase::of_day(4), MoonPhase::New);
        assert_eq!(MoonPhase::of_day(7), MoonPhase::Gibbous);
        assert_eq!(MoonPhase::of_day(8), MoonPhase::Full);
        assert!((MoonPhase::Full.multiplier() - 1.1).abs() < 0.001);
        assert!((MoonPhase::Gibbous.multiplier() - 1.05).abs() < 0.001);
        assert!((MoonPhase::Quarter.multiplier() - 1.0).abs() < 0.001);
        assert!((MoonPhase::Crescent.multiplier() - 0.95).abs() < 0.001);
        assert!((MoonPhase::New.multiplier() - 0.9).abs() < 0.001);
    }

    #[test]
    fn small_bodies_are_penalized() {
        assert!(!can_fish(MIN_WATER_TILES - 1, LiquidKind::Water));
        assert!(can_fish(MIN_WATER_TILES, LiquidKind::Water));
        assert!(!can_fish(MIN_HONEY_TILES - 1, LiquidKind::Honey));
        assert!(can_fish(MIN_HONEY_TILES, LiquidKind::Honey));
        assert!(!can_fish(1000, LiquidKind::Shimmer));
        assert!(!can_fish(1000, LiquidKind::Lava));
        assert!((size_factor(75, LiquidKind::Water) - 0.25).abs() < 0.001);
        assert!((size_factor(300, LiquidKind::Water) - 1.0).abs() < 0.001);
        assert!((size_factor(600, LiquidKind::Water) - 1.0).abs() < 0.001);
        assert!((size_factor(50, LiquidKind::Honey) - 0.25).abs() < 0.001);
        assert!((size_factor(200, LiquidKind::Honey) - 1.0).abs() < 0.001);
    }

    #[test]
    fn fishing_power_combines_gear_and_world() {
        let gear = FishingGear {
            rod: 100,
            bait: 25,
            ..FishingGear::default()
        };
        // Noon: x0.8; full moon: x1.1; 125 * 0.88 = 110.
        assert_eq!(fishing_power(gear, context()), 110);
        // The Chum Bucket bonus is added unscaled.
        let chummed = FishingGear { chum: 11, ..gear };
        assert_eq!(fishing_power(chummed, context()), 121);
        // A Blood Moon replaces the phase multiplier.
        let blood = FishingContext {
            moon: MoonPhase::New,
            blood_moon: true,
            ..context()
        };
        assert_eq!(fishing_power(gear, blood), 110);
        // Too little water gives no power at all.
        let dry = FishingContext {
            water_tiles: 10,
            ..context()
        };
        assert_eq!(fishing_power(gear, dry), 0);
    }

    #[test]
    fn the_catch_counter_grows_with_power() {
        assert!((catch_counter_gain(0) - 2.5).abs() < 0.001);
        assert!((catch_counter_gain(600) - 25.5).abs() < 0.001);
        assert!((catch_counter_gain(123) - 7.215).abs() < 0.001);
    }

    #[test]
    fn bite_chance_reaches_certainty() {
        assert!((bite_chance(0) - 37.5).abs() < 0.001);
        assert!((bite_chance(123) - 99.0).abs() < 0.001);
        assert!((bite_chance(125) - 100.0).abs() < 0.001);
        assert!((bite_chance(400) - 100.0).abs() < 0.001);
    }

    #[test]
    fn reel_window_and_consumption() {
        assert!((reel_time(50, 0) - 141.0).abs() < 0.001);
        assert!((reel_time(50, 149) - 290.0).abs() < 0.001);
        assert!((bait_loss_chance(0, false) - 1.0).abs() < 0.001);
        assert!((bait_loss_chance(6, false) - 0.5).abs() < 0.001);
        assert!((bait_loss_chance(6, true) - 1.0 / 3.0).abs() < 0.001);
        assert!((line_break_chance(false) - 1.0 / 7.0).abs() < 0.001);
        assert!((line_break_chance(true)).abs() < 0.001);
    }

    #[test]
    fn water_bodies_are_counted_by_flood_fill() {
        let mut world = World::new(20, 10).unwrap();
        for x in 5..10 {
            for y in 5..8 {
                world.set_tile(
                    x,
                    y,
                    Tile {
                        liquid: 255,
                        liquid_kind: LiquidKind::Water,
                        ..Tile::default()
                    },
                );
            }
        }
        assert_eq!(water_body_tiles(&world, 5, 5), 15);
        // Out of the pool there is no liquid.
        assert_eq!(water_body_tiles(&world, 0, 0), 0);
        // A separate kind is not connected.
        world.set_tile(
            15,
            5,
            Tile {
                liquid: 255,
                liquid_kind: LiquidKind::Honey,
                ..Tile::default()
            },
        );
        assert_eq!(water_body_tiles(&world, 15, 5), 1);
    }

    #[test]
    fn a_high_power_bobber_bites_quickly() {
        let mut bobber = Bobber::new(600, false, 7);
        bobber.cast();
        let mut bit = false;
        for _ in 0..40 {
            if bobber.update() == BobberEvent::Bite {
                bit = true;
                break;
            }
        }
        assert!(bit, "no bite at 100% chance");
        assert_eq!(bobber.state(), BobberState::Biting);
        assert!((2..=3).contains(&bobber.shakes()));
        assert!(bobber.reel_timer() > 0.0);
    }

    #[test]
    fn reeling_in_time_catches_the_fish() {
        for seed in 0..50 {
            let mut bobber = Bobber::new(600, true, seed);
            bobber.cast();
            while bobber.update() != BobberEvent::Bite {}
            assert_eq!(bobber.reel(), BobberEvent::Caught);
            assert_eq!(bobber.state(), BobberState::Caught);
        }
    }

    #[test]
    fn a_missed_bite_is_lost() {
        let mut bobber = Bobber::new(600, true, 3);
        bobber.cast();
        while bobber.update() != BobberEvent::Bite {}
        let mut lost = false;
        for _ in 0..2000 {
            if bobber.update() == BobberEvent::Lost {
                lost = true;
                break;
            }
        }
        assert!(lost, "the bite window never expired");
        assert_eq!(bobber.state(), BobberState::Lost);
    }

    #[test]
    fn the_line_snaps_without_a_high_test_line() {
        let mut snapped = false;
        for seed in 0..50 {
            let mut bobber = Bobber::new(600, false, seed);
            bobber.cast();
            while bobber.update() != BobberEvent::Bite {}
            if bobber.reel() == BobberEvent::Lost {
                snapped = true;
                break;
            }
        }
        assert!(snapped, "no seed snapped the line in 50 tries");
    }

    #[test]
    fn junk_needs_small_water_and_low_power() {
        assert!((junk_chance(0, true) - 0.9604).abs() < 0.001);
        assert!((junk_chance(24, true) - 0.25).abs() < 0.001);
        assert!((junk_chance(49, true)).abs() < 0.001);
        assert!((junk_chance(10, false)).abs() < 0.001);
    }

    #[test]
    fn quality_denominators_follow_power() {
        assert_eq!(quality_denominator(CatchQuality::Common, 75), 2);
        assert_eq!(quality_denominator(CatchQuality::Uncommon, 75), 4);
        assert_eq!(quality_denominator(CatchQuality::Rare, 75), 14);
        assert_eq!(quality_denominator(CatchQuality::VeryRare, 75), 30);
        assert_eq!(quality_denominator(CatchQuality::ExtremelyRare, 75), 60);
        assert_eq!(quality_denominator(CatchQuality::Common, 0), 150);
        assert_eq!(quality_denominator(CatchQuality::Plentiful, 0), 1);
        // At high power every slot bottoms out at its cap.
        assert_eq!(quality_denominator(CatchQuality::Common, 300), 2);
        assert_eq!(quality_denominator(CatchQuality::ExtremelyRare, 100_000), 6);
        assert_eq!(crate_denominator(false), 10);
        assert_eq!(crate_denominator(true), 4);
    }

    #[test]
    fn catches_cover_every_category() {
        let mut rng = SplitMix64::new(11);
        let (mut junk, mut crates) = (0, 0);
        for _ in 0..2000 {
            match catch_kind(&mut rng, 0, true, false) {
                CatchKind::Junk => junk += 1,
                CatchKind::Crate => crates += 1,
                CatchKind::Fish(_) => {}
            }
        }
        assert!(junk > 0, "no junk");
        assert!(crates > 0, "no crates");

        let mut rng = SplitMix64::new(12);
        let mut best = CatchQuality::Plentiful;
        for _ in 0..2000 {
            if let CatchKind::Fish(quality) = catch_kind(&mut rng, 300, false, true) {
                best = best.max(quality);
            }
        }
        assert!(best >= CatchQuality::Rare, "best was {best:?}");
    }

    #[test]
    fn crate_families_follow_the_biome() {
        assert_eq!(crate_type(CatchBiome::Jungle), CrateType::Jungle);
        assert_eq!(crate_type(CatchBiome::Corruption), CrateType::Corrupt);
        assert_eq!(crate_type(CatchBiome::Crimson), CrateType::Crimson);
        assert_eq!(crate_type(CatchBiome::Snow), CrateType::Frozen);
        assert_eq!(crate_type(CatchBiome::Desert), CrateType::Oasis);
        assert_eq!(crate_type(CatchBiome::Lava), CrateType::Obsidian);
        assert_eq!(crate_type(CatchBiome::Pure), CrateType::Wooden);
    }

    #[test]
    fn blood_moon_enemies_depend_on_progress() {
        let mut pre = SplitMix64::new(5);
        let mut hard = SplitMix64::new(5);
        let (mut pre_enemies, mut hard_enemies, mut dread) = (0, 0, 0);
        for _ in 0..2000 {
            if let Some(catch) = blood_moon_catch(&mut pre, false, false) {
                pre_enemies += 1;
                assert!(matches!(
                    catch,
                    BloodMoonCatch::ZombieMerman | BloodMoonCatch::WanderingEyeFish
                ));
            }
            match blood_moon_catch(&mut hard, true, false) {
                Some(BloodMoonCatch::Dreadnautilus) => {
                    dread += 1;
                    hard_enemies += 1;
                }
                Some(_) => hard_enemies += 1,
                None => {}
            }
        }
        assert!(pre_enemies > 0, "no pre-hardmode enemies");
        assert!(hard_enemies > 0, "no hardmode enemies");
        assert!(dread > 0, "no dreadnautilus");
        // The Chum Caster doubles the enemy rate.
        let mut plain = SplitMix64::new(9);
        let mut chum = SplitMix64::new(9);
        let mut plain_hits = 0;
        let mut chum_hits = 0;
        for _ in 0..3000 {
            plain_hits += usize::from(blood_moon_catch(&mut plain, true, false).is_some());
            chum_hits += usize::from(blood_moon_catch(&mut chum, true, true).is_some());
        }
        assert!(
            chum_hits > plain_hits + 200,
            "chum {chum_hits} vs plain {plain_hits}"
        );
    }

    #[test]
    fn fishing_items_are_known() {
        assert_eq!(pole_power(items::WOOD_FISHING_POLE), Some(5));
        assert_eq!(pole_power(items::GOLDEN_FISHING_ROD), Some(50));
        assert_eq!(pole_power(items::HOTLINE_FISHING_HOOK), Some(45));
        assert_eq!(pole_power(items::BASS), None);
        assert_eq!(bait_power(items::WORM), Some(25));
        assert_eq!(bait_power(items::BASS), None);
        assert_eq!(
            catch_item(CatchKind::Fish(CatchQuality::Plentiful)),
            items::BASS
        );
        assert_eq!(catch_item(CatchKind::Crate), items::WOODEN_CRATE);
        assert_eq!(catch_item(CatchKind::Junk), items::OLD_SHOE);
    }

    #[test]
    fn pure_catches_always_land_something() {
        let mut rng = SplitMix64::new(71);
        for _ in 0..500 {
            assert!(pick_catch(&mut rng, 0, CatchBiome::Pure, false).is_some());
        }
    }

    #[test]
    fn underground_rows_need_the_underground_layer() {
        let cave = [
            items::SPECULAR_FISH,
            items::ARMORED_CAVEFISH,
            items::ROCKFISH,
            items::STINKFISH,
            items::GOLDEN_CARP,
        ];
        let mut rng = SplitMix64::new(72);
        for _ in 0..2000 {
            let item = pick_catch(&mut rng, 100, CatchBiome::Pure, false).unwrap();
            assert!(!cave.contains(&item), "caught {item} on the surface");
        }
        let mut rng = SplitMix64::new(72);
        let mut saw = false;
        for _ in 0..2000 {
            let item = pick_catch(&mut rng, 100, CatchBiome::Pure, true).unwrap();
            if cave.contains(&item) {
                saw = true;
            }
        }
        assert!(saw, "no underground fish");
    }

    #[test]
    fn catch_tables_have_a_plentiful_row() {
        assert!(
            catch_table(CatchBiome::Pure)
                .iter()
                .any(|entry| entry.quality == CatchQuality::Plentiful && entry.chance == 100)
        );
    }

    #[test]
    fn biome_tables_only_yield_their_rows() {
        for (biome, table) in [
            (CatchBiome::Snow, SNOW_CATCHES),
            (CatchBiome::Jungle, JUNGLE_CATCHES),
            (CatchBiome::Ocean, OCEAN_CATCHES),
            (CatchBiome::Corruption, CORRUPTION_CATCHES),
            (CatchBiome::Crimson, CRIMSON_CATCHES),
            (CatchBiome::Hallow, HALLOW_CATCHES),
            (CatchBiome::Honey, HONEY_CATCHES),
            (CatchBiome::Dungeon, DUNGEON_CATCHES),
        ] {
            let mut rng = SplitMix64::new(81);
            let mut caught = 0;
            for _ in 0..2000 {
                if let Some(item) = pick_catch(&mut rng, 300, biome, false) {
                    assert!(
                        table.iter().any(|entry| entry.item == item),
                        "{biome:?}: unexpected {item}"
                    );
                    caught += 1;
                }
            }
            assert!(caught > 0, "{biome:?} never catches");
        }
    }

    #[test]
    fn every_quest_fish_is_listed() {
        assert_eq!(QUEST_FISH.len(), 41);
        let names: std::collections::BTreeSet<_> =
            QUEST_FISH.iter().map(|fish| fish.name).collect();
        assert_eq!(names.len(), 41, "duplicate quest fish");
        assert!(
            QUEST_FISH
                .iter()
                .any(|fish| fish.place == QuestPlace::Honey)
        );
    }

    #[test]
    fn daily_quests_skip_the_absent_evil_biome() {
        let mut rng = SplitMix64::new(21);
        for _ in 0..200 {
            let fish = daily_quest(&mut rng, true);
            assert_ne!(fish.place, QuestPlace::Crimson);
        }
        let mut rng = SplitMix64::new(21);
        for _ in 0..200 {
            let fish = daily_quest(&mut rng, false);
            assert_ne!(fish.place, QuestPlace::Corruption);
        }
        // The same seed gives the same quest.
        let mut a = SplitMix64::new(5);
        let mut b = SplitMix64::new(5);
        assert_eq!(daily_quest(&mut a, true), daily_quest(&mut b, true));
    }

    #[test]
    fn quests_advance_once_per_day() {
        let mut rng = SplitMix64::new(31);
        let mut quest = QuestState::new(4, &mut rng, true);
        assert_eq!(quest.day, 4);
        assert!(!quest.delivered);
        assert!(
            !quest.advance(4, &mut rng, true),
            "same day must not reroll"
        );
        assert!(quest.advance(5, &mut rng, true));
        assert_eq!(quest.day, 5);
    }

    #[test]
    fn a_quest_fish_is_delivered_once() {
        let mut rng = SplitMix64::new(32);
        let mut quest = QuestState::new(1, &mut rng, true);
        let item = quest_fish_item(quest.fish);
        assert_ne!(item, 0);
        assert!(quest.can_catch(&[]));
        assert!(!quest.can_catch(&[item]));
        assert!(!quest.deliver(&[]));
        assert!(quest.deliver(&[item]));
        assert!(quest.delivered);
        assert!(!quest.can_catch(&[]));
        assert!(!quest.deliver(&[item]), "delivered twice");
    }

    #[test]
    fn quest_items_and_rewards_are_mapped() {
        let unique: std::collections::BTreeSet<_> = QUEST_FISH_ITEMS.into_iter().collect();
        assert_eq!(unique.len(), 41);
        for (index, fish) in QUEST_FISH.iter().enumerate() {
            assert_eq!(quest_fish_item(*fish), QUEST_FISH_ITEMS[index]);
        }
        assert_eq!(FixedReward::FuzzyCarrot.item(), items::FUZZY_CARROT);
        assert_eq!(
            FixedReward::GoldenFishingRod.item(),
            items::GOLDEN_FISHING_ROD
        );
        assert_eq!(QuestBait::Master.item(), items::MASTER_BAIT);
        assert_eq!(bait_power(items::MASTER_BAIT), Some(50));
    }

    #[test]
    fn fixed_rewards_land_on_milestones() {
        assert_eq!(fixed_reward(4), None);
        assert_eq!(fixed_reward(5), Some(FixedReward::FuzzyCarrot));
        assert_eq!(fixed_reward(10), Some(FixedReward::AnglerHat));
        assert_eq!(fixed_reward(15), Some(FixedReward::AnglerVest));
        assert_eq!(fixed_reward(20), Some(FixedReward::AnglerPants));
        assert_eq!(fixed_reward(25), Some(FixedReward::BottomlessWaterBucket));
        assert_eq!(fixed_reward(30), Some(FixedReward::GoldenFishingRod));
        assert_eq!(fixed_reward(31), None);
    }

    #[test]
    fn coin_rewards_grow_and_scale() {
        assert_eq!(coin_units(0, 0), 1);
        assert_eq!(coin_units(100, 150), 33);
        assert_eq!(coin_reward(0, 0, false, false), 100);
        assert_eq!(coin_reward(0, 0, true, false), 200);
        assert_eq!(coin_reward(0, 0, true, true), 400);
        assert!(coin_units(100, 150) > coin_units(0, 0));
    }

    #[test]
    fn bait_rewards_cover_every_kind() {
        let mut rng = SplitMix64::new(41);
        let mut kinds = std::collections::BTreeSet::new();
        for _ in 0..500 {
            let (kind, count) = bait_reward(&mut rng);
            assert!((1..=7).contains(&count));
            kinds.insert(format!("{kind:?}"));
        }
        assert_eq!(kinds.len(), 3, "missing a bait kind: {kinds:?}");
    }

    #[test]
    fn angler_main_rewards_respect_conditions() {
        let mut rng = SplitMix64::new(51);
        let mut golden = 0;
        for _ in 0..5000 {
            if main_reward(100, true, &[], &mut rng) == MainReward::Item(items::GOLDEN_FISHING_ROD)
            {
                golden += 1;
            }
        }
        assert!(golden > 0, "no golden rod in 5000 draws");
        // Before the 76th quest the golden rod never appears.
        let mut rng = SplitMix64::new(52);
        for _ in 0..5000 {
            assert_ne!(
                main_reward(10, true, &[], &mut rng),
                MainReward::Item(items::GOLDEN_FISHING_ROD)
            );
        }
    }

    #[test]
    fn owned_accessories_are_never_rewarded() {
        let mut rng = SplitMix64::new(53);
        for _ in 0..5000 {
            if let MainReward::Item(item) = main_reward(50, true, &ACCESSORY_POOL, &mut rng) {
                assert!(!ACCESSORY_POOL.contains(&item));
            }
        }
    }

    #[test]
    fn potion_fallback_comes_in_twos_to_fives() {
        let mut rng = SplitMix64::new(54);
        let mut saw = false;
        for _ in 0..2000 {
            if let MainReward::Potions(_, count) = main_reward(0, false, &ACCESSORY_POOL, &mut rng)
            {
                assert!((2..=5).contains(&count));
                saw = true;
            }
        }
        assert!(saw, "no potion fallback");
    }
}
