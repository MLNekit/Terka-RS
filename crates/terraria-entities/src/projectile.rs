//! Projectiles and their hit detection.

// Physics coordinates are f32; tile indices are bounded by the world.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_world::world::World;

use crate::collision::{TileRegistry, rect_collision};
use crate::npc::Npc;

const PROJECTILE_SIZE: f32 = 8.0;
const DEFAULT_LIFE: f32 = 3.0;
const MAX_SUBSTEP: f32 = 8.0;
/// Push speed applied to an NPC on hit.
const KNOCKBACK_SPEED: f32 = 140.0;
/// Seconds an NPC is pushed before its AI resumes.
const KNOCKBACK_SECONDS: f32 = 0.18;

/// Kind of projectile, shared by client and server.
///
/// Ids are the prototype's own space; the Terraria texture mapping lives in
/// `docs/specs/projectiles.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProjectileType {
    /// Unclassified projectile.
    #[default]
    Generic = 0,
    /// Arrow shot by a bow.
    Arrow = 1,
    /// Eye of Cthulhu laser.
    EyeLaser = 2,
    /// Harpy feather.
    Feather = 3,
    /// Hornet stinger.
    Stinger = 4,
    /// Dark Caster water sphere.
    WaterSphere = 5,
    /// Skeletron skull.
    Skull = 6,
    /// Destroyer, Retinazer and Wall of Flesh death laser.
    DeathLaser = 7,
    /// Spazmatism cursed flame.
    CursedFlame = 8,
    /// Skeletron Prime bomb.
    Bomb = 9,
    /// Queen Bee stinger.
    QueenStinger = 10,
    /// Duke Fishron sharknado bolt.
    SharknadoBolt = 11,
    /// Queen Slime regal gel.
    RegalGel = 12,
    /// Plantera thorn ball.
    ThornBall = 13,
    /// Golem eye beam.
    GolemBeam = 14,
    /// Moon Lord phantasmal eye.
    PhantasmalEye = 15,
    /// Empress of Light prismatic bolt.
    PrismaticBolt = 16,
    /// Lunatic Cultist fireball.
    Fireball = 17,
    /// Deerclops ice spike.
    IceSpike = 18,
    /// Martian Saucer laser.
    MartianLaser = 19,
    /// Flying Dutchman cannonball.
    Cannonball = 20,
    /// Ice Queen frost shard.
    FrostShard = 21,
    /// Everscream pine needle.
    PineNeedle = 22,
    /// Pumpking flaming scythe.
    FlamingScythe = 23,
    /// Antlion sand ball.
    SandBall = 24,
    /// Corruptor spit (a projectile-like NPC in the original).
    VileSpit = 25,
    /// Fire Imp burning sphere (NPC 25 in the original).
    BurningSphere = 26,
    /// Goblin Sorcerer spell (NPC 30 in the original).
    ChaosBall = 27,
    /// Clown bomb that explodes in an area.
    HappyBomb = 28,
    /// Necromancer Shadow Beam that reflects off walls.
    ShadowBeam = 29,
    /// Hoplite javelin.
    Javelin = 30,
    /// Ice Elemental frost orb.
    FrostBlast = 31,
    /// Paladin hammer.
    PaladinsHammer = 32,
    /// Diabolist fire bolt.
    InfernoBolt = 33,
    /// Desert Spirit homing curse.
    DesertCurse = 34,
    /// Ice Golem frost beam.
    FrostBeam = 35,
    /// Sand Elemental stationary sandnado.
    AncientStorm = 36,
    /// Ragged Caster homing soul.
    LostSoul = 37,
    /// Skeleton Commando rocket.
    Rocket = 38,
    /// Skeleton Sniper bullet.
    SniperBullet = 39,
    /// Tactical Skeleton shotgun pellet.
    DeadeyeBullet = 40,
    /// Rune Wizard blast.
    RuneBlast = 43,
    /// Demon sickle.
    DemonSickle = 44,
    /// Red Devil trident.
    UnholyTrident = 45,
    /// Spiked Jungle Slime spike.
    JungleSpike = 46,
    /// Blood Squid shot.
    BloodShot = 47,
    /// Nailhead nail.
    Nail = 48,
    /// Salamander poison spit.
    PoisonSpit = 41,
    /// Giant Cursed Skull flame.
    Shadowflame = 42,
    /// Dr. Man Fly toxic flask.
    Flask = 49,
    /// Toxic gas left by the flask.
    ToxicGas = 50,
    /// Rain drop from an Angry Nimbus.
    RainNimbus = 51,
    /// Ichor Sticker's Golden Shower stream.
    GoldenShower = 52,
    /// Spore fired by a Giant Fungi Bulb.
    FungiSpore = 53,
    /// Dreadnautilus blood spray.
    BloodNautilusShot = 54,
    /// Gastropod pink laser.
    PinkLaser = 55,
    /// Truffle defensive spore.
    TruffleSpore = 56,
    /// Angry Dandelion seed.
    DandelionSeed = 57,
    /// Santa-NK1 missile.
    Missile = 58,
    /// Santa-NK1 present.
    Present = 59,
    /// Santa-NK1 spike ball.
    Spike = 60,
    /// Mourning Wood flaming wood.
    FlamingWood = 61,
    /// Mourning Wood Greek fire.
    GreekFire = 62,
    /// Headless Horseman pumpkin.
    PumpkinHead = 63,
    /// Frost Legion snowball.
    SnowBall = 64,
    /// Frost Legion snowman bullet.
    SnowmanBullet = 65,
    /// Gigazapper electric spearhead.
    GigazapperSpear = 66,
    /// Martian Walker laser ray.
    MartianWalkerLaser = 67,
    /// Scutlix Gunner laser ray.
    ScutlixLaser = 68,
    /// Tesla Turret electric bolt.
    ElectricBolt = 69,
    /// Brain Scrambler bolt.
    BrainScramblingBolt = 70,
    /// Nebula Floater laser.
    NebulaLaser = 71,
    /// Alien Queen goop.
    AlienGoop = 72,
    /// Stargazer cosmic ray.
    StardustLaser = 73,
    /// Predictor piercer.
    NebulaPiercer = 74,
    /// Storm Diver laser.
    VortexLaser = 75,
    /// Evolution Beast homing sphere.
    NebulaSphere = 76,
    /// Rock Golem boulder.
    Rock = 77,
}

