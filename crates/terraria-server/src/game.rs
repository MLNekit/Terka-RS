//! Server-owned world state and fixed-step simulation.

use std::collections::BTreeMap;

use terraria_core::{LiquidKind, Rect, SplitMix64, Tile};
use terraria_entities::buffs::BuffKind;
use terraria_entities::collision::{CollisionKind, TileRegistry, collision_kind};
use terraria_entities::drop::ItemDrop;
use terraria_entities::inventory::Inventory;
use terraria_entities::item::{ItemRegistry, ItemStack};
use terraria_entities::npc::town::{House, MUSHROOM_BIOME_TILES, find_house, mushroom_tiles};
use terraria_entities::npc::{Npc, NpcType, TURRETS_PER_ENGINEER};
use terraria_entities::player::{Input, Player};
use terraria_entities::projectile::{Projectile, ProjectileType};
use terraria_net::item_sync::ItemSync;
use terraria_net::npc_sync::NpcSync;
use terraria_world::door::{DOOR_CLOSED, open_door_tiles};
use terraria_world::world::World;

const INVENTORY_SLOTS: usize = 50;
const DEFAULT_DROP_LIFETIME: f32 = 300.0;
const SERVANT_INTERVAL: f32 = 3.0;
const MAX_NPCS: usize = 100;
/// Distance in pixels beyond which ordinary enemies despawn.
const DESPAWN_RANGE: f32 = 100.0 * 16.0;
/// Distance between worm segments in pixels.
const WORM_SPACING: f32 = 20.0;
/// Maximum body segments spawned with one worm (World Feeder has over 20).
const MAX_WORM_SEGMENTS: u16 = 26;
/// Seconds between natural enemy spawns.
const SPAWN_INTERVAL: f32 = 2.0;
/// Seconds between town NPC move-in checks.
const TOWN_CHECK_INTERVAL: f32 = 5.0;
/// Tiles around a house scanned for its biome.
const MUSHROOM_MARGIN: usize = 12;
/// Seconds between invasion spawns.
const INVASION_SPAWN_INTERVAL: f32 = 1.0;
/// Seconds a dead player waits before respawning.
const PLAYER_RESPAWN_DELAY: f32 = 3.0;
/// Tile size in world pixels.
const TILE: f32 = 16.0;
/// Horizontal spawn distance from the player in pixels.
const SPAWN_DISTANCE: f32 = 24.0 * 16.0;
/// Vertical search radius around the player when spawning, in tiles.
const SPAWN_SCAN_TILES: i32 = 20;
/// Enemies in a forest during the day.
const FOREST_DAY: [NpcType; 4] = [
    NpcType::Slime,
    NpcType::Bunny,
    NpcType::Bird,
    NpcType::Squirrel,
];
/// Enemies in a forest at night.
// The Wraith and Werewolf are Hardmode-only in the original; Hardmode is not
// modelled by the spawn tables yet.
const FOREST_NIGHT: [NpcType; 7] = [
    NpcType::Zombie,
    NpcType::DemonEye,
    NpcType::Wraith,
    NpcType::Werewolf,
    NpcType::PossessedArmor,
    NpcType::WanderingEye,
    // The Hallow in the original; biome not modelled yet.
    NpcType::Gastropod,
];
/// Enemies in a desert during the day.
// The Sand Elemental is Hardmode and Sandstorm-only in the original; neither
// is modelled yet.
const DESERT_DAY: [NpcType; 5] = [
    NpcType::Vulture,
    NpcType::Slime,
    NpcType::Antlion,
    NpcType::SandElemental,
    // Sandstorm in the original; the sandstorm is not modelled yet.
    NpcType::SandShark,
];
/// Enemies during a blood moon, regardless of biome.
const BLOOD_MOON: [NpcType; 6] = [
    NpcType::BloodZombie,
    NpcType::Drippler,
    NpcType::DemonEye,
    NpcType::Clown,
    // Fishing enemies in the original; the Blood Moon table stands in for
    // them.
    NpcType::ZombieMerman,
    NpcType::WanderingEyeFish,
];
/// Enemies during a solar eclipse, regardless of biome.
const SOLAR_ECLIPSE: [NpcType; 15] = [
    NpcType::Mothron,
    NpcType::Vampire,
    NpcType::Vampire,
    NpcType::Frankenstein,
    NpcType::SwampThing,
    NpcType::Nailhead,
    NpcType::Psycho,
    NpcType::Reaper,
    NpcType::Butcher,
    NpcType::DeadlySphere,
    NpcType::DrManFly,
    NpcType::Possessed,
    NpcType::Eyezor,
    NpcType::Fritz,
    NpcType::CreatureFromTheDeep,
];
/// Enemies spawned by a goblin invasion.
const GOBLIN_ENEMIES: [NpcType; 6] = [
    NpcType::Goblin,
    NpcType::GoblinSorcerer,
    NpcType::GoblinWarlock,
    NpcType::GoblinArcher,
    NpcType::GoblinThief,
    NpcType::GoblinWarrior,
];
/// Enemies spawned by a Pumpkin Moon.
const PUMPKIN_MOON_ENEMIES: [NpcType; 5] = [
    NpcType::Scarecrow,
    NpcType::Hellhound,
    NpcType::Poltergeist,
    NpcType::MourningWood,
    NpcType::HeadlessHorseman,
];
/// Enemies spawned by a Frost Moon.
const FROST_MOON_ENEMIES: [NpcType; 10] = [
    NpcType::ZombieElf,
    NpcType::GingerbreadMan,
    NpcType::Yeti,
    NpcType::Nutcracker,
    NpcType::Krampus,
    NpcType::ElfArcher,
    NpcType::PresentMimic,
    NpcType::SantaNK1,
    NpcType::Flocko,
    NpcType::ElfCopter,
];
/// Enemies spawned by a Pirate Invasion.
const PIRATE_ENEMIES: [NpcType; 6] = [
    NpcType::PirateDeckhand,
    NpcType::PirateCorsair,
    NpcType::PirateCaptain,
    NpcType::Parrot,
    NpcType::PirateCrossbower,
    NpcType::PirateDeadeye,
];
/// Enemies spawned by Martian Madness.
const MARTIAN_MADNESS_ENEMIES: [NpcType; 9] = [
    NpcType::MartianDrone,
    NpcType::MartianOfficer,
    NpcType::Gigazapper,
    NpcType::MartianWalker,
    NpcType::Scutlix,
    NpcType::GrayGrunt,
    NpcType::MartianEngineer,
    NpcType::RayGunner,
    NpcType::BrainScrambler,
];
/// Enemies in a desert at night.
const DESERT_NIGHT: [NpcType; 4] = [
    NpcType::Vulture,
    NpcType::Zombie,
    NpcType::SandElemental,
    NpcType::SandShark,
];
/// Enemies in a snow biome during the day.
const SNOW_DAY: [NpcType; 2] = [NpcType::IceSlime, NpcType::Slime];
/// Enemies in a snow biome at night.
// The Ice Elemental and Ice Golem are Hardmode-only in the original; Hardmode is not modelled yet.
const SNOW_NIGHT: [NpcType; 5] = [
    NpcType::Zombie,
    NpcType::DemonEye,
    NpcType::IceElemental,
    NpcType::IceGolem,
    NpcType::Wolf,
];
/// Enemies in a jungle during the day.
// The Derpling is Hardmode-only in the original; Hardmode is not modelled yet.
const JUNGLE_DAY: [NpcType; 4] = [
    NpcType::Hornet,
    NpcType::Slime,
    NpcType::Derpling,
    NpcType::JungleBat,
];
/// Enemies in a jungle at night.
const JUNGLE_NIGHT: [NpcType; 3] = [NpcType::Hornet, NpcType::DemonEye, NpcType::JungleBat];
/// Enemies that spawn underground.
// The Face Monster is Crimson-only in the original; Crimson is not a
// modelled biome yet, so it joins the underground roster.
const UNDERGROUND: [NpcType; 144] = [
    NpcType::CaveBat,
    NpcType::Slime,
    NpcType::Hornet,
    NpcType::Skeleton,
    NpcType::SkeletonArcher,
    NpcType::DarkCaster,
    NpcType::GiantWormHead,
    NpcType::FaceMonster,
    NpcType::WallCreeper,
    NpcType::BloodCrawler,
    NpcType::ManEater,
    NpcType::DevourerHead,
    NpcType::EaterOfSouls,
    NpcType::WorldFeederHead,
    NpcType::Corruptor,
    NpcType::MotherSlime,
    NpcType::Piranha,
    NpcType::BoneSerpentHead,
    NpcType::Crimera,
    NpcType::LostGirl,
    NpcType::GiantTortoise,
    NpcType::IceTortoise,
    NpcType::Mimic,
    NpcType::BlueJellyfish,
    NpcType::GreenJellyfish,
    NpcType::FireImp,
    NpcType::Shark,
    NpcType::GiantBat,
    NpcType::LavaSlime,
    NpcType::Medusa,
    NpcType::WyvernHead,
    // Post-Plantera in the original; progression gating is not modelled yet.
    NpcType::Necromancer,
    // Marble Cave in the original; biome not modelled yet.
    NpcType::Hoplite,
    // Granite Cave in the original; biome not modelled yet.
    NpcType::GraniteElemental,
    NpcType::CursedSkull,
    // Ice biome plus Corruption/Crimson/Hallow in the original; those
    // conditions are not modelled yet.
    NpcType::PigronCorruption,
    NpcType::PigronHallow,
    NpcType::PigronCrimson,
    // Post-Plantera Dungeon in the original; gating is not modelled yet.
    NpcType::Paladin,
    NpcType::BoneLee,
    NpcType::BlueArmoredBones,
    NpcType::MaceBlueArmoredBones,
    NpcType::SwordBlueArmoredBones,
    NpcType::NoPantsBlueArmoredBones,
    NpcType::RustyArmoredBonesAxe,
    NpcType::RustyArmoredBonesFlail,
    NpcType::RustyArmoredBonesSword,
    NpcType::RustyArmoredBonesNoArmor,
    NpcType::HellArmoredBones,
    NpcType::HellArmoredBonesSpikeShield,
    NpcType::HellArmoredBonesMace,
    NpcType::HellArmoredBonesSword,
    // Cavern in the original; the Crawdad/Shelly/Salamander exclusivity is
    // not modelled.
    NpcType::GiantShelly,
    NpcType::GiantShellyOrange,
    NpcType::Crawdad,
    NpcType::CrawdadBlue,
    NpcType::SandPoacher,
    NpcType::RaggedCaster,
    NpcType::RaggedCasterOpenCoat,
    NpcType::SkeletonCommando,
    NpcType::SkeletonSniper,
    NpcType::TacticalSkeleton,
    NpcType::DiabolistRed,
    NpcType::DiabolistWhite,
    // Dungeon skeletons; the Dungeon is part of the generic underground
    // roster in this prototype.
    NpcType::AngryBones,
    NpcType::BigAngryBones,
    NpcType::BigMuscleBones,
    NpcType::BigHelmetBones,
    // Underground Desert in the original; biome not modelled yet.
    NpcType::DesertSpirit,
    NpcType::LamiaLight,
    NpcType::LamiaDark,
    NpcType::Ghoul,
    NpcType::VileGhoul,
    NpcType::TaintedGhoul,
    NpcType::DreamerGhoul,
    // Meteorite biome in the original; biome not modelled yet.
    NpcType::MeteorHead,
    NpcType::Mummy,
    NpcType::DarkMummy,
    NpcType::LightMummy,
    NpcType::BloodMummy,
    NpcType::AntlionCharger,
    NpcType::GiantAntlionCharger,
    // The nine original variants differ only in palette.
    NpcType::Salamander,
    NpcType::GiantCursedSkull,
    NpcType::Basilisk,
    NpcType::DuneSplicerHead,
    NpcType::AntlionSwarmer,
    NpcType::GiantAntlionSwarmer,
    NpcType::TombCrawlerHead,
    NpcType::Herpling,
    NpcType::Moth,
    NpcType::Bee,
    NpcType::SmallBee,
    NpcType::BlackRecluse,
    NpcType::JungleCreeper,
    NpcType::MossHornet,
    NpcType::AngryTrapper,
    NpcType::Arapaima,
    NpcType::Goldfish,
    NpcType::CorruptGoldfish,
    NpcType::ViciousGoldfish,
    NpcType::RuneWizard,
    NpcType::Tim,
    // Ocean in the original; water biomes are not modelled.
    NpcType::Pufferfish,
    NpcType::AnglerFish,
    NpcType::PinkJellyfish,
    NpcType::FungoFish,
    NpcType::BloodJelly,
    NpcType::Orca,
    NpcType::Demon,
    NpcType::VoodooDemon,
    NpcType::RedDevil,
    NpcType::Hellbat,
    NpcType::LavaBat,
    NpcType::IceBat,
    NpcType::SpikedJungleSlime,
    NpcType::SporeBat,
    NpcType::UndeadMiner,
    NpcType::PossessedArmor,
    NpcType::ArmoredSkeleton,
    NpcType::BloodFeeder,
    // Underground Crimson in the original; biome not modelled yet.
    NpcType::IchorSticker,
    NpcType::FloatyGross,
    // Glowing Mushroom biome in the original; biome not modelled yet.
    NpcType::FungiBulb,
    // Corruption in the original; biome not modelled yet.
    NpcType::CorruptSlime,
    // Glowing Mushroom biome in the original; biome not modelled yet.
    NpcType::MushiLadybug,
    NpcType::AnomuraFungus,
    NpcType::GiantFungiBulb,
    // Corruption in the original; biome not modelled yet.
    NpcType::Clinger,
    // Glowing Mushroom biome in the original; biome not modelled yet.
    NpcType::SporeZombie,
    NpcType::HatSporeZombie,
    // Jungle Temple in the original; biome not modelled yet.
    NpcType::Lihzahrd,
    NpcType::LihzahrdCrawler,
    // Granite Cave in the original; biome not modelled yet.
    NpcType::GraniteGolem,
    // Ocean in the original; biome not modelled yet.
    NpcType::Squid,
    NpcType::SeaSnail,
    // Jungle Temple in the original; biome not modelled yet.
    NpcType::FlyingSnake,
    // Cavern, Ice cavern and Underground Jungle in the original.
    NpcType::CochinealBeetle,
    NpcType::CyanBeetle,
    NpcType::LacBeetle,
    // Underground Crimson in the original; biome not modelled yet.
    NpcType::Crimslime,
    // Underground Corruption in the original; biome not modelled yet.
    NpcType::ToxicSludge,
    // Underground Snow in the original; biome not modelled yet.
    NpcType::SpikedIceSlime,
    NpcType::SnowFlinx,
];
/// Damage of a Desert Spirit's Curse burst.
const DESERT_CURSE_DAMAGE: i32 = 60;
/// Radius of the curse burst in pixels (unconfirmed).
const DESERT_CURSE_RADIUS: f32 = 40.0;
/// Damage of a Skeleton Commando rocket explosion.
const ROCKET_DAMAGE: i32 = 120;
/// Block id of sand.
const BLOCK_SAND: u16 = 53;
/// Damage of a Clown's Happy Bomb explosion.
const HAPPY_BOMB_DAMAGE: i32 = 120;
/// Damage of the gas cloud left by a Dr. Man Fly flask (project value).
const TOXIC_GAS_DAMAGE: i32 = 60;
/// Block id of grass.
const BLOCK_GRASS: u16 = 2;
/// Block id of snow.
const BLOCK_SNOW: u16 = 147;
/// Block id of ice.
const BLOCK_ICE: u16 = 161;
/// Block id of jungle grass.
const BLOCK_JUNGLE_GRASS: u16 = 60;

/// Rough biome around the first player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Biome {
    /// Grass and dirt.
    Forest,
    /// Sand.
    Desert,
    /// Snow and ice.
    Snow,
    /// Jungle grass.
    Jungle,
    /// Below the surface layer.
    Underground,
}

/// Whether a kind is Hardmode-only in the original.
///
/// First pass from the per-NPC specs; extend as more are described.
#[must_use]
pub fn requires_hardmode(kind: NpcType) -> bool {
    kind.hardmode()
}

