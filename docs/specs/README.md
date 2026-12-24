# Specifications

Behavior specs of the original's systems, which the implementation is written
against (process: `docs/CLEANROOM.md`).

- `trees.md` — tree styles and frames.
- `backgrounds.md` — background layers: styles, order, parallax, positioning
  (filled in as measurements come in).
- `npc_sprites.md` — NPCs: internal id → Terraria NPC id, texture sizes,
  frame grids; frame semantics work in progress.
- `player_sprites.md` — player sprite parts
  (`Player_<variant>_<textureID>`), 9×4 atlas, frames, layer order, and offsets.
- `projectiles.md` — projectiles: our types → Terraria projectile id, textures,
  frame grids, rotation by velocity, and fields for network sync.
- `map.md` — map: data model, reveal, colors, minimap, and relation
  to the `.map` format.
- `npc_worm_wraith.md` — Giant Worm (segments, shared pool) and Wraith (hovering
  through blocks): characteristics, spawn conditions, limitations.
- `npc_face_monster.md` — Face Monster: Fighter AI, stats, Crimson spawn,
  texture, and preliminary hitbox.
- `npc_antlion.md` — Antlion: stationary desert shooter, Sand Ball,
  head and body textures, spawn.
- `npc_spiders.md` — Wall Creeper and Blood Crawler: climbing on background walls,
  stats, ground and wall variant textures.
- `npc_man_eater.md` — Man Eater: Plant AI, stats, spawn, and drops; open
  questions on the stem and speed block implementation.
- `npc_devourer.md` — Devourer: segmented Corruption worm with a shared pool,
  head/body/tail textures.
- `npc_eater_of_souls.md` — Eater of Souls: flying Corruption enemy,
  variants, Crimera, stats and frames.
- `npc_world_feeder.md` — World Feeder: long Hardmode segmented worm,
  shared pool, head/body/tail textures.
- `npc_corruptor.md` — Corruptor: flying Corruption shooter, Vile Spit
  (NPC 112), stats and texture.
- `npc_mother_slime.md` — Mother Slime and Baby Slime: Slime AI, child spawn
  on death, textures.
- `npc_piranha.md` — Piranha: swimming in water, "flop" on land, stats and
  texture.
- `npc_bone_serpent.md` — Bone Serpent: segmented Underworld worm with a shared
  pool, head/body/tail textures.
- `npc_crimera.md` — Crimera: Crimson analogue of Eater of Souls, variants,
  Expert acceleration difference.
- `npc_nymph.md` — Lost Girl → Nymph: transformation on damage, proximity, or
  movement, stats and textures of both forms.
- `npc_tortoise.md` — Giant/Ice Tortoise: "shell → dash" cycle, cooldowns,
  stats and textures.
- `npc_mimic.md` — Mimic: disguises as a chest, hopping AI, variants,
  drops and frames.
- `npc_jellyfish.md` — Jellyfish: variants, water dash, electrification (Expert+),
  textures.
- `npc_fire_imp.md` — Fire Imp and Burning Sphere: teleport, volley of three spheres,
  textures.
- `npc_shark.md` — Shark: fast aquatic predator, Ocean spawn, drops,
  texture.
- `npc_giant_bat.md` — Giant Bat and Giant Flying Fox: Bat AI, stats, textures.
- `npc_lava_slime.md` — Lava Slime: Slime AI in the Underworld, lava on death
  (Expert+ only), texture.
- `npc_medusa.md` — Medusa and petrification (Stoned): gaze conditions, timings,
  input lockout, texture.
- `npc_wyvern.md` — Wyvern: sky Hardmode segmented worm with a shared pool,
  segment textures.
- `npc_bunny.md` — Bunny: peaceful critter, passive AI, variants, spawn, and
  texture.
- `npc_goblin_sorcerer.md` — Goblin Sorcerer: Caster AI, Chaos Ball (NPC 30),
  participation in the goblin invasion.
- `npc_clown.md` — Clown: Blood Moon fighter, Happy Bomb with a 128×128 explosion,
  stats and texture.