impl ProjectileType {
    /// Raw id stored in snapshots.
    #[must_use]
    pub fn id(self) -> u16 {
        self as u16
    }

    /// Type for a raw id, if known.
    #[must_use]
    pub fn from_id(id: u16) -> Option<Self> {
        Some(match id {
            0 => Self::Generic,
            1 => Self::Arrow,
            2 => Self::EyeLaser,
            3 => Self::Feather,
            4 => Self::Stinger,
            5 => Self::WaterSphere,
            6 => Self::Skull,
            7 => Self::DeathLaser,
            8 => Self::CursedFlame,
            9 => Self::Bomb,
            10 => Self::QueenStinger,
            11 => Self::SharknadoBolt,
            12 => Self::RegalGel,
            13 => Self::ThornBall,
            14 => Self::GolemBeam,
            15 => Self::PhantasmalEye,
            16 => Self::PrismaticBolt,
            17 => Self::Fireball,
            18 => Self::IceSpike,
            19 => Self::MartianLaser,
            20 => Self::Cannonball,
            21 => Self::FrostShard,
            22 => Self::PineNeedle,
            23 => Self::FlamingScythe,
            24 => Self::SandBall,
            25 => Self::VileSpit,
            26 => Self::BurningSphere,
            27 => Self::ChaosBall,
            28 => Self::HappyBomb,
            29 => Self::ShadowBeam,
            30 => Self::Javelin,
            31 => Self::FrostBlast,
            32 => Self::PaladinsHammer,
            33 => Self::InfernoBolt,
            34 => Self::DesertCurse,
            35 => Self::FrostBeam,
            36 => Self::AncientStorm,
            37 => Self::LostSoul,
            38 => Self::Rocket,
            39 => Self::SniperBullet,
            40 => Self::DeadeyeBullet,
            43 => Self::RuneBlast,
            44 => Self::DemonSickle,
            45 => Self::UnholyTrident,
            46 => Self::JungleSpike,
            47 => Self::BloodShot,
            48 => Self::Nail,
            41 => Self::PoisonSpit,
            42 => Self::Shadowflame,
            49 => Self::Flask,
            50 => Self::ToxicGas,
            51 => Self::RainNimbus,
            52 => Self::GoldenShower,
            53 => Self::FungiSpore,
            54 => Self::BloodNautilusShot,
            55 => Self::PinkLaser,
            56 => Self::TruffleSpore,
            57 => Self::DandelionSeed,
            58 => Self::Missile,
            59 => Self::Present,
            60 => Self::Spike,
            61 => Self::FlamingWood,
            62 => Self::GreekFire,
            63 => Self::PumpkinHead,
            64 => Self::SnowBall,
            65 => Self::SnowmanBullet,
            66 => Self::GigazapperSpear,
            67 => Self::MartianWalkerLaser,
            68 => Self::ScutlixLaser,
            69 => Self::ElectricBolt,
            70 => Self::BrainScramblingBolt,
            71 => Self::NebulaLaser,
            72 => Self::AlienGoop,
            73 => Self::StardustLaser,
            74 => Self::NebulaPiercer,
            75 => Self::VortexLaser,
            76 => Self::NebulaSphere,
            77 => Self::Rock,
            _ => return None,
        })
    }
}