/// Enemy table for a biome and time of day.
fn enemy_table(biome: Biome, night: bool) -> &'static [NpcType] {
    match (biome, night) {
        (Biome::Underground, _) => &UNDERGROUND,
        (Biome::Desert, true) => &DESERT_NIGHT,
        (Biome::Desert, false) => &DESERT_DAY,
        (Biome::Snow, true) => &SNOW_NIGHT,
        (Biome::Snow, false) => &SNOW_DAY,
        (Biome::Jungle, true) => &JUNGLE_NIGHT,
        (Biome::Jungle, false) => &JUNGLE_DAY,
        (Biome::Forest, true) => &FOREST_NIGHT,
        (Biome::Forest, false) => &FOREST_DAY,
    }
}

/// Distance from a Prime head to each orbiting arm.
const PRIME_ARM_RADIUS: f32 = 70.0;
/// Angular speed of Prime arms, radians per second.
const PRIME_ARM_SPIN: f32 = 1.6;
/// Quarter-turn offsets of the four Prime arms.
const ARM_OFFSETS: [f32; 4] = [
    0.0,
    std::f32::consts::FRAC_PI_2,
    std::f32::consts::PI,
    3.0 * std::f32::consts::FRAC_PI_2,
];

/// One worm: a head, its ordered body segments and a shared health pool.
#[derive(Debug, Clone)]
struct WormState {
    head: u16,
    /// Type spawned when the worm splits into a new head.
    head_kind: NpcType,
    /// Segment ids ordered from the head backwards.
    segments: Vec<u16>,
    life: i32,
    max_life: i32,
}

/// Kind of wave event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvasionKind {
    /// Goblin invasion.
    Goblin,
    /// Pumpkin Moon.
    PumpkinMoon,
    /// Frost Moon.
    FrostMoon,
    /// Pirate Invasion.
    Pirate,
    /// Martian Madness.
    MartianMadness,
}

impl InvasionKind {
    /// Last wave of the event.
    fn waves(self) -> u8 {
        match self {
            Self::Goblin => 3,
            Self::PumpkinMoon | Self::Pirate | Self::MartianMadness => 5,
            Self::FrostMoon => 6,
        }
    }

    /// Kills needed for the first wave.
    fn first_required(self) -> u16 {
        match self {
            Self::Goblin => 4,
            Self::PumpkinMoon | Self::Pirate | Self::MartianMadness => 5,
            Self::FrostMoon => 6,
        }
    }

    /// Extra kills needed per later wave.
    fn required_step(self) -> u16 {
        match self {
            Self::Goblin => 3,
            Self::PumpkinMoon | Self::Pirate | Self::MartianMadness => 4,
            Self::FrostMoon => 5,
        }
    }

    /// Enemies spawned during the event.
    fn enemies(self) -> &'static [NpcType] {
        match self {
            Self::Goblin => &GOBLIN_ENEMIES,
            Self::PumpkinMoon => &PUMPKIN_MOON_ENEMIES,
            Self::FrostMoon => &FROST_MOON_ENEMIES,
            Self::Pirate => &PIRATE_ENEMIES,
            Self::MartianMadness => &MARTIAN_MADNESS_ENEMIES,
        }
    }

    /// Event boss that joins from the third wave, if any.
    fn boss(self) -> Option<NpcType> {
        match self {
            Self::Goblin => None,
            Self::PumpkinMoon => Some(NpcType::Pumpking),
            Self::FrostMoon => Some(NpcType::IceQueen),
            Self::Pirate => Some(NpcType::FlyingDutchman),
            Self::MartianMadness => Some(NpcType::MartianSaucer),
        }
    }

    /// Whether a dying NPC counts toward the event.
    fn counts_death(self, id: u16) -> bool {
        self.boss().is_some_and(|boss| boss.id() == id)
            || self.enemies().iter().any(|kind| kind.id() == id)
    }
}

/// A wave event in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invasion {
    /// Event kind.
    pub kind: InvasionKind,
    /// Current wave, starting at 1.
    pub wave: u8,
    /// Kills needed to finish the wave.
    pub required: u16,
    /// Kills so far in the wave.
    pub kills: u16,
}

/// One Skeletron Prime: its head and the arms orbiting it.
#[derive(Debug, Clone)]
struct PrimeArms {
    head: u16,
    arms: Vec<u16>,
    angle: f32,
}

/// A mount and its rider, linked by net id.
#[derive(Debug, Clone, Copy)]
struct MountPair {
    mount: u16,
    rider: u16,
}

/// A running wire timer found at world load.
struct WireTimer {
    position: (usize, usize),
    remaining: f32,
    period: f32,
}

/// A pressure plate stepped on by a player.
struct PlateTrigger {
    slot: u8,
    plate: (usize, usize),
    center: (f32, f32),
}

struct ServerPlayer {
    player: Player,
    inventory: Inventory,
    input: Input,
    respawn_timer: f32,
    /// Seconds until pressure plates can trigger again.
    wire_timer: f32,
}

/// Server-owned hostile projectile from a boss attack.
#[derive(Debug, Clone, Copy)]
pub struct Hazard {
    /// Network id, negative to stay clear of player projectile ids.
    pub net_id: i16,
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Horizontal velocity.
    pub vx: f32,
    /// Vertical velocity.
    pub vy: f32,
    /// Hitbox width.
    pub width: f32,
    /// Hitbox height.
    pub height: f32,
    /// Damage on contact.
    pub damage: i32,
    /// Projectile kind for rendering and sync.
    pub kind: ProjectileType,
    /// Debuff applied on a successful hit.
    pub debuff: Option<(BuffKind, f32)>,
    /// Downward acceleration in pixels per second squared; 0 for straight shots.
    pub gravity: f32,
    /// Remaining lifetime.
    pub life: f32,
    /// Whether the hazard hurts enemies instead of players.
    pub friendly: bool,
    /// Net id of the NPC that owns a friendly hazard.
    pub owner_npc: Option<u16>,
}

impl Hazard {
    /// Hitbox.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }
}

/// Rain cycle of a session.
///
/// The original randomizes rain at runtime and saves only the current state;
/// this reproduces the cycle deterministically from a seed.
#[derive(Debug, Clone)]
pub struct Weather {
    raining: bool,
    intensity: f32,
    target: f32,
    timer: f32,
    wind: f32,
    wind_target: f32,
    wind_timer: f32,
    rng: SplitMix64,
}

impl Weather {
    /// Bounds of a dry spell, in seconds.
    const DRY: (f32, f32) = (120.0, 600.0);
    /// Bounds of a rain spell, in seconds.
    const WET: (f32, f32) = (60.0, 300.0);

    /// Starts a dry spell.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            raining: false,
            intensity: 0.0,
            target: 0.0,
            timer: Self::DRY.0,
            wind: 0.0,
            wind_target: 0.0,
            wind_timer: 0.0,
            rng: SplitMix64::new(seed),
        }
    }

    /// Current wind speed, positive to the right.
    #[must_use]
    pub fn wind(&self) -> f32 {
        self.wind
    }

    /// Current rain intensity in `0..=1`.
    #[must_use]
    pub fn intensity(&self) -> f32 {
        self.intensity
    }

    /// Whether it is raining.
    #[must_use]
    pub fn is_raining(&self) -> bool {
        self.raining
    }

    fn span(&mut self, (low, high): (f32, f32)) -> f32 {
        low + (high - low) * self.rng.next_f32()
    }

    /// Advances the weather by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.timer -= dt;
        if self.timer <= 0.0 {
            if self.raining {
                self.raining = false;
                self.target = 0.0;
                self.timer = self.span(Self::DRY);
            } else {
                self.raining = true;
                self.target = 0.3 + 0.7 * self.rng.next_f32();
                self.timer = self.span(Self::WET);
            }
        }
        let step = (self.target - self.intensity) * (dt * 0.5).min(1.0);
        self.intensity = (self.intensity + step).clamp(0.0, 1.0);
        // The wind wanders between -1 and 1, picking a new target every so often.
        self.wind_timer -= dt;
        if self.wind_timer <= 0.0 {
            self.wind_target = self.rng.next_f32() * 2.0 - 1.0;
            self.wind_timer = 20.0 + self.rng.next_f32() * 60.0;
        }
        self.wind += (self.wind_target - self.wind) * (dt * 0.05).min(1.0);
    }
}

/// Server-owned simulation state.
// Independent flags: spawn toggle plus day/night event latches.
#[allow(clippy::struct_excessive_bools)]
pub struct GameState {
    world: World,
    tile_registry: TileRegistry,
    players: BTreeMap<u8, ServerPlayer>,
    npcs: Vec<Npc>,
    projectiles: Vec<Projectile>,
    drops: Vec<ItemDrop>,
    hazards: Vec<Hazard>,
    item_registry: ItemRegistry,
    drop_lifetime: f32,
    next_drop_id: i16,
    next_hazard_id: i16,
    worms: Vec<WormState>,
    prime_arms: Vec<PrimeArms>,
    mounts: Vec<MountPair>,
    invasion: Option<Invasion>,
    invasion_spawn_timer: f32,
    wire_timers: Vec<WireTimer>,
    blood_moon: bool,
    was_night: bool,
    solar_eclipse: bool,
    was_day: bool,
    hardmode: bool,
    creeper_owner: BTreeMap<u16, u16>,
    next_npc_id: u16,
    servant_timer: f32,
    boss_volley: u8,
    spawning: bool,
    spawn_timer: f32,
    town_timer: f32,
    spawn_rng: SplitMix64,
    time: f32,
    weather: Weather,
    frame_important: Vec<u8>,
    spawn_point: (f32, f32),
    pending_tile_edits: Vec<(usize, usize)>,
}

impl GameState {
    /// Creates an empty simulation over `world`.
    #[must_use]
    pub fn new(world: World, tile_registry: TileRegistry) -> Self {
        let wire_timers = scan_wire_timers(&world);
        Self {
            world,
            tile_registry,
            players: BTreeMap::new(),
            npcs: Vec::new(),
            projectiles: Vec::new(),
            drops: Vec::new(),
            hazards: Vec::new(),
            item_registry: ItemRegistry::default(),
            drop_lifetime: DEFAULT_DROP_LIFETIME,
            next_drop_id: 1,
            next_hazard_id: 1,
            worms: Vec::new(),
            prime_arms: Vec::new(),
            mounts: Vec::new(),
            invasion: None,
            invasion_spawn_timer: 0.0,
            wire_timers,
            blood_moon: false,
            was_night: false,
            solar_eclipse: false,
            was_day: false,
            hardmode: false,
            creeper_owner: BTreeMap::new(),
            next_npc_id: 1,
            servant_timer: SERVANT_INTERVAL,
            boss_volley: 0,
            spawning: false,
            spawn_timer: SPAWN_INTERVAL,
            town_timer: TOWN_CHECK_INTERVAL,
            spawn_rng: SplitMix64::new(0x5EED_5EED_5EED_5EED),
            time: 0.0,
            weather: Weather::new(0x5EED_1234_5678_9ABC),
            frame_important: Vec::new(),
            spawn_point: (0.0, 0.0),
            pending_tile_edits: Vec::new(),
        }
    }

    /// World.
    #[must_use]
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Mutable world for authoritative edits.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Tile frame-important bitset used for network encoding.
    #[must_use]
    pub fn frame_important(&self) -> &[u8] {
        &self.frame_important
    }

    /// Replaces the frame-important bitset.
    pub fn set_frame_important(&mut self, bitset: Vec<u8>) {
        self.frame_important = bitset;
    }

    /// Accumulated simulation time.
    #[must_use]
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Overrides the simulation clock (time of day).
    pub fn set_time(&mut self, time: f32) {
        self.time = time.max(0.0);
    }

    /// Current weather.
    #[must_use]
    pub fn weather(&self) -> &Weather {
        &self.weather
    }

    /// Sets where dead players respawn.
    pub fn set_spawn_point(&mut self, x: f32, y: f32) {
        self.spawn_point = (x, y);
    }

    /// Player respawn point.
    #[must_use]
    pub fn spawn_point(&self) -> (f32, f32) {
        self.spawn_point
    }

    /// Adds or replaces a player slot.
    pub fn add_player(&mut self, slot: u8, player: Player) -> Option<Player> {
        let inventory = Inventory::try_new(INVENTORY_SLOTS).ok()?;
        self.players
            .insert(
                slot,
                ServerPlayer {
                    player,
                    inventory,
                    input: Input::default(),
                    respawn_timer: 0.0,
                    wire_timer: 0.0,
                },
            )
            .map(|old| old.player)
    }

    /// Removes a player slot.
    pub fn remove_player(&mut self, slot: u8) -> Option<Player> {
        self.players.remove(&slot).map(|entry| entry.player)
    }

    /// Player by slot.
    #[must_use]
    pub fn player(&self, slot: u8) -> Option<&Player> {
        self.players.get(&slot).map(|entry| &entry.player)
    }

    /// Mutable player by slot.
    pub fn player_mut(&mut self, slot: u8) -> Option<&mut Player> {
        self.players.get_mut(&slot).map(|entry| &mut entry.player)
    }

    /// Sets the input applied to a player slot on the next tick.
    pub fn set_player_input(&mut self, slot: u8, input: Input) {
        if let Some(entry) = self.players.get_mut(&slot) {
            entry.input = input;
        }
    }

    /// Enables or disables natural enemy spawning.
    pub fn set_spawning(&mut self, spawning: bool) {
        self.spawning = spawning;
    }

    /// Whether natural enemy spawning is enabled.
    #[must_use]
    pub fn spawning(&self) -> bool {
        self.spawning
    }

    /// Whether the world is in Hardmode.
    #[must_use]
    pub fn hardmode(&self) -> bool {
        self.hardmode
    }

    /// Enters or leaves Hardmode (the original switches on Wall of Flesh).
    pub fn set_hardmode(&mut self, hardmode: bool) {
        self.hardmode = hardmode;
    }

    /// Types from `table` that may spawn now.
    ///
    /// Hardmode-only enemies are filtered out before Hardmode; a table made
    /// only of them is kept as is.
    #[must_use]
    pub fn allowed_spawns(&self, table: &[NpcType]) -> Vec<NpcType> {
        if self.hardmode {
            return table.to_vec();
        }
        let allowed: Vec<NpcType> = table
            .iter()
            .copied()
            .filter(|kind| !requires_hardmode(*kind))
            .collect();
        if allowed.is_empty() {
            table.to_vec()
        } else {
            allowed
        }
    }

    fn spawn_enemies(&mut self, dt: f32) {
        if !self.spawning {
            return;
        }
        self.spawn_timer -= dt;
        if self.spawn_timer > 0.0 {
            return;
        }
        self.spawn_timer = if self.blood_moon || self.solar_eclipse {
            SPAWN_INTERVAL / 3.0
        } else {
            SPAWN_INTERVAL
        };
        self.try_spawn_enemy();
    }

    /// Spawns one enemy near the first player, if there is room and ground.
    fn try_spawn_enemy(&mut self) {
        if self.npcs.len() >= MAX_NPCS {
            return;
        }
        let Some((target_x, target_y)) = self
            .players
            .values()
            .next()
            .map(|entry| entry.player.center())
        else {
            return;
        };
        let kind = self.enemy_type();
        let height = kind.spawn(0.0, 0.0).height();
        let side = if self.spawn_rng.next_u64() & 1 == 0 {
            -1.0
        } else {
            1.0
        };
        let world_width = u16::try_from(self.world.width()).map_or(0.0, f32::from) * TILE;
        let x = (target_x + side * SPAWN_DISTANCE).clamp(0.0, (world_width - 32.0).max(0.0));
        let Some((x, y)) = self.find_spawn_spot(x, target_y, height) else {
            return;
        };
        // Segmented enemies spawn as one chain with a shared pool.
        match kind {
            NpcType::GiantWormHead => {
                self.add_giant_worm(x, y);
            }
            NpcType::DevourerHead => {
                self.add_devourer(x, y);
            }
            NpcType::WorldFeederHead => {
                self.add_world_feeder(x, y);
            }
            NpcType::WyvernHead => {
                self.add_wyvern(x, y);
            }
            NpcType::BoneSerpentHead => {
                self.add_bone_serpent(x, y);
            }
            NpcType::DuneSplicerHead => {
                self.add_dune_splicer(x, y);
            }
            NpcType::TombCrawlerHead => {
                self.add_tomb_crawler(x, y);
            }
            _ => {
                self.add_npc(kind.spawn(x, y));
            }
        }
    }