- `npc_dark_caster.md` — Dark Caster: Caster AI in the Dungeon, Water Sphere
  (NPC 33, 360 px/s, through blocks), stats and textures.
- `npc_necromancer.md` — Necromancer: Caster AI, 5 bouncing Shadow Beams,
  Slow debuff, stats and textures.
- `npc_hoplite.md` — Hoplite: fighter that throws a Javelin, 100/50 tick timing,
  stats and textures.
- `npc_granite_elemental.md` — Granite Elemental: hovering AI, bounces,
  animation 0–11, Expert/Master shield (not implemented).
- `npc_cursed_skull.md` — Cursed Skull: flight through blocks, orbit and
  dash phases, Cursed debuff (effect not wired up).
- `npc_ice_elemental.md` — Ice Elemental: hovering AI, Frost Blast (Projectile
  128, Frostburn), stats and textures.
- `npc_pigron.md` — Pigron: three variants, Demon Eye AI with phasing through
  blocks, stats and textures.
- `npc_paladin.md` — Paladin: fighter that throws a hammer (Projectile 300,
  through blocks), stats and textures.
- `npc_bone_lee.md` — Bone Lee: fast Dungeon fighter, stats and texture.
- `npc_giant_shelly.md` — Giant Shelly: Tortoise AI, rolling with doubled
  defense/damage, two variants and textures.
- `npc_diabolist.md` — Diabolist: Caster AI, 3 Inferno Bolts, teleport on
  hit, two variants and textures.
- `npc_angry_bones.md` — Angry Bones: four Dungeon skeleton variants,
  shared fighter AI, stats and textures.
- `npc_desert_spirit.md` — Desert Spirit: Caster AI, 5 homing
  curses with explosions, stats and textures.
- `npc_lamia.md` — Lamia: Light/Dark fighter that does not open doors, stats,
  speeds and textures.
- `npc_ghoul.md` — Ghoul: four biome variants with debuffs, stats,
  textures.
- `npc_meteor_head.md` — Meteor Head: flyer through blocks, On Fire!, stats
  and texture.
- `npc_mummy.md` — Mummy: four variants with contact debuffs, stats
  and textures.
- `npc_ice_golem.md` — Ice Golem: fighter with Frost Beam, Chilled/Frozen,
  stats and textures.
- `npc_crawdad.md` — Crawdad: two variants, 20-tick claw attack with
  increased damage.
- `npc_sand_poacher.md` — Sand Poacher: ground/wall, Acid Venom, two textures.
- `npc_sand_elemental.md` — Sand Elemental: unique AI, 3 Ancient Storm,
  stats and textures.
- `npc_ragged_caster.md` — Ragged Caster: 3×3 homing Lost Soul,
  Blackout, two variants.
- `npc_skeleton_commando.md` — Skeleton Commando: rocket with a 128×128
  area explosion, stats and textures.
- `npc_skeleton_sniper.md` — Skeleton Sniper: sniper bullet at 88 px/tick with
  substeps, stats and textures.
- `npc_tactical_skeleton.md` — Tactical Skeleton: fan of 4 Deadeye Bullets,
  stats and textures.
- `npc_antlion_charger.md` — Antlion Charger: two variants, fighter without doors
  that accelerates into a dash.
- `npc_salamander.md` — Salamander: one type for 9 palette variants,
  Poison Spit (Projectile 572, invisible), Poisoned.
- `npc_giant_cursed_skull.md` — Giant Cursed Skull: Cursed Skull AI +
  Shadowflames (Cursed), stats and texture.
- `npc_basilisk.md` — Basilisk: Hardmode Desert beast with a dash, stats and
  texture.
- `npc_dune_splicer.md` — Dune Splicer: worm of head/body/tail, shared
  HP pool, stats and textures.
- `npc_antlion_swarmer.md` — Antlion Swarmer: two flying variants, stats and
  textures.
- `npc_tomb_crawler.md` — Tomb Crawler: worm of head/body/tail, shared pool
  HP, stats and textures.
