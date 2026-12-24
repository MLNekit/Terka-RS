# Roadmap

Statuses: `[ ]` not started, `[~]` in progress, `[x]` done and verified.

## M0. Repository Foundation

- [x] git repository, workspace, unified lints
- [x] documentation: goal, architecture, roadmap, legal policy, development, ADR
- [x] CLI skeleton `terka-tools`
- [x] mini launcher (`terka-launcher`): Steam discovery, structural installation layout check (not ownership verification), local asset
  extraction, release build of the client and game launch from one window
- [x] English documentation, GitHub Actions CI/release workflows, issue templates and repository
  hygiene check (no game assets, binaries, saves or C# sources)
- Exit criterion: `cargo test --workspace` passes, documentation describes boundaries and the roadmap.

## M1. Asset Pipeline

- [x] installation and license verification (`TerrariaInstall`)
- [x] XNB container: header, LZX decompression, reader table
- [x] `Texture2D`: Color, Bgr565, Bgra5551, Bgra4444, DXT1/3/5, Alpha8 → RGBA8
- [x] `DynamicSpriteFont` (Terraria), `SoundEffect`, `Effect` readers
- [x] XACT: `TerrariaMusic.xgs`, `Sound Bank.xsb`, `Wave Bank.xwb` (music and sounds)
  — verified by `cargo test -p terka-audio` on an installation: 22 unit + integration
  tests, including reading all three banks
- [x] asset catalog with lazy loading and cache (`AssetCatalog`, `AssetCache`)
- [x] extraction to PNG/WAV as a tool (`assets texture|font|sound|effect`)
- Exit criterion: all XNBs of the installation decode without errors
  (`terka-tools assets check --all`), extracted textures open.
  XNB part complete: 16 005 of 16 005 files, 0 errors.

## M2. Save Compatibility

- [~] `.plr` (player): all format versions, reading and writing
  - [x] AES-128-CBC (public key `h3y_gUyZ` UTF-16LE), int32 version
  - [x] v≥135 metadata: magic `relogic`, file type 3, revision, favorite (u64 bit)
  - [x] character core v≥124: name, difficulty, playtime, appearance, stats, colors, 20 equipment slots, 10 dyes, 58 inventory slots
  - [x] misc equipment (5), banks 1–4 (40), Void Vault, buffs, spawn points
  - [x] Journey powers, super cart, loadouts, voice, crafting refunds, dialogs
  - [x] round-trip writing for v≥124 (`write`, byte-for-byte equality in test)
- [~] `.wld` (world): all versions, reading and writing
  - [x] v329: file header, section table, name/seed/sizes, tile decoding
  - [x] complete reading of the world-header section fields of v329
  - [x] byte-for-byte round-trip of an unmodified real 1.4.6.2 world
  - [x] tile recoding; the rewritten world opens in the original
  - [x] chests, signs, footer
  - [x] NPCs, pressure plates, town manager, bestiary, journey powers
  - [~] tile entities, tile/chest editing API and saving edits on exit (`--save-edits`), old versions
- [~] `.map` (exploration map): reading/writing in `terka-saves::map` and RGBA pixel rendering in `terka-client::minimap`; verified on synthetic data, no real 1.4.6.2 sample
- [ ] migration: old versions → current, with backups
- [x] round-trip and fuzz tests on real saves
  - [x] byte-for-byte round-trip of a real world
  - [x] deterministic mutations (32 rounds) decode/re-encode without panics; truncations are rejected during full decoding (`crates/terka-saves/tests/robustness.rs`)
  - [ ] cargo-fuzz with coverage
- Exit criterion: a world saved by the original opens and is re-saved without
  data loss; backward compatibility is confirmed by the original game.

## M3. World Core

- [~] chunk model, tiles, walls, liquids (64×64 chunks, shared `Tile` and deterministic liquid simulation ready)
- [~] lighting (colored, as in the original) (first BFS pass: sky, blocks/walls, torches, lava; incremental recalculation of columns after edits)
- [ ] time, weather, events, NPC spawning
- [~] world generation compatible by seed (first pass: terrain, layers, caves, spawn, desert edges, ores, ruins, trees, water, chests in ruins, `--generate` in the client; no parity with Terraria worldgen yet)
- Exit criterion: the generated world is compatible with an original save.

## M4. Entities and the Player

- [~] player/NPC/projectile physics, collisions (player: gravity, jump, walls/floor/ceiling, substeps, one-way platforms, slopes, step-up, death and respawn; server respawn at the spawn point; NPC walker; projectile with collision)
- [~] items, inventory, equipment (3 armor sets with set bonus, accessories with effects, defense, network Equip Sync and slot panel via E), crafting, buffs, damage (damage, i-frames, knockback, inventory, weapon cooldown, pickup, hotbar, harvesting and placing blocks and walls, doors (opening/closing by save frames), chests, crafting with recipes/stations and UI, boss summon items, buffs/debuffs (fire, poison, regeneration), healing potions with server-side validation)
- [~] AI of all NPCs (in stages) (walker, slime, flying eye, zombie chaser, cave bat, Harpy with ranged attack, Vulture with dive, Hornet with sting, Eye of Cthulhu, King Slime, Queen Bee, Skeletron, Eater of Worlds with segments, shared health pool and splitting, Brain of Cthulhu with creepers on a shared pool, Wall of Flesh, Duke Fishron, Queen Slime, The Destroyer (generalized worm), Plantera, Golem, Moon Lord, Empress of Light, Skeletron Prime (phase of rotating around the target, 4 NPC arms in orbit), The Twins (Retinazer with paired lasers and Spazmatism with a flame fan), Lunatic Cultist (teleport after a dash), Deerclops (ground boss with a stomp jump), Martian Saucer (strafing without dashes with bombs), Pumpking (spiral volleys), Pumpkin Moon (wave event with Scarecrow, Hellhound, Poltergeist and Pumpking, trigger item), Frost Moon (Zombie Elf, Gingerbread Man, Ice Queen, Everscream, trigger item), Pirate Invasion (Pirate Deckhand/Corsair, Flying Dutchman, trigger item), Martian Madness (Martian Drone, Martian Saucer, trigger item); `NpcType` type registry, segments and minions are addressed by `net_id`, natural enemy spawning through the registry with ground checks and biome/time tables (forest, desert, snow, jungle, dungeon), Wraith (hovering through blocks), Giant Worm (segments with a shared pool), Face Monster (shared fighter AI), Antlion (stationary shooter), Wall Creeper/Blood Crawler (wall climbing), Devourer (Corruption worm), Eater of Souls (Corruption flyer), World Feeder (long Hardmode worm), Corruptor (flying shooter), Mother Slime/Baby Slime (splitting on death), Piranha (swimming in water), Crimera (Crimson flyer), Lost Girl/Nymph (NPC transformation), Giant/Ice Tortoise (dash out of its shell), Mimic (chest disguise), Jellyfish (aquatic dash), Fire Imp (teleport and volley), Shark (fast swimmer), Giant Bat/Flying Fox, Lava Slime, Medusa (petrification), Wyvern (sky worm), Bunny (passive critter), Goblin Sorcerer (invasion caster), Clown (Blood Moon, throws exploding bombs), Necromancer (ricocheting Shadow Beam), Hoplite (Javelin throw), Granite Elemental (hovering with bounces), Cursed Skull (through blocks), Ice Elemental (hovers and fires Frost Blast), Pigron (phasing through blocks), Paladin (hammer throw), Bone Lee (fast fighter), Giant Shelly (rolling with increased defense), Diabolist (Inferno Bolt), Angry Bones (4 Dungeon skeleton variants), Desert Spirit (homing curse), Lamia (Light/Dark fighter), Ghoul (4 biome variants with debuffs), Meteor Head (through blocks, On Fire!), Mummy (4 variants with debuffs), Ice Golem (Frost Beam, Chilled/Frozen), Crawdad (claw attack), Sand Poacher (ground/wall, Acid Venom), Sand Elemental (3 Ancient Storm), Ragged Caster (Lost Soul volleys), Skeleton Commando (rocket), Skeleton Sniper (sniper bullet), Tactical Skeleton (fan of 4 bullets), Antlion Charger (2 variants, accelerating into a dash), Salamander (Poison Spit), Giant Cursed Skull (Shadowflames), Basilisk (dash), Dune Splicer (worm with a shared pool), Antlion Swarmer (2 flying variants), Tomb Crawler (worm), Derpling (jungle jumper), Herpling (Crimson jumper), Moth (jungle flyer), Bee/Small Bee (tiny flyers), Black Recluse (crawling spider), Jungle Creeper (jungle spider), Moss Hornet (hornet with a sting), Angry Trapper (plant with a ranged vine), Arapaima (aquatic fish), Goldfish (critter and evil variants), Rune Wizard (rare caster), Tim (rare pre-HM caster), Pufferfish (aquatic critter), Angler Fish (aquatic predator, Bleeding), Pink Jellyfish (ocean drifter), Fungo Fish (mushroom biome jellyfish), Blood Jelly (Crimson jellyfish), Orca (aquatic predator), Demon (Demon Sickle volley), Red Devil (trident barrage), Hellbat (Underworld bat), Spiked Jungle Slime (spikes), Lava Bat (Hardmode Underworld bat), Ice Bat (snow bat, Chilled/Frozen), Jungle Bat (jungle bat), Spore Bat (mushroom biome bat), Undead Miner (Cavern fighter), Werewolf (night fighter), Possessed Armor (Hardmode walker), Armored Skeleton (Broken Armor), Wandering Eye (second form), Blood Squid (Blood Shot), Blood Feeder (Crimson aquatic predator), Nailhead (nails on damage), Psycho (fast fighter with stealth), Reaper (hovers through blocks), Butcher (speed increases with damage), Deadly Sphere (dash with phases), Dr. Man Fly (flask throw), The Possessed (wall climbing), Eyezor (laser with increasing rate), Fritz (fast jumper), Creature from the Deep (swimming), Blue Armored Bones (Broken Armor), Mace Blue Armored Bones, Sword Blue Armored Bones, No Pants Blue Armored Bones, Dungeon Spirit (through blocks), Axe Rusty Armored Bones (Bleeding/Slow), Flail Rusty Armored Bones, Sword Rusty Armored Bones, Sword No Armor Rusty Armored Bones, Hell Armored Bones (On Fire!), Spike Shield Hell Armored Bones, Mace Hell Armored Bones, Sword Hell Armored Bones (family complete), Angry Nimbus (rain from above), Ichor Sticker (Golden Shower), Floaty Gross (through blocks + Weak), Fungi Bulb (plant), Corrupt Slime (splitting), Mushi Ladybug (mushroom fighter), Anomura Fungus, Giant Fungi Bulb (spores), Clinger (Cursed Flame), Goblin Warlock (summon + Chaos Ball), Spore Zombie, Lihzahrd (transformation into Crawler), Sand Shark (in sand), Dreadnautilus (phases + Blood Squid), Blood Eel (worm), Hemogoblin Shark (volleys), Zombie Merman (speed increase), Granite Golem (shield), Gastropod (pink laser), Wandering Eye Fish, Squid (jellyfish style), Sea Snail (crawler), Flying Snake, Antlion Larva, Angry Dandelion, Beetles, Yeti, Nutcracker, Krampus, Elf Archer, Present Mimic, Santa-NK1, Flocko, Mourning Wood, Headless Horseman, Elf Copter, Pirate Captain, Parrot, Crimslime, Toxic Sludge, Umbrella Slime, Goblin Archer, Snowman Gangsta, Mister Stabby, Snow Balla, Martian Officer (Bubble Shield), Gigazapper (electric spear), Martian Walker (fast laser), Scutlix + Scutlix Gunner (mount and rider), Tesla Turret (deployment and bolt), Gray Grunt, Martian Engineer (builds turrets with a limit), Martian Probe (escape triggers the invasion), Ray Gunner, Brain Scrambler (bolt with Confused), Goblin Thief, Goblin Scout, Goblin Warrior, Pirate Crossbower, Pirate Deadeye, Pirate's Curse (captain's ghost), Spiked Ice Slime (spikes), Wolf, Snow Flinx (weak to knockback), Ice Mimic, Pixie (debuffs), Chaos Elemental (teleport), Unicorn, Rainbow Slime, Ghost (through blocks), Raven (Vulture AI), Hoppin' Jack, Maggot Zombie, Guide, Merchant (shop), Nurse (move-in conditions), Demolitionist, Arms Dealer, Dryad, Wizard, Mechanic (wiring shop), Steampunker, Party Girl, Tavernkeep, Witch Doctor, Clothier, Painter, Stylist, Dye Trader, Princess, Golfer, Cyborg, Zoologist, Santa Claus, Tax Collector, Traveling Merchant, Skeleton Merchant, Bird (flies away from the player), Squirrel, Mouse, Frog, The Groom, Doctor Bones, The Bride, Raincoat Zombie, Sea Turtle, Dolphin, Crab, Seahorse, Enchanted Sword (Cursed), Blazing Wheel, Crimson Axe, Cursed Hammer, Hell Butterfly, Truffle Worm, Magma Snail, Lavafly, Nebula Floater (laser), Alien Queen (goop), Crawltipede (tail ×10), Star Cell (splitting), Stargazer (beam), Selenian, Drakanian, Corite, Predictor (Piercer), Vortexian, Storm Diver (Vortex Laser), Twinkle Popper, Twinkle, Alien Hornet, Alien Larva, Brain Suckler (Obstructed), Evolution Beast (Nebula Sphere), Rock Golem (stone), Flow Invader, Gnome, Milkyway Weaver (worm), Solar/Nebula/Vortex/Stardust Pillar (stationary, 20000 HP), Firefly, Lightning Bug, Glowing Snail, Jungle Turtle, Biome Mimics (Corrupt, Crimson, Hallowed, Jungle), Sroller (Tortoise AI), Drakomire, Drakomire Rider, Snatcher, Jungle Slime, Dragonfly, Sand Slime, Angry Tumbler, Flesh Reaver, Eternia Crystal (stationary), Dark Mage (T1/T3), Ogre (T2/T3), Betsy, Owl, Penguin, Duck, Turtle, Golden Slime, Torch God (dummy), Slimer (Bat AI), Pinky, Servant of Cthulhu, Golem Fist (L/R), Skeletron Hand; remaining AI not yet)
- Exit criterion: core mechanics match the original in scenario tests.

## M5. Client

- [~] window, input, configuration (winit 0.30, WASD/arrows, zoom)
- [~] wgpu renderer, batching, lighting, shaders (textured tile/wall pass, sky color by time of day, entity sprites: NPCs, player, items in the world; batching and lighting later)
- [~] audio and music (XNB sounds, mixer, cpal, XWB/ADPCM, XSB cues/variations, loop, XGS categories/variables/RPC/DSP with runtime evaluation; applying DSP effects not yet)
- [~] UI: menus, inventory, map (hotbar, text HUD, item icons, minimap and fullscreen map with zoom/pan; no menus)
- Exit criterion: playable client at 60+ FPS.

## M6. Multiplayer

- [~] Terraria protocol (messages, serialization) (framing, 7-bit strings, handshake, World Info, Tile Section, rate limiter ready)
- [~] dedicated server (authoritative `GameState::tick`, NPC spawning, loot drops and multi-client publication; full server loop not yet)
- [~] client-server synchronization, prediction (PlayerSync, reconnect sessions, multi-client session loop; client `--connect`/`--host` (built-in server) accepts the world (World Info/Tile Sections/frame bitset) and NPC/item/HP; server-side simulation of player inputs, prediction with replay, interpolation of other players, time-of-day synchronization, shot synchronization (broadcast, periodic snapshots and removal), pickup, tile edits, chest contents and inventory in both directions on connect, removal of dead NPCs by unique network ids; bitset from the loader is passed to the host)
- [ ] Steam P2P (optional)
- Exit criterion: co-op play without desynchronization, fuzz resistance.

## M7. Content Completeness

- [ ] all items, NPCs, projectiles, buffs, tiles
- [~] all events, bosses, biomes (goblin invasion with waves, HUD status, trigger item and reward, Blood Moon with a night trigger, increased spawning and its own enemies (Blood Zombie, Drippler, Clown with exploding bombs), Solar Eclipse with a day trigger and enemies (Mothron, Vampire, Frankenstein, Swamp Thing); other events not yet)
- [ ] achievements, difficulties, seed features
- Exit criterion: completing the game from world creation to the finale.

## M8. Polish and Performance

- [ ] profiling, multithreading, SIMD
- [ ] parity of feel: animations, sound, timings
- Exit criterion: performance not lower than the original.

## M9. tModLoader Compatibility

- [ ] reading `.tmod` (zip: Info, assets, assemblies)
- [ ] content mods — natively
- [ ] code mods — bridge to .NET (optional, behind a feature flag)
- [ ] hook API compatible with popular mods
- Exit criterion: key mods load and are playable; limitations are documented.

## Nearest Focus

Visual parity of the world against static references of the original (the original
is launched only to capture the reference, not for every iteration). Night
sky calibration is done: world-only mean 4.195 with the player area explicitly excluded;
daytime baseline 13.338. Next: tree styles and the cloud/star layer,
then gradual addition of entities (player, NPC) with explicit masks.

Separately, for M1 the XACT banks remain (`TerrariaMusic.xgs`, `Sound Bank.xsb`,
`Wave Bank.xwb`).