    /// Picks an enemy for the current depth and time of day.
    fn enemy_type(&mut self) -> NpcType {
        let table = if self.blood_moon {
            &BLOOD_MOON
        } else if self.solar_eclipse {
            &SOLAR_ECLIPSE
        } else {
            enemy_table(self.biome(), self.is_night())
        };
        let mut pool = self.allowed_spawns(table);
        // Rain brings Angry Nimbus to the surface; a blizzard replaces it in
        // the Snow biome.
        if !self.blood_moon
            && !self.solar_eclipse
            && self.hardmode
            && self.weather.is_raining()
            && !matches!(self.biome(), Biome::Underground | Biome::Snow)
        {
            pool.push(NpcType::AngryNimbus);
        }
        // Umbrella Slimes also appear on the surface while it rains.
        if !self.blood_moon
            && !self.solar_eclipse
            && self.weather.is_raining()
            && !matches!(self.biome(), Biome::Underground | Biome::Snow)
        {
            pool.push(NpcType::UmbrellaSlime);
        }
        let len = u64::try_from(pool.len()).unwrap_or(1).max(1);
        let roll = self.spawn_rng.next_u64() % len;
        pool[usize::try_from(roll).unwrap_or(0)]
    }

    /// Rough biome around the first player.
    #[must_use]
    pub fn biome(&self) -> Biome {
        let Some((center_x, center_y)) = self
            .players
            .values()
            .next()
            .map(|entry| entry.player.center())
        else {
            return Biome::Forest;
        };
        let surface = u16::try_from(self.world.height() / 3).map_or(0.0, f32::from) * TILE;
        if center_y > surface {
            return Biome::Underground;
        }
        let center_x = (center_x / TILE) as i32;
        let center_y = (center_y / TILE) as i32;
        let mut sand = 0;
        let mut grass = 0;
        let mut snow = 0;
        let mut jungle = 0;
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let (Ok(x), Ok(y)) = (
                    usize::try_from(center_x + dx),
                    usize::try_from(center_y + dy),
                ) else {
                    continue;
                };
                let Some(tile) = self.world.tile(x, y) else {
                    continue;
                };
                if !tile.is_active() {
                    continue;
                }
                match tile.block {
                    BLOCK_SAND => sand += 1,
                    BLOCK_GRASS => grass += 1,
                    BLOCK_SNOW | BLOCK_ICE => snow += 1,
                    BLOCK_JUNGLE_GRASS => jungle += 1,
                    _ => {}
                }
            }
        }
        if jungle > snow && jungle > sand && jungle > grass {
            Biome::Jungle
        } else if snow > sand && snow > grass {
            Biome::Snow
        } else if sand > grass {
            Biome::Desert
        } else {
            Biome::Forest
        }
    }

    /// Whether it is night in the current cycle.
    fn is_night(&self) -> bool {
        terraria_core::time::is_night(self.time)
    }

    /// Finds open ground for an NPC `height` pixels tall near `x`.
    fn find_spawn_spot(&self, x: f32, target_y: f32, height: f32) -> Option<(f32, f32)> {
        let tile_x = usize::try_from((x / TILE) as i32).ok()?;
        if tile_x >= self.world.width() {
            return None;
        }
        let center = (target_y / TILE) as i32;
        let last = i32::try_from(self.world.height().saturating_sub(1)).ok()?;
        let top = (center - SPAWN_SCAN_TILES).max(0);
        let bottom = (center + SPAWN_SCAN_TILES).min(last);
        for ty in top..=bottom {
            let ground = usize::try_from(ty).ok()?;
            if !self.is_solid(tile_x, ground) {
                continue;
            }
            let mut clear = true;
            for offset in 1..=3 {
                let Some(check) = ground.checked_sub(offset) else {
                    clear = false;
                    break;
                };
                if self.is_solid(tile_x, check) {
                    clear = false;
                    break;
                }
            }
            if clear {
                let ground_y = u16::try_from(ground).map_or(0.0, f32::from) * TILE;
                return Some((x, (ground_y - height).max(0.0)));
            }
        }
        None
    }

    /// Whether a tile is an active solid block.
    fn is_solid(&self, x: usize, y: usize) -> bool {
        self.world
            .tile(x, y)
            .is_some_and(|tile| tile.is_active() && self.tile_registry.properties(tile.block).solid)
    }

    /// Player slots with their entities, ordered by slot.
    pub fn player_entries(&self) -> impl Iterator<Item = (u8, &Player)> {
        self.players
            .iter()
            .map(|(&slot, entry)| (slot, &entry.player))
    }

    /// Inventory by slot.
    #[must_use]
    pub fn inventory(&self, slot: u8) -> Option<&Inventory> {
        self.players.get(&slot).map(|entry| &entry.inventory)
    }

    /// Mutable inventory by slot.
    pub fn inventory_mut(&mut self, slot: u8) -> Option<&mut Inventory> {
        self.players
            .get_mut(&slot)
            .map(|entry| &mut entry.inventory)
    }

    /// Replaces the item registry used for pickups.
    pub fn set_item_registry(&mut self, registry: ItemRegistry) {
        self.item_registry = registry;
    }

    /// Sets how long newly spawned drops live, in seconds.
    pub fn set_drop_lifetime(&mut self, seconds: f32) {
        self.drop_lifetime = seconds.max(0.0);
    }

    /// Adds an item drop, assigning a network id when it has none.
    pub fn add_drop(&mut self, drop: ItemDrop) {
        let drop = if drop.net_id().is_some() {
            drop
        } else {
            let id = self.allocate_drop_id();
            drop.with_net_id(id)
        };
        self.drops.push(drop);
    }

    /// Removes the drop with `net_id`. Returns whether one was removed.
    pub fn remove_drop(&mut self, net_id: i16) -> bool {
        let before = self.drops.len();
        self.drops.retain(|drop| drop.net_id() != Some(net_id));
        self.drops.len() != before
    }

    fn allocate_drop_id(&mut self) -> i16 {
        let id = self.next_drop_id;
        self.next_drop_id = if id == i16::MAX { 1 } else { id + 1 };
        id
    }

    fn push_hazard(&mut self, x: f32, y: f32, vx: f32, vy: f32, damage: i32) {
        self.push_hazard_with(x, y, vx, vy, damage, ProjectileType::Generic, None);
    }

    /// Spawns a hazard of a known projectile kind.
    fn push_hazard_typed(
        &mut self,
        kind: ProjectileType,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        damage: i32,
    ) {
        self.push_hazard_with(x, y, vx, vy, damage, kind, None);
    }

    #[allow(clippy::too_many_arguments)]
    fn push_hazard_with(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        damage: i32,
        kind: ProjectileType,
        debuff: Option<(BuffKind, f32)>,
    ) {
        // Negative ids keep hazards apart from player projectile ids.
        let net_id = -self.next_hazard_id;
        self.next_hazard_id = self.next_hazard_id.wrapping_add(1).max(1);
        // The Sand Ball's hitbox is 10x10; its sprite is 14x14.
        let (width, height) = match kind {
            ProjectileType::SandBall
            | ProjectileType::AncientStorm
            | ProjectileType::BloodNautilusShot
            | ProjectileType::SnowBall => (10.0, 10.0),
            ProjectileType::Rocket | ProjectileType::RuneBlast | ProjectileType::Flask => {
                (14.0, 14.0)
            }
            ProjectileType::DemonSickle => (24.0, 24.0),
            ProjectileType::UnholyTrident => (16.0, 16.0),
            ProjectileType::JungleSpike
            | ProjectileType::Shadowflame
            | ProjectileType::EyeLaser => (6.0, 6.0),
            ProjectileType::SniperBullet
            | ProjectileType::DeadeyeBullet
            | ProjectileType::ShadowBeam
            | ProjectileType::Javelin
            | ProjectileType::DandelionSeed
            | ProjectileType::SnowmanBullet => (4.0, 4.0),
            ProjectileType::PaladinsHammer => (38.0, 38.0),
            ProjectileType::DesertCurse => (20.0, 20.0),
            ProjectileType::FrostBeam => (8.0, 8.0),
            ProjectileType::ToxicGas => (48.0, 48.0),
            ProjectileType::RainNimbus => (2.0, 12.0),
            ProjectileType::GoldenShower => (32.0, 32.0),
            ProjectileType::Missile => (16.0, 32.0),
            ProjectileType::Present => (46.0, 58.0),
            ProjectileType::Spike => (30.0, 30.0),
            ProjectileType::FlamingWood => (14.0, 38.0),
            ProjectileType::GreekFire => (14.0, 16.0),
            ProjectileType::PumpkinHead => (26.0, 28.0),
            _ => (12.0, 12.0),
        };
        self.hazards.push(Hazard {
            net_id,
            x,
            y,
            vx,
            vy,
            width,
            height,
            damage,
            kind,
            debuff,
            gravity: hazard_gravity(kind),
            life: hazard_life(kind),
            friendly: false,
            owner_npc: None,
        });
    }

    /// Spawns a friendly hazard that hurts hostile NPCs.
    fn push_friendly_hazard(
        &mut self,
        kind: ProjectileType,
        position: (f32, f32),
        velocity: (f32, f32),
        damage: i32,
        owner_npc: u16,
    ) {
        let (x, y) = position;
        let (vx, vy) = velocity;
        let net_id = -self.next_hazard_id;
        self.next_hazard_id = self.next_hazard_id.wrapping_add(1).max(1);
        self.hazards.push(Hazard {
            net_id,
            x,
            y,
            vx,
            vy,
            width: 96.0,
            height: 20.0,
            damage,
            kind,
            debuff: None,
            gravity: 0.0,
            life: 3.0,
            friendly: true,
            owner_npc: Some(owner_npc),
        });
    }

    /// Maintains Prime arms: orbits them around the head and removes them
    /// with it. Dead arms drop out of the orbit.
    fn update_prime_arms(&mut self, dt: f32) {
        let mut index = 0;
        while index < self.prime_arms.len() {
            let head_id = self.prime_arms[index].head;
            let head = self
                .npcs
                .iter()
                .find(|npc| npc.net_id() == head_id && npc.active())
                .map(|npc| (npc.x(), npc.y()));
            let Some((head_x, head_y)) = head else {
                for arm in self.prime_arms[index].arms.clone() {
                    if let Some(arm_index) = self.npcs.iter().position(|npc| npc.net_id() == arm) {
                        self.npcs[arm_index].take_damage(i32::MAX);
                    }
                }
                self.prime_arms.remove(index);
                continue;
            };
            self.prime_arms[index].angle += dt * PRIME_ARM_SPIN;
            let base = self.prime_arms[index].angle;
            let arms = self.prime_arms[index].arms.clone();
            let mut live = Vec::with_capacity(arms.len());
            for (offset, arm) in ARM_OFFSETS.into_iter().zip(arms) {
                let Some(arm_index) = self
                    .npcs
                    .iter()
                    .position(|npc| npc.net_id() == arm && npc.active())
                else {
                    continue;
                };
                let angle = base + offset;
                self.npcs[arm_index].set_position(
                    head_x + angle.cos() * PRIME_ARM_RADIUS,
                    head_y + angle.sin() * PRIME_ARM_RADIUS,
                );
                live.push(arm);
            }
            self.prime_arms[index].arms = live;
            if self.prime_arms[index].arms.is_empty() {
                self.prime_arms.remove(index);
            } else {
                index += 1;
            }
        }
    }

    /// Keeps riders on their mounts and drops pairs when either side dies.
    fn update_mounts(&mut self) {
        let mut index = 0;
        while index < self.mounts.len() {
            let pair = self.mounts[index];
            let mount = self
                .npcs
                .iter()
                .position(|npc| npc.net_id() == pair.mount && npc.active());
            let rider = self
                .npcs
                .iter()
                .position(|npc| npc.net_id() == pair.rider && npc.active());
            if let (Some(mount_index), Some(rider_index)) = (mount, rider) {
                self.pin_mount(mount_index, rider_index);
                index += 1;
            } else {
                if let Some(rider_index) = rider {
                    self.npcs[rider_index].dismount();
                }
                self.mounts.remove(index);
            }
        }
    }

    /// Places the rider on its mount.
    fn pin_mount(&mut self, mount_index: usize, rider_index: usize) {
        if mount_index < rider_index {
            let (left, right) = self.npcs.split_at_mut(rider_index);
            right[0].ride_on(&left[mount_index]);
        } else if rider_index < mount_index {
            let (left, right) = self.npcs.split_at_mut(mount_index);
            left[rider_index].ride_on(&right[0]);
        }
    }

    /// Fires wired dart traps when a player stands on a pressure plate.
    ///
    /// A dart flies from each trap in the plate's wire component toward the
    /// triggering player, and the player's plate cooldown restarts.
    fn update_wiring(&mut self, dt: f32) {
        for entry in self.players.values_mut() {
            entry.wire_timer = (entry.wire_timer - dt).max(0.0);
        }
        let mut triggers: Vec<PlateTrigger> = Vec::new();
        for (slot, entry) in &self.players {
            if entry.wire_timer > 0.0 {
                continue;
            }
            let bounds = entry.player.bounds();
            let min_x = (bounds.x / TILE).floor().max(0.0) as usize;
            let max_x = ((bounds.x + bounds.width) / TILE).floor().max(0.0) as usize;
            let min_y = (bounds.y / TILE).floor().max(0.0) as usize;
            let max_y = ((bounds.y + bounds.height) / TILE).floor().max(0.0) as usize;
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    if self.world.tile(x, y).is_some_and(|tile| {
                        tile.is_active() && tile.block == terraria_world::wiring::PRESSURE_PLATE
                    }) {
                        triggers.push(PlateTrigger {
                            slot: *slot,
                            plate: (x, y),
                            center: entry.player.center(),
                        });
                    }
                }
            }
        }
        for trigger in triggers {
            self.fire_wire_component(trigger.plate, Some(trigger.center));
            if let Some(entry) = self.players.get_mut(&trigger.slot) {
                entry.wire_timer = 1.0;
            }
        }
        let mut pulsed = Vec::new();
        for timer in &mut self.wire_timers {
            timer.remaining -= dt;
            if timer.remaining <= 0.0 {
                timer.remaining += timer.period;
                pulsed.push(timer.position);
            }
        }
        for source in pulsed {
            let target = self
                .players
                .values()
                .next()
                .map(|entry| entry.player.center());
            self.fire_wire_component(source, target);
        }
    }

    /// Fires every dart trap connected to `source` by wire.
    fn fire_wire_component(&mut self, source: (usize, usize), target: Option<(f32, f32)>) {
        for (x, y) in terraria_world::wiring::signal_component(&self.world, source) {
            let Some(tile) = self.world.tile(x, y) else {
                continue;
            };
            if !tile.is_active() || tile.block != terraria_world::wiring::DART_TRAP {
                continue;
            }
            let trap_x = u16::try_from(x).map_or(0.0, f32::from) * TILE + TILE / 2.0;
            let trap_y = u16::try_from(y).map_or(0.0, f32::from) * TILE + TILE / 2.0;
            let (dx, dy) = match target {
                Some((target_x, target_y)) => (target_x - trap_x, target_y - trap_y),
                None => (1.0, 0.0),
            };
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            self.push_hazard(trap_x, trap_y, dx / length * 300.0, dy / length * 300.0, 20);
        }
    }

    /// Updates the timer index after a tile edit at `(x, y)`.
    ///
    /// A placed timer starts pulsing immediately; a removed one stops.
    pub fn on_tile_edited(&mut self, x: usize, y: usize) {
        let period = self.world.tile(x, y).and_then(|tile| {
            if tile.is_active() {
                terraria_world::wiring::timer_period(tile.block)
            } else {
                None
            }
        });
        self.wire_timers.retain(|timer| timer.position != (x, y));
        if let Some(period) = period {
            self.wire_timers.push(WireTimer {
                position: (x, y),
                remaining: period,
                period,
            });
        }
    }

    /// Drains the tiles changed by the simulation itself (for example by
    /// NPCs opening doors), so the network layer can forward them.
    pub fn take_tile_edits(&mut self) -> Vec<(usize, usize)> {
        std::mem::take(&mut self.pending_tile_edits)
    }

    /// Removes ordinary enemies that fell out of range of every player.
    ///
    /// Bosses stay: their fights are expected to pull players around.
    fn despawn_npcs(&mut self) {
        if self.players.is_empty() {
            return;
        }
        let targets: Vec<(f32, f32)> = self
            .players
            .values()
            .map(|entry| entry.player.center())
            .collect();
        self.npcs.retain(|npc| {
            if npc.boss_phase().is_some() || npc.is_town_npc() {
                return true;
            }
            let center = (npc.x() + npc.width() / 2.0, npc.y() + npc.height() / 2.0);
            targets.iter().any(|target| {
                let (dx, dy) = (target.0 - center.0, target.1 - center.1);
                dx * dx + dy * dy <= DESPAWN_RANGE * DESPAWN_RANGE
            })
        });
    }

    /// Moves town NPCs into valid houses every few seconds.
    fn update_town_npcs(&mut self, dt: f32) {
        self.town_timer -= dt;
        if self.town_timer > 0.0 {
            return;
        }
        self.town_timer = TOWN_CHECK_INTERVAL;
        let targets: Vec<(f32, f32)> = self
            .players
            .values()
            .filter(|entry| !entry.player.is_dead())
            .map(|entry| entry.player.center())
            .collect();
        if targets.is_empty() {
            return;
        }
        let kinds: Vec<NpcType> = [
            NpcType::Truffle,
            NpcType::Angler,
            NpcType::Merchant,
            NpcType::Nurse,
            NpcType::Demolitionist,
            NpcType::ArmsDealer,
            NpcType::Dryad,
            NpcType::Wizard,
            NpcType::Mechanic,
            NpcType::Steampunker,
            NpcType::PartyGirl,
            NpcType::Tavernkeep,
            NpcType::WitchDoctor,
            NpcType::Clothier,
            NpcType::Painter,
            NpcType::Stylist,
            NpcType::DyeTrader,
            NpcType::Princess,
            NpcType::Golfer,
            NpcType::Cyborg,
            NpcType::Zoologist,
            NpcType::SantaClaus,
            NpcType::TaxCollector,
            NpcType::Guide,
        ]
        .into_iter()
        .filter(|kind| self.hardmode || !kind.hardmode())
        .filter(|kind| {
            !self
                .npcs
                .iter()
                .any(|npc| npc.active() && npc.id() == kind.id())
        })
        .filter(|kind| match kind {
            // The Nurse needs a veteran player and a Merchant.
            NpcType::Nurse => {
                self.players
                    .values()
                    .any(|entry| entry.player.max_life() > 100)
                    && self
                        .npcs
                        .iter()
                        .any(|npc| npc.active() && npc.id() == NpcType::Merchant.id())
            }
            // The explosive-inventory requirement is not modelled yet.
            NpcType::Demolitionist => self
                .npcs
                .iter()
                .any(|npc| npc.active() && npc.id() == NpcType::Merchant.id()),
            _ => true,
        })
        .collect();
        if kinds.is_empty() {
            return;
        }
        let mut occupied: Vec<House> = self
            .npcs
            .iter()
            .filter(|npc| npc.active() && npc.is_town_npc())
            .filter_map(Npc::town_home)
            .map(house_from_rect)
            .collect();
        for kind in kinds {
            for (x, y) in &targets {
                let scan = scan_around(*x, *y);
                let Some(house) = find_house(&self.world, &self.tile_registry, scan, &occupied)
                else {
                    continue;
                };
                if kind == NpcType::Truffle
                    && mushroom_tiles(&self.world, &house, MUSHROOM_MARGIN) < MUSHROOM_BIOME_TILES
                {
                    continue;
                }
                let rect = house.rect();
                let mut npc = kind.spawn(rect.x, rect.y + rect.height - 40.0);
                npc.set_town_home(rect);
                self.add_npc(npc);
                // The next kind must not take the same house.
                occupied.push(house_from_rect(rect));
                break;
            }
        }
    }

    /// Town NPCs fire at nearby hostile NPCs.
    fn update_town_attacks(&mut self) {
        let shots: Vec<(u16, f32, f32)> = self
            .npcs
            .iter_mut()
            .filter(|npc| npc.id() == NpcType::Truffle.id())
            .filter_map(|npc| {
                npc.take_town_attack()
                    .then(|| (npc.net_id(), npc.x(), npc.y()))
            })
            .collect();
        for (owner, x, y) in shots {
            let Some((tx, ty)) = nearest_enemy(&self.npcs, x, y) else {
                continue;
            };
            let (dx, dy) = (tx - x, ty - y);
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            self.push_friendly_hazard(
                ProjectileType::TruffleSpore,
                (x, y),
                (dx / length * 240.0, dy / length * 240.0),
                20,
                owner,
            );
        }
    }

    /// Opens closed doors that NPCs walked into.
    fn open_npc_doors(&mut self) {
        let requests: Vec<(usize, usize, bool)> = self
            .npcs
            .iter_mut()
            .filter_map(Npc::take_door_request)
            .collect();
        for (x, top, side) in requests {
            self.open_door(x, top, side);
        }
    }

    /// Builds Tesla Turrets requested by Martian Engineers.
    ///
    /// The original allows four turrets per living engineer.
    fn build_engineer_turrets(&mut self) {
        let requests: Vec<(f32, f32)> = self
            .npcs
            .iter_mut()
            .filter_map(Npc::take_turret_request)
            .collect();
        for (x, y) in requests {
            let engineers = self
                .npcs
                .iter()
                .filter(|npc| npc.active() && npc.id() == NpcType::MartianEngineer.id())
                .count()
                .max(1);
            let turrets = self
                .npcs
                .iter()
                .filter(|npc| npc.active() && npc.id() == NpcType::TeslaTurret.id())
                .count();
            if turrets >= TURRETS_PER_ENGINEER * engineers {
                break;
            }
            self.add_npc(NpcType::TeslaTurret.spawn(x, y));
        }
    }

    /// Starts Martian Madness when an escaping probe gets away.
    fn apply_probe_escapes(&mut self) {
        let escaped = self.npcs.iter_mut().any(Npc::take_probe_escape);
        if escaped && self.invasion.is_none() {
            self.start_martian_madness();
        }
    }

    /// Swings the closed 1x3 door at `(x, top)` open toward `side`.
    ///
    /// Mirrors the client's door rules: the panel occupies the column beside
    /// the door, which must be free. Changed tiles are queued for clients.
    fn open_door(&mut self, x: usize, top: usize, side: bool) {
        let mut closed = [Tile::default(); 3];
        for (row, slot) in closed.iter_mut().enumerate() {
            let Some(tile) = self.world.tile(x, top + row).copied() else {
                return;
            };
            if !tile.is_active() || tile.block != DOOR_CLOSED {
                return;
            }
            *slot = tile;
        }
        let target_x = if side {
            let Some(target) = x.checked_sub(1) else {
                return;
            };
            target
        } else {
            x + 1
        };
        for row in 0..3 {
            if self
                .world
                .tile(target_x, top + row)
                .is_some_and(Tile::is_active)
            {
                return;
            }
        }
        let Some(open) = open_door_tiles(&closed, side) else {
            return;
        };
        let left = if side { target_x } else { x };
        for row in 0..3 {
            for col in 0..2 {
                self.world
                    .set_tile(left + col, top + row, open[col * 3 + row]);
                self.pending_tile_edits.push((left + col, top + row));
            }
        }
        self.on_tile_edited(left, top);
        self.on_tile_edited(left + 1, top);
    }

    /// Flips a lever and fires its wire component.
    ///
    /// Returns whether a lever was at the tile.
    pub fn toggle_wire(&mut self, x: usize, y: usize) -> bool {
        let Some(tile) = self.world.tile(x, y) else {
            return false;
        };
        if !tile.is_active() || tile.block != terraria_world::wiring::LEVER {
            return false;
        }
        let target = self
            .players
            .values()
            .next()
            .map(|entry| entry.player.center());
        self.fire_wire_component((x, y), target);
        true
    }

    /// Starts a goblin invasion at wave one.
    pub fn start_invasion(&mut self) {
        self.start_wave_event(InvasionKind::Goblin);
    }

    /// Starts a Pumpkin Moon at wave one.
    pub fn start_pumpkin_moon(&mut self) {
        self.start_wave_event(InvasionKind::PumpkinMoon);
    }

    /// Starts a Frost Moon at wave one.
    pub fn start_frost_moon(&mut self) {
        self.start_wave_event(InvasionKind::FrostMoon);
    }

    /// Starts a Pirate Invasion at wave one.
    pub fn start_pirate_invasion(&mut self) {
        self.start_wave_event(InvasionKind::Pirate);
    }

    /// Starts Martian Madness at wave one.
    pub fn start_martian_madness(&mut self) {
        self.start_wave_event(InvasionKind::MartianMadness);
    }

    fn start_wave_event(&mut self, kind: InvasionKind) {
        self.invasion = Some(Invasion {
            kind,
            wave: 1,
            required: kind.first_required(),
            kills: 0,
        });
        self.invasion_spawn_timer = 0.0;
    }

    /// Invasion in progress, if any.
    #[must_use]
    pub fn invasion(&self) -> Option<Invasion> {
        self.invasion
    }

    /// Forces a blood moon to start.
    pub fn start_blood_moon(&mut self) {
        self.blood_moon = true;
    }

    /// Whether a blood moon is running.
    #[must_use]
    pub fn blood_moon(&self) -> bool {
        self.blood_moon
    }

    /// Starts a blood moon on some nights and ends it at dawn.
    fn update_blood_moon(&mut self) {
        let night = self.is_night();
        if !night {
            self.blood_moon = false;
        } else if !self.was_night && self.spawn_rng.next_u64().is_multiple_of(4) {
            self.blood_moon = true;
        }
        self.was_night = night;
    }

    /// Forces a solar eclipse to start.
    pub fn start_solar_eclipse(&mut self) {
        self.solar_eclipse = true;
    }

    /// Whether a solar eclipse is running.
    #[must_use]
    pub fn solar_eclipse(&self) -> bool {
        self.solar_eclipse
    }

    /// Starts a solar eclipse on some days and ends it at dusk.
    fn update_solar_eclipse(&mut self) {
        let day = !self.is_night();
        if !day {
            self.solar_eclipse = false;
        } else if !self.was_day && self.spawn_rng.next_u64().is_multiple_of(5) {
            self.solar_eclipse = true;
        }
        self.was_day = day;
    }

    /// Spawns invasion enemies while the event runs.
    fn update_invasion(&mut self, dt: f32) {
        let Some(invasion) = self.invasion else {
            return;
        };
        self.invasion_spawn_timer -= dt;
        if self.invasion_spawn_timer > 0.0 {
            return;
        }
        self.invasion_spawn_timer = INVASION_SPAWN_INTERVAL;
        // The event boss joins from the third wave on.
        if let Some(boss) = invasion.kind.boss()
            && invasion.wave >= 3
            && !self
                .npcs
                .iter()
                .any(|npc| npc.active() && npc.id() == boss.id())
        {
            self.spawn_event_enemy(boss);
            return;
        }
        // Hardmode-only invaders wait for Hardmode.
        let table = self.allowed_spawns(invasion.kind.enemies());
        let roll = self.spawn_rng.next_u64() % u64::try_from(table.len()).unwrap_or(1);
        let enemy = table[usize::try_from(roll).unwrap_or(0)];
        self.spawn_event_enemy(enemy);
    }

    /// Spawns one event enemy near the first player.
    fn spawn_event_enemy(&mut self, kind: NpcType) {
        if self.npcs.len() >= MAX_NPCS {
            return;
        }
        let Some((target_x, target_y)) = self
            .players
            .values()
            .next()
            .map(|entry| entry.player.center())
        else {
            return;
        };
        let height = kind.spawn(0.0, 0.0).height();
        let side = if self.spawn_rng.next_u64() & 1 == 0 {
            -1.0
        } else {
            1.0
        };
        let world_width = u16::try_from(self.world.width()).map_or(0.0, f32::from) * TILE;
        let x = (target_x + side * SPAWN_DISTANCE).clamp(0.0, (world_width - 32.0).max(0.0));
        if let Some((x, y)) = self.find_spawn_spot(x, target_y, height) {
            self.add_npc(kind.spawn(x, y));
        }
    }

    /// Counts dead invasion enemies and advances or ends the event.
    fn track_invasion_kills(&mut self) {
        let Some(mut invasion) = self.invasion else {
            return;
        };
        let kills = self
            .npcs
            .iter()
            .filter(|npc| !npc.active() && invasion.kind.counts_death(npc.id()))
            .count();
        if kills == 0 {
            return;
        }
        invasion.kills = invasion
            .kills
            .saturating_add(u16::try_from(kills).unwrap_or(u16::MAX));
        while invasion.kills >= invasion.required {
            if invasion.wave >= invasion.kind.waves() {
                self.invasion = None;
                self.spawn_invasion_reward();
                return;
            }
            invasion.kills -= invasion.required;
            invasion.wave += 1;
            invasion.required = invasion
                .required
                .saturating_add(invasion.kind.required_step());
        }
        self.invasion = Some(invasion);
    }

    /// Drops the invasion reward near the first player.
    fn spawn_invasion_reward(&mut self) {
        let Some((x, y)) = self
            .players
            .values()
            .next()
            .map(|entry| entry.player.center())
        else {
            return;
        };
        for (item, stack) in [(12u16, 5u16), (3, 10)] {
            let id = self.allocate_drop_id();
            self.drops.push(
                ItemDrop::new(ItemStack { item, stack }, x, y)
                    .with_lifetime(self.drop_lifetime)
                    .with_net_id(id),
            );
        }
    }

    /// Connected player count.
    #[must_use]
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Adds an NPC and returns its index.
    ///
    /// Every spawned NPC gets a unique network identity.
    pub fn add_npc(&mut self, mut npc: Npc) -> usize {
        npc.set_net_id(self.next_npc_id);
        self.next_npc_id = self.next_npc_id.wrapping_add(1).max(1);
        let spawns_arms = npc.id() == NpcType::SkeletronPrime.id();
        let spawns_rider = npc.id() == NpcType::Scutlix.id();
        self.npcs.push(npc);
        let index = self.npcs.len() - 1;
        if spawns_arms {
            self.spawn_prime_arms(index);
        }
        if spawns_rider {
            self.spawn_scutlix_gunner(index);
        }
        index
    }

    /// Spawns the gunner riding a Scutlix and links the pair.
    fn spawn_scutlix_gunner(&mut self, mount_index: usize) {
        let mount = self.npcs[mount_index].net_id();
        let (x, y) = (self.npcs[mount_index].x(), self.npcs[mount_index].y());
        let rider_index = self.add_npc(NpcType::ScutlixGunner.spawn(x, y));
        self.pin_mount(mount_index, rider_index);
        let rider = self.npcs[rider_index].net_id();
        self.mounts.push(MountPair { mount, rider });
    }

    /// Spawns the four arms orbiting a Skeletron Prime head.
    fn spawn_prime_arms(&mut self, head_index: usize) {
        let head = self.npcs[head_index].net_id();
        let (x, y) = (self.npcs[head_index].x(), self.npcs[head_index].y());
        let mut arms = Vec::with_capacity(ARM_OFFSETS.len());
        for offset in ARM_OFFSETS {
            let arm = NpcType::PrimeArm.spawn(
                x + offset.cos() * PRIME_ARM_RADIUS,
                y + offset.sin() * PRIME_ARM_RADIUS,
            );
            let index = self.add_npc(arm);
            arms.push(self.npcs[index].net_id());
        }
        self.prime_arms.push(PrimeArms {
            head,
            arms,
            angle: 0.0,
        });
    }

    /// Adds an NPC if the population cap allows it.
    ///
    /// Returns the index, or `None` at the cap.
    pub fn try_add_npc(&mut self, npc: Npc) -> Option<usize> {
        if self.npcs.len() >= MAX_NPCS {
            return None;
        }
        Some(self.add_npc(npc))
    }

    /// Spawns an Eater of Worlds head with `segments` body segments.
    ///
    /// The segments share the head's health pool. Returns the head's index in
    /// the NPC list.
    pub fn add_eater_of_worlds(&mut self, x: f32, y: f32, segments: usize) -> usize {
        self.add_worm(NpcType::EaterOfWorlds, x, y, segments)
    }

    /// Spawns a segmented boss head with `segments` shared-pool body segments.
    ///
    /// Returns the head's index in the NPC list.
    pub fn add_worm(&mut self, head_kind: NpcType, x: f32, y: f32, segments: usize) -> usize {
        self.add_worm_chain(
            head_kind,
            NpcType::EaterOfWorldsSegment,
            None,
            x,
            y,
            segments,
        )
    }

    /// Spawns a segmented worm whose bodies use `body_kind` and whose last
    /// segment uses `tail_kind`, if any.
    ///
    /// The segments share the head's health pool. Returns the head's index in
    /// the NPC list.
    pub fn add_worm_chain(
        &mut self,
        head_kind: NpcType,
        body_kind: NpcType,
        tail_kind: Option<NpcType>,
        x: f32,
        y: f32,
        segments: usize,
    ) -> usize {
        let head_npc = head_kind.spawn(x, y);
        let max_life = head_npc.max_life();
        let head = self.add_npc(head_npc);
        let head_id = self.npcs[head].net_id();
        let segments = segments.min(usize::from(MAX_WORM_SEGMENTS));
        let mut segment_ids = Vec::with_capacity(segments);
        let mut offset = WORM_SPACING;
        for index in 0..segments {
            let kind = match tail_kind {
                Some(tail) if index + 1 == segments => tail,
                _ => body_kind,
            };
            let segment = kind.spawn((x - offset).max(0.0), y);
            let npc = self.add_npc(segment);
            segment_ids.push(self.npcs[npc].net_id());
            offset += WORM_SPACING;
        }
        self.worms.push(WormState {
            head: head_id,
            head_kind,
            segments: segment_ids,
            life: max_life,
            max_life,
        });
        head
    }

    /// Spawns a Giant Worm: head, five body segments and a tail.
    pub fn add_giant_worm(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::GiantWormHead,
            NpcType::GiantWormBody,
            Some(NpcType::GiantWormTail),
            x,
            y,
            6,
        )
    }

    /// Spawns a Bone Serpent: head, 15 body segments and a tail.
    pub fn add_bone_serpent(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::BoneSerpentHead,
            NpcType::BoneSerpentBody,
            Some(NpcType::BoneSerpentTail),
            x,
            y,
            16,
        )
    }

    /// Spawns a Blood Eel: head, 15 body segments and a tail.
    pub fn add_blood_eel(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::BloodEelHead,
            NpcType::BloodEelBody,
            Some(NpcType::BloodEelTail),
            x,
            y,
            16,
        )
    }

    /// Spawns a Wyvern: head, 13 body segments and a tail.
    pub fn add_wyvern(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::WyvernHead,
            NpcType::WyvernBody,
            Some(NpcType::WyvernTail),
            x,
            y,
            14,
        )
    }

    /// Spawns a World Feeder: head, 23 body segments and a tail.
    pub fn add_world_feeder(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::WorldFeederHead,
            NpcType::WorldFeederBody,
            Some(NpcType::WorldFeederTail),
            x,
            y,
            24,
        )
    }

    /// Spawns a Dune Splicer: head, 16 body segments and a tail.
    pub fn add_dune_splicer(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::DuneSplicerHead,
            NpcType::DuneSplicerBody,
            Some(NpcType::DuneSplicerTail),
            x,
            y,
            16,
        )
    }

    /// Spawns a Tomb Crawler: head, eight body segments and a tail.
    pub fn add_tomb_crawler(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::TombCrawlerHead,
            NpcType::TombCrawlerBody,
            Some(NpcType::TombCrawlerTail),
            x,
            y,
            8,
        )
    }

    /// Spawns a Devourer: head, nine body segments and a tail.
    pub fn add_devourer(&mut self, x: f32, y: f32) -> usize {
        self.add_worm_chain(
            NpcType::DevourerHead,
            NpcType::DevourerBody,
            Some(NpcType::DevourerTail),
            x,
            y,
            10,
        )
    }

    /// Number of live worm chains.
    #[must_use]
    pub fn worm_count(&self) -> usize {
        self.worms.len()
    }

    /// NPCs.
    #[must_use]
    pub fn npcs(&self) -> &[Npc] {
        &self.npcs
    }

    /// Adds a projectile.
    pub fn add_projectile(&mut self, projectile: Projectile) {
        self.projectiles.push(projectile);
    }

    /// Projectiles.
    #[must_use]
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    /// Item drops.
    #[must_use]
    pub fn drops(&self) -> &[ItemDrop] {
        &self.drops
    }

    /// Hostile boss hazards.
    #[must_use]
    pub fn hazards(&self) -> &[Hazard] {
        &self.hazards
    }

    /// Maintains worm chains: shared health, splitting and segment spacing.
    ///
    /// A worm whose head is gone or whose shared pool is empty is killed.
    /// When a segment dies, the tail behind it becomes a new worm with its own
    /// head and half of the remaining pool. Segments stay [`WORM_SPACING`]
    /// pixels apart behind their head.
    fn update_worms(&mut self) {
        let mut index = 0;
        while index < self.worms.len() {
            let head_id = self.worms[index].head;
            let life = self.worms[index].life;
            let head = self
                .npcs
                .iter()
                .find(|npc| npc.net_id() == head_id && npc.active())
                .map(|npc| (npc.x(), npc.y()));
            let Some((head_x, head_y)) = head else {
                self.kill_worm(index);
                continue;
            };
            if life <= 0 {
                self.kill_worm(index);
                continue;
            }

            let segments = self.worms[index].segments.clone();
            if let Some(position) = segments.iter().position(|&id| {
                !self
                    .npcs
                    .iter()
                    .any(|npc| npc.net_id() == id && npc.active())
            }) {
                let tail: Vec<u16> = segments[position + 1..].to_vec();
                self.worms[index].segments.truncate(position);
                if !tail.is_empty() {
                    let (x, y) = self
                        .npcs
                        .iter()
                        .find(|npc| npc.net_id() == tail[0])
                        .map_or((head_x, head_y), |npc| (npc.x(), npc.y()));
                    let split_life = self.worms[index].life / 2;
                    self.worms[index].life -= split_life;
                    let head_kind = self.worms[index].head_kind;
                    let new_head_index = self.add_npc(head_kind.spawn(x, y));
                    let new_head = self.npcs[new_head_index].net_id();
                    self.worms.push(WormState {
                        head: new_head,
                        head_kind,
                        segments: tail,
                        life: split_life,
                        max_life: split_life.max(1),
                    });
                }
            }

            let (life, max_life) = (self.worms[index].life, self.worms[index].max_life);
            if let Some(head) = self.npcs.iter_mut().find(|npc| npc.net_id() == head_id) {
                head.sync_health(life, max_life);
            }
            let mut previous_x = head_x;
            let mut previous_y = head_y;
            for segment in self.worms[index].segments.clone() {
                let Some(npc) = self.npcs.iter_mut().find(|npc| npc.net_id() == segment) else {
                    continue;
                };
                let (x, y) = (npc.x(), npc.y());
                let (mut dx, mut dy) = (x - previous_x, y - previous_y);
                let length = (dx * dx + dy * dy).sqrt();
                if length < 0.001 {
                    dx = -1.0;
                    dy = 0.0;
                } else {
                    dx /= length;
                    dy /= length;
                }
                let target_x = previous_x + dx * WORM_SPACING;
                let target_y = previous_y + dy * WORM_SPACING;
                npc.set_position(target_x, target_y);
                previous_x = target_x;
                previous_y = target_y;
            }
            index += 1;
        }
    }

    /// Kills one worm's head and remaining body and forgets it.
    fn kill_worm(&mut self, index: usize) {
        let head = self.worms[index].head;
        let segments = self.worms[index].segments.clone();
        for npc in &mut self.npcs {
            if npc.net_id() == head || segments.contains(&npc.net_id()) {
                npc.take_damage(i32::MAX);
            }
        }
        self.worms.remove(index);
    }

    /// Drops creeper links whose owner died and kills orphaned creepers.
    fn update_brains(&mut self) {
        let alive: Vec<u16> = self
            .npcs
            .iter()
            .filter(|npc| npc.active())
            .map(Npc::net_id)
            .collect();
        let mut orphaned = Vec::new();
        self.creeper_owner.retain(|&creeper, brain| {
            let creeper_alive = alive.contains(&creeper);
            let brain_alive = alive.contains(&*brain);
            if creeper_alive && !brain_alive {
                orphaned.push(creeper);
            }
            creeper_alive && brain_alive
        });
        for creeper in orphaned {
            if let Some(npc) = self.npcs.iter_mut().find(|npc| npc.net_id() == creeper) {
                npc.take_damage(i32::MAX);
            }
        }
    }

    /// Current `(slot, life, max_life)` for every player.
    #[must_use]
    pub fn player_health(&self) -> Vec<(u8, i32, i32)> {
        self.players
            .iter()
            .map(|(slot, entry)| (*slot, entry.player.life(), entry.player.max_life()))
            .collect()
    }

    /// Current active buffs with remaining time for every player.
    #[must_use]
    pub fn player_buffs(&self) -> Vec<(u8, Vec<(BuffKind, f32)>)> {
        self.players
            .iter()
            .map(|(slot, entry)| (*slot, entry.player.buffs().entries().to_vec()))
            .collect()
    }

    /// Network snapshots of item drops, using each drop's stable id.
    #[must_use]
    pub fn item_snapshots(&self) -> Vec<ItemSync> {
        self.drops
            .iter()
            .filter_map(|drop| {
                let item = drop.item();
                Some(ItemSync {
                    item_id: drop.net_id()?,
                    x: drop.x(),
                    y: drop.y(),
                    vx: drop.vx(),
                    vy: drop.vy(),
                    stack: item.stack as i16,
                    prefix: 0,
                    no_delay: 0,
                    net_id: item.item as i16,
                })
            })
            .collect()
    }

    /// Advances all server-owned entities by `dt` seconds.
    // One ordered simulation step; splitting it would hide update ordering.
    #[allow(clippy::too_many_lines)]
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.25);
        if dt == 0.0 {
            return;
        }
        self.time += dt;
        self.weather.tick(dt);
        for player in self.players.values_mut() {
            if player.player.is_dead() {
                player.respawn_timer += dt;
                if player.respawn_timer >= PLAYER_RESPAWN_DELAY {
                    player
                        .player
                        .respawn(self.spawn_point.0, self.spawn_point.1);
                    player.respawn_timer = 0.0;
                }
                continue;
            }
            player.respawn_timer = 0.0;
            player
                .player
                .update(dt, player.input, &self.world, &self.tile_registry);
            let (center_x, center_y) = player.player.center();
            if center_x >= 0.0 && center_y >= 0.0 {
                let (tx, ty) = ((center_x / TILE) as usize, (center_y / TILE) as usize);
                if self
                    .world
                    .tile(tx, ty)
                    .is_some_and(|tile| tile.liquid > 0 && tile.liquid_kind == LiquidKind::Lava)
                {
                    player
                        .player
                        .buffs_mut()
                        .apply(terraria_entities::buffs::BuffKind::OnFire, 5.0);
                }
            }
        }
        self.update_wiring(dt);
        self.update_blood_moon();
        self.update_solar_eclipse();
        self.spawn_enemies(dt);
        self.update_invasion(dt);
        self.update_town_npcs(dt);
        self.update_town_attacks();
        let targets: Vec<(f32, f32)> = self
            .players
            .values()
            .map(|entry| entry.player.center())
            .collect();

        for npc in &mut self.npcs {
            let target = nearest(npc, &targets);
            npc.update_toward(dt, &self.world, &self.tile_registry, target);
            for player in self.players.values_mut() {
                npc.damage_player(&mut player.player);
            }
        }
        self.open_npc_doors();
        self.build_engineer_turrets();
        // Medusa's gaze petrifies the nearest player looking at her.
        let gazes: Vec<(f32, f32, f32)> = self
            .npcs
            .iter_mut()
            .filter_map(|npc| {
                npc.take_gaze().map(|seconds| {
                    (
                        npc.x() + npc.width() / 2.0,
                        npc.y() + npc.height() / 2.0,
                        seconds,
                    )
                })
            })
            .collect();
        for (x, y, seconds) in gazes {
            let Some(player) = self.players.values_mut().min_by(|a, b| {
                let da = (a.player.center().0 - x).powi(2) + (a.player.center().1 - y).powi(2);
                let db = (b.player.center().0 - x).powi(2) + (b.player.center().1 - y).powi(2);
                da.total_cmp(&db)
            }) else {
                continue;
            };
            let dx = x - player.player.center().0;
            // The player must face the Medusa.
            if dx.abs() > 0.5 && dx * player.player.facing() < 0.0 {
                continue;
            }
            player.player.buffs_mut().apply(BuffKind::Stoned, seconds);
            player.player.take_damage(20);
        }
        self.despawn_npcs();
        let rangedshots: Vec<(u16, f32, f32)> = self
            .npcs
            .iter_mut()
            .filter_map(|npc| {
                if npc.take_ranged_attack() {
                    Some((npc.id(), npc.x(), npc.y()))
                } else {
                    None
                }
            })
            .collect();
        for (kind, x, y) in rangedshots {
            let Some((target_x, target_y)) = nearest_target(x, y, &targets) else {
                continue;
            };
            let dx = target_x - x;
            let dy = target_y - y;
            let length = (dx * dx + dy * dy).sqrt().max(1.0);
            if kind == NpcType::SkeletonArcher.id() {
                // Flaming arrows: fast and hard-hitting, one in three burns.
                let debuff = self
                    .spawn_rng
                    .next_u64()
                    .is_multiple_of(3)
                    .then_some((BuffKind::OnFire, 7.0));
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    70,
                    ProjectileType::Arrow,
                    debuff,
                );
            } else if kind == NpcType::GoblinArcher.id() {
                // Wooden arrows: plain, no debuff.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    22,
                    ProjectileType::Arrow,
                    None,
                );
            } else if kind == NpcType::SnowBalla.id() {
                // Snow balls are heavy and arc down under gravity.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    70,
                    ProjectileType::SnowBall,
                    None,
                );
            } else if kind == NpcType::SnowmanGangsta.id() {
                // Snowman bullets fly only horizontally.
                let direction = if dx >= 0.0 { 1.0 } else { -1.0 };
                self.push_hazard_with(
                    x,
                    y,
                    direction * 360.0,
                    0.0,
                    50,
                    ProjectileType::SnowmanBullet,
                    None,
                );
            } else if kind == NpcType::Gigazapper.id() {
                // Electric spear: shocks the player into taking damage when moving.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    50,
                    ProjectileType::GigazapperSpear,
                    Some((BuffKind::Electrified, 6.0)),
                );
            } else if kind == NpcType::MartianWalker.id() {
                // Laser ray: fast, straight and aimed at the nearest player.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 600.0,
                    dy / length * 600.0,
                    70,
                    ProjectileType::MartianWalkerLaser,
                    None,
                );
            } else if kind == NpcType::ScutlixGunner.id() || kind == NpcType::RayGunner.id() {
                // Rider laser: fast and straight.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 600.0,
                    dy / length * 600.0,
                    60,
                    ProjectileType::ScutlixLaser,
                    None,
                );
            } else if kind == NpcType::TeslaTurret.id() {
                // Electric bolt: shocks two times out of three.
                let debuff = (!self.spawn_rng.next_u64().is_multiple_of(3))
                    .then_some((BuffKind::Electrified, 5.0));
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    70,
                    ProjectileType::ElectricBolt,
                    debuff,
                );
            } else if kind == NpcType::BrainScrambler.id() {
                // Brain bolt: confuses three times out of five.
                let debuff =
                    (self.spawn_rng.next_u64() % 5 < 3).then_some((BuffKind::Confused, 5.0));
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    48,
                    ProjectileType::BrainScramblingBolt,
                    debuff,
                );
            } else if kind == NpcType::PirateCrossbower.id() {
                // Flaming arrow: fast, and one in three burns.
                let debuff = self
                    .spawn_rng
                    .next_u64()
                    .is_multiple_of(3)
                    .then_some((BuffKind::OnFire, 7.0));
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    70,
                    ProjectileType::Arrow,
                    debuff,
                );
            } else if kind == NpcType::PirateDeadeye.id() {
                // Blunderbuss bullet: slow and inaccurate in the original.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    50,
                    ProjectileType::DeadeyeBullet,
                    None,
                );
            } else if kind == NpcType::NebulaFloater.id() {
                // Nebula Laser: fast and hard-hitting.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 600.0,
                    dy / length * 600.0,
                    130,
                    ProjectileType::NebulaLaser,
                    None,
                );
            } else if kind == NpcType::AlienQueen.id() {
                // Alien Goop: a slow blob.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 480.0,
                    dy / length * 480.0,
                    120,
                    ProjectileType::AlienGoop,
                    None,
                );
            } else if kind == NpcType::Stargazer.id() {
                // Cosmic ray: long and bright.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 600.0,
                    dy / length * 600.0,
                    90,
                    ProjectileType::StardustLaser,
                    None,
                );
            } else if kind == NpcType::Predictor.id() {
                // Nebula Piercer: a spiky burst.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 480.0,
                    dy / length * 480.0,
                    120,
                    ProjectileType::NebulaPiercer,
                    None,
                );
            } else if kind == NpcType::StormDiver.id() {
                // Vortex Laser: a narrow shotgun spread in the original.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 600.0,
                    dy / length * 600.0,
                    150,
                    ProjectileType::VortexLaser,
                    None,
                );
            } else if kind == NpcType::EvolutionBeast.id() {
                // Nebula Sphere: slow and homing in the original.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    100,
                    ProjectileType::NebulaSphere,
                    None,
                );
            } else if kind == NpcType::RockGolem.id() {
                // Thrown rock: slow and heavy.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    40,
                    ProjectileType::Rock,
                    None,
                );
            } else if kind == NpcType::Antlion.id() {
                // Sand balls leave the mouth at 12 px/tick and arc down.
                self.push_hazard_with(
                    x + 12.0,
                    y + 12.0,
                    dx / length * 720.0,
                    dy / length * 720.0,
                    10,
                    ProjectileType::SandBall,
                    None,
                );
            } else if kind == NpcType::FireImp.id() {
                // Burning spheres pass through blocks at 5 px/tick.
                let debuff = self
                    .spawn_rng
                    .next_u64()
                    .is_multiple_of(3)
                    .then_some((BuffKind::OnFire, 7.0));
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    30,
                    ProjectileType::BurningSphere,
                    debuff,
                );
            } else if kind == NpcType::Necromancer.id() {
                // Shadow Beams ricochet off walls at ~10 px/tick.
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    dx / length * 600.0,
                    dy / length * 600.0,
                    60,
                    ProjectileType::ShadowBeam,
                    Some((BuffKind::Slow, 5.0)),
                );
            } else if kind == NpcType::Hoplite.id() {
                // Javelin: 8 px/tick with a small random spread.
                let spread_x = (self.spawn_rng.next_f32() - 0.5) * 32.0;
                let spread_y = (self.spawn_rng.next_f32() - 0.5) * 32.0;
                let aim_x = dx + spread_x;
                let aim_y = dy + spread_y;
                let aim_length = (aim_x * aim_x + aim_y * aim_y).sqrt().max(1.0);
                self.push_hazard_with(
                    x + 9.0,
                    y + 6.0,
                    aim_x / aim_length * 480.0,
                    aim_y / aim_length * 480.0,
                    18,
                    ProjectileType::Javelin,
                    None,
                );
            } else if kind == NpcType::IceElemental.id() {
                // Frost Blast: slow glowing orb that stops on walls.
                let debuff = self
                    .spawn_rng
                    .next_u64()
                    .is_multiple_of(3)
                    .then_some((BuffKind::Frostburn, 6.0));
                self.push_hazard_with(
                    x + 11.0,
                    y + 27.0,
                    dx / length * 240.0,
                    dy / length * 240.0,
                    90,
                    ProjectileType::FrostBlast,
                    debuff,
                );
            } else if kind == NpcType::Paladin.id() {
                // Paladin's Hammer: passes through blocks and spins.
                self.push_hazard_with(
                    x + 17.0,
                    y + 31.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    120,
                    ProjectileType::PaladinsHammer,
                    None,
                );
            } else if kind == NpcType::DiabolistRed.id() || kind == NpcType::DiabolistWhite.id() {
                // Inferno Bolt: passes through blocks and sets targets on fire.
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    80,
                    ProjectileType::InfernoBolt,
                    Some((BuffKind::OnFire, 8.0)),
                );
            } else if kind == NpcType::DesertSpirit.id() {
                // Desert Spirit's Curse: slow homing orb, harmless until it
                // bursts after three seconds.
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    dx / length * 180.0,
                    dy / length * 180.0,
                    60,
                    ProjectileType::DesertCurse,
                    None,
                );
            } else if kind == NpcType::IceGolem.id() {
                // Frost Beam: fast, stops on walls.
                self.push_hazard_with(
                    x + 30.0,
                    y + 60.0,
                    dx / length * 600.0,
                    dy / length * 600.0,
                    64,
                    ProjectileType::FrostBeam,
                    Some((BuffKind::Chilled, 45.0)),
                );
            } else if kind == NpcType::SandElemental.id() {
                // Three stationary sandnadoes scattered around the player.
                let (target_x, target_y) = (x + dx, y + dy);
                for _ in 0..3 {
                    let offset_x = (self.spawn_rng.next_f32() - 0.5) * 160.0;
                    let offset_y = (self.spawn_rng.next_f32() - 0.5) * 120.0;
                    self.push_hazard_with(
                        target_x + offset_x,
                        target_y + offset_y,
                        0.0,
                        0.0,
                        60,
                        ProjectileType::AncientStorm,
                        None,
                    );
                }
            } else if kind == NpcType::RaggedCaster.id()
                || kind == NpcType::RaggedCasterOpenCoat.id()
            {
                // Lost Soul: homing wisp that passes through blocks.
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    dx / length * 200.0,
                    dy / length * 200.0,
                    80,
                    ProjectileType::LostSoul,
                    Some((BuffKind::Blackout, 4.0)),
                );
            } else if kind == NpcType::SkeletonCommando.id() {
                // Rocket: 12 px/tick with a small spread.
                let spread_x = (self.spawn_rng.next_f32() - 0.5) * 80.0;
                let spread_y = (self.spawn_rng.next_f32() - 0.5) * 80.0;
                let aim_x = dx + spread_x;
                let aim_y = dy + spread_y;
                let aim_length = (aim_x * aim_x + aim_y * aim_y).sqrt().max(1.0);
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    aim_x / aim_length * 720.0,
                    aim_y / aim_length * 720.0,
                    120,
                    ProjectileType::Rocket,
                    None,
                );
            } else if kind == NpcType::SkeletonSniper.id() {
                // Sniper Bullet: 11 px/tick with 8 updates per tick.
                let spread_x = (self.spawn_rng.next_f32() - 0.5) * 16.0;
                let spread_y = (self.spawn_rng.next_f32() - 0.5) * 16.0;
                let aim_x = dx + spread_x;
                let aim_y = dy + spread_y;
                let aim_length = (aim_x * aim_x + aim_y * aim_y).sqrt().max(1.0);
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    aim_x / aim_length * 5280.0,
                    aim_y / aim_length * 5280.0,
                    200,
                    ProjectileType::SniperBullet,
                    None,
                );
            } else if kind == NpcType::TacticalSkeleton.id() {
                // Deadeye Bullet: a fan of four fast bullets.
                let angle = dy.atan2(dx);
                for offset in [-0.15_f32, -0.05, 0.05, 0.15] {
                    let (sin, cos) = (angle + offset).sin_cos();
                    self.push_hazard_with(
                        x + 9.0,
                        y + 20.0,
                        cos * 900.0,
                        sin * 900.0,
                        100,
                        ProjectileType::DeadeyeBullet,
                        None,
                    );
                }
            } else if kind == NpcType::Salamander.id() {
                // Poison Spit: invisible in the original (drawn as dust).
                let debuff = (!self.spawn_rng.next_u64().is_multiple_of(3))
                    .then_some((BuffKind::Poisoned, 3.0));
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    dx / length * 420.0,
                    dy / length * 420.0,
                    14,
                    ProjectileType::PoisonSpit,
                    debuff,
                );
            } else if kind == NpcType::GiantCursedSkull.id() {
                // Shadowflames: invisible in the original (drawn as dust).
                self.push_hazard_with(
                    x + 22.0,
                    y + 22.0,
                    dx / length * 900.0,
                    dy / length * 900.0,
                    50,
                    ProjectileType::Shadowflame,
                    Some((BuffKind::Cursed, 4.0)),
                );
            } else if kind == NpcType::RuneWizard.id() {
                // Rune Blast: passes through blocks and cannot be destroyed.
                self.push_hazard_with(
                    x + 17.0,
                    y + 28.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    80,
                    ProjectileType::RuneBlast,
                    None,
                );
            } else if kind == NpcType::Tim.id() {
                // Chaos Ball: passes through blocks.
                self.push_hazard_with(
                    x + 17.0,
                    y + 28.0,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    20,
                    ProjectileType::ChaosBall,
                    None,
                );
            } else if kind == NpcType::Demon.id() {
                // Demon Sickle: four spinning blades in a spread.
                let angle = dy.atan2(dx);
                for offset in [-0.3_f32, -0.1, 0.1, 0.3] {
                    let (sin, cos) = (angle + offset).sin_cos();
                    // The original darkens a third of the hits.
                    let debuff = self
                        .spawn_rng
                        .next_u64()
                        .is_multiple_of(3)
                        .then_some((BuffKind::Darkness, 15.0));
                    self.push_hazard_with(
                        x + 30.0,
                        y + 24.0,
                        cos * 300.0,
                        sin * 300.0,
                        42,
                        ProjectileType::DemonSickle,
                        debuff,
                    );
                }
            } else if kind == NpcType::RedDevil.id() {
                // Unholy Trident: accelerates to about 365 px/s.
                self.push_hazard_with(
                    x + 14.0,
                    y + 24.0,
                    dx / length * 365.0,
                    dy / length * 365.0,
                    160,
                    ProjectileType::UnholyTrident,
                    None,
                );
            } else if kind == NpcType::SpikedJungleSlime.id() {
                // Jungle Spike: 7 px/tick, poisoned.
                let roll = self.spawn_rng.next_u64() % 8;
                let debuff = match roll {
                    0 | 1 => Some((BuffKind::Poisoned, 20.0)),
                    2..=4 => Some((BuffKind::Poisoned, 5.0)),
                    _ => None,
                };
                self.push_hazard_with(
                    x + 12.0,
                    y,
                    dx / length * 420.0,
                    dy / length * 420.0,
                    26,
                    ProjectileType::JungleSpike,
                    debuff,
                );
            } else if kind == NpcType::SpikedIceSlime.id() {
                // Ice Spike: a short, chilly shard.
                self.push_hazard_with(
                    x + 12.0,
                    y,
                    dx / length * 240.0,
                    dy / length * 240.0,
                    18,
                    ProjectileType::IceSpike,
                    None,
                );
            } else if kind == NpcType::BloodSquid.id() {
                // Blood Shot: a slow blob that stops on walls.
                self.push_hazard_with(
                    x + 20.0,
                    y + 30.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    70,
                    ProjectileType::BloodShot,
                    None,
                );
            } else if kind == NpcType::Nailhead.id() {
                // Nail: three per burst with a wide spread.
                let angle = dy.atan2(dx);
                for offset in [-0.25_f32, 0.0, 0.25] {
                    let (sin, cos) = (angle + offset).sin_cos();
                    self.push_hazard_with(
                        x + 9.0,
                        y + 20.0,
                        cos * 420.0,
                        sin * 420.0,
                        30,
                        ProjectileType::Nail,
                        None,
                    );
                }
            } else if kind == NpcType::Clown.id() {
                // Lobbed bomb: forward and up, then gravity.
                self.push_hazard_with(
                    x + 29.0,
                    y + 20.0,
                    dx / length * 180.0,
                    -260.0,
                    120,
                    ProjectileType::HappyBomb,
                    None,
                );
            } else if kind == NpcType::DrManFly.id() {
                // Toxic Flask: lobbed in an arc toward the player.
                self.push_hazard_with(
                    x + 9.0,
                    y + 12.0,
                    dx / length * 420.0,
                    -320.0,
                    100,
                    ProjectileType::Flask,
                    None,
                );
            } else if kind == NpcType::Eyezor.id() {
                // Eye Laser: a fast beam from the eye toward the player.
                self.push_hazard_with(
                    x + 9.0,
                    y + 8.0,
                    dx / length * 480.0,
                    dy / length * 480.0,
                    60,
                    ProjectileType::EyeLaser,
                    None,
                );
            } else if kind == NpcType::AngryNimbus.id() {
                // Rain falls straight down from the cloud.
                self.push_hazard_with(
                    x + 20.0,
                    y + 24.0,
                    0.0,
                    360.0,
                    40,
                    ProjectileType::RainNimbus,
                    None,
                );
            } else if kind == NpcType::IchorSticker.id() {
                // Golden Shower: a wide ichor stream that inflicts Ichor.
                self.push_hazard_with(
                    x + 15.0,
                    y + 15.0,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    80,
                    ProjectileType::GoldenShower,
                    Some((BuffKind::Ichor, 15.0)),
                );
            } else if kind == NpcType::GiantFungiBulb.id() {
                // Fungi Spore: drifts toward the player while sinking.
                self.push_hazard_with(
                    x + 18.0,
                    y + 18.0,
                    dx / length * 120.0,
                    180.0,
                    80,
                    ProjectileType::FungiSpore,
                    None,
                );
            } else if kind == NpcType::Clinger.id() {
                // Cursed Flame: an orb that burns about two thirds of the time.
                let debuff =
                    (self.spawn_rng.next_u64() % 16 < 11).then_some((BuffKind::CursedInferno, 2.5));
                self.push_hazard_with(
                    x + 15.0,
                    y + 10.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    44,
                    ProjectileType::CursedFlame,
                    debuff,
                );
            } else if kind == NpcType::GoblinWarlock.id() {
                // Chaos Ball: a slow sphere that ignores blocks.
                self.push_hazard_with(
                    x + 9.0,
                    y + 20.0,
                    dx / length * 372.0,
                    dy / length * 372.0,
                    20,
                    ProjectileType::ChaosBall,
                    None,
                );
                // It keeps one Shadowflame Apparition alive at a time.
                if !self
                    .npcs
                    .iter()
                    .any(|npc| npc.id() == NpcType::ShadowflameApparition.id())
                {
                    self.add_npc(NpcType::ShadowflameApparition.spawn(x, y - 40.0));
                }
            } else if kind == NpcType::Dreadnautilus.id() {
                // Blood Nautilus Shot: a three-shot spray that ignores blocks.
                let base = dy.atan2(dx);
                for spread in [-0.2f32, 0.0, 0.2] {
                    let angle = base + spread;
                    self.push_hazard_with(
                        x + 60.0,
                        y + 60.0,
                        angle.cos() * 300.0,
                        angle.sin() * 300.0,
                        60,
                        ProjectileType::BloodNautilusShot,
                        None,
                    );
                }
                // It keeps up to three Blood Squids alive.
                let squids = self
                    .npcs
                    .iter()
                    .filter(|npc| npc.id() == NpcType::BloodSquid.id())
                    .count();
                if squids < 3 {
                    self.add_npc(NpcType::BloodSquid.spawn(x, y));
                }
            } else if kind == NpcType::HemogoblinShark.id() {
                // Blood Shot: a heavy blood glob.
                self.push_hazard_with(
                    x + 40.0,
                    y + 25.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    80,
                    ProjectileType::BloodShot,
                    None,
                );
            } else if kind == NpcType::Gastropod.id() {
                // Pink Laser: a fast beam toward the player.
                self.push_hazard_with(
                    x + 10.0,
                    y + 10.0,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    50,
                    ProjectileType::PinkLaser,
                    None,
                );
            } else if kind == NpcType::AngryDandelion.id() {
                // Dandelion Seed: it can only spit downwind.
                if self.weather.wind() * dx >= 0.0 {
                    self.push_hazard_with(
                        x + 11.0,
                        y + 10.0,
                        dx / length * 240.0,
                        dy / length * 240.0,
                        14,
                        ProjectileType::DandelionSeed,
                        None,
                    );
                }
            } else if kind == NpcType::ElfArcher.id() {
                // Flaming Arrow: a third of hits set the player on fire.
                let debuff = self
                    .spawn_rng
                    .next_u64()
                    .is_multiple_of(3)
                    .then_some((BuffKind::OnFire, 7.0));
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 480.0,
                    dy / length * 480.0,
                    90,
                    ProjectileType::Arrow,
                    debuff,
                );
            } else if kind == NpcType::SantaNK1.id() {
                // Four weapons in the original; one weighted roll per attack
                // here.
                let roll = self.spawn_rng.next_u64() % 20;
                let (shot, damage) = match roll {
                    0..=11 => (ProjectileType::DeadeyeBullet, 72),
                    12..=15 => (ProjectileType::Missile, 84),
                    16..=18 => (ProjectileType::Present, 100),
                    _ => (ProjectileType::Spike, 160),
                };
                self.push_hazard_with(
                    x + 56.0,
                    y + 70.0,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    damage,
                    shot,
                    None,
                );
            } else if kind == NpcType::MourningWood.id() {
                // Alternates a Flaming Wood volley and a Greek Fire stream.
                let (shot, damage) = if self.spawn_rng.next_u64().is_multiple_of(2) {
                    (ProjectileType::FlamingWood, 100)
                } else {
                    (ProjectileType::GreekFire, 80)
                };
                self.push_hazard_with(
                    x + 30.0,
                    y + 40.0,
                    dx / length * 300.0,
                    dy / length * 300.0,
                    damage,
                    shot,
                    None,
                );
            } else if kind == NpcType::HeadlessHorseman.id() {
                // Pumpkin Head: it homes in the original; straight here.
                self.push_hazard_with(
                    x + 40.0,
                    y + 20.0,
                    dx / length * 240.0,
                    dy / length * 240.0,
                    80,
                    ProjectileType::PumpkinHead,
                    None,
                );
            } else if kind == NpcType::ElfCopter.id() {
                // Deadeye Bullet: a quick aimed shot.
                self.push_hazard_with(
                    x + 25.0,
                    y + 25.0,
                    dx / length * 480.0,
                    dy / length * 480.0,
                    64,
                    ProjectileType::DeadeyeBullet,
                    None,
                );
            } else if kind == NpcType::PirateCaptain.id() {
                // Alternates a Deadeye Bullet and a heavy Cannonball.
                if self.spawn_rng.next_u64().is_multiple_of(2) {
                    self.push_hazard_with(
                        x + 9.0,
                        y + 20.0,
                        dx / length * 480.0,
                        dy / length * 480.0,
                        30,
                        ProjectileType::DeadeyeBullet,
                        None,
                    );
                } else {
                    self.push_hazard_with(
                        x + 9.0,
                        y + 20.0,
                        dx / length * 300.0,
                        dy / length * 300.0,
                        200,
                        ProjectileType::Cannonball,
                        None,
                    );
                }
            } else if kind == NpcType::GoblinSorcerer.id() {
                // Chaos Balls fly straight through blocks at ~6 px/tick.
                self.push_hazard_with(
                    x + 9.0,
                    y + 19.0,
                    dx / length * 364.0,
                    dy / length * 364.0,
                    20,
                    ProjectileType::ChaosBall,
                    None,
                );
            } else if kind == NpcType::Corruptor.id() {
                // Vile Spit flies straight at 7 px/tick.
                self.push_hazard_with(
                    x + 22.0,
                    y + 22.0,
                    dx / length * 420.0,
                    dy / length * 420.0,
                    65,
                    ProjectileType::VileSpit,
                    None,
                );
            } else if kind == NpcType::DarkCaster.id() {
                // Water spheres pass through walls at 22.5 tiles per second.
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 360.0,
                    dy / length * 360.0,
                    20,
                    ProjectileType::WaterSphere,
                    None,
                );
            } else {
                let stinger = kind == NpcType::Hornet.id() || kind == NpcType::MossHornet.id();
                let shot = if stinger {
                    ProjectileType::Stinger
                } else {
                    ProjectileType::Feather
                };
                let mut debuff = None;
                if stinger && self.spawn_rng.next_u64().is_multiple_of(3) {
                    debuff = Some((BuffKind::Poisoned, 10.0));
                }
                let damage = if kind == NpcType::MossHornet.id() {
                    60
                } else {
                    12
                };
                self.push_hazard_with(
                    x,
                    y,
                    dx / length * 220.0,
                    dy / length * 220.0,
                    damage,
                    shot,
                    debuff,
                );
            }
        }
        let boss = self
            .npcs
            .iter()
            .find(|npc| npc.boss_phase() == Some(2))
            .map(|npc| (npc.id(), npc.net_id(), npc.x(), npc.y()));
        if let Some((id, boss_id, x, y)) = boss {
            self.servant_timer -= dt;
            if self.servant_timer <= 0.0 {
                let servant = match id {
                    4 | 65 => Some(Npc::demon_eye(3, x, y)),
                    5 | 61 => Some(Npc::slime(2, x, y)),
                    6 => Some(Npc::cave_bat(7, x, y)),
                    _ => None,
                };
                if let Some(servant) = servant
                    && self.npcs.len() < MAX_NPCS
                {
                    self.add_npc(servant);
                }
                if id == NpcType::BrainOfCthulhu.id() && self.npcs.len() < MAX_NPCS {
                    // Creepers are extensions of the Brain's health pool, so
                    // the pool owns their network identities.
                    let index = self.add_npc(Npc::creeper(NpcType::Creeper.id(), x, y));
                    let creeper_id = self.npcs[index].net_id();
                    self.creeper_owner.insert(creeper_id, boss_id);
                }
                if !targets.is_empty() {
                    match id {
                        4 => {
                            let shot = ProjectileType::EyeLaser;
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.25f32, 0.0, 0.25] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 240.0,
                                        angle.sin() * 240.0,
                                        15,
                                    );
                                }
                            }
                        }
                        5 => {
                            let shot = ProjectileType::Generic;
                            for index in 0..8u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 8.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 180.0,
                                    angle.sin() * 180.0,
                                    12,
                                );
                            }
                        }
                        6 => {
                            let shot = ProjectileType::QueenStinger;
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.4f32, -0.2, 0.0, 0.2, 0.4] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 260.0,
                                        angle.sin() * 260.0,
                                        11,
                                    );
                                }
                            }
                        }
                        8 => {
                            let shot = ProjectileType::Skull;
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.3f32, 0.0, 0.3] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 200.0,
                                        angle.sin() * 200.0,
                                        18,
                                    );
                                }
                            }
                        }
                        9 => {
                            let shot = ProjectileType::Generic;
                            for index in 0..6u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 6.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 160.0,
                                    angle.sin() * 160.0,
                                    10,
                                );
                            }
                        }
                        30 => {
                            let shot = ProjectileType::Generic;
                            for index in 0..4u8 {
                                let angle = f32::from(index) * std::f32::consts::FRAC_PI_2;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 150.0,
                                    angle.sin() * 150.0,
                                    14,
                                );
                            }
                        }
                        50 => {
                            let shot = ProjectileType::EyeLaser;
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.2f32, 0.0, 0.2] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 240.0,
                                        angle.sin() * 240.0,
                                        22,
                                    );
                                }
                            }
                        }
                        60 => {
                            let shot = ProjectileType::SharknadoBolt;
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.5f32, -0.25, 0.0, 0.25, 0.5] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 180.0,
                                        angle.sin() * 180.0,
                                        15,
                                    );
                                }
                            }
                        }
                        61 => {
                            let shot = ProjectileType::RegalGel;
                            for index in 0..5u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 5.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 170.0,
                                    angle.sin() * 170.0,
                                    12,
                                );
                            }
                        }
                        62 => {
                            let shot = ProjectileType::DeathLaser;
                            for index in 0..8u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 8.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 200.0,
                                    angle.sin() * 200.0,
                                    16,
                                );
                            }
                        }
                        63 => {
                            let shot = ProjectileType::ThornBall;
                            for index in 0..10u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 10.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 120.0,
                                    angle.sin() * 120.0,
                                    10,
                                );
                            }
                        }
                        64 => {
                            let shot = ProjectileType::GolemBeam;
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.15f32, 0.15] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 260.0,
                                        angle.sin() * 260.0,
                                        20,
                                    );
                                }
                            }
                        }
                        65 => {
                            let shot = ProjectileType::PhantasmalEye;
                            for index in 0..12u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 12.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 150.0,
                                    angle.sin() * 150.0,
                                    25,
                                );
                            }
                        }
                        66 => {
                            let shot = ProjectileType::PrismaticBolt;
                            // Enraged by daylight: twice as many rays.
                            let rays: u8 = if self.is_night() { 6 } else { 12 };
                            for index in 0..rays {
                                let angle =
                                    f32::from(index) * std::f32::consts::TAU / f32::from(rays);
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 220.0,
                                    angle.sin() * 220.0,
                                    18,
                                );
                            }
                        }
                        67 => {
                            let shot = ProjectileType::Bomb;
                            // Prime's spinning phase sprays lasers in every
                            // direction.
                            for index in 0..8u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 8.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 210.0,
                                    angle.sin() * 210.0,
                                    20,
                                );
                            }
                            // Each surviving arm also fires an aimed laser.
                            let arm_positions: Vec<(f32, f32)> = self
                                .prime_arms
                                .iter()
                                .filter(|state| state.head == boss_id)
                                .flat_map(|state| state.arms.iter())
                                .filter_map(|arm| {
                                    self.npcs
                                        .iter()
                                        .find(|npc| npc.net_id() == *arm && npc.active())
                                        .map(|npc| (npc.x(), npc.y()))
                                })
                                .collect();
                            for (arm_x, arm_y) in arm_positions {
                                if let Some((target_x, target_y)) =
                                    nearest_target(arm_x, arm_y, &targets)
                                {
                                    let dx = target_x - arm_x;
                                    let dy = target_y - arm_y;
                                    let length = (dx * dx + dy * dy).sqrt().max(1.0);
                                    self.push_hazard_typed(
                                        shot,
                                        arm_x,
                                        arm_y,
                                        dx / length * 280.0,
                                        dy / length * 280.0,
                                        16,
                                    );
                                }
                            }
                        }
                        68 => {
                            let shot = ProjectileType::EyeLaser;
                            // Retinazer's paired lasers.
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.12f32, 0.12] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 320.0,
                                        angle.sin() * 320.0,
                                        22,
                                    );
                                }
                            }
                        }
                        69 => {
                            let shot = ProjectileType::CursedFlame;
                            // Spazmatism's cursed flame fan.
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.5f32, -0.25, 0.0, 0.25, 0.5] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 200.0,
                                        angle.sin() * 200.0,
                                        16,
                                    );
                                }
                            }
                        }
                        70 => {
                            let shot = ProjectileType::Fireball;
                            // Lunatic Cultist's bolt spread.
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.3f32, -0.1, 0.1, 0.3] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 260.0,
                                        angle.sin() * 260.0,
                                        20,
                                    );
                                }
                            }
                        }
                        71 => {
                            let shot = ProjectileType::IceSpike;
                            // Deerclops stomp: a ring of ice shards.
                            for index in 0..6u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 6.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 190.0,
                                    angle.sin() * 190.0,
                                    22,
                                );
                            }
                        }
                        72 => {
                            let shot = ProjectileType::MartianLaser;
                            // Saucer bombing run: three bombs fall below it.
                            for offset in [-60.0f32, 0.0, 60.0] {
                                self.push_hazard_typed(
                                    shot,
                                    x + offset,
                                    y,
                                    offset * 0.6,
                                    260.0,
                                    24,
                                );
                            }
                        }
                        88 => {
                            let shot = ProjectileType::Cannonball;
                            // Flying Dutchman's cannon broadside.
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let base = (target_y - y).atan2(target_x - x);
                                for spread in [-0.45f32, -0.15, 0.15, 0.45] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 240.0,
                                        angle.sin() * 240.0,
                                        26,
                                    );
                                }
                            }
                        }
                        84 => {
                            let shot = ProjectileType::FrostShard;
                            // Ice Queen's ring of frost shards.
                            for index in 0..12u8 {
                                let angle = f32::from(index) * std::f32::consts::TAU / 12.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 170.0,
                                    angle.sin() * 170.0,
                                    20,
                                );
                            }
                        }
                        90 => {
                            let shot = ProjectileType::PineNeedle;
                            // Everscream alternates an ornament ring with an
                            // aimed needle spread.
                            if self.boss_volley.is_multiple_of(2) {
                                for index in 0..8u8 {
                                    let angle = f32::from(index) * std::f32::consts::TAU / 8.0;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 190.0,
                                        angle.sin() * 190.0,
                                        18,
                                    );
                                }
                            } else {
                                let base = match nearest_target(x, y, &targets) {
                                    Some((target_x, target_y)) => {
                                        (target_y - y).atan2(target_x - x)
                                    }
                                    None => 0.0,
                                };
                                for spread in [-0.2f32, 0.0, 0.2] {
                                    let angle = base + spread;
                                    self.push_hazard_typed(
                                        shot,
                                        x,
                                        y,
                                        angle.cos() * 300.0,
                                        angle.sin() * 300.0,
                                        22,
                                    );
                                }
                            }
                        }
                        79 => {
                            let shot = ProjectileType::FlamingScythe;
                            // Pumpking's scythes spiral: each volley is turned
                            // by a fixed step from the previous one.
                            let offset = f32::from(self.boss_volley) * 0.4;
                            for index in 0..10u8 {
                                let angle =
                                    offset + f32::from(index) * std::f32::consts::TAU / 10.0;
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    angle.cos() * 180.0,
                                    angle.sin() * 180.0,
                                    18,
                                );
                            }
                        }
                        _ => {
                            let shot = ProjectileType::Generic;
                            if let Some((target_x, target_y)) = nearest_target(x, y, &targets) {
                                let dx = target_x - x;
                                let dy = target_y - y;
                                let length = (dx * dx + dy * dy).sqrt().max(1.0);
                                self.push_hazard_typed(
                                    shot,
                                    x,
                                    y,
                                    dx / length * 240.0,
                                    dy / length * 240.0,
                                    15,
                                );
                            }
                        }
                    }
                }
                self.boss_volley = self.boss_volley.wrapping_add(1);
                self.servant_timer = SERVANT_INTERVAL;
            }
        } else {
            self.servant_timer = SERVANT_INTERVAL;
        }

        let worm_of: BTreeMap<u16, usize> = self
            .worms
            .iter()
            .enumerate()
            .flat_map(|(index, worm)| {
                std::iter::once(worm.head)
                    .chain(worm.segments.iter().copied())
                    .map(move |id| (id, index))
            })
            .collect();
        let creeper_owner = self.creeper_owner.clone();
        for projectile in &mut self.projectiles {
            projectile.update(dt, &self.world, &self.tile_registry);
            for index in 0..self.npcs.len() {
                if !self.npcs[index].active() {
                    continue;
                }
                let npc_id = self.npcs[index].net_id();
                // Creepers are hit through their Brain's health pool.
                let target = match creeper_owner.get(&npc_id) {
                    Some(&brain) => self
                        .npcs
                        .iter()
                        .position(|npc| npc.net_id() == brain && npc.active()),
                    None => Some(index),
                };
                let Some(target) = target else {
                    continue;
                };
                let before = self.npcs[target].life();
                projectile.hit_npc(&mut self.npcs[target]);
                let lost = before - self.npcs[target].life();
                if lost > 0
                    && let Some(&worm) = worm_of.get(&self.npcs[target].net_id())
                {
                    self.worms[worm].life = (self.worms[worm].life - lost).max(0);
                }
            }
        }
        let mut sand = Vec::new();
        let mut blasts = Vec::new();
        let targets: Vec<(f32, f32)> = self
            .players
            .values()
            .map(|player| {
                let bounds = player.player.bounds();
                (
                    bounds.x + bounds.width / 2.0,
                    bounds.y + bounds.height / 2.0,
                )
            })
            .collect();
        let mut curses = Vec::new();
        let mut rockets = Vec::new();
        let mut flasks = Vec::new();
        for hazard in &mut self.hazards {
            if hazard.gravity > 0.0 {
                hazard.vy = (hazard.vy + hazard.gravity * dt).min(600.0);
            }
            if matches!(
                hazard.kind,
                ProjectileType::DesertCurse | ProjectileType::LostSoul
            ) {
                // The curse and the Lost Soul home in on the nearest player.
                let center = (
                    hazard.x + hazard.width / 2.0,
                    hazard.y + hazard.height / 2.0,
                );
                if let Some((px, py)) = nearest_target(center.0, center.1, &targets) {
                    let (dx, dy) = (px - center.0, py - center.1);
                    let distance = (dx * dx + dy * dy).sqrt().max(1.0);
                    let speed = (hazard.vx * hazard.vx + hazard.vy * hazard.vy)
                        .sqrt()
                        .max(1.0);
                    let turn = (3.0 * dt).min(1.0);
                    hazard.vx += (dx / distance * speed - hazard.vx) * turn;
                    hazard.vy += (dy / distance * speed - hazard.vy) * turn;
                }
            }
            let next_x = hazard.x + hazard.vx * dt;
            let next_y = hazard.y + hazard.vy * dt;
            hazard.life -= dt;
            if hazard.life <= 0.0 {
                if hazard.kind == ProjectileType::HappyBomb {
                    blasts.push((
                        hazard.x + hazard.width / 2.0,
                        hazard.y + hazard.height / 2.0,
                    ));
                }
                if hazard.kind == ProjectileType::DesertCurse {
                    curses.push((
                        hazard.x + hazard.width / 2.0,
                        hazard.y + hazard.height / 2.0,
                    ));
                }
                if hazard.kind == ProjectileType::Flask {
                    flasks.push((
                        hazard.x + hazard.width / 2.0,
                        hazard.y + hazard.height / 2.0,
                    ));
                }
                continue;
            }
            // Arcing hazards stop on terrain; sand balls leave a sand tile
            // where they stop.
            if hazard.gravity > 0.0
                || matches!(
                    hazard.kind,
                    ProjectileType::FrostBlast
                        | ProjectileType::Rocket
                        | ProjectileType::JungleSpike
                        | ProjectileType::BloodShot
                        | ProjectileType::Nail
                )
            {
                let center = (
                    (next_x + hazard.width / 2.0).max(0.0),
                    (next_y + hazard.height / 2.0).max(0.0),
                );
                let (tx, ty) = ((center.0 / TILE) as usize, (center.1 / TILE) as usize);
                let blocked = self.world.tile(tx, ty).is_some_and(|tile| {
                    collision_kind(tile, &self.tile_registry) != CollisionKind::None
                });
                if blocked {
                    if hazard.kind == ProjectileType::SandBall {
                        let rest = (
                            (hazard.x + hazard.width / 2.0).max(0.0),
                            (hazard.y + hazard.height / 2.0).max(0.0),
                        );
                        sand.push(((rest.0 / TILE) as usize, (rest.1 / TILE) as usize));
                    }
                    if hazard.kind == ProjectileType::HappyBomb {
                        blasts.push((
                            hazard.x + hazard.width / 2.0,
                            hazard.y + hazard.height / 2.0,
                        ));
                    }
                    if hazard.kind == ProjectileType::Rocket {
                        rockets.push((
                            hazard.x + hazard.width / 2.0,
                            hazard.y + hazard.height / 2.0,
                        ));
                    }
                    if hazard.kind == ProjectileType::Flask {
                        flasks.push((
                            hazard.x + hazard.width / 2.0,
                            hazard.y + hazard.height / 2.0,
                        ));
                    }
                    hazard.life = 0.0;
                    continue;
                }
            }
            if hazard.kind == ProjectileType::ShadowBeam {
                // Shadow Beams reflect off solid tiles, one axis at a time.
                let center = (
                    (next_x + hazard.width / 2.0).max(0.0),
                    (next_y + hazard.height / 2.0).max(0.0),
                );
                let blocked = |px: f32, py: f32| {
                    let (tx, ty) = ((px.max(0.0) / TILE) as usize, (py.max(0.0) / TILE) as usize);
                    self.world.tile(tx, ty).is_some_and(|tile| {
                        collision_kind(tile, &self.tile_registry) != CollisionKind::None
                    })
                };
                if blocked(center.0, hazard.y + hazard.height / 2.0) {
                    hazard.vx = -hazard.vx;
                } else {
                    hazard.x = next_x;
                }
                if blocked(hazard.x + hazard.width / 2.0, center.1) {
                    hazard.vy = -hazard.vy;
                } else {
                    hazard.y = next_y;
                }
            } else if hazard.kind == ProjectileType::SniperBullet {
                // The original updates the bullet eight times per tick; step
                // it so thin walls still stop it.
                const STEPS: u8 = 8;
                let step_x = hazard.vx * dt / f32::from(STEPS);
                let step_y = hazard.vy * dt / f32::from(STEPS);
                let mut hit = false;
                for _ in 0..STEPS {
                    let step_next_x = hazard.x + step_x;
                    let step_next_y = hazard.y + step_y;
                    let (tx, ty) = (
                        ((step_next_x + hazard.width / 2.0).max(0.0) / TILE) as usize,
                        ((step_next_y + hazard.height / 2.0).max(0.0) / TILE) as usize,
                    );
                    let blocked = self.world.tile(tx, ty).is_some_and(|tile| {
                        collision_kind(tile, &self.tile_registry) != CollisionKind::None
                    });
                    if blocked {
                        hit = true;
                        break;
                    }
                    hazard.x = step_next_x;
                    hazard.y = step_next_y;
                }
                if hit {
                    hazard.life = 0.0;
                    continue;
                }
            } else {
                hazard.x = next_x;
                hazard.y = next_y;
            }
            if hazard.friendly {
                // Friendly hazards only hit hostile NPCs.
                for npc in &mut self.npcs {
                    if !npc.active() || npc.is_town_npc() || Some(npc.net_id()) == hazard.owner_npc
                    {
                        continue;
                    }
                    if hazard.bounds().intersects(&npc.bounds()) {
                        npc.take_damage(hazard.damage);
                        hazard.life = 0.0;
                        break;
                    }
                }
                continue;
            }
            for player in self.players.values_mut() {
                if !hazard.bounds().intersects(&player.player.bounds()) {
                    continue;
                }
                // The curse only damages with its final burst.
                if hazard.kind == ProjectileType::DesertCurse {
                    continue;
                }
                // Bombs explode over an area instead of hitting once.
                if hazard.kind == ProjectileType::HappyBomb {
                    blasts.push((
                        hazard.x + hazard.width / 2.0,
                        hazard.y + hazard.height / 2.0,
                    ));
                    hazard.life = 0.0;
                    break;
                }
                if player.player.take_damage(hazard.damage) {
                    if hazard.kind == ProjectileType::Flask {
                        flasks.push((
                            hazard.x + hazard.width / 2.0,
                            hazard.y + hazard.height / 2.0,
                        ));
                    }
                    if let Some((kind, seconds)) = hazard.debuff {
                        player.player.buffs_mut().apply(kind, seconds);
                    }
                    // Frost Beams also freeze a fifth of the time.
                    if hazard.kind == ProjectileType::FrostBeam
                        && self.spawn_rng.next_u64().is_multiple_of(5)
                    {
                        player.player.buffs_mut().apply(BuffKind::Frozen, 1.0);
                    }
                    hazard.life = 0.0;
                    break;
                }
            }
        }
        // Happy Bomb explosions hit everyone in an 8x8 tile square.
        for (x, y) in blasts {
            let area = Rect::new(x - 64.0, y - 64.0, 128.0, 128.0);
            for player in self.players.values_mut() {
                if area.intersects(&player.player.bounds()) {
                    player.player.take_damage(HAPPY_BOMB_DAMAGE);
                }
            }
        }
        // Desert Spirit curses burst after three seconds.
        for (x, y) in curses {
            let area = Rect::new(
                x - DESERT_CURSE_RADIUS,
                y - DESERT_CURSE_RADIUS,
                DESERT_CURSE_RADIUS * 2.0,
                DESERT_CURSE_RADIUS * 2.0,
            );
            for player in self.players.values_mut() {
                if area.intersects(&player.player.bounds()) {
                    player.player.take_damage(DESERT_CURSE_DAMAGE);
                }
            }
        }
        // Rocket explosions hit everyone in an 8x8 tile square.
        for (x, y) in rockets {
            let area = Rect::new(x - 64.0, y - 64.0, 128.0, 128.0);
            for player in self.players.values_mut() {
                if area.intersects(&player.player.bounds()) {
                    player.player.take_damage(ROCKET_DAMAGE);
                }
            }
        }
        // A shattered flask leaves a toxic gas cloud behind.
        for (x, y) in flasks {
            self.push_hazard_with(
                x - 24.0,
                y - 24.0,
                0.0,
                0.0,
                TOXIC_GAS_DAMAGE,
                ProjectileType::ToxicGas,
                None,
            );
        }
        for (x, y) in sand {
            let Some(tile) = self.world.tile(x, y).copied() else {
                continue;
            };
            if tile.is_active() {
                continue;
            }
            let mut placed = tile;
            placed.active = true;
            placed.block = BLOCK_SAND;
            self.world.set_tile(x, y, placed);
            self.on_tile_edited(x, y);
        }
        self.hazards.retain(|hazard| hazard.life > 0.0);
        self.update_worms();
        self.update_prime_arms(dt);
        self.update_mounts();
        self.update_brains();

        let mut loot = Vec::new();
        let mut babies = Vec::new();
        for npc in &self.npcs {
            if npc.active() {
                continue;
            }
            let (x, y) = (npc.x(), npc.y());
            for item in npc.roll_loot(&mut self.spawn_rng) {
                loot.push((item, x, y));
            }
            // A Mother Slime sheds one to three Baby Slimes.
            if npc.id() == NpcType::MotherSlime.id() {
                let count = 1 + usize::try_from(self.spawn_rng.next_u64() % 3).unwrap_or(0);
                for index in 0..count {
                    let shift = f32::from(u8::try_from(index).unwrap_or(0)) - 1.0;
                    babies.push((NpcType::BabySlime, x + shift * 20.0, y));
                }
            }
            // A Corrupt Slime sheds two or three Slimelings.
            if npc.id() == NpcType::CorruptSlime.id() {
                let count = 2 + usize::try_from(self.spawn_rng.next_u64() % 2).unwrap_or(0);
                for index in 0..count {
                    let shift = f32::from(u8::try_from(index).unwrap_or(0)) - 1.5;
                    babies.push((NpcType::Slimeling, x + shift * 16.0, y));
                }
            }
            // A dead Pirate Captain leaves a Pirate's Curse behind.
            if npc.id() == NpcType::PirateCaptain.id() {
                babies.push((NpcType::PiratesCurse, x, y));
            }
            // A Star Cell breaks into two Mini Star Cells.
            if npc.id() == NpcType::StarCell.id() {
                babies.push((NpcType::MiniStarCell, x - 8.0, y));
                babies.push((NpcType::MiniStarCell, x + 8.0, y));
            }
            // Defeating the Wall of Flesh enters Hardmode.
            if npc.id() == NpcType::WallOfFlesh.id() {
                self.hardmode = true;
            }
        }
        for (item, x, y) in loot {
            let id = self.allocate_drop_id();
            self.drops.push(
                ItemDrop::new(item, x, y)
                    .with_lifetime(self.drop_lifetime)
                    .with_net_id(id),
            );
        }
        self.track_invasion_kills();
        self.apply_probe_escapes();
        self.npcs.retain(Npc::active);
        for (kind, x, y) in babies {
            self.add_npc(kind.spawn(x.max(0.0), y));
        }
        self.projectiles.retain(Projectile::active);
        for drop in &mut self.drops {
            drop.update(dt, &self.world, &self.tile_registry);
            if !drop.active() {
                continue;
            }
            for player in self.players.values_mut() {
                drop.try_pickup(
                    player.player.bounds(),
                    &mut player.inventory,
                    &self.item_registry,
                );
                if !drop.active() {
                    break;
                }
            }
        }
        self.drops.retain(ItemDrop::active);
    }

    /// Network snapshots of all active NPCs.
    #[must_use]
    pub fn npc_snapshots(&self) -> Vec<NpcSync> {
        self.npcs
            .iter()
            .map(|npc| {
                let identity = i16::try_from(npc.net_id()).unwrap_or(i16::MAX);
                let kind = i16::try_from(npc.id()).unwrap_or(i16::MAX);
                let mut sync = NpcSync::new(identity, kind, npc.x(), npc.y()).with_life(npc.life());
                sync.vx = npc.vx();
                sync.vy = npc.vy();
                if let Some(phase) = npc.boss_phase() {
                    sync.ai = vec![f32::from(phase)];
                }
                sync
            })
            .collect()
    }
}