- `npc_derpling.md` — Derpling: jungle hopper with air control,
  stats and texture.
- `hardmode_gating.md` — the Hardmode flag in GameState and filtering of
  spawn tables by the Hardmode enemy list.
- `npc_herpling.md` — Herpling: Crimson hopper on the shared Herpling AI.
- `npc_moth.md` — Moth: Underground Jungle flyer, stats and texture.
- `npc_bee.md` — Bee / Small Bee: tiny jungle flyers, stats and textures.
- `npc_black_recluse.md` — Black Recluse: climbing spider, Acid Venom, two
  textures (ground/wall).
- `npc_jungle_creeper.md` — Jungle Creeper: Underground Jungle spider,
  Acid Venom, two textures.
- `npc_moss_hornet.md` — Moss Hornet: Hardmode wasp with a stinger (Stinger), stats
  and texture.
- `npc_angry_trapper.md` — Angry Trapper: Plant AI with a long-range vine,
  Chain14 stem, stats and texture.
- `npc_arapaima.md` — Arapaima: Hardmode aquatic jungle enemy, stats and
  texture.
- `npc_goldfish.md` — Goldfish: critter and evil variants (Corrupt/Vicious),
  stats and textures.
- `npc_rune_wizard.md` — Rune Wizard: rare Cavern caster, 6 Rune Blast.
- `npc_tim.md` — Tim: rare pre-Hardmode Cavern caster, 3 Chaos Ball.
- `npc_pufferfish.md` — Pufferfish: aquatic ocean critter, inflation (not implemented).
- `npc_angler_fish.md` — Angler Fish: Hardmode aquatic predator, Bleeding.
- `npc_pink_jellyfish.md` — Pink Jellyfish: drifting ocean enemy, stats and texture.
- `npc_fungo_fish.md` — Fungo Fish: Glowing Mushroom jellyfish, does not electrify.
- `npc_blood_jelly.md` — Blood Jelly: Crimson jellyfish, stats and texture.
- `npc_orca.md` — Orca: Hardmode ocean aquatic predator, stats and texture.
- `npc_demon.md` — Demon: Bat AI + volley of 4 Demon Sickles (Darkness), stats and textures.
- `npc_red_devil.md` — Red Devil: Bat AI + burst of 5 Unholy Tridents, stats and textures.
- `npc_hellbat.md` — Hellbat: Underworld bat, stats and texture.
- `npc_spiked_jungle_slime.md` — Spiked Jungle Slime: spiked slime
  (Poisoned), Slime AI.
- `npc_lava_bat.md` — Lava Bat: Hardmode Underworld bat, stats and texture.
- `npc_ice_bat.md` — Ice Bat: snow bat with Chilled/Frozen.
- `npc_jungle_bat.md` — Jungle Bat: jungle bat, stats and texture.
- `npc_spore_bat.md` — Spore Bat: mushroom biome bat, stats and texture.
- `npc_undead_miner.md` — Undead Miner: Cavern fighter with a glowing helmet,
  stats and texture.
- `npc_werewolf.md` — Werewolf: night fighter with Bleeding, stats and texture.
- `npc_possessed_armor.md` — Possessed Armor: Hardmode armored walker, stats
  and texture.
- `npc_armored_skeleton.md` — Armored Skeleton: Cavern fighter with Broken Armor.
- `npc_wandering_eye.md` — Wandering Eye: Demon Eye AI, second form at <50% HP.
- `npc_blood_squid.md` — Blood Squid: Flying AI + Blood Shot, summoned by Dreadnautilus.
- `npc_blood_feeder.md` — Blood Feeder: Crimson aquatic predator, stats and texture.
- `npc_nailhead.md` — Nailhead: fires nails when damaged, stats and texture.
- `npc_psycho.md` — Psycho: fast Solar Eclipse fighter with stealth (not implemented).
- `npc_reaper.md` — Reaper: spirit with a scythe hovering through blocks, stats and texture.
- `npc_butcher.md` — Butcher: fighter with increasing speed, chainsaw.
- `npc_deadly_sphere.md` — Deadly Sphere: approach phase through blocks and a dash
  with collision.
