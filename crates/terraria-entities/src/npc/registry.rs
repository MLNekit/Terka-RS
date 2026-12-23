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
        $variant:ident = $id:literal, $name:literal, $ctor:expr;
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
        }
    };
}

use super::Npc;

npc_registry! {
    /// Hopping slime.
    Slime = 2, "Slime", |id, x, y| Npc::slime(id, x, y);
    /// Flying demon eye.
    DemonEye = 3, "Demon Eye", |id, x, y| Npc::demon_eye(id, x, y);
    /// Eye of Cthulhu boss.
    EyeOfCthulhu = 4, "Eye of Cthulhu", |id, x, y| Npc::eye_of_cthulhu(id, x, y);
    /// King Slime boss.
    KingSlime = 5, "King Slime", |id, x, y| Npc::king_slime(id, x, y);
    /// Queen Bee boss.
    QueenBee = 6, "Queen Bee", |id, x, y| Npc::queen_bee(id, x, y);
    /// Cave bat.
    CaveBat = 7, "Cave Bat", |id, x, y| Npc::cave_bat(id, x, y);
    /// Skeletron boss.
    Skeletron = 8, "Skeletron", |id, x, y| Npc::skeletron(id, x, y);
    /// Eater of Worlds head.
    EaterOfWorlds = 9, "Eater of Worlds", |id, x, y| Npc::eater_of_worlds(id, x, y);
    /// Eater of Worlds body segment.
    EaterOfWorldsSegment = 10, "Eater Segment", |id, x, y| Npc::worm_segment(id, x, y);
    /// Brain of Cthulhu boss.
    BrainOfCthulhu = 30, "Brain of Cthulhu", |id, x, y| Npc::brain_of_cthulhu(id, x, y);
    /// Brain of Cthulhu minion.
    Creeper = 31, "Creeper", |id, x, y| Npc::creeper(id, x, y);
    /// Harpy.
    Harpy = 40, "Harpy", |id, x, y| Npc::harpy(id, x, y);
    /// Zombie.
    Zombie = 41, "Zombie", |id, x, y| Npc::zombie(id, x, y);
    /// Vulture.
    Vulture = 42, "Vulture", |id, x, y| Npc::vulture(id, x, y);
    /// Hornet.
    Hornet = 43, "Hornet", |id, x, y| Npc::hornet(id, x, y);
    /// Wall of Flesh boss.
    WallOfFlesh = 50, "Wall of Flesh", |id, x, y| Npc::wall_of_flesh(id, x, y);
    /// Duke Fishron boss.
    DukeFishron = 60, "Duke Fishron", |id, x, y| Npc::duke_fishron(id, x, y);
    /// Queen Slime boss.
    QueenSlime = 61, "Queen Slime", |id, x, y| Npc::queen_slime(id, x, y);
    /// The Destroyer boss head.
    TheDestroyer = 62, "The Destroyer", |id, x, y| Npc::the_destroyer(id, x, y);
    /// Plantera boss.
    Plantera = 63, "Plantera", |id, x, y| Npc::plantera(id, x, y);
    /// Golem boss.
    Golem = 64, "Golem", |id, x, y| Npc::golem(id, x, y);
    /// Moon Lord boss.
    MoonLord = 65, "Moon Lord", |id, x, y| Npc::moon_lord(id, x, y);
    /// Empress of Light boss.
    EmpressOfLight = 66, "Empress of Light", |id, x, y| Npc::empress_of_light(id, x, y);
    /// Skeletron Prime boss.
    SkeletronPrime = 67, "Skeletron Prime", |id, x, y| Npc::skeletron_prime(id, x, y);
    /// Retinazer, the laser eye of The Twins.
    Retinazer = 68, "Retinazer", |id, x, y| Npc::retinazer(id, x, y);
    /// Spazmatism, the flame eye of The Twins.
    Spazmatism = 69, "Spazmatism", |id, x, y| Npc::spazmatism(id, x, y);
    /// Lunatic Cultist boss.
    LunaticCultist = 70, "Lunatic Cultist", |id, x, y| Npc::lunatic_cultist(id, x, y);
    /// Deerclops boss.
    Deerclops = 71, "Deerclops", |id, x, y| Npc::deerclops(id, x, y);
    /// Martian Saucer mini-boss.
    MartianSaucer = 72, "Martian Saucer", |id, x, y| Npc::martian_saucer(id, x, y);
    /// Skeletron Prime arm.
    PrimeArm = 73, "Prime Arm", |id, x, y| Npc::prime_arm(id, x, y);
    /// Goblin invasion enemy.
    Goblin = 74, "Goblin", |id, x, y| Npc::goblin(id, x, y);
    /// Blood Moon zombie.
    BloodZombie = 75, "Blood Zombie", |id, x, y| Npc::blood_zombie(id, x, y);
    /// Blood Moon flying enemy.
    Drippler = 76, "Drippler", |id, x, y| Npc::drippler(id, x, y);
    /// Solar Eclipse mini-boss.
    Mothron = 77, "Mothron", |id, x, y| Npc::mothron(id, x, y);
    /// Solar Eclipse flying enemy.
    Vampire = 78, "Vampire", |id, x, y| Npc::vampire(id, x, y);
    /// Pumpking boss.
    Pumpking = 79, "Pumpking", |id, x, y| Npc::pumpking(id, x, y);
    /// Pumpkin Moon enemy.
    Scarecrow = 80, "Scarecrow", |id, x, y| Npc::scarecrow(id, x, y);
    /// Pumpkin Moon fast ground enemy.
    Hellhound = 81, "Hellhound", |id, x, y| Npc::hellhound(id, x, y);
    /// Pumpkin Moon flying enemy.
    Poltergeist = 82, "Poltergeist", |id, x, y| Npc::poltergeist(id, x, y);
    /// Frost Moon ground enemy.
    ZombieElf = 83, "Zombie Elf", |id, x, y| Npc::zombie_elf(id, x, y);
    /// Frost Moon boss.
    IceQueen = 84, "Ice Queen", |id, x, y| Npc::ice_queen(id, x, y);
    /// Frost Moon ground enemy.
    GingerbreadMan = 85, "Gingerbread Man", |id, x, y| Npc::gingerbread_man(id, x, y);
    /// Pirate Invasion ground enemy.
    PirateDeckhand = 86, "Pirate Deckhand", |id, x, y| Npc::pirate_deckhand(id, x, y);
    /// Pirate Invasion ground enemy.
    PirateCorsair = 87, "Pirate Corsair", |id, x, y| Npc::pirate_corsair(id, x, y);
    /// Pirate Invasion boss.
    FlyingDutchman = 88, "Flying Dutchman", |id, x, y| Npc::flying_dutchman(id, x, y);
    /// Martian Madness flying enemy.
    MartianDrone = 89, "Martian Drone", |id, x, y| Npc::martian_drone(id, x, y);
    /// Frost Moon boss.
    Everscream = 90, "Everscream", |id, x, y| Npc::everscream(id, x, y);
    /// Snow biome slime.
    IceSlime = 91, "Ice Slime", |id, x, y| Npc::ice_slime(id, x, y);
    /// Solar Eclipse ground enemy.
    Frankenstein = 92, "Frankenstein", |id, x, y| Npc::frankenstein(id, x, y);
    /// Solar Eclipse ground enemy.
    SwampThing = 93, "Swamp Thing", |id, x, y| Npc::swamp_thing(id, x, y);
    /// Underground skeleton fighter.
    Skeleton = 94, "Skeleton", |id, x, y| Npc::skeleton(id, x, y);
    /// Underground skeleton that shoots flaming arrows.
    SkeletonArcher = 95, "Skeleton Archer", |id, x, y| Npc::skeleton_archer(id, x, y);
    /// Underground mage that casts water spheres and teleports.
    DarkCaster = 96, "Dark Caster", |id, x, y| Npc::dark_caster(id, x, y);
    /// Hardmode night ghost that hovers through blocks.
    Wraith = 97, "Wraith", |id, x, y| Npc::wraith(id, x, y);
    /// Giant Worm head.
    GiantWormHead = 98, "Giant Worm", |id, x, y| Npc::giant_worm_head(id, x, y);
    /// Giant Worm body segment.
    GiantWormBody = 99, "Giant Worm Body", |id, x, y| Npc::giant_worm_body(id, x, y);
    /// Giant Worm tail segment.
    GiantWormTail = 100, "Giant Worm Tail", |id, x, y| Npc::giant_worm_tail(id, x, y);
    /// Crimson fighter that opens doors.
    FaceMonster = 101, "Face Monster", |id, x, y| Npc::face_monster(id, x, y);
    /// Stationary desert shooter.
    Antlion = 102, "Antlion", |id, x, y| Npc::antlion(id, x, y);
    /// Spider that climbs background walls.
    WallCreeper = 103, "Wall Creeper", |id, x, y| Npc::wall_creeper(id, x, y);
    /// Crimson spider variant.
    BloodCrawler = 104, "Blood Crawler", |id, x, y| Npc::blood_crawler(id, x, y);
    /// Plant that reaches through blocks.
    ManEater = 105, "Man Eater", |id, x, y| Npc::man_eater(id, x, y);
    /// Devourer head.
    DevourerHead = 106, "Devourer", |id, x, y| Npc::devourer_head(id, x, y);
    /// Devourer body segment.
    DevourerBody = 107, "Devourer Body", |id, x, y| Npc::devourer_body(id, x, y);
    /// Devourer tail segment.
    DevourerTail = 108, "Devourer Tail", |id, x, y| Npc::devourer_tail(id, x, y);
    /// Flying Corrupt enemy.
    EaterOfSouls = 109, "Eater of Souls", |id, x, y| Npc::eater_of_souls(id, x, y);
    /// World Feeder head.
    WorldFeederHead = 110, "World Feeder", |id, x, y| Npc::world_feeder_head(id, x, y);
    /// World Feeder body segment.
    WorldFeederBody = 111, "World Feeder Body", |id, x, y| Npc::world_feeder_body(id, x, y);
    /// World Feeder tail segment.
    WorldFeederTail = 112, "World Feeder Tail", |id, x, y| Npc::world_feeder_tail(id, x, y);
    /// Hardmode flying Corrupt shooter.
    Corruptor = 113, "Corruptor", |id, x, y| Npc::corruptor(id, x, y);
    /// Large slime that sheds babies on death.
    MotherSlime = 114, "Mother Slime", |id, x, y| Npc::mother_slime(id, x, y);
    /// Small slime shed by a Mother Slime.
    BabySlime = 115, "Baby Slime", |id, x, y| Npc::baby_slime(id, x, y);
    /// Water fish that flops on land.
    Piranha = 116, "Piranha", |id, x, y| Npc::piranha(id, x, y);
    /// Bone Serpent head.
    BoneSerpentHead = 117, "Bone Serpent", |id, x, y| Npc::bone_serpent_head(id, x, y);
    /// Bone Serpent body segment.
    BoneSerpentBody = 118, "Bone Serpent Body", |id, x, y| Npc::bone_serpent_body(id, x, y);
    /// Bone Serpent tail segment.
    BoneSerpentTail = 119, "Bone Serpent Tail", |id, x, y| Npc::bone_serpent_tail(id, x, y);
    /// Flying Crimson enemy.
    Crimera = 120, "Crimera", |id, x, y| Npc::crimera(id, x, y);
    /// Disguised Nymph.
    LostGirl = 121, "Lost Girl", |id, x, y| Npc::lost_girl(id, x, y);
    /// Revealed Nymph.
    Nymph = 122, "Nymph", |id, x, y| Npc::nymph(id, x, y);
    /// Jungle shelled charger.
    GiantTortoise = 123, "Giant Tortoise", |id, x, y| Npc::giant_tortoise(id, x, y);
    /// Ice shelled charger.
    IceTortoise = 124, "Ice Tortoise", |id, x, y| Npc::ice_tortoise(id, x, y);
    /// Chest disguise that hops at players.
    Mimic = 125, "Mimic", |id, x, y| Npc::mimic(id, x, y);
    /// Blue water drifter.
    BlueJellyfish = 126, "Blue Jellyfish", |id, x, y| Npc::blue_jellyfish(id, x, y);
    /// Hardmode water drifter.
    GreenJellyfish = 127, "Green Jellyfish", |id, x, y| Npc::green_jellyfish(id, x, y);
    /// Teleporting Underworld caster.
    FireImp = 128, "Fire Imp", |id, x, y| Npc::fire_imp(id, x, y);
    /// Fast ocean predator.
    Shark = 129, "Shark", |id, x, y| Npc::shark(id, x, y);
    /// Hardmode cavern bat.
    GiantBat = 130, "Giant Bat", |id, x, y| Npc::giant_bat(id, x, y);
    /// Large Jungle night bat.
    GiantFlyingFox = 131, "Giant Flying Fox", |id, x, y| Npc::giant_flying_fox(id, x, y);
    /// Underworld slime.
    LavaSlime = 132, "Lava Slime", |id, x, y| Npc::lava_slime(id, x, y);
    /// Marble-cave gaze enemy.
    Medusa = 133, "Medusa", |id, x, y| Npc::medusa(id, x, y);
    /// Wyvern head.
    WyvernHead = 134, "Wyvern", |id, x, y| Npc::wyvern_head(id, x, y);
    /// Wyvern body segment.
    WyvernBody = 135, "Wyvern Body", |id, x, y| Npc::wyvern_body(id, x, y);
    /// Wyvern tail segment.
    WyvernTail = 136, "Wyvern Tail", |id, x, y| Npc::wyvern_tail(id, x, y);
    /// Harmless hopping critter.
    Bunny = 137, "Bunny", |id, x, y| Npc::bunny(id, x, y);
    /// Goblin invasion caster.
    GoblinSorcerer = 138, "Goblin Sorcerer", |id, x, y| Npc::goblin_sorcerer(id, x, y);
    /// Blood Moon bomb thrower.
    Clown = 139, "Clown", |id, x, y| Npc::clown(id, x, y);
    /// Post-Plantera Dungeon caster.
    Necromancer = 140, "Necromancer", |id, x, y| Npc::necromancer(id, x, y);
    /// Marble-cave javelin thrower.
    Hoplite = 141, "Hoplite", |id, x, y| Npc::hoplite(id, x, y);
    /// Floating Granite Cave elemental.
    GraniteElemental = 142, "Granite Elemental", |id, x, y| Npc::granite_elemental(id, x, y);
    /// Flying Dungeon skull.
    CursedSkull = 143, "Cursed Skull", |id, x, y| Npc::cursed_skull(id, x, y);
    /// Hardmode Dungeon skull that casts Shadowflames.
    GiantCursedSkull = 183, "Giant Cursed Skull", |id, x, y| Npc::giant_cursed_skull(id, x, y);
    /// Hovering snow elemental.
    IceElemental = 144, "Ice Elemental", |id, x, y| Npc::ice_elemental(id, x, y);
    /// Flying pig (Corruption colors).
    PigronCorruption = 145, "Pigron (Corruption)", |id, x, y| Npc::pigron(id, x, y);
    /// Flying pig (Hallow colors).
    PigronHallow = 146, "Pigron (Hallow)", |id, x, y| Npc::pigron(id, x, y);
    /// Flying pig (Crimson colors).
    PigronCrimson = 147, "Pigron (Crimson)", |id, x, y| Npc::pigron(id, x, y);
    /// Heavy Dungeon knight.
    Paladin = 148, "Paladin", |id, x, y| Npc::paladin(id, x, y);
    /// Fast Dungeon martial artist.
    BoneLee = 149, "Bone Lee", |id, x, y| Npc::bone_lee(id, x, y);
    /// Cavern shell critter (purple).
    GiantShelly = 150, "Giant Shelly", |id, x, y| Npc::giant_shelly(id, x, y);
    /// Cavern shell critter (orange).
    GiantShellyOrange = 151, "Giant Shelly (orange)", |id, x, y| Npc::giant_shelly(id, x, y);
    /// Dungeon caster (red).
    DiabolistRed = 152, "Diabolist (red)", |id, x, y| Npc::diabolist(id, x, y, false);
    /// Dungeon caster (white).
    DiabolistWhite = 153, "Diabolist (white)", |id, x, y| Npc::diabolist(id, x, y, true);
    /// Desert caster.
    DesertSpirit = 158, "Desert Spirit", |id, x, y| Npc::desert_spirit(id, x, y);
    /// Desert serpent (light).
    LamiaLight = 159, "Lamia (light)", |id, x, y| Npc::lamia(id, x, y);
    /// Desert serpent (dark).
    LamiaDark = 160, "Lamia (dark)", |id, x, y| Npc::lamia(id, x, y);
    /// Underground Desert ghoul.
    Ghoul = 161, "Ghoul", |id, x, y| Npc::ghoul(id, x, y);
    /// Corruption ghoul.
    VileGhoul = 162, "Vile Ghoul", |id, x, y| Npc::vile_ghoul(id, x, y);
    /// Crimson ghoul.
    TaintedGhoul = 163, "Tainted Ghoul", |id, x, y| Npc::tainted_ghoul(id, x, y);
    /// Hallow ghoul.
    DreamerGhoul = 164, "Dreamer Ghoul", |id, x, y| Npc::dreamer_ghoul(id, x, y);
    /// Flaming meteorite flyer.
    MeteorHead = 165, "Meteor Head", |id, x, y| Npc::meteor_head(id, x, y);
    /// Underground Desert mummy.
    Mummy = 166, "Mummy", |id, x, y| Npc::mummy(id, x, y);
    /// Corruption mummy.
    DarkMummy = 167, "Dark Mummy", |id, x, y| Npc::dark_mummy(id, x, y);
    /// Hallow mummy.
    LightMummy = 168, "Light Mummy", |id, x, y| Npc::light_mummy(id, x, y);
    /// Crimson mummy.
    BloodMummy = 169, "Blood Mummy", |id, x, y| Npc::blood_mummy(id, x, y);
    /// Heavy Snow fighter.
    IceGolem = 170, "Ice Golem", |id, x, y| Npc::ice_golem(id, x, y);
    /// Cavern crustacean (red).
    Crawdad = 171, "Crawdad", |id, x, y| Npc::crawdad(id, x, y);
    /// Cavern crustacean (blue).
    CrawdadBlue = 172, "Crawdad (blue)", |id, x, y| Npc::crawdad(id, x, y);
    /// Underground Desert scorpion.
    SandPoacher = 173, "Sand Poacher", |id, x, y| Npc::sand_poacher(id, x, y);
    /// Sandstorm elemental.
    SandElemental = 174, "Sand Elemental", |id, x, y| Npc::sand_elemental(id, x, y);
    /// Dungeon soul caster.
    RaggedCaster = 175, "Ragged Caster", |id, x, y| Npc::ragged_caster(id, x, y);
    /// Dungeon soul caster (open coat).
    RaggedCasterOpenCoat = 176, "Open Coat Ragged Caster", |id, x, y| Npc::open_coat_ragged_caster(id, x, y);
    /// Dungeon rocket soldier.
    SkeletonCommando = 177, "Skeleton Commando", |id, x, y| Npc::skeleton_commando(id, x, y);
    /// Dungeon marksman.
    SkeletonSniper = 178, "Skeleton Sniper", |id, x, y| Npc::skeleton_sniper(id, x, y);
    /// Dungeon trooper.
    TacticalSkeleton = 179, "Tactical Skeleton", |id, x, y| Npc::tactical_skeleton(id, x, y);
    /// Small Antlion Charger.
    AntlionCharger = 180, "Antlion Charger", |id, x, y| Npc::antlion_charger(id, x, y);
    /// Giant Antlion Charger.
    GiantAntlionCharger = 181, "Giant Antlion Charger", |id, x, y| Npc::giant_antlion_charger(id, x, y);
    /// Cavern salamander.
    Salamander = 182, "Salamander", |id, x, y| Npc::salamander(id, x, y);
    /// Hardmode Desert beast.
    Basilisk = 184, "Basilisk", |id, x, y| Npc::basilisk(id, x, y);
    /// Dune Splicer head.
    DuneSplicerHead = 185, "Dune Splicer", |id, x, y| Npc::dune_splicer_head(id, x, y);
    /// Dune Splicer body segment.
    DuneSplicerBody = 186, "Dune Splicer Body", |id, x, y| Npc::dune_splicer_body(id, x, y);
    /// Dune Splicer tail segment.
    DuneSplicerTail = 187, "Dune Splicer Tail", |id, x, y| Npc::dune_splicer_tail(id, x, y);
    /// Small desert flyer.
    AntlionSwarmer = 188, "Antlion Swarmer", |id, x, y| Npc::antlion_swarmer(id, x, y);
    /// Large desert flyer.
    GiantAntlionSwarmer = 189, "Giant Antlion Swarmer", |id, x, y| Npc::giant_antlion_swarmer(id, x, y);
    /// Tomb Crawler head.
    TombCrawlerHead = 190, "Tomb Crawler", |id, x, y| Npc::tomb_crawler_head(id, x, y);
    /// Tomb Crawler body segment.
    TombCrawlerBody = 191, "Tomb Crawler Body", |id, x, y| Npc::tomb_crawler_body(id, x, y);
    /// Tomb Crawler tail segment.
    TombCrawlerTail = 192, "Tomb Crawler Tail", |id, x, y| Npc::tomb_crawler_tail(id, x, y);
    /// Jungle jumper.
    Derpling = 193, "Derpling", |id, x, y| Npc::derpling(id, x, y);
    /// Crimson jumper.
    Herpling = 194, "Herpling", |id, x, y| Npc::herpling(id, x, y);
    /// Jungle moth.
    Moth = 195, "Moth", |id, x, y| Npc::moth(id, x, y);
    /// Jungle bee.
    Bee = 196, "Bee", |id, x, y| Npc::bee(id, x, y);
    /// Small jungle bee.
    SmallBee = 197, "Small Bee", |id, x, y| Npc::small_bee(id, x, y);
    /// Hardmode spider.
    BlackRecluse = 198, "Black Recluse", |id, x, y| Npc::black_recluse(id, x, y);
    /// Hardmode jungle spider.
    JungleCreeper = 199, "Jungle Creeper", |id, x, y| Npc::jungle_creeper(id, x, y);
    /// Hardmode jungle hornet.
    MossHornet = 200, "Moss Hornet", |id, x, y| Npc::moss_hornet(id, x, y);
    /// Hardmode jungle plant.
    AngryTrapper = 201, "Angry Trapper", |id, x, y| Npc::angry_trapper(id, x, y);
    /// Hardmode jungle fish.
    Arapaima = 202, "Arapaima", |id, x, y| Npc::arapaima(id, x, y);
    /// Water critter.
    Goldfish = 203, "Goldfish", |id, x, y| Npc::goldfish(id, x, y);
    /// Corruption fish.
    CorruptGoldfish = 204, "Corrupt Goldfish", |id, x, y| Npc::corrupt_goldfish(id, x, y);
    /// Crimson fish.
    ViciousGoldfish = 205, "Vicious Goldfish", |id, x, y| Npc::vicious_goldfish(id, x, y);
    /// Rare Cavern caster.
    RuneWizard = 206, "Rune Wizard", |id, x, y| Npc::rune_wizard(id, x, y);
    /// Rare pre-Hardmode caster.
    Tim = 207, "Tim", |id, x, y| Npc::tim(id, x, y);
    /// Ocean water critter.
    Pufferfish = 208, "Pufferfish", |id, x, y| Npc::pufferfish(id, x, y);
    /// Hardmode water predator.
    AnglerFish = 209, "Angler Fish", |id, x, y| Npc::angler_fish(id, x, y);
    /// Ocean jellyfish.
    PinkJellyfish = 210, "Pink Jellyfish", |id, x, y| Npc::pink_jellyfish(id, x, y);
    /// Glowing Mushroom jellyfish.
    FungoFish = 211, "Fungo Fish", |id, x, y| Npc::fungo_fish(id, x, y);
    /// Crimson jellyfish.
    BloodJelly = 212, "Blood Jelly", |id, x, y| Npc::blood_jelly(id, x, y);
    /// Hardmode ocean predator.
    Orca = 213, "Orca", |id, x, y| Npc::orca(id, x, y);
    /// Underworld sickle thrower.
    Demon = 214, "Demon", |id, x, y| Npc::demon(id, x, y);
    /// Demon variant carrying a voodoo doll.
    VoodooDemon = 215, "Voodoo Demon", |id, x, y| Npc::voodoo_demon(id, x, y);
    /// Hardmode Underworld fighter.
    RedDevil = 216, "Red Devil", |id, x, y| Npc::red_devil(id, x, y);
    /// Underworld bat.
    Hellbat = 217, "Hellbat", |id, x, y| Npc::hellbat(id, x, y);
    /// Hardmode Underworld bat.
    LavaBat = 219, "Lava Bat", |id, x, y| Npc::lava_bat(id, x, y);
    /// Snow biome bat.
    IceBat = 220, "Ice Bat", |id, x, y| Npc::ice_bat(id, x, y);
    /// Jungle bat.
    JungleBat = 221, "Jungle Bat", |id, x, y| Npc::jungle_bat(id, x, y);
    /// Glowing Mushroom bat.
    SporeBat = 222, "Spore Bat", |id, x, y| Npc::spore_bat(id, x, y);
    /// Cavern undead miner.
    UndeadMiner = 223, "Undead Miner", |id, x, y| Npc::undead_miner(id, x, y);
    /// Night fighter under a full moon.
    Werewolf = 224, "Werewolf", |id, x, y| Npc::werewolf(id, x, y);
    /// Hardmode armored walker.
    PossessedArmor = 225, "Possessed Armor", |id, x, y| Npc::possessed_armor(id, x, y);
    /// Cavern armored skeleton.
    ArmoredSkeleton = 226, "Armored Skeleton", |id, x, y| Npc::armored_skeleton(id, x, y);
    /// Hardmode night flyer.
    WanderingEye = 227, "Wandering Eye", |id, x, y| Npc::wandering_eye(id, x, y);
    /// Blood Moon flying squid.
    BloodSquid = 228, "Blood Squid", |id, x, y| Npc::blood_squid(id, x, y);
    /// Crimson water predator.
    BloodFeeder = 229, "Blood Feeder", |id, x, y| Npc::blood_feeder(id, x, y);
    /// Solar Eclipse nail gunner.
    Nailhead = 230, "Nailhead", |id, x, y| Npc::nailhead(id, x, y);
    /// Solar Eclipse knife fighter.
    Psycho = 231, "Psycho", |id, x, y| Npc::psycho(id, x, y);
    /// Solar Eclipse hovering scythe ghost.
    Reaper = 232, "Reaper", |id, x, y| Npc::reaper(id, x, y);
    /// Solar Eclipse chainsaw maniac.
    Butcher = 233, "Butcher", |id, x, y| Npc::butcher(id, x, y);
    /// Solar Eclipse spiked sphere.
    DeadlySphere = 234, "Deadly Sphere", |id, x, y| Npc::deadly_sphere(id, x, y);
    /// Solar Eclipse mad doctor that lobs flasks.
    DrManFly = 235, "Dr. Man Fly", |id, x, y| Npc::dr_man_fly(id, x, y);
    /// Solar Eclipse possessed girl.
    Possessed = 236, "The Possessed", |id, x, y| Npc::possessed(id, x, y);
    /// Solar Eclipse fighter that fires eye lasers.
    Eyezor = 237, "Eyezor", |id, x, y| Npc::eyezor(id, x, y);
    /// Solar Eclipse fast hunchback fighter.
    Fritz = 238, "Fritz", |id, x, y| Npc::fritz(id, x, y);
    /// Solar Eclipse aquatic fighter.
    CreatureFromTheDeep = 239, "Creature from the Deep", |id, x, y| Npc::creature_from_the_deep(id, x, y);
    /// Post-Plantera Dungeon armored skeleton.
    BlueArmoredBones = 240, "Blue Armored Bones", |id, x, y| Npc::blue_armored_bones(id, x, y);
    /// Post-Plantera Dungeon armored skeleton with a mace.
    MaceBlueArmoredBones = 241, "Mace Blue Armored Bones", |id, x, y| Npc::mace_blue_armored_bones(id, x, y);
    /// Post-Plantera Dungeon armored skeleton with a sword.
    SwordBlueArmoredBones = 242, "Sword Blue Armored Bones", |id, x, y| Npc::sword_blue_armored_bones(id, x, y);
    /// Post-Plantera Dungeon armored skeleton without leg armor.
    NoPantsBlueArmoredBones = 243, "No Pants Blue Armored Bones", |id, x, y| Npc::no_pants_blue_armored_bones(id, x, y);
    /// Dungeon spirit that flies through blocks.
    DungeonSpirit = 244, "Dungeon Spirit", |id, x, y| Npc::dungeon_spirit(id, x, y);
    /// Dungeon armored skeleton with an axe (Rusty).
    RustyArmoredBonesAxe = 245, "Axe Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_axe(id, x, y);
    /// Dungeon armored skeleton with a flail (Rusty).
    RustyArmoredBonesFlail = 246, "Flail Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_flail(id, x, y);
    /// Dungeon armored skeleton with a sword (Rusty).
    RustyArmoredBonesSword = 247, "Sword Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_sword(id, x, y);
    /// Dungeon armored skeleton without armor (Rusty).
    RustyArmoredBonesNoArmor = 248, "Sword No Armor Rusty Armored Bones", |id, x, y| Npc::rusty_armored_bones_no_armor(id, x, y);
    /// Dungeon armored skeleton (Hell).
    HellArmoredBones = 249, "Hell Armored Bones", |id, x, y| Npc::hell_armored_bones(id, x, y);
    /// Dungeon armored skeleton with a spike shield (Hell).
    HellArmoredBonesSpikeShield = 250, "Spike Shield Hell Armored Bones", |id, x, y| Npc::hell_armored_bones_spike_shield(id, x, y);
    /// Dungeon armored skeleton with a mace (Hell).
    HellArmoredBonesMace = 251, "Mace Hell Armored Bones", |id, x, y| Npc::hell_armored_bones_mace(id, x, y);
    /// Dungeon armored skeleton with a sword (Hell).
    HellArmoredBonesSword = 252, "Sword Hell Armored Bones", |id, x, y| Npc::hell_armored_bones_sword(id, x, y);
    /// Rain cloud that hovers over the player.
    AngryNimbus = 253, "Angry Nimbus", |id, x, y| Npc::angry_nimbus(id, x, y);
    /// Crimson floating caster that spews ichor.
    IchorSticker = 254, "Ichor Sticker", |id, x, y| Npc::ichor_sticker(id, x, y);
    /// Hovering blob that passes through blocks.
    FloatyGross = 255, "Floaty Gross", |id, x, y| Npc::floaty_gross(id, x, y);
    /// Anchored mushroom plant.
    FungiBulb = 256, "Fungi Bulb", |id, x, y| Npc::fungi_bulb(id, x, y);
    /// Corruption slime that splits on death.
    CorruptSlime = 257, "Corrupt Slime", |id, x, y| Npc::corrupt_slime(id, x, y);
    /// Child shed by a Corrupt Slime.
    Slimeling = 258, "Slimeling", |id, x, y| Npc::slimeling(id, x, y);
    /// Glowing Mushroom ladybug.
    MushiLadybug = 259, "Mushi Ladybug", |id, x, y| Npc::mushi_ladybug(id, x, y);
    /// Jungle slime that shoots spikes.
    SpikedJungleSlime = 218, "Spiked Jungle Slime", |id, x, y| Npc::spiked_jungle_slime(id, x, y);
    /// Dungeon skeleton fighter.
    AngryBones = 154, "Angry Bones", |id, x, y| Npc::angry_bones(id, x, y);
    /// Large Dungeon skeleton.
    BigAngryBones = 155, "Big Angry Bones", |id, x, y| Npc::big_angry_bones(id, x, y);
    /// Muscular Dungeon skeleton.
    BigMuscleBones = 156, "Big Muscle Angry Bones", |id, x, y| Npc::big_muscle_bones(id, x, y);
    /// Helmeted Dungeon skeleton.
    BigHelmetBones = 157, "Big Helmet Angry Bones", |id, x, y| Npc::big_helmet_bones(id, x, y);}