/// Finds timer tiles once, when a world is loaded.
fn scan_wire_timers(world: &World) -> Vec<WireTimer> {
    let mut timers = Vec::new();
    for y in 0..world.height() {
        for x in 0..world.width() {
            let Some(tile) = world.tile(x, y) else {
                continue;
            };
            if !tile.is_active() {
                continue;
            }
            if let Some(period) = terraria_world::wiring::timer_period(tile.block) {
                timers.push(WireTimer {
                    position: (x, y),
                    remaining: period,
                    period,
                });
            }
        }
    }
    timers
}

/// Gravity of a hazard kind, in pixels per second squared.
fn hazard_gravity(kind: ProjectileType) -> f32 {
    match kind {
        // Antlion sand balls arc and fall (the original's 0.2 px/tick²).
        ProjectileType::SandBall
        | ProjectileType::HappyBomb
        | ProjectileType::Flask
        | ProjectileType::GreekFire
        | ProjectileType::SnowBall => 720.0,
        _ => 0.0,
    }
}

/// Lifetime of a hazard kind in seconds.
fn hazard_life(kind: ProjectileType) -> f32 {
    match kind {
        ProjectileType::SandBall
        | ProjectileType::HappyBomb
        | ProjectileType::AncientStorm
        | ProjectileType::UnholyTrident => 5.0,
        // Shadow Beam: 112.5 tiles at 600 px/s; the curse bursts at 3 s.
        ProjectileType::ShadowBeam | ProjectileType::DesertCurse | ProjectileType::Nail => 3.0,
        ProjectileType::InfernoBolt | ProjectileType::LostSoul => 2.5,
        ProjectileType::FrostBeam | ProjectileType::ToxicGas => 2.0,
        ProjectileType::SniperBullet => 0.63,
        ProjectileType::DeadeyeBullet => 1.5,
        _ => 4.0,
    }
}