- `npc_dr_man_fly.md` — Dr. Man Fly: slow Solar Eclipse fighter, throws a
  jar with a gas cloud.
- `npc_the_possessed.md` — The Possessed: fighter that climbs background walls.
- `npc_eyezor.md` — Eyezor: Solar Eclipse fighter firing Eye Laser.
- `npc_fritz.md` — Fritz: very fast Solar Eclipse fighter with a jump
  into the player.
- `npc_creature_from_the_deep.md` — Creature from the Deep: fighter that
  swims fast in water.
- `npc_blue_armored_bones.md` — Blue Armored Bones: Dungeon fighter with Broken
  Armor (Armored Bones family).
- `npc_mace_blue_armored_bones.md` — Mace Blue Armored Bones: family variant
  with a mace.
- `npc_sword_blue_armored_bones.md` — Sword Blue Armored Bones: the Blue variant
  with the highest damage.
- `npc_no_pants_blue_armored_bones.md` — No Pants Blue Armored Bones: the Blue variant
  with the most health.
- `npc_dungeon_spirit.md` — Dungeon Spirit: flyer through blocks with inertia.
- `npc_rusty_armored_bones_axe.md` — Axe Rusty Armored Bones: family variant
  with Bleeding/Slow.
- `npc_rusty_armored_bones_flail.md` — Flail Rusty Armored Bones: variant
  with a flail, high defense/KB resist.
- `npc_rusty_armored_bones_sword.md` — Sword Rusty Armored Bones: variant
  with a sword.
- `npc_rusty_armored_bones_no_armor.md` — Sword No Armor Rusty Armored Bones:
  the frailest but hardest-hitting Rusty variant.
- `npc_hell_armored_bones.md` — Hell Armored Bones: variant with On Fire!.
- `npc_hell_armored_bones_spike_shield.md` — Spike Shield Hell Armored Bones:
  the most armored Hell variant.
- `npc_hell_armored_bones_mace.md` — Mace Hell Armored Bones: maximum defense
  in the family with a weak hit.
- `npc_hell_armored_bones_sword.md` — Sword Hell Armored Bones: hardest-hitting
  Hell variant; completes the Armored Bones family.
- `npc_angry_nimbus.md` — Angry Nimbus: cloud hovering over the player and
  firing rain.
- `npc_ichor_sticker.md` — Ichor Sticker: hovering Crimson caster with Golden
  Shower (Ichor).
- `npc_floaty_gross.md` — Floaty Gross: blob hovering through blocks with Weak.
- `npc_fungi_bulb.md` — Fungi Bulb: mushroom plant on Plant AI (no spores).
- `npc_corrupt_slime.md` — Corrupt Slime and Slimeling: Slime AI that splits
  on death.
- `npc_mushi_ladybug.md` — Mushi Ladybug: mushroom fighter with a short flight.
- `npc_anomura_fungus.md` — Anomura Fungus: mushroom crab fighter; the first NPC
  through the registry.
- `npc_giant_fungi_bulb.md` — Giant Fungi Bulb: shooting plant and Fungi
  Spore.
- `npc_clinger.md` — Clinger: Corruption plant with Cursed Flame.
- `npc_goblin_warlock.md` — Goblin Warlock and Shadowflame Apparition.
- `npc_spore_zombie.md` — Spore Zombie: two mushroom zombies.
- `npc_lihzahrd.md` — Lihzahrd and Crawler Form: transformation on losing HP.
- `npc_sand_shark.md` — Sand Shark: swimming in sand and dashes.
- `npc_dreadnautilus.md` — Dreadnautilus: Blood Moon fishing boss.
- `npc_blood_eel.md` — Blood Eel: Blood Moon segmented worm.
- `npc_hemogoblin_shark.md` — Hemogoblin Shark: volleys of Blood Shot.
- `npc_zombie_merman.md` — Zombie Merman: Blood Moon zombie angler with increasing
  speed.
