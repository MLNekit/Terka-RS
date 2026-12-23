//! Data-driven NPC registry.
//!
//! One entry per NPC kind: internal id, display name and a constructor. The
//! macro generates `NpcType` together with its `id`/`name`/`from_id`/`spawn`
//! accessors, so a new NPC is one entry instead of five hand-written match
//! arms. Internal ids are the prototype's own space and are stable.

/// Defines `NpcType` and its accessors from one entry per NPC.
macro_rules! npc_registry {
    ($(
        $(#[$meta:meta])*
        $variant:ident = $id:literal, $name:literal, $ctor:expr, $hardmode:literal;
    )*) => {
        /// Known NPC type ids shared by client and server.
        ///
        /// Type ids identify the kind of NPC; each spawned NPC additionally gets a
        /// unique network identity ([`Npc::net_id`]).
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum NpcType {
            $(
                $(#[$meta])*
                $variant = $id,
            )*
        }

        impl NpcType {
            /// Raw id stored in snapshots.
            #[must_use]
            pub fn id(self) -> u16 {
                self as u16
            }

            /// Display name.
            #[must_use]
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }

            /// Type for a raw id, if known.
            #[must_use]
            pub fn from_id(id: u16) -> Option<Self> {
                Some(match id {
                    $($id => Self::$variant,)*
                    _ => return None,
                })
            }

            /// Spawns a fresh NPC of this kind.
            // Every constructor is written as a closure so entries stay
            // uniform; plain function paths look redundant to clippy.
            #[must_use]
            #[allow(clippy::redundant_closure)]
            pub fn spawn(self, x: f32, y: f32) -> Npc {
                let id = self.id();
                match self {
                    $(Self::$variant => ($ctor)(id, x, y),)*
                }
            }

            /// Whether the kind only spawns in Hardmode.
            #[must_use]
            pub fn hardmode(self) -> bool {
                match self {
                    $(Self::$variant => $hardmode,)*
                }
            }
        }
    };
}

use super::Npc;

npc_registry! {
    /// Hopping slime.
    Slime = 2, "Slime", |id, x, y| Npc::slime(id, x, y), false;
    /// Flying demon eye.
    DemonEye = 3, "Demon Eye", |id, x, y| Npc::demon_eye(id, x, y), false;
    /// Eye of Cthulhu boss.
    EyeOfCthulhu = 4, "Eye of Cthulhu", |id, x, y| Npc::eye_of_cthulhu(id, x, y), false;
    /// King Slime boss.
    KingSlime = 5, "King Slime", |id, x, y| Npc::king_slime(id, x, y), false;
    /// Queen Bee boss.
    QueenBee = 6, "Queen Bee", |id, x, y| Npc::queen_bee(id, x, y), false;
    /// Cave bat.
    CaveBat = 7, "Cave Bat", |id, x, y| Npc::cave_bat(id, x, y), false;
    /// Skeletron boss.
    Skeletron = 8, "Skeletron", |id, x, y| Npc::skeletron(id, x, y), false;
    /// Eater of Worlds head.
    EaterOfWorlds = 9, "Eater of Worlds", |id, x, y| Npc::eater_of_worlds(id, x, y), false;
    /// Eater of Worlds body segment.
    EaterOfWorldsSegment = 10, "Eater Segment", |id, x, y| Npc::worm_segment(id, x, y), false;
    /// Brain of Cthulhu boss.
    BrainOfCthulhu = 30, "Brain of Cthulhu", |id, x, y| Npc::brain_of_cthulhu(id, x, y), false;
    /// Brain of Cthulhu minion.
    Creeper = 31, "Creeper", |id, x, y| Npc::creeper(id, x, y), false;
    /// Harpy.
    Harpy = 40, "Harpy", |id, x, y| Npc::harpy(id, x, y), false;
    /// Zombie.
    Zombie = 41, "Zombie", |id, x, y| Npc::zombie(id, x, y), false;
    /// Vulture.
    Vulture = 42, "Vulture", |id, x, y| Npc::vulture(id, x, y), false;
    /// Hornet.
    Hornet = 43, "Hornet", |id, x, y| Npc::hornet(id, x, y), false;
    /// Wall of Flesh boss.
    WallOfFlesh = 50, "Wall of Flesh", |id, x, y| Npc::wall_of_flesh(id, x, y), false;
    /// Duke Fishron boss.
    DukeFishron = 60, "Duke Fishron", |id, x, y| Npc::duke_fishron(id, x, y), false;
    /// Queen Slime boss.
    QueenSlime = 61, "Queen Slime", |id, x, y| Npc::queen_slime(id, x, y), false;
    /// The Destroyer boss head.
    TheDestroyer = 62, "The Destroyer", |id, x, y| Npc::the_destroyer(id, x, y), false;
    /// Plantera boss.
    Plantera = 63, "Plantera", |id, x, y| Npc::plantera(id, x, y), false;
    /// Golem boss.
    Golem = 64, "Golem", |id, x, y| Npc::golem(id, x, y), false;
    /// Moon Lord boss.
    MoonLord = 65, "Moon Lord", |id, x, y| Npc::moon_lord(id, x, y), false;
    /// Empress of Light boss.
    EmpressOfLight = 66, "Empress of Light", |id, x, y| Npc::empress_of_light(id, x, y), false;
    /// Skeletron Prime boss.
    SkeletronPrime = 67, "Skeletron Prime", |id, x, y| Npc::skeletron_prime(id, x, y), false;
    /// Retinazer, the laser eye of The Twins.
    Retinazer = 68, "Retinazer", |id, x, y| Npc::retinazer(id, x, y), false;
    /// Spazmatism, the flame eye of The Twins.
    Spazmatism = 69, "Spazmatism", |id, x, y| Npc::spazmatism(id, x, y), false;
    /// Lunatic Cultist boss.
    LunaticCultist = 70, "Lunatic Cultist", |id, x, y| Npc::lunatic_cultist(id, x, y), false;
    /// Deerclops boss.
    Deerclops = 71, "Deerclops", |id, x, y| Npc::deerclops(id, x, y), false;
    /// Martian Saucer mini-boss.
    MartianSaucer = 72, "Martian Saucer", |id, x, y| Npc::martian_saucer(id, x, y), false;
    /// Skeletron Prime arm.
    PrimeArm = 73, "Prime Arm", |id, x, y| Npc::prime_arm(id, x, y), false;
    /// Goblin invasion enemy.
    Goblin = 74, "Goblin", |id, x, y| Npc::goblin(id, x, y), false;
    /// Blood Moon zombie.
    BloodZombie = 75, "Blood Zombie", |id, x, y| Npc::blood_zombie(id, x, y), false;
    /// Blood Moon flying enemy.
    Drippler = 76, "Drippler", |id, x, y| Npc::drippler(id, x, y), false;
    /// Solar Eclipse mini-boss.
    Mothron = 77, "Mothron", |id, x, y| Npc::mothron(id, x, y), false;
    /// Solar Eclipse flying enemy.
    Vampire = 78, "Vampire", |id, x, y| Npc::vampire(id, x, y), false;
    /// Pumpking boss.
    Pumpking = 79, "Pumpking", |id, x, y| Npc::pumpking(id, x, y), false;
    /// Pumpkin Moon enemy.
    Scarecrow = 80, "Scarecrow", |id, x, y| Npc::scarecrow(id, x, y), false;
    /// Pumpkin Moon fast ground enemy.
    Hellhound = 81, "Hellhound", |id, x, y| Npc::hellhound(id, x, y), false;
    /// Pumpkin Moon flying enemy.
    Poltergeist = 82, "Poltergeist", |id, x, y| Npc::poltergeist(id, x, y), false;
    /// Frost Moon ground enemy.
    ZombieElf = 83, "Zombie Elf", |id, x, y| Npc::zombie_elf(id, x, y), false;
    /// Frost Moon boss.
    IceQueen = 84, "Ice Queen", |id, x, y| Npc::ice_queen(id, x, y), false;
    /// Frost Moon ground enemy.
    GingerbreadMan = 85, "Gingerbread Man", |id, x, y| Npc::gingerbread_man(id, x, y), false;
    /// Pirate Invasion ground enemy.
    PirateDeckhand = 86, "Pirate Deckhand", |id, x, y| Npc::pirate_deckhand(id, x, y), false;
    /// Pirate Invasion ground enemy.
    PirateCorsair = 87, "Pirate Corsair", |id, x, y| Npc::pirate_corsair(id, x, y), false;
    /// Pirate Invasion boss.
    FlyingDutchman = 88, "Flying Dutchman", |id, x, y| Npc::flying_dutchman(id, x, y), false;
    /// Martian Madness flying enemy.
    MartianDrone = 89, "Martian Drone", |id, x, y| Npc::martian_drone(id, x, y), false;
    /// Frost Moon boss.
    Everscream = 90, "Everscream", |id, x, y| Npc::everscream(id, x, y), false;
    /// Snow biome slime.
    IceSlime = 91, "Ice Slime", |id, x, y| Npc::ice_slime(id, x, y), false;
    /// Solar Eclipse ground enemy.
    Frankenstein = 92, "Frankenstein", |id, x, y| Npc::frankenstein(id, x, y), false;
    /// Solar Eclipse ground enemy.
    SwampThing = 93, "Swamp Thing", |id, x, y| Npc::swamp_thing(id, x, y), false;
    /// Underground skeleton fighter.
    Skeleton = 94, "Skeleton", |id, x, y| Npc::skeleton(id, x, y), false;
    /// Underground skeleton that shoots flaming arrows.
    SkeletonArcher = 95, "Skeleton Archer", |id, x, y| Npc::skeleton_archer(id, x, y), false;
    /// Underground mage that casts water spheres and teleports.
    DarkCaster = 96, "Dark Caster", |id, x, y| Npc::dark_caster(id, x, y), false;
    /// Hardmode night ghost that hovers through blocks.
    Wraith = 97, "Wraith", |id, x, y| Npc::wraith(id, x, y), true;
    /// Giant Worm head.
    GiantWormHead = 98, "Giant Worm", |id, x, y| Npc::giant_worm_head(id, x, y), false;
    /// Giant Worm body segment.
    GiantWormBody = 99, "Giant Worm Body", |id, x, y| Npc::giant_worm_body(id, x, y), false;
    /// Giant Worm tail segment.
    GiantWormTail = 100, "Giant Worm Tail", |id, x, y| Npc::giant_worm_tail(id, x, y), false;
    /// Crimson fighter that opens doors.
    FaceMonster = 101, "Face Monster", |id, x, y| Npc::face_monster(id, x, y), false;
    /// Stationary desert shooter.
    Antlion = 102, "Antlion", |id, x, y| Npc::antlion(id, x, y), false;
    /// Spider that climbs background walls.
    WallCreeper = 103, "Wall Creeper", |id, x, y| Npc::wall_creeper(id, x, y), false;
    /// Crimson spider variant.
    BloodCrawler = 104, "Blood Crawler", |id, x, y| Npc::blood_crawler(id, x, y), false;
    /// Plant that reaches through blocks.
    ManEater = 105, "Man Eater", |id, x, y| Npc::man_eater(id, x, y), false;
    /// Devourer head.
    DevourerHead = 106, "Devourer", |id, x, y| Npc::devourer_head(id, x, y), false;
    /// Devourer body segment.
    DevourerBody = 107, "Devourer Body", |id, x, y| Npc::devourer_body(id, x, y), false;
    /// Devourer tail segment.
    DevourerTail = 108, "Devourer Tail", |id, x, y| Npc::devourer_tail(id, x, y), false;
    /// Flying Corrupt enemy.
    EaterOfSouls = 109, "Eater of Souls", |id, x, y| Npc::eater_of_souls(id, x, y), false;
    /// World Feeder head.
    WorldFeederHead = 110, "World Feeder", |id, x, y| Npc::world_feeder_head(id, x, y), true;
    /// World Feeder body segment.
    WorldFeederBody = 111, "World Feeder Body", |id, x, y| Npc::world_feeder_body(id, x, y), false;
    /// World Feeder tail segment.
    WorldFeederTail = 112, "World Feeder Tail", |id, x, y| Npc::world_feeder_tail(id, x, y), false;
    /// Hardmode flying Corrupt shooter.
    Corruptor = 113, "Corruptor", |id, x, y| Npc::corruptor(id, x, y), true;
    /// Large slime that sheds babies on death.
    MotherSlime = 114, "Mother Slime", |id, x, y| Npc::mother_slime(id, x, y), false;
    /// Small slime shed by a Mother Slime.
    BabySlime = 115, "Baby Slime", |id, x, y| Npc::baby_slime(id, x, y), false;
    /// Water fish that flops on land.
    Piranha = 116, "Piranha", |id, x, y| Npc::piranha(id, x, y), false;
    /// Bone Serpent head.
    BoneSerpentHead = 117, "Bone Serpent", |id, x, y| Npc::bone_serpent_head(id, x, y), false;
    /// Bone Serpent body segment.
    BoneSerpentBody = 118, "Bone Serpent Body", |id, x, y| Npc::bone_serpent_body(id, x, y), false;
    /// Bone Serpent tail segment.
    BoneSerpentTail = 119, "Bone Serpent Tail", |id, x, y| Npc::bone_serpent_tail(id, x, y), false;
    /// Flying Crimson enemy.
    Crimera = 120, "Crimera", |id, x, y| Npc::crimera(id, x, y), false;
    /// Disguised Nymph.
    LostGirl = 121, "Lost Girl", |id, x, y| Npc::lost_girl(id, x, y), false;
    /// Revealed Nymph.
    Nymph = 122, "Nymph", |id, x, y| Npc::nymph(id, x, y), false;
    /// Jungle shelled charger.
    GiantTortoise = 123, "Giant Tortoise", |id, x, y| Npc::giant_tortoise(id, x, y), true;
    /// Ice shelled charger.
    IceTortoise = 124, "Ice Tortoise", |id, x, y| Npc::ice_tortoise(id, x, y), true;
    /// Chest disguise that hops at players.
    Mimic = 125, "Mimic", |id, x, y| Npc::mimic(id, x, y), true;
    /// Blue water drifter.
    BlueJellyfish = 126, "Blue Jellyfish", |id, x, y| Npc::blue_jellyfish(id, x, y), false;
    /// Hardmode water drifter.
    GreenJellyfish = 127, "Green Jellyfish", |id, x, y| Npc::green_jellyfish(id, x, y), false;
    /// Teleporting Underworld caster.
    FireImp = 128, "Fire Imp", |id, x, y| Npc::fire_imp(id, x, y), false;
    /// Fast ocean predator.
    Shark = 129, "Shark", |id, x, y| Npc::shark(id, x, y), false;
    /// Hardmode cavern bat.
    GiantBat = 130, "Giant Bat", |id, x, y| Npc::giant_bat(id, x, y), true;
    /// Large Jungle night bat.
    GiantFlyingFox = 131, "Giant Flying Fox", |id, x, y| Npc::giant_flying_fox(id, x, y), true;
    /// Underworld slime.
    LavaSlime = 132, "Lava Slime", |id, x, y| Npc::lava_slime(id, x, y), false;
    /// Marble-cave gaze enemy.
    Medusa = 133, "Medusa", |id, x, y| Npc::medusa(id, x, y), true;
    /// Wyvern head.
    WyvernHead = 134, "Wyvern", |id, x, y| Npc::wyvern_head(id, x, y), true;
    /// Wyvern body segment.
    WyvernBody = 135, "Wyvern Body", |id, x, y| Npc::wyvern_body(id, x, y), false;
    /// Wyvern tail segment.
    WyvernTail = 136, "Wyvern Tail", |id, x, y| Npc::wyvern_tail(id, x, y), false;
    /// Harmless hopping critter.
    Bunny = 137, "Bunny", |id, x, y| Npc::bunny(id, x, y), false;
    /// Goblin invasion caster.
    GoblinSorcerer = 138, "Goblin Sorcerer", |id, x, y| Npc::goblin_sorcerer(id, x, y), false;
    /// Blood Moon bomb thrower.
    Clown = 139, "Clown", |id, x, y| Npc::clown(id, x, y), true;
    /// Post-Plantera Dungeon caster.
    Necromancer = 140, "Necromancer", |id, x, y| Npc::necromancer(id, x, y), true;
    /// Marble-cave javelin thrower.
    Hoplite = 141, "Hoplite", |id, x, y| Npc::hoplite(id, x, y), false;
    /// Floating Granite Cave elemental.
    GraniteElemental = 142, "Granite Elemental", |id, x, y| Npc::granite_elemental(id, x, y), false;
    /// Flying Dungeon skull.
    CursedSkull = 143, "Cursed Skull", |id, x, y| Npc::cursed_skull(id, x, y), false;
    /// Hardmode Dungeon skull that casts Shadowflames.
    GiantCursedSkull = 183, "Giant Cursed Skull", |id, x, y| Npc::giant_cursed_skull(id, x, y), true;
    /// Hovering snow elemental.
    IceElemental = 144, "Ice Elemental", |id, x, y| Npc::ice_elemental(id, x, y), true;
    /// Flying pig (Corruption colors).
    PigronCorruption = 145, "Pigron (Corruption)", |id, x, y| Npc::pigron(id, x, y), true;
    /// Flying pig (Hallow colors).
    PigronHallow = 146, "Pigron (Hallow)", |id, x, y| Npc::pigron(id, x, y), true;
    /// Flying pig (Crimson colors).
    PigronCrimson = 147, "Pigron (Crimson)", |id, x, y| Npc::pigron(id, x, y), true;
    /// Heavy Dungeon knight.
    Paladin = 148, "Paladin", |id, x, y| Npc::paladin(id, x, y), true;
    /// Fast Dungeon martial artist.
    BoneLee = 149, "Bone Lee", |id, x, y| Npc::bone_lee(id, x, y), true;
    /// Cavern shell critter (purple).
    GiantShelly = 150, "Giant Shelly", |id, x, y| Npc::giant_shelly(id, x, y), false;
    /// Cavern shell critter (orange).
    GiantShellyOrange = 151, "Giant Shelly (orange)", |id, x, y| Npc::giant_shelly(id, x, y), false;
    /// Dungeon caster (red).
    DiabolistRed = 152, "Diabolist (red)", |id, x, y| Npc::diabolist(id, x, y, false), true;
    /// Dungeon caster (white).
    DiabolistWhite = 153, "Diabolist (white)", |id, x, y| Npc::diabolist(id, x, y, true), true;
    /// Desert caster.
    DesertSpirit = 158, "Desert Spirit", |id, x, y| Npc::desert_spirit(id, x, y), true;
    /// Desert serpent (light).
    LamiaLight = 159, "Lamia (light)", |id, x, y| Npc::lamia(id, x, y), true;
    /// Desert serpent (dark).
    LamiaDark = 160, "Lamia (dark)", |id, x, y| Npc::lamia(id, x, y), true;
    /// Underground Desert ghoul.
    Ghoul = 161, "Ghoul", |id, x, y| Npc::ghoul(id, x, y), true;
    /// Corruption ghoul.
    VileGhoul = 162, "Vile Ghoul", |id, x, y| Npc::vile_ghoul(id, x, y), true;
    /// Crimson ghoul.
    TaintedGhoul = 163, "Tainted Ghoul", |id, x, y| Npc::tainted_ghoul(id, x, y), true;
    /// Hallow ghoul.
    DreamerGhoul = 164, "Dreamer Ghoul", |id, x, y| Npc::dreamer_ghoul(id, x, y), true;
    /// Flaming meteorite flyer.
    MeteorHead = 165, "Meteor Head", |id, x, y| Npc::meteor_head(id, x, y), false;
    /// Underground Desert mummy.
    Mummy = 166, "Mummy", |id, x, y| Npc::mummy(id, x, y), false;
    /// Corruption mummy.
    DarkMummy = 167, "Dark Mummy", |id, x, y| Npc::dark_mummy(id, x, y), false;
    /// Hallow mummy.
    LightMummy = 168, "Light Mummy", |id, x, y| Npc::light_mummy(id, x, y), false;
    /// Crimson mummy.
    BloodMummy = 169, "Blood Mummy", |id, x, y| Npc::blood_mummy(id, x, y), false;
    /// Heavy Snow fighter.
    IceGolem = 170, "Ice Golem", |id, x, y| Npc::ice_golem(id, x, y), true;
    /// Cavern crustacean (red).
    Crawdad = 171, "Crawdad", |id, x, y| Npc::crawdad(id, x, y), false;
    /// Cavern crustacean (blue).
    CrawdadBlue = 172, "Crawdad (blue)", |id, x, y| Npc::crawdad(id, x, y), false;
    /// Underground Desert scorpion.
    SandPoacher = 173, "Sand Poacher", |id, x, y| Npc::sand_poacher(id, x, y), true;
    /// Sandstorm elemental.
    SandElemental = 174, "Sand Elemental", |id, x, y| Npc::sand_elemental(id, x, y), false;
    /// Dungeon soul caster.
    RaggedCaster = 175, "Ragged Caster", |id, x, y| Npc::ragged_caster(id, x, y), true;
    /// Dungeon soul caster (open coat).
    RaggedCasterOpenCoat = 176, "Open Coat Ragged Caster", |id, x, y| Npc::open_coat_ragged_caster(id, x, y), true;
    /// Dungeon rocket soldier.
    SkeletonCommando = 177, "Skeleton Commando", |id, x, y| Npc::skeleton_commando(id, x, y), true;
    /// Dungeon marksman.
    SkeletonSniper = 178, "Skeleton Sniper", |id, x, y| Npc::skeleton_sniper(id, x, y), true;
    /// Dungeon trooper.
    TacticalSkeleton = 179, "Tactical Skeleton", |id, x, y| Npc::tactical_skeleton(id, x, y), true;
    /// Small Antlion Charger.
    AntlionCharger = 180, "Antlion Charger", |id, x, y| Npc::antlion_charger(id, x, y), false;
    /// Giant Antlion Charger.
    GiantAntlionCharger = 181, "Giant Antlion Charger", |id, x, y| Npc::giant_antlion_charger(id, x, y), false;
    /// Cavern salamander.
    Salamander = 182, "Salamander", |id, x, y| Npc::salamander(id, x, y), false;
    /// Hardmode Desert beast.
    Basilisk = 184, "Basilisk", |id, x, y| Npc::basilisk(id, x, y), true;
    /// Dune Splicer head.
    DuneSplicerHead = 185, "Dune Splicer", |id, x, y| Npc::dune_splicer_head(id, x, y), true;
    /// Dune Splicer body segment.
    DuneSplicerBody = 186, "Dune Splicer Body", |id, x, y| Npc::dune_splicer_body(id, x, y), false;
    /// Dune Splicer tail segment.
    DuneSplicerTail = 187, "Dune Splicer Tail", |id, x, y| Npc::dune_splicer_tail(id, x, y), false;
    /// Small desert flyer.
    AntlionSwarmer = 188, "Antlion Swarmer", |id, x, y| Npc::antlion_swarmer(id, x, y), false;
    /// Large desert flyer.
    GiantAntlionSwarmer = 189, "Giant Antlion Swarmer", |id, x, y| Npc::giant_antlion_swarmer(id, x, y), false;
    /// Tomb Crawler head.
    TombCrawlerHead = 190, "Tomb Crawler", |id, x, y| Npc::tomb_crawler_head(id, x, y), false;
    /// Tomb Crawler body segment.
    TombCrawlerBody = 191, "Tomb Crawler Body", |id, x, y| Npc::tomb_crawler_body(id, x, y), false;
    /// Tomb Crawler tail segment.
    TombCrawlerTail = 192, "Tomb Crawler Tail", |id, x, y| Npc::tomb_crawler_tail(id, x, y), false;
    /// Jungle jumper.
    Derpling = 193, "Derpling", |id, x, y| Npc::derpling(id, x, y), true;
    /// Crimson jumper.
    Herpling = 194, "Herpling", |id, x, y| Npc::herpling(id, x, y), false;
    /// Jungle moth.
    Moth = 195, "Moth", |id, x, y| Npc::moth(id, x, y), false;
    /// Jungle bee.
    Bee = 196, "Bee", |id, x, y| Npc::bee(id, x, y), false;
    /// Small jungle bee.
    SmallBee = 197, "Small Bee", |id, x, y| Npc::small_bee(id, x, y), false;
    /// Hardmode spider.
    BlackRecluse = 198, "Black Recluse", |id, x, y| Npc::black_recluse(id, x, y), false;
    /// Hardmode jungle spider.
    JungleCreeper = 199, "Jungle Creeper", |id, x, y| Npc::jungle_creeper(id, x, y), false;
    /// Hardmode jungle hornet.
    MossHornet = 200, "Moss Hornet", |id, x, y| Npc::moss_hornet(id, x, y), false;
    /// Hardmode jungle plant.
    AngryTrapper = 201, "Angry Trapper", |id, x, y| Npc::angry_trapper(id, x, y), false;
    /// Hardmode jungle fish.
    Arapaima = 202, "Arapaima", |id, x, y| Npc::arapaima(id, x, y), false;
    /// Water critter.
    Goldfish = 203, "Goldfish", |id, x, y| Npc::goldfish(id, x, y), false;
    /// Corruption fish.
    CorruptGoldfish = 204, "Corrupt Goldfish", |id, x, y| Npc::corrupt_goldfish(id, x, y), false;
    /// Crimson fish.
    ViciousGoldfish = 205, "Vicious Goldfish", |id, x, y| Npc::vicious_goldfish(id, x, y), false;
    /// Rare Cavern caster.
    RuneWizard = 206, "Rune Wizard", |id, x, y| Npc::rune_wizard(id, x, y), false;
    /// Rare pre-Hardmode caster.
    Tim = 207, "Tim", |id, x, y| Npc::tim(id, x, y), false;
    /// Ocean water critter.
    Pufferfish = 208, "Pufferfish", |id, x, y| Npc::pufferfish(id, x, y), false;
    /// Hardmode water predator.
    AnglerFish = 209, "Angler Fish", |id, x, y| Npc::angler_fish(id, x, y), false;
    /// Ocean jellyfish.
    PinkJellyfish = 210, "Pink Jellyfish", |id, x, y| Npc::pink_jellyfish(id, x, y), false;
    /// Glowing Mushroom jellyfish.
    FungoFish = 211, "Fungo Fish", |id, x, y| Npc::fungo_fish(id, x, y), false;
    /// Crimson jellyfish.
    BloodJelly = 212, "Blood Jelly", |id, x, y| Npc::blood_jelly(id, x, y), false;
    /// Hardmode ocean predator.
    Orca = 213, "Orca", |id, x, y| Npc::orca(id, x, y), false;
    /// Underworld sickle thrower.
    Demon = 214, "Demon", |id, x, y| Npc::demon(id, x, y), false;
    /// Demon variant carrying a voodoo doll.
    VoodooDemon = 215, "Voodoo Demon", |id, x, y| Npc::voodoo_demon(id, x, y), false;
    /// Hardmode Underworld fighter.
    RedDevil = 216, "Red Devil", |id, x, y| Npc::red_devil(id, x, y), false;
    /// Underworld bat.
    Hellbat = 217, "Hellbat", |id, x, y| Npc::hellbat(id, x, y), false;
    /// Hardmode Underworld bat.
    LavaBat = 219, "Lava Bat", |id, x, y| Npc::lava_bat(id, x, y), true;
    /// Snow biome bat.
    IceBat = 220, "Ice Bat", |id, x, y| Npc::ice_bat(id, x, y), false;
    /// Jungle bat.
    JungleBat = 221, "Jungle Bat", |id, x, y| Npc::jungle_bat(id, x, y), false;
    /// Glowing Mushroom bat.
    SporeBat = 222, "Spore Bat", |id, x, y| Npc::spore_bat(id, x, y), false;
    /// Cavern undead miner.
    UndeadMiner = 223, "Undead Miner", |id, x, y| Npc::undead_miner(id, x, y), false;
    /// Night fighter under a full moon.
    Werewolf = 224, "Werewolf", |id, x, y| Npc::werewolf(id, x, y), true;
    /// Hardmode armored walker.
    PossessedArmor = 225, "Possessed Armor", |id, x, y| Npc::possessed_armor(id, x, y), true;
    /// Cavern armored skeleton.
    ArmoredSkeleton = 226, "Armored Skeleton", |id, x, y| Npc::armored_skeleton(id, x, y), true;
    /// Hardmode night flyer.
    WanderingEye = 227, "Wandering Eye", |id, x, y| Npc::wandering_eye(id, x, y), true;
    /// Blood Moon flying squid.
    BloodSquid = 228, "Blood Squid", |id, x, y| Npc::blood_squid(id, x, y), false;
    /// Crimson water predator.
    BloodFeeder = 229, "Blood Feeder", |id, x, y| Npc::blood_feeder(id, x, y), true;
    /// Solar Eclipse nail gunner.
    Nailhead = 230, "Nailhead", |id, x, y| Npc::nailhead(id, x, y), true;
    /// Solar Eclipse knife fighter.
    Psycho = 231, "Psycho", |id, x, y| Npc::psycho(id, x, y), true;
    /// Solar Eclipse hovering scythe ghost.
    Reaper = 232, "Reaper", |id, x, y| Npc::reaper(id, x, y), true;
    /// Solar Eclipse chainsaw maniac.
    Butcher = 233, "Butcher", |id, x, y| Npc::butcher(id, x, y), true;
    /// Solar Eclipse spiked sphere.
    DeadlySphere = 234, "Deadly Sphere", |id, x, y| Npc::deadly_sphere(id, x, y), true;
    /// Solar Eclipse mad doctor that lobs flasks.
    DrManFly = 235, "Dr. Man Fly", |id, x, y| Npc::dr_man_fly(id, x, y), true;
    /// Solar Eclipse possessed girl.
    Possessed = 236, "The Possessed", |id, x, y| Npc::possessed(id, x, y), true;
    /// Solar Eclipse fighter that fires eye lasers.
    Eyezor = 237, "Eyezor", |id, x, y| Npc::eyezor(id, x, y), true;
    /// Solar Eclipse fast hunchback fighter.
    Fritz = 238, "Fritz", |id, x, y| Npc::fritz(id, x, y), true;
    /// Solar Eclipse aquatic fighter.
    CreatureFromTheDeep = 239, "Creature from the Deep", |id, x, y| Npc::creature_from_the_deep(id, x, y), true;
    /// Post-Plantera Dungeon armored skeleton.
    BlueArmoredBones = 240, "Blue Armored Bones", |id, x, y| Npc::blue_armored_bones(id, x, y), true;
    /// Post-Plantera Dungeon armored skeleton with a mace.
    MaceBlueArmoredBones = 241, "Mace Blue Armored Bones", |id, x, y| Npc::mace_blue_armored_bones(id, x, y), true;
    /// Post-Plantera Dungeon armored skeleton with a sword.
    SwordBlueArmoredBones = 242, "Sword Blue Armored Bones", |id, x, y| Npc::sword_blue_armored_bones(id, x, y), true;
    /// Post-Plantera Dungeon armored skeleton without leg armor.
    NoPantsBlueArmoredBones = 243, "No Pants Blue Armored Bones", |id, x, y| Npc::no_pants_blue_armored_bones(id, x, y), true;
    /// Dungeon spirit that flies through blocks.
    DungeonSpirit = 244, "Dungeon Spirit", |id, x, y| Npc::dungeon_spirit(id, x, y), false;
    /// Dungeon armored skeleton with an axe (Rusty).
    RustyArmoredBonesAxe = 245, "Axe Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_axe(id, x, y), true;
    /// Dungeon armored skeleton with a flail (Rusty).
    RustyArmoredBonesFlail = 246, "Flail Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_flail(id, x, y), true;
    /// Dungeon armored skeleton with a sword (Rusty).
    RustyArmoredBonesSword = 247, "Sword Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_sword(id, x, y), true;
    /// Dungeon armored skeleton without armor (Rusty).
    RustyArmoredBonesNoArmor = 248, "Sword No Armor Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_no_armor(id, x, y), true;
    /// Dungeon armored skeleton (Hell).
    HellArmoredBones = 249, "Hell Armored Bones", |id, x, y| Npc::hell_armored_bones(id, x, y), true;
    /// Dungeon armored skeleton with a spike shield (Hell).
    HellArmoredBonesSpikeShield = 250, "Spike Shield Hell Armored Bones", |id, x, y| Npc::hell_armored_bones_spike_shield(id, x, y), true;
    /// Dungeon armored skeleton with a mace (Hell).
    HellArmoredBonesMace = 251, "Mace Hell Armored Bones", |id, x, y| Npc::hell_armored_bones_mace(id, x, y), true;
    /// Dungeon armored skeleton with a sword (Hell).
    HellArmoredBonesSword = 252, "Sword Hell Armored Bones", |id, x, y| Npc::hell_armored_bones_sword(id, x, y), true;
    /// Rain cloud that hovers over the player.
    AngryNimbus = 253, "Angry Nimbus", |id, x, y| Npc::angry_nimbus(id, x, y), false;
    /// Crimson floating caster that spews ichor.
    IchorSticker = 254, "Ichor Sticker", |id, x, y| Npc::ichor_sticker(id, x, y), true;
    /// Hovering blob that passes through blocks.
    FloatyGross = 255, "Floaty Gross", |id, x, y| Npc::floaty_gross(id, x, y), true;
    /// Anchored mushroom plant.
    FungiBulb = 256, "Fungi Bulb", |id, x, y| Npc::fungi_bulb(id, x, y), false;
    /// Corruption slime that splits on death.
    CorruptSlime = 257, "Corrupt Slime", |id, x, y| Npc::corrupt_slime(id, x, y), true;
    /// Child shed by a Corrupt Slime.
    Slimeling = 258, "Slimeling", |id, x, y| Npc::slimeling(id, x, y), false;
    /// Glowing Mushroom ladybug.
    MushiLadybug = 259, "Mushi Ladybug", |id, x, y| Npc::mushi_ladybug(id, x, y), true;
    /// Glowing Mushroom crab fighter.
    AnomuraFungus = 260, "Anomura Fungus", |id, x, y| Npc::anomura_fungus(id, x, y), true;
    /// Hardmode Glowing Mushroom plant that fires spores.
    GiantFungiBulb = 261, "Giant Fungi Bulb", |id, x, y| Npc::giant_fungi_bulb(id, x, y), true;
    /// Corruption plant that fires Cursed Flame.
    Clinger = 262, "Clinger", |id, x, y| Npc::clinger(id, x, y), true;
    /// Goblin invasion summoner.
    GoblinWarlock = 263, "Goblin Warlock", |id, x, y| Npc::goblin_warlock(id, x, y), true;
    /// Shadowflame ghost summoned by the Warlock.
    ShadowflameApparition = 264, "Shadowflame Apparition", |id, x, y| Npc::shadowflame_apparition(id, x, y), true;
    /// Glowing Mushroom zombie.
    SporeZombie = 265, "Spore Zombie", |id, x, y| Npc::spore_zombie(id, x, y), false;
    /// Glowing Mushroom zombie with a mushroom hat.
    HatSporeZombie = 266, "Spore Zombie", |id, x, y| Npc::hat_spore_zombie(id, x, y), false;
    /// Temple lizard fighter.
    Lihzahrd = 267, "Lihzahrd", |id, x, y| Npc::lihzahrd(id, x, y), false;
    /// Temple lizard in its faster crawler form.
    LihzahrdCrawler = 268, "Lihzahrd (Crawler Form)", |id, x, y| Npc::lihzahrd_crawler(id, x, y), false;
    /// Desert shark that swims through sand.
    SandShark = 269, "Sand Shark", |id, x, y| Npc::sand_shark(id, x, y), true;
    /// Blood Moon fishing boss.
    Dreadnautilus = 270, "Dreadnautilus", |id, x, y| Npc::dreadnautilus(id, x, y), true;
    /// Blood Eel head.
    BloodEelHead = 271, "Blood Eel Head", |id, x, y| Npc::blood_eel_head(id, x, y), true;
    /// Blood Eel body segment.
    BloodEelBody = 272, "Blood Eel Body", |id, x, y| Npc::blood_eel_body(id, x, y), true;
    /// Blood Eel tail.
    BloodEelTail = 273, "Blood Eel Tail", |id, x, y| Npc::blood_eel_tail(id, x, y), true;
    /// Blood Moon shark that fires Blood Shot volleys.
    HemogoblinShark = 274, "Hemogoblin Shark", |id, x, y| Npc::hemogoblin_shark(id, x, y), true;
    /// Blood Moon fishing zombie.
    ZombieMerman = 275, "Zombie Merman", |id, x, y| Npc::zombie_merman(id, x, y), false;
    /// Granite Cave stone golem.
    GraniteGolem = 276, "Granite Golem", |id, x, y| Npc::granite_golem(id, x, y), false;
    /// Hallow flying snail that fires a pink laser.
    Gastropod = 277, "Gastropod", |id, x, y| Npc::gastropod(id, x, y), true;
    /// Blood Moon flying fish.
    WanderingEyeFish = 278, "Wandering Eye Fish", |id, x, y| Npc::wandering_eye_fish(id, x, y), false;
    /// Ocean squid on Jellyfish AI.
    Squid = 279, "Squid", |id, x, y| Npc::squid(id, x, y), false;
    /// Ocean snail.
    SeaSnail = 280, "Sea Snail", |id, x, y| Npc::sea_snail(id, x, y), false;
    /// Friendly Glowing Mushroom town NPC.
    Truffle = 281, "Truffle", |id, x, y| Npc::truffle(id, x, y), true;
    /// Temple flying snake on Bat AI.
    FlyingSnake = 282, "Flying Snake", |id, x, y| Npc::flying_snake(id, x, y), false;
    /// Small Desert larva.
    AntlionLarva = 283, "Antlion Larva", |id, x, y| Npc::antlion_larva(id, x, y), false;
    /// Stationary Windy Day flower that spits seeds.
    AngryDandelion = 284, "Angry Dandelion", |id, x, y| Npc::angry_dandelion(id, x, y), false;
    /// Cavern beetle.
    CochinealBeetle = 285, "Cochineal Beetle", |id, x, y| Npc::cochineal_beetle(id, x, y), false;
    /// Ice cavern beetle.
    CyanBeetle = 286, "Cyan Beetle", |id, x, y| Npc::cyan_beetle(id, x, y), false;
    /// Underground Jungle beetle.
    LacBeetle = 287, "Lac Beetle", |id, x, y| Npc::lac_beetle(id, x, y), false;
    /// Frost Moon ape.
    Yeti = 288, "Yeti", |id, x, y| Npc::yeti(id, x, y), true;
    /// Frost Moon nutcracker.
    Nutcracker = 289, "Nutcracker", |id, x, y| Npc::nutcracker(id, x, y), true;
    /// Frost Moon nutcracker spinning form.
    SpinningNutcracker = 290, "Spinning Nutcracker", |id, x, y| Npc::spinning_nutcracker(id, x, y), true;
    /// Frost Moon horned demon.
    Krampus = 291, "Krampus", |id, x, y| Npc::krampus(id, x, y), true;
    /// Frost Moon archer.
    ElfArcher = 292, "Elf Archer", |id, x, y| Npc::elf_archer(id, x, y), true;
    /// Frost Moon mimic disguised as a gift.
    PresentMimic = 293, "Present Mimic", |id, x, y| Npc::present_mimic(id, x, y), true;
    /// Frost Moon mechanical Santa.
    SantaNK1 = 294, "Santa-NK1", |id, x, y| Npc::santa_nk1(id, x, y), true;
    /// Frost Moon snowflake minion.
    Flocko = 295, "Flocko", |id, x, y| Npc::flocko(id, x, y), true;
    /// Pumpkin Moon walking tree.
    MourningWood = 296, "Mourning Wood", |id, x, y| Npc::mourning_wood(id, x, y), true;
    /// Pumpkin Moon headless rider.
    HeadlessHorseman = 297, "Headless Horseman", |id, x, y| Npc::headless_horseman(id, x, y), true;
    /// Frost Moon flying gunner.
    ElfCopter = 298, "Elf Copter", |id, x, y| Npc::elf_copter(id, x, y), true;
    /// Pirate Invasion captain.
    PirateCaptain = 299, "Pirate Captain", |id, x, y| Npc::pirate_captain(id, x, y), true;
    /// Pirate Invasion flying parrot.
    Parrot = 300, "Parrot", |id, x, y| Npc::parrot(id, x, y), true;
    /// Crimson slime (Hardmode).
    Crimslime = 301, "Crimslime", |id, x, y| Npc::crimslime(id, x, y), true;
    /// Corruption slime whose touch poisons (Hardmode).
    ToxicSludge = 302, "Toxic Sludge", |id, x, y| Npc::toxic_sludge(id, x, y), true;
    /// Rain slime carrying an umbrella.
    UmbrellaSlime = 303, "Umbrella Slime", |id, x, y| Npc::umbrella_slime(id, x, y), false;
    /// Goblin Invasion archer.
    GoblinArcher = 304, "Goblin Archer", |id, x, y| Npc::goblin_archer(id, x, y), false;
    /// Frost Legion snowman with a gun.
    SnowmanGangsta = 305, "Snowman Gangsta", |id, x, y| Npc::snowman_gangsta(id, x, y), true;
    /// Frost Legion snowman with a knife.
    MisterStabby = 306, "Mister Stabby", |id, x, y| Npc::mister_stabby(id, x, y), true;
    /// Frost Legion snowman throwing snowballs.
    SnowBalla = 307, "Snow Balla", |id, x, y| Npc::snow_balla(id, x, y), true;
    /// Martian Madness officer behind a bubble shield.
    MartianOfficer = 308, "Martian Officer", |id, x, y| Npc::martian_officer(id, x, y), true;
    /// Martian Madness soldier with an electric spear.
    Gigazapper = 309, "Gigazapper", |id, x, y| Npc::gigazapper(id, x, y), true;
    /// Martian Madness walking laser machine.
    MartianWalker = 310, "Martian Walker", |id, x, y| Npc::martian_walker(id, x, y), true;
    /// Martian cavalry mount.
    Scutlix = 311, "Scutlix", |id, x, y| Npc::scutlix(id, x, y), true;
    /// Rider of a Scutlix mount.
    ScutlixGunner = 312, "Scutlix Gunner", |id, x, y| Npc::scutlix_gunner(id, x, y), true;
    /// Immobile Martian turret built by engineers.
    TeslaTurret = 313, "Tesla Turret", |id, x, y| Npc::tesla_turret(id, x, y), true;
    /// Martian Madness melee soldier.
    GrayGrunt = 314, "Gray Grunt", |id, x, y| Npc::gray_grunt(id, x, y), true;
    /// Martian Madness engineer that builds turrets.
    MartianEngineer = 315, "Martian Engineer", |id, x, y| Npc::martian_engineer(id, x, y), true;
    /// Martian Madness scout that starts the invasion.
    MartianProbe = 316, "Martian Probe", |id, x, y| Npc::martian_probe(id, x, y), true;
    /// Martian Madness soldier with a laser rifle.
    RayGunner = 317, "Ray Gunner", |id, x, y| Npc::ray_gunner(id, x, y), true;
    /// Martian Madness soldier that confuses on hit.
    BrainScrambler = 318, "Brain Scrambler", |id, x, y| Npc::brain_scrambler(id, x, y), true;
    /// Town Angler who hands out fishing quests.
    Angler = 319, "Angler", |id, x, y| Npc::angler(id, x, y), false;
    /// Goblin Invasion thief.
    GoblinThief = 320, "Goblin Thief", |id, x, y| Npc::goblin_thief(id, x, y), false;
    /// Surface goblin carrying Tattered Cloth.
    GoblinScout = 321, "Goblin Scout", |id, x, y| Npc::goblin_scout(id, x, y), false;
    /// Goblin Invasion armored soldier.
    GoblinWarrior = 322, "Goblin Warrior", |id, x, y| Npc::goblin_warrior(id, x, y), false;
    /// Pirate Invasion ghost left by a dead captain.
    PiratesCurse = 323, "Pirate's Curse", |id, x, y| Npc::pirates_curse(id, x, y), true;
    /// Pirate Invasion crossbowwoman.
    PirateCrossbower = 324, "Pirate Crossbower", |id, x, y| Npc::pirate_crossbower(id, x, y), true;
    /// Pirate Invasion musketman.
    PirateDeadeye = 325, "Pirate Deadeye", |id, x, y| Npc::pirate_deadeye(id, x, y), true;
    /// Snow slime that shoots ice spikes.
    SpikedIceSlime = 326, "Spiked Ice Slime", |id, x, y| Npc::spiked_ice_slime(id, x, y), false;
    /// Snow biome night predator.
    Wolf = 327, "Wolf", |id, x, y| Npc::wolf(id, x, y), true;
    /// Ice cavern critter-like fighter.
    SnowFlinx = 328, "Snow Flinx", |id, x, y| Npc::snow_flinx(id, x, y), false;
    /// Snow chest in disguise.
    IceMimic = 329, "Ice Mimic", |id, x, y| Npc::ice_mimic(id, x, y), true;
    /// Hallow hovering fey.
    Pixie = 330, "Pixie", |id, x, y| Npc::pixie(id, x, y), true;
    /// Underground Hallow teleporter.
    ChaosElemental = 331, "Chaos Elemental", |id, x, y| Npc::chaos_elemental(id, x, y), true;
    /// Hallow charging beast.
    Unicorn = 332, "Unicorn", |id, x, y| Npc::unicorn(id, x, y), true;
    /// Hallow rain slime.
    RainbowSlime = 333, "Rainbow Slime", |id, x, y| Npc::rainbow_slime(id, x, y), true;
    /// Graveyard hovering apparition.
    Ghost = 334, "Ghost", |id, x, y| Npc::ghost(id, x, y), false;
    /// Graveyard roosting flyer.
    Raven = 335, "Raven", |id, x, y| Npc::raven(id, x, y), false;
    /// Halloween pumpkin slime.
    HoppinJack = 336, "Hoppin' Jack", |id, x, y| Npc::hoppin_jack(id, x, y), true;
    /// Graveyard shambler that sheds maggots.
    MaggotZombie = 337, "Maggot Zombie", |id, x, y| Npc::maggot_zombie(id, x, y), false;
    /// Town merchant.
    Merchant = 338, "Merchant", |id, x, y| Npc::merchant(id, x, y), false;
    /// Town healer.
    Nurse = 339, "Nurse", |id, x, y| Npc::nurse(id, x, y), false;
    /// Town explosives dealer.
    Demolitionist = 340, "Demolitionist", |id, x, y| Npc::demolitionist(id, x, y), false;
    /// First town NPC and advisor.
    Guide = 341, "Guide", |id, x, y| Npc::guide(id, x, y), false;
    /// Town weapons vendor.
    ArmsDealer = 342, "Arms Dealer", |id, x, y| Npc::arms_dealer(id, x, y), false;
    /// Town nature spirit.
    Dryad = 343, "Dryad", |id, x, y| Npc::dryad(id, x, y), false;
    /// Town magic vendor (Hardmode).
    Wizard = 344, "Wizard", |id, x, y| Npc::wizard(id, x, y), true;
    /// Town wiring vendor.
    Mechanic = 345, "Mechanic", |id, x, y| Npc::mechanic(id, x, y), false;
    /// Town steampunk vendor.
    Steampunker = 346, "Steampunker", |id, x, y| Npc::steampunker(id, x, y), true;
    /// Town party vendor.
    PartyGirl = 347, "Party Girl", |id, x, y| Npc::party_girl(id, x, y), false;
    /// Town bartender.
    Tavernkeep = 348, "Tavernkeep", |id, x, y| Npc::tavernkeep(id, x, y), false;
    /// Town jungle shaman.
    WitchDoctor = 349, "Witch Doctor", |id, x, y| Npc::witch_doctor(id, x, y), false;
    /// Town vanity vendor.
    Clothier = 350, "Clothier", |id, x, y| Npc::clothier(id, x, y), false;
    /// Town paint vendor.
    Painter = 351, "Painter", |id, x, y| Npc::painter(id, x, y), false;
    /// Town hairdresser.
    Stylist = 352, "Stylist", |id, x, y| Npc::stylist(id, x, y), false;
    /// Town dye vendor.
    DyeTrader = 353, "Dye Trader", |id, x, y| Npc::dye_trader(id, x, y), false;
    /// Town royalty (late Hardmode).
    Princess = 354, "Princess", |id, x, y| Npc::princess(id, x, y), true;
    /// Town golfer.
    Golfer = 355, "Golfer", |id, x, y| Npc::golfer(id, x, y), false;
    /// Town rocket vendor.
    Cyborg = 356, "Cyborg", |id, x, y| Npc::cyborg(id, x, y), true;
    /// Town animal vendor who turns into a werefox.
    Zoologist = 357, "Zoologist", |id, x, y| Npc::zoologist(id, x, y), false;
    /// Town Christmas vendor.
    SantaClaus = 358, "Santa Claus", |id, x, y| Npc::santa_claus(id, x, y), true;
    /// Town tax collector.
    TaxCollector = 359, "Tax Collector", |id, x, y| Npc::tax_collector(id, x, y), true;
    /// Wandering merchant who leaves after a day.
    TravelingMerchant = 360, "Traveling Merchant", |id, x, y| Npc::traveling_merchant(id, x, y), false;
    /// Cavern merchant who despawns off screen.
    SkeletonMerchant = 361, "Skeleton Merchant", |id, x, y| Npc::skeleton_merchant(id, x, y), false;
    /// Flying critter.
    Bird = 362, "Bird", |id, x, y| Npc::bird(id, x, y), false;
    /// Ground critter.
    Squirrel = 363, "Squirrel", |id, x, y| Npc::squirrel(id, x, y), false;
    /// Small ground critter.
    Mouse = 364, "Mouse", |id, x, y| Npc::mouse(id, x, y), false;
    /// Hopping critter.
    Frog = 365, "Frog", |id, x, y| Npc::frog(id, x, y), false;
    /// Blood Moon dapper zombie.
    TheGroom = 366, "The Groom", |id, x, y| Npc::the_groom(id, x, y), false;
    /// Rare jungle-grass zombie.
    DoctorBones = 367, "Doctor Bones", |id, x, y| Npc::doctor_bones(id, x, y), false;
    /// Blood Moon bridal zombie.
    TheBride = 368, "The Bride", |id, x, y| Npc::the_bride(id, x, y), false;
    /// Rain zombie in a raincoat.
    RaincoatZombie = 369, "Raincoat Zombie", |id, x, y| Npc::raincoat_zombie(id, x, y), false;
    /// Ocean turtle critter.
    SeaTurtle = 370, "Sea Turtle", |id, x, y| Npc::sea_turtle(id, x, y), false;
    /// Ocean dolphin critter.
    Dolphin = 371, "Dolphin", |id, x, y| Npc::dolphin(id, x, y), false;
    /// Ocean crab enemy.
    Crab = 372, "Crab", |id, x, y| Npc::crab(id, x, y), false;
    /// Ocean seahorse critter.
    Seahorse = 373, "Seahorse", |id, x, y| Npc::seahorse(id, x, y), false;
    /// Underground Hallow flying sword.
    EnchantedSword = 374, "Enchanted Sword", |id, x, y| Npc::enchanted_sword(id, x, y), true;
    /// Dungeon rolling fire wheel.
    BlazingWheel = 375, "Blazing Wheel", |id, x, y| Npc::blazing_wheel(id, x, y), true;
    /// Underground Crimson flying axe.
    CrimsonAxe = 376, "Crimson Axe", |id, x, y| Npc::crimson_axe(id, x, y), true;
    /// Nebula Pillar floating brain.
    NebulaFloater = 382, "Nebula Floater", |id, x, y| Npc::nebula_floater(id, x, y), true;
    /// Vortex Pillar flying insect.
    AlienQueen = 383, "Alien Queen", |id, x, y| Npc::alien_queen(id, x, y), true;
    /// Crawltipede head (Solar Pillar).
    CrawltipedeHead = 384, "Crawltipede Head", |id, x, y| Npc::crawltipede_head(id, x, y), true;
    /// Crawltipede body.
    CrawltipedeBody = 385, "Crawltipede Body", |id, x, y| Npc::crawltipede_body(id, x, y), true;
    /// Crawltipede tail, its only weak point.
    CrawltipedeTail = 386, "Crawltipede Tail", |id, x, y| Npc::crawltipede_tail(id, x, y), true;
    /// Stardust Pillar cell.
    StarCell = 387, "Star Cell", |id, x, y| Npc::star_cell(id, x, y), true;
    /// Small Star Cell.
    MiniStarCell = 388, "Mini Star Cell", |id, x, y| Npc::mini_star_cell(id, x, y), true;
    /// Stardust Pillar laser soldier.
    Stargazer = 389, "Stargazer", |id, x, y| Npc::stargazer(id, x, y), true;
    /// Solar Pillar spinning warrior.
    Selenian = 390, "Selenian", |id, x, y| Npc::selenian(id, x, y), true;
    /// Solar Pillar spearman.
    Drakanian = 391, "Drakanian", |id, x, y| Npc::drakanian(id, x, y), true;
    /// Solar Pillar charging meteor.
    Corite = 392, "Corite", |id, x, y| Npc::corite(id, x, y), true;
    /// Nebula Pillar soldier.
    Predictor = 393, "Predictor", |id, x, y| Npc::predictor(id, x, y), true;
    /// Vortex Pillar soldier whose death leaves lightning.
    Vortexian = 394, "Vortexian", |id, x, y| Npc::vortexian(id, x, y), true;
    /// Vortex Pillar shotgunner.
    StormDiver = 395, "Storm Diver", |id, x, y| Npc::storm_diver(id, x, y), true;
    /// Stardust Pillar spider that spawns Twinkles.
    TwinklePopper = 396, "Twinkle Popper", |id, x, y| Npc::twinkle_popper(id, x, y), true;
    /// Small explosive spider spawned by Twinkle Popper.
    Twinkle = 397, "Twinkle", |id, x, y| Npc::twinkle(id, x, y), true;
    /// Alien Queen offspring.
    AlienLarva = 398, "Alien Larva", |id, x, y| Npc::alien_larva(id, x, y), true;
    /// Alien Larva grown up.
    AlienHornet = 399, "Alien Hornet", |id, x, y| Npc::alien_hornet(id, x, y), true;
    /// Flying parasite that blinds on contact.
    BrainSuckler = 400, "Brain Suckler", |id, x, y| Npc::brain_suckler(id, x, y), true;
    /// Nebula Pillar charging beast.
    EvolutionBeast = 401, "Evolution Beast", |id, x, y| Npc::evolution_beast(id, x, y), true;
    /// Cavern stone golem that throws rocks.
    RockGolem = 402, "Rock Golem", |id, x, y| Npc::rock_golem(id, x, y), true;
    /// Stardust Pillar jellyfish that spawns minions.
    FlowInvader = 403, "Flow Invader", |id, x, y| Npc::flow_invader(id, x, y), true;
    /// Small surface enemy that petrifies in daylight.
    Gnome = 404, "Gnome", |id, x, y| Npc::gnome(id, x, y), false;
    /// Milkyway Weaver head.
    MilkywayWeaverHead = 405, "Milkyway Weaver Head", |id, x, y| Npc::milkyway_weaver_head(id, x, y), true;
    /// Milkyway Weaver body.
    MilkywayWeaverBody = 406, "Milkyway Weaver Body", |id, x, y| Npc::milkyway_weaver_body(id, x, y), true;
    /// Milkyway Weaver tail.
    MilkywayWeaverTail = 407, "Milkyway Weaver Tail", |id, x, y| Npc::milkyway_weaver_tail(id, x, y), true;
    /// Solar Celestial Pillar.
    SolarPillar = 408, "Solar Pillar", |id, x, y| Npc::solar_pillar(id, x, y), true;
    /// Nebula Celestial Pillar.
    NebulaPillar = 409, "Nebula Pillar", |id, x, y| Npc::nebula_pillar(id, x, y), true;
    /// Vortex Celestial Pillar.
    VortexPillar = 410, "Vortex Pillar", |id, x, y| Npc::vortex_pillar(id, x, y), true;
    /// Stardust Celestial Pillar.
    StardustPillar = 411, "Stardust Pillar", |id, x, y| Npc::stardust_pillar(id, x, y), true;
    /// Old One's Army objective crystal.
    EterniaCrystal = 429, "Eternia Crystal", |id, x, y| Npc::eternia_crystal(id, x, y), false;
    /// Old One's Army final boss.
    Betsy = 430, "Betsy", |id, x, y| Npc::betsy(id, x, y), true;
    /// Old One's Army Tier 1 caster.
    DarkMageT1 = 431, "Dark Mage (T1)", |id, x, y| Npc::dark_mage_t1(id, x, y), true;
    /// Old One's Army Tier 3 caster.
    DarkMageT3 = 432, "Dark Mage (T3)", |id, x, y| Npc::dark_mage_t3(id, x, y), true;
    /// Old One's Army Tier 2 bruiser.
    OgreT2 = 433, "Ogre (T2)", |id, x, y| Npc::ogre_t2(id, x, y), true;
    /// Old One's Army Tier 3 bruiser.
    OgreT3 = 434, "Ogre (T3)", |id, x, y| Npc::ogre_t3(id, x, y), true;
    /// Snow biome penguin critter.
    Penguin = 435, "Penguin", |id, x, y| Npc::penguin(id, x, y), false;
    /// Water duck critter.
    Duck = 436, "Duck", |id, x, y| Npc::duck(id, x, y), false;
    /// Forest/Hallow night owl critter.
    Owl = 437, "Owl", |id, x, y| Npc::owl(id, x, y), false;
    /// Forest turtle critter.
    Turtle = 438, "Turtle", |id, x, y| Npc::turtle(id, x, y), false;
    /// Rare golden slime.
    GoldenSlime = 439, "Golden Slime", |id, x, y| Npc::golden_slime(id, x, y), false;
    /// Bestiary dummy of the Torch God event.
    TorchGod = 440, "The Torch God", |id, x, y| Npc::torch_god(id, x, y), true;
    /// Winged Corruption slime.
    Slimer = 441, "Slimer", |id, x, y| Npc::slimer(id, x, y), true;
    /// Small fast pink slime.
    Pinky = 442, "Pinky", |id, x, y| Npc::pinky(id, x, y), false;
    /// Eye of Cthulhu minion.
    ServantOfCthulhu = 443, "Servant of Cthulhu", |id, x, y| Npc::servant_of_cthulhu(id, x, y), false;
    /// Golem's left fist.
    GolemFistLeft = 444, "Golem Fist (Left)", |id, x, y| Npc::golem_fist_left(id, x, y), true;
    /// Golem's right fist.
    GolemFistRight = 445, "Golem Fist (Right)", |id, x, y| Npc::golem_fist_right(id, x, y), true;
    /// Skeletron's detached hand.
    SkeletronHand = 446, "Skeletron Hand", |id, x, y| Npc::skeletron_hand(id, x, y), true;
    /// Hallow night firefly.
    LightningBug = 412, "Lightning Bug", |id, x, y| Npc::lightning_bug(id, x, y), false;
    /// Glowing Mushroom snail.
    GlowingSnail = 413, "Glowing Snail", |id, x, y| Npc::glowing_snail(id, x, y), false;
    /// Jungle turtle critter.
    JungleTurtle = 414, "Jungle Turtle", |id, x, y| Npc::jungle_turtle(id, x, y), false;
    /// Forest night firefly.
    Firefly = 415, "Firefly", |id, x, y| Npc::firefly(id, x, y), false;
    /// Hallow Biome Mimic.
    HallowedMimic = 416, "Hallowed Mimic", |id, x, y| Npc::hallowed_mimic(id, x, y), true;
    /// Crimson Biome Mimic.
    CrimsonMimic = 417, "Crimson Mimic", |id, x, y| Npc::crimson_mimic(id, x, y), true;
    /// Corruption Biome Mimic.
    CorruptMimic = 418, "Corrupt Mimic", |id, x, y| Npc::corrupt_mimic(id, x, y), true;
    /// Jungle Biome Mimic.
    JungleMimic = 419, "Jungle Mimic", |id, x, y| Npc::jungle_mimic(id, x, y), true;
    /// Solar Pillar rolling tortoise.
    Sroller = 420, "Sroller", |id, x, y| Npc::sroller(id, x, y), true;
    /// Solar Pillar four-legged beast.
    Drakomire = 421, "Drakomire", |id, x, y| Npc::drakomire(id, x, y), true;
    /// Drakanian riding a Drakomire.
    DrakomireRider = 422, "Drakomire Rider", |id, x, y| Npc::drakomire_rider(id, x, y), true;
    /// Surface Jungle plant enemy.
    Snatcher = 423, "Snatcher", |id, x, y| Npc::snatcher(id, x, y), false;
    /// Daytime surface dragonfly (one of seven colors).
    Dragonfly = 424, "Dragonfly", |id, x, y| Npc::dragonfly(id, x, y), false;
    /// Jungle slime variant.
    JungleSlime = 425, "Jungle Slime", |id, x, y| Npc::jungle_slime(id, x, y), false;
    /// Underground Desert slime.
    SandSlime = 426, "Sand Slime", |id, x, y| Npc::sand_slime(id, x, y), false;
    /// Desert sandstorm tumbleweed.
    AngryTumbler = 427, "Angry Tumbler", |id, x, y| Npc::angry_tumbler(id, x, y), false;
    /// Crimson sand shark variant.
    FleshReaver = 428, "Flesh Reaver", |id, x, y| Npc::flesh_reaver(id, x, y), true;
    /// Underground Corruption flying hammer.
    CursedHammer = 377, "Cursed Hammer", |id, x, y| Npc::cursed_hammer(id, x, y), true;
    /// Underworld butterfly critter.
    HellButterfly = 378, "Hell Butterfly", |id, x, y| Npc::hell_butterfly(id, x, y), false;
    /// Mushroom biome bait worm.
    TruffleWorm = 379, "Truffle Worm", |id, x, y| Npc::truffle_worm(id, x, y), true;
    /// Underworld snail critter.
    MagmaSnail = 380, "Magma Snail", |id, x, y| Npc::magma_snail(id, x, y), false;
    /// Underworld firefly critter.
    Lavafly = 381, "Lavafly", |id, x, y| Npc::lavafly(id, x, y), false;
    /// Jungle slime that shoots spikes.
    SpikedJungleSlime = 218, "Spiked Jungle Slime", |id, x, y| Npc::spiked_jungle_slime(id, x, y), false;
    /// Dungeon skeleton fighter.
    AngryBones = 154, "Angry Bones", |id, x, y| Npc::angry_bones(id, x, y), false;
    /// Large Dungeon skeleton.
    BigAngryBones = 155, "Big Angry Bones", |id, x, y| Npc::big_angry_bones(id, x, y), false;
    /// Muscular Dungeon skeleton.
    BigMuscleBones = 156, "Big Muscle Angry Bones", |id, x, y| Npc::big_muscle_bones(id, x, y), false;
    /// Helmeted Dungeon skeleton.
    BigHelmetBones = 157, "Big Helmet Angry Bones", |id, x, y| Npc::big_helmet_bones(id, x, y), false;
}