/// House bounds in tiles from a pixel rect.
fn house_from_rect(rect: Rect) -> House {
    House {
        left: (rect.x / TILE) as usize,
        top: (rect.y / TILE) as usize,
        right: ((rect.x + rect.width) / TILE) as usize,
        bottom: ((rect.y + rect.height) / TILE) as usize,
    }
}

/// Tile scan around a point, in tiles.
fn scan_around(x: f32, y: f32) -> (usize, usize, usize, usize) {
    let left = ((x / TILE) - 50.0).max(0.0) as usize;
    let top = ((y / TILE) - 35.0).max(0.0) as usize;
    (left, top, 100, 70)
}

/// Nearest hostile NPC center to a point, within forty tiles.
fn nearest_enemy(npcs: &[Npc], x: f32, y: f32) -> Option<(f32, f32)> {
    const RANGE: f32 = 40.0 * TILE;
    npcs.iter()
        .filter(|npc| npc.active() && !npc.is_town_npc())
        .map(|npc| {
            let center = (npc.x() + npc.width() / 2.0, npc.y() + npc.height() / 2.0);
            let distance = (center.0 - x).powi(2) + (center.1 - y).powi(2);
            (distance, center)
        })
        .filter(|(distance, _)| *distance <= RANGE * RANGE)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, center)| center)
}

fn nearest(npc: &Npc, targets: &[(f32, f32)]) -> Option<(f32, f32)> {
    nearest_target(
        npc.x() + npc.width() / 2.0,
        npc.y() + npc.height() / 2.0,
        targets,
    )
}

fn nearest_target(x: f32, y: f32, targets: &[(f32, f32)]) -> Option<(f32, f32)> {
    targets.iter().copied().min_by(|a, b| {
        let da = (a.0 - x).powi(2) + (a.1 - y).powi(2);
        let db = (b.0 - x).powi(2) + (b.1 - y).powi(2);
        da.total_cmp(&db)
    })
}