- `npc_granite_golem.md` — Granite Golem: fighter with a shield.
- `npc_gastropod.md` — Gastropod: hovering snail with Pink Laser.
- `npc_wandering_eye_fish.md` — Wandering Eye Fish: fast Blood Moon flying
  enemy.
- `npc_squid.md` — Squid: drifting jellyfish-style ocean enemy.
- `npc_sea_snail.md` — Sea Snail: slow ocean crawler.
- `fishing.md` — fishing: bobber cycle, Fishing Power, catch, and Blood Moon
  fishing (system; implementation not started).
- `npc_flying_snake.md` — Flying Snake: Lihzahrd flyer on Bat AI.
- `npc_antlion_larva.md` — Antlion Larva: small fast desert fighter.
- `npc_angry_dandelion.md` — Angry Dandelion: stationary flower with seeds.
- `npc_beetles.md` — Cochineal/Cyan/Lac Beetle: three beetles with shared Fighter AI.
- `npc_yeti.md` — Yeti: Frost Moon ape-fighter.
- `npc_nutcracker.md` — Nutcracker and Spinning Nutcracker: transformation
  at HP < 55%.
- `npc_krampus.md` — Krampus: tall Frost Moon fighter.
- `npc_elf_archer.md` — Elf Archer: Frost Moon shooter (shared Skeleton
  Archer AI).
- `npc_present_mimic.md` — Present Mimic: gift mimic of the Frost Moon.
- `npc_santa_nk1.md` — Santa-NK1: Frost Moon mini-boss with four weapons.
- `npc_flocko.md` — Flocko: Ice Queen snowflake minion.
- `npc_mourning_wood.md` — Mourning Wood: Pumpkin Moon mini-boss with two
  kinds of flame.
- `npc_headless_horseman.md` — Headless Horseman: Pumpkin Moon rider
  with a pumpkin.