/// A moving projectile that damages NPCs and stops on solid tiles.
#[derive(Debug, Clone)]
pub struct Projectile {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    width: f32,
    height: f32,
    damage: i32,
    life: f32,
    active: bool,
    net_id: Option<i16>,
    owner: Option<u8>,
    kind: ProjectileType,
}

impl Projectile {
    /// Creates an 8×8 projectile with a three-second lifetime.
    #[must_use]
    pub fn new(x: f32, y: f32, vx: f32, vy: f32, damage: i32) -> Self {
        Self {
            x,
            y,
            vx,
            vy,
            width: PROJECTILE_SIZE,
            height: PROJECTILE_SIZE,
            damage: damage.max(0),
            life: DEFAULT_LIFE,
            active: true,
            net_id: None,
            owner: None,
            kind: ProjectileType::Generic,
        }
    }

    /// Kind of projectile, for sprites and sync.
    #[must_use]
    pub fn kind(&self) -> ProjectileType {
        self.kind
    }

    /// Sets the projectile kind.
    #[must_use]
    pub fn with_kind(mut self, kind: ProjectileType) -> Self {
        self.kind = kind;
        self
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

    /// Server network id, when assigned.
    #[must_use]
    pub fn net_id(&self) -> Option<i16> {
        self.net_id
    }

    /// Owning player slot, when known.
    #[must_use]
    pub fn owner(&self) -> Option<u8> {
        self.owner
    }

    /// Tags the projectile with a server network id.
    #[must_use]
    pub fn with_net_id(mut self, net_id: i16) -> Self {
        self.net_id = Some(net_id);
        self
    }

    /// Tags the projectile with its owning player slot.
    #[must_use]
    pub fn with_owner(mut self, owner: u8) -> Self {
        self.owner = Some(owner);
        self
    }

    /// Overrides position (network snapshots).
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    /// Overrides velocity (network snapshots).
    pub fn set_velocity(&mut self, vx: f32, vy: f32) {
        self.vx = vx;
        self.vy = vy;
    }

    /// Damage on hit.
    #[must_use]
    pub fn damage(&self) -> i32 {
        self.damage
    }

    /// Remaining lifetime in seconds.
    #[must_use]
    pub fn life(&self) -> f32 {
        self.life
    }

    /// Whether the projectile can still hit or move.
    #[must_use]
    pub fn active(&self) -> bool {
        self.active
    }

    /// Hitbox in world pixels.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    /// Moves the projectile, expiring it on timeout or solid terrain.
    pub fn update(&mut self, dt: f32, world: &World, registry: &TileRegistry) {
        if !self.active {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);
        self.life -= dt;
        if self.life <= 0.0 {
            self.active = false;
            return;
        }
        let dx = self.vx * dt;
        let dy = self.vy * dt;
        let distance = dx.abs().max(dy.abs());
        let steps = (distance / MAX_SUBSTEP).ceil().max(1.0) as usize;
        let step_x = dx / steps as f32;
        let step_y = dy / steps as f32;
        for _ in 0..steps {
            self.x += step_x;
            self.y += step_y;
            if rect_collision(self.x, self.y, self.width, self.height, world, registry).blocked() {
                self.active = false;
                return;
            }
        }
    }

    /// Damages `npc` if the hitboxes overlap. Returns whether it hit.
    ///
    /// A hit also knocks the NPC back along the projectile's direction.
    pub fn hit_npc(&mut self, npc: &mut Npc) -> bool {
        if !self.active || !npc.active() || !self.bounds().intersects(&npc.bounds()) {
            return false;
        }
        npc.take_damage(self.damage);
        let length = (self.vx * self.vx + self.vy * self.vy).sqrt().max(1.0);
        npc.apply_knockback(
            self.vx / length * KNOCKBACK_SPEED,
            self.vy / length * KNOCKBACK_SPEED,
            KNOCKBACK_SECONDS,
        );
        self.active = false;
        true
    }
}