- `npc_elf_copter.md` — Elf Copter: Frost Moon flying shooter.
- `npc_pirate_captain.md` — Pirate Captain: pirate invasion shooter.
- `npc_parrot.md` — Parrot: invasion flying parrot.
- `npc_crimslime.md` — Crimslime: Crimson slime with Darkness.
- `npc_toxic_sludge.md` — Toxic Sludge: Corruption slime with Poisoned.
- `npc_umbrella_slime.md` — Umbrella Slime: rain slime with an umbrella.
- `npc_goblin_archer.md` — Goblin Archer: goblin invasion archer.
- `npc_snowman_gangsta.md` — Snowman Gangsta: Frost Legion snowman with a gun.
- `npc_mister_stabby.md` — Mister Stabby: Frost Legion snowman with a knife.
- `npc_snow_balla.md` — Snow Balla: Frost Legion snowman throwing snowballs.
- `npc_martian_officer.md` — Martian Officer: Bubble Shield.
- `npc_gigazapper.md` — Gigazapper: electric spear of Martian Madness.
- `npc_martian_walker.md` — Martian Walker: heavy walking machine with a laser.
- `npc_scutlix.md` — Scutlix and Scutlix Gunner: "mount + rider" pair.
- `npc_tesla_turret.md` — Tesla Turret: stationary Martian turret.
- `npc_gray_grunt.md` — Gray Grunt: Martian melee fighter.
- `npc_martian_engineer.md` — Martian Engineer: builds Tesla Turrets.
- `npc_martian_probe.md` — Martian Probe: scout that triggers the invasion.
- `npc_ray_gunner.md` — Ray Gunner: trooper with a laser rifle.
- `npc_brain_scrambler.md` — Brain Scrambler: bolt with Confused.
- `npc_angler.md` — Angler: town NPC for fishing quests.
- `npc_goblin_thief.md` — Goblin Thief: fast goblin with a dagger.
- `npc_goblin_scout.md` — Goblin Scout: surface goblin with Tattered Cloth.
- `npc_goblin_warrior.md` — Goblin Warrior: armored invasion trooper.
- `npc_pirate_crossbower.md` — Pirate Crossbower: invasion crossbowwoman.
- `npc_pirate_deadeye.md` — Pirate Deadeye: invasion musketeer.
- `npc_pirates_curse.md` — Pirate's Curse: ghost of the slain captain.
- `npc_spiked_ice_slime.md` — Spiked Ice Slime: spiked snow slime.
- `npc_wolf.md` — Wolf: Snow biome night predator.
- `npc_snow_flinx.md` — Snow Flinx: light ice cave dweller.
- `npc_ice_mimic.md` — Ice Mimic: Snow biome chest trickster.
- `npc_pixie.md` — Pixie: hovering Hallow fairy.
- `npc_chaos_elemental.md` — Chaos Elemental: teleporting Hallow fighter.
- `npc_unicorn.md` — Unicorn: fast Hallow rammer.
- `npc_rainbow_slime.md` — Rainbow Slime: rainbow slime in rain.
- `npc_ghost.md` — Ghost: hovering Graveyard ghost.
- `npc_raven.md` — Raven: raven that perches and dives.
- `npc_hoppin_jack.md` — Hoppin' Jack: Halloween pumpkin "slime".
- `npc_maggot_zombie.md` — Maggot Zombie: graveyard zombie.
- `npc_guide.md` — Guide: starting town NPC.
- `npc_merchant.md` — Merchant: first merchant.
- `npc_nurse.md` — Nurse: town healer.
- `npc_demolitionist.md` — Demolitionist: explosives merchant.
- `npc_arms_dealer.md` — Arms Dealer: weapons merchant.
- `npc_dryad.md` — Dryad: forest priestess.
- `npc_wizard.md` — Wizard: magic merchant (Hardmode).
- `npc_mechanic.md` — Mechanic: wiring merchant.
- `npc_steampunker.md` — Steampunker: Hardmode steampunk merchant.
- `npc_party_girl.md` — Party Girl: party merchant.
- `npc_tavernkeep.md` — Tavernkeep: DD2 bartender.
- `npc_witch_doctor.md` — Witch Doctor: jungle shaman.
- `npc_clothier.md` — Clothier: clothing merchant.
- `npc_painter.md` — Painter: paint merchant.
- `npc_stylist.md` — Stylist: hairdresser.
- `npc_dye_trader.md` — Dye Trader: dye materials merchant.
- `npc_princess.md` — Princess: late-game royal merchant.
- `npc_golfer.md` — Golfer: golf goods merchant.
- `npc_cyborg.md` — Cyborg: rocket merchant.
- `npc_zoologist.md` — Zoologist: animal and werefox merchant.
- `npc_santa_claus.md` — Santa Claus: Christmas merchant.
- `npc_tax_collector.md` — Tax Collector: tax collector.
- `npc_traveling_merchant.md` — Traveling Merchant: guest without a house.
- `npc_skeleton_merchant.md` — Skeleton Merchant: cave merchant.
- `npc_bird.md` — Bird: flying critter.
- `npc_squirrel.md` — Squirrel: ground critter.
- `npc_mouse.md` — Mouse: small cave critter.
- `npc_frog.md` — Frog: jumping jungle critter.
- `npc_the_groom.md` — The Groom: dapper Blood Moon zombie.
- `npc_doctor_bones.md` — Doctor Bones: rare jungle zombie.
- `npc_the_bride.md` — The Bride: Blood Moon zombie bride.
- `npc_raincoat_zombie.md` — Raincoat Zombie: zombie in a raincoat.
- `npc_sea_turtle.md` — Sea Turtle: sea turtle.
- `npc_dolphin.md` — Dolphin: dolphin.
- `npc_crab.md` — Crab: ocean enemy.
- `npc_seahorse.md` — Seahorse: seahorse.
- `npc_enchanted_sword.md` — Enchanted Sword: flying Hallow sword.
- `npc_blazing_wheel.md` — Blazing Wheel: Dungeon fire wheel.
- `npc_crimson_axe.md` — Crimson Axe: flying Crimson axe.
- `npc_cursed_hammer.md` — Cursed Hammer: flying Corruption hammer.
- `npc_hell_butterfly.md` — Hell Butterfly: Underworld butterfly.
- `npc_truffle_worm.md` — Truffle Worm: Duke Fishron bait.
- `npc_magma_snail.md` — Magma Snail: Underworld snail.
- `npc_lavafly.md` — Lavafly: Underworld firefly.
- `npc_nebula_floater.md` — Nebula Floater: brain of the Nebula Pillar.
- `npc_alien_queen.md` — Alien Queen: flying Vortex wasp.
- `npc_crawltipede.md` — Crawltipede: Solar worm with a vulnerable tail.
- `npc_star_cell.md` — Star Cell: dividing Stardust cell.
- `npc_stargazer.md` — Stargazer: Stardust archer.
- `npc_selenian.md` — Selenian: spinning Solar warrior.
- `npc_drakanian.md` — Drakanian: Solar spearman.
- `npc_corite.md` — Corite: Solar meteor rammer.
- `npc_predictor.md` — Predictor: Nebula shooter.
- `npc_vortexian.md` — Vortexian: Vortex soldier with death lightning.
- `npc_storm_diver.md` — Storm Diver: Vortex shotgunner.
- `npc_twinkle_popper.md` — Twinkle Popper and Twinkle: Stardust spider.
- `npc_alien_hornet.md` — Alien Hornet: flying stage of the Vortex insectoid.
- `npc_alien_larva.md` — Alien Larva: Alien Queen larva.
- `npc_brain_suckler.md` — Brain Suckler: parasite with Obstructed.
- `npc_evolution_beast.md` — Evolution Beast: Nebula rammer with a sphere.
- `npc_rock_golem.md` — Rock Golem: stone golem that throws rocks.
- `npc_flow_invader.md` — Flow Invader: Stardust jellyfish with minions.
- `npc_gnome.md` — Gnome: small surface enemy.
- `npc_milkyway_weaver.md` — Milkyway Weaver: Stardust worm.
- `npc_solar_pillar.md` — Solar Pillar: the Solar pillar.
- `npc_nebula_pillar.md` — Nebula Pillar: the Nebula pillar.
- `npc_vortex_pillar.md` — Vortex Pillar: the Vortex pillar.
- `npc_stardust_pillar.md` — Stardust Pillar: the Stardust pillar.
- `npc_firefly.md` — Firefly: firefly.
- `npc_lightning_bug.md` — Lightning Bug: Hallow firefly.
- `npc_glowing_snail.md` — Glowing Snail: mushroom biome snail.
- `npc_jungle_turtle.md` — Jungle Turtle: jungle turtle.
- `npc_biome_mimics.md` — Biome Mimics: Corrupt, Crimson, Hallowed, Jungle.
- `npc_solar_riders.md` — Solar Riders: Sroller, Drakomire, Drakomire Rider.
- `npc_snatcher.md` — Snatcher: surface jungle plant.
- `npc_jungle_slime.md` — Jungle Slime: jungle slime variant.
- `npc_dragonfly.md` — Dragonfly: daytime dragonfly.
- `npc_sand_slime.md` — Sand Slime: Underground Desert slime.
- `npc_angry_tumbler.md` — Angry Tumbler: sandstorm tumbleweed.
- `npc_flesh_reaver.md` — Flesh Reaver: Crimson Desert shark.
- `npc_old_ones_army.md` — Old One's Army: Eternia Crystal, Dark Mage, Ogre, Betsy.
- `npc_owl.md` — Owl: night owl.
- `npc_penguin.md` — Penguin: snow penguin.
- `npc_duck.md` — Duck: pond duck.
- `npc_turtle.md` — Turtle: forest turtle.
- `npc_golden_slime.md` — Golden Slime: rare golden slime.
- `npc_torch_god.md` — Torch God: event and dummy NPC.
- `npc_slimer.md` — Slimer: winged Corruption slime.
- `npc_pinky.md` — Pinky: small fast slime.
- `npc_boss_parts.md` — boss parts: Servant of Cthulhu, Golem Fist, Skeletron Hand, Phantasmal projectiles.
- `player_save.md` — .plr: player save format.
