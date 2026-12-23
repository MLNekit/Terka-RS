# Спецификации

Поведенческие спецификации систем оригинала, по которым пишется реализация
(процесс: `docs/CLEANROOM.md`).

- `trees.md` — стили и кадры деревьев.
- `backgrounds.md` — фоновые слои: стили, порядок, параллакс, позиционирование
  (заполняется по мере измерений).
- `npc_sprites.md` — NPC: внутренний id → Terraria NPC id, размеры текстур,
  сетки кадров; семантика кадров в работе.
- `player_sprites.md` — части спрайта игрока
  (`Player_<variant>_<textureID>`), атлас 9×4, кадры, порядок слоёв и смещения.
- `projectiles.md` — снаряды: наши типы → Terraria projectile id, текстуры,
  сетки кадров, поворот по скорости и поля для сетевой синхронизации.
- `map.md` — карта: модель данных, раскрытие, цвета, мини-карта и связь
  с `.map`-форматом.
- `npc_worm_wraith.md` — Giant Worm (сегменты, общий пул) и Wraith (парение
  сквозь блоки): характеристики, условия спавна, ограничения.
- `npc_face_monster.md` — Face Monster: Fighter AI, статы, спавн в Crimson,
  текстура и предварительный хитбокс.
- `npc_antlion.md` — Antlion: стационарный стрелок пустыни, Sand Ball,
  текстуры головы и тела, спавн.
- `npc_spiders.md` — Wall Creeper и Blood Crawler: лазание по фоновым стенам,
  статы, текстуры земного и стенного вариантов.
- `npc_man_eater.md` — Man Eater: Plant AI, статы, спавн и дропы; открытые
  вопросы по стеблю и скорости блокируют реализацию.
- `npc_devourer.md` — Devourer: сегментный червь Corruption с общим пулом,
  текстуры головы/тела/хвоста.
- `npc_eater_of_souls.md` — Eater of Souls: летающий враг Corruption,
  варианты, Crimera, статы и кадры.
- `npc_world_feeder.md` — World Feeder: длинный сегментный червь Hardmode,
  общий пул, текстуры головы/тела/хвоста.
- `npc_corruptor.md` — Corruptor: летающий стрелок Corruption, Vile Spit
  (NPC 112), статы и текстура.
- `npc_mother_slime.md` — Mother Slime и Baby Slime: Slime AI, спавн детей
  при смерти, текстуры.
- `npc_piranha.md` — Piranha: плавание в воде, «flop» на земле, статы и
  текстура.
- `npc_bone_serpent.md` — Bone Serpent: сегментный червь Underworld с общим
  пулом, текстуры головы/тела/хвоста.
- `npc_crimera.md` — Crimera: Crimson-аналог Eater of Souls, варианты,
  отличие Expert-ускорения.
- `npc_nymph.md` — Lost Girl → Nymph: превращение по урону, близости или
  движению, статы и текстуры обеих форм.
- `npc_tortoise.md` — Giant/Ice Tortoise: цикл «панцирь → рывок», кулдауны,
  статы и текстуры.
- `npc_mimic.md` — Mimic: маскировка под сундук, прыгающий AI, варианты,
  дропы и кадры.
- `npc_jellyfish.md` — Jellyfish: варианты, водный рывок, электризация (Expert+),
  текстуры.
- `npc_fire_imp.md` — Fire Imp и Burning Sphere: телепорт, залп из трёх сфер,
  текстуры.
- `npc_shark.md` — Shark: быстрый водный хищник, спавн в Ocean, дропы,
  текстура.
- `npc_giant_bat.md` — Giant Bat и Giant Flying Fox: Bat AI, статы, текстуры.
- `npc_lava_slime.md` — Lava Slime: Slime AI в Underworld, лава при смерти
  (только Expert+), текстура.
- `npc_medusa.md` — Medusa и окаменение (Stoned): условия взгляда, тайминги,
  блокировка ввода, текстура.
- `npc_wyvern.md` — Wyvern: небесный сегментный червь Hardmode с общим пулом,
  текстуры сегментов.
- `npc_bunny.md` — Bunny: мирный криттер, пассивный AI, варианты, спавн и
  текстура.
- `npc_goblin_sorcerer.md` — Goblin Sorcerer: Caster AI, Chaos Ball (NPC 30),
  участие во вторжении гоблинов.
- `npc_clown.md` — Clown: Blood Moon fighter, Happy Bomb со взрывом 128×128,
  статы и текстура.
- `npc_dark_caster.md` — Dark Caster: Caster AI в Подземелье, Water Sphere
  (NPC 33, 360 px/s, сквозь блоки), статы и текстуры.
- `npc_necromancer.md` — Necromancer: Caster AI, 5 Shadow Beam с рикошетом,
  дебафф Slow, статы и текстуры.
- `npc_hoplite.md` — Hoplite: fighter с броском Javelin, тайминг 100/50 тиков,
  статы и текстуры.
- `npc_granite_elemental.md` — Granite Elemental: парящий AI, отскоки,
  анимация 0–11, щит Expert/Master (не реализован).
- `npc_cursed_skull.md` — Cursed Skull: полёт сквозь блоки, фазы орбиты и
  рывка, дебафф Cursed (эффект не подключён).
- `npc_ice_elemental.md` — Ice Elemental: парящий AI, Frost Blast (Projectile
  128, Frostburn), статы и текстуры.
- `npc_pigron.md` — Pigron: три варианта, Demon Eye AI с фазированием сквозь
  блоки, статы и текстуры.
- `npc_paladin.md` — Paladin: fighter с броском молота (Projectile 300,
  сквозь блоки), статы и текстуры.
- `npc_bone_lee.md` — Bone Lee: быстрый fighter Подземелья, статы и текстура.
- `npc_giant_shelly.md` — Giant Shelly: Tortoise AI, качение с удвоенной
  защитой/уроном, два варианта и текстуры.
- `npc_diabolist.md` — Diabolist: Caster AI, 3 Inferno Bolt, телепорт при
  ударе, два варианта и текстуры.
- `npc_angry_bones.md` — Angry Bones: четыре варианта Dungeon-скелетов,
  общий fighter AI, статы и текстуры.
- `npc_desert_spirit.md` — Desert Spirit: Caster AI, 5 самонаводящихся проклятий
  со взрывом, статы и текстуры.
- `npc_lamia.md` — Lamia: Light/Dark fighter без открывания дверей, статы,
  скорости и текстуры.
- `npc_ghoul.md` — Ghoul: четыре биомных варианта с дебаффами, статы,
  текстуры.
- `npc_meteor_head.md` — Meteor Head: летун сквозь блоки, On Fire!, статы
  и текстура.
- `npc_mummy.md` — Mummy: четыре варианта с контактными дебаффами, статы
  и текстуры.
- `npc_ice_golem.md` — Ice Golem: fighter с Frost Beam, Chilled/Frozen,
  статы и текстуры.
- `npc_crawdad.md` — Crawdad: два варианта, 20-тиковая клешнёвая атака с
  усиленным уроном.
- `npc_sand_poacher.md` — Sand Poacher: земля/стена, Acid Venom, две текстуры.
- `npc_sand_elemental.md` — Sand Elemental: уникальный AI, 3 Ancient Storm,
  статы и текстуры.
- `npc_ragged_caster.md` — Ragged Caster: 3×3 Lost Soul с наведением,
  Blackout, два варианта.
- `npc_skeleton_commando.md` — Skeleton Commando: ракета с площадным взрывом
  128×128, статы и текстуры.
- `npc_skeleton_sniper.md` — Skeleton Sniper: снайперская пуля 88 px/тик с
  субшагами, статы и текстуры.
- `npc_tactical_skeleton.md` — Tactical Skeleton: веер из 4 Deadeye Bullet,
  статы и текстуры.
- `npc_antlion_charger.md` — Antlion Charger: два варианта, fighter без дверей
  с разгоном в рывок.
- `npc_salamander.md` — Salamander: один тип на 9 палитровых вариантов,
  Poison Spit (Projectile 572, невидимый), Poisoned.
- `npc_giant_cursed_skull.md` — Giant Cursed Skull: Cursed Skull AI +
  Shadowflames (Cursed), статы и текстура.
- `npc_basilisk.md` — Basilisk: Hardmode Desert beast с рывком, статы и
  текстура.
- `npc_dune_splicer.md` — Dune Splicer: червь из головы/тела/хвоста, общий пул
  HP, статы и текстуры.
- `npc_antlion_swarmer.md` — Antlion Swarmer: два летающих варианта, статы и
  текстуры.
- `npc_tomb_crawler.md` — Tomb Crawler: червь из головы/тела/хвоста, общий пул
  HP, статы и текстуры.
- `npc_derpling.md` — Derpling: прыгун джунглей с управлением в воздухе,
  статы и текстура.
- `hardmode_gating.md` — флаг Hardmode в GameState и фильтрация
  спавн-таблиц по списку Hardmode-врагов.
- `npc_herpling.md` — Herpling: Crimson-прыгун на общем Herpling AI.
- `npc_moth.md` — Moth: летун Underground Jungle, статы и текстура.
- `npc_bee.md` — Bee / Small Bee: крошечные летуны джунглей, статы и текстуры.
- `npc_black_recluse.md` — Black Recluse: паук-лазун, Acid Venom, две
  текстуры (земля/стена).
- `npc_jungle_creeper.md` — Jungle Creeper: паук Underground Jungle,
  Acid Venom, две текстуры.
- `npc_moss_hornet.md` — Moss Hornet: Hardmode-оса с жалом (Stinger), статы
  и текстура.
- `npc_angry_trapper.md` — Angry Trapper: Plant AI с дальней лозой,
  стебель Chain14, статы и текстура.
- `npc_arapaima.md` — Arapaima: водный Hardmode-враг джунглей, статы и
  текстура.
- `npc_goldfish.md` — Goldfish: криттер и злые варианты (Corrupt/Vicious),
  статы и текстуры.
- `npc_rune_wizard.md` — Rune Wizard: редкий кастер Cavern, 6 Rune Blast.
- `npc_tim.md` — Tim: редкий pre-Hardmode кастер Cavern, 3 Chaos Ball.
- `npc_pufferfish.md` — Pufferfish: водный криттер океана, надувание (не реализовано).
- `npc_angler_fish.md` — Angler Fish: водный хищник Hardmode, Bleeding.
- `npc_pink_jellyfish.md` — Pink Jellyfish: океанский дрейфующий враг, статы и текстура.
- `npc_fungo_fish.md` — Fungo Fish: медуза Glowing Mushroom, не электризуется.
- `npc_blood_jelly.md` — Blood Jelly: медуза Crimson, статы и текстура.
- `npc_orca.md` — Orca: водный хищник океана Hardmode, статы и текстура.
- `npc_demon.md` — Demon: Bat AI + залп 4 Demon Sickle (Darkness), статы и текстуры.
- `npc_red_devil.md` — Red Devil: Bat AI + очередь 5 Unholy Trident, статы и текстуры.
- `npc_hellbat.md` — Hellbat: летучая мышь Ада, статы и текстура.
- `npc_spiked_jungle_slime.md` — Spiked Jungle Slime: слизень с шипами
  (Poisoned), Slime AI.
- `npc_lava_bat.md` — Lava Bat: летучая мышь Ада Hardmode, статы и текстура.
- `npc_ice_bat.md` — Ice Bat: снежная мышь с Chilled/Frozen.
- `npc_jungle_bat.md` — Jungle Bat: мышь джунглей, статы и текстура.
- `npc_spore_bat.md` — Spore Bat: мышь грибного биома, статы и текстура.
- `npc_undead_miner.md` — Undead Miner: Cavern-fighter со светящимся шлемом,
  статы и текстура.
- `npc_werewolf.md` — Werewolf: ночной fighter с Bleeding, статы и текстура.
- `npc_possessed_armor.md` — Possessed Armor: Hardmode armored walker, статы
  и текстура.
- `npc_armored_skeleton.md` — Armored Skeleton: Cavern-fighter с Broken Armor.
- `npc_wandering_eye.md` — Wandering Eye: Demon Eye AI, вторая форма при <50% HP.
- `npc_blood_squid.md` — Blood Squid: Flying AI + Blood Shot, призывается Dreadnautilus.
- `npc_blood_feeder.md` — Blood Feeder: водный хищник Crimson, статы и текстура.
- `npc_nailhead.md` — Nailhead: стреляет гвоздями при уроне, статы и текстура.
- `npc_psycho.md` — Psycho: быстрый fighter Solar Eclipse со стелсом (не реализован).
- `npc_reaper.md` — Reaper: парящий сквозь блоки дух с косой, статы и текстура.
- `npc_butcher.md` — Butcher: fighter с растущей скоростью, бензопила.
- `npc_deadly_sphere.md` — Deadly Sphere: фаза сближения сквозь блоки и рывок
  с коллизией.
- `npc_dr_man_fly.md` — Dr. Man Fly: медленный fighter Solar Eclipse, бросок
  флакона с облаком газа.
- `npc_the_possessed.md` — The Possessed: fighter с лазанием по фоновым стенам.
- `npc_eyezor.md` — Eyezor: fighter Solar Eclipse со стрельбой Eye Laser.
- `npc_fritz.md` — Fritz: очень быстрый fighter Solar Eclipse с прыжком
  в игрока.
- `npc_creature_from_the_deep.md` — Creature from the Deep: fighter, который
  быстро плавает в воде.
- `npc_blue_armored_bones.md` — Blue Armored Bones: Dungeon-fighter с Broken
  Armor (семейство Armored Bones).
- `npc_mace_blue_armored_bones.md` — Mace Blue Armored Bones: вариант
  семейства с булавой.
- `npc_sword_blue_armored_bones.md` — Sword Blue Armored Bones: самый
  сильный по урону вариант Blue.
- `npc_no_pants_blue_armored_bones.md` — No Pants Blue Armored Bones: самый
  живучий вариант Blue.
- `npc_dungeon_spirit.md` — Dungeon Spirit: летун сквозь блоки с инерцией.
- `npc_rusty_armored_bones_axe.md` — Axe Rusty Armored Bones: вариант
  семейства с Bleeding/Slow.
- `npc_rusty_armored_bones_flail.md` — Flail Rusty Armored Bones: вариант
  с цепом, высокие defense/KB resist.
- `npc_rusty_armored_bones_sword.md` — Sword Rusty Armored Bones: вариант
  с мечом.
- `npc_rusty_armored_bones_no_armor.md` — Sword No Armor Rusty Armored Bones:
  самый хрупкий, но самый бьющий вариант Rusty.
- `npc_hell_armored_bones.md` — Hell Armored Bones: вариант с On Fire!.
- `npc_hell_armored_bones_spike_shield.md` — Spike Shield Hell Armored Bones:
  самый бронированный Hell-вариант.
- `npc_hell_armored_bones_mace.md` — Mace Hell Armored Bones: максимум defense
  в семействе при слабом ударе.
- `npc_hell_armored_bones_sword.md` — Sword Hell Armored Bones: самый бьющий
  Hell-вариант; закрывает семейство Armored Bones.
- `npc_angry_nimbus.md` — Angry Nimbus: туча, зависающая над игроком и
  стреляющая дождём.
- `npc_ichor_sticker.md` — Ichor Sticker: парящий кастер Crimson с Golden
  Shower (Ichor).
- `npc_floaty_gross.md` — Floaty Gross: парящий сквозь блоки комок с Weak.
- `npc_fungi_bulb.md` — Fungi Bulb: грибное растение на Plant AI (без спор).
- `npc_corrupt_slime.md` — Corrupt Slime и Slimeling: Slime AI с разделением
  при смерти.
- `npc_mushi_ladybug.md` — Mushi Ladybug: грибной fighter с коротким полётом.
- `npc_anomura_fungus.md` — Anomura Fungus: грибной fighter-краб; первый NPC
  через реестр.
- `npc_giant_fungi_bulb.md` — Giant Fungi Bulb: стреляющее растение и Fungi
  Spore.
- `npc_clinger.md` — Clinger: растение Corruption с Cursed Flame.
- `npc_goblin_warlock.md` — Goblin Warlock и Shadowflame Apparition.
- `npc_spore_zombie.md` — Spore Zombie: два грибных зомби.
- `npc_lihzahrd.md` — Lihzahrd и Crawler Form: превращение при потере HP.
- `npc_sand_shark.md` — Sand Shark: плавание в песке и рывки.
- `npc_dreadnautilus.md` — Dreadnautilus: Blood Moon fishing boss.
- `npc_blood_eel.md` — Blood Eel: сегментный червь Blood Moon.
- `npc_hemogoblin_shark.md` — Hemogoblin Shark: залпы Blood Shot.
- `npc_zombie_merman.md` — Zombie Merman: зомби-рыбак Blood Moon с ростом
  скорости.
- `npc_granite_golem.md` — Granite Golem: fighter со щитом.
- `npc_gastropod.md` — Gastropod: парящая улитка с Pink Laser.
- `npc_wandering_eye_fish.md` — Wandering Eye Fish: быстрый летающий враг
  Blood Moon.
- `npc_squid.md` — Squid: дрейфующая медуза-стиль враг океана.
- `npc_sea_snail.md` — Sea Snail: медленный ползун океана.
- `fishing.md` — рыбалка: цикл поплавка, Fishing Power, улов и Blood Moon
  fishing (система; реализация не начата).
- `npc_flying_snake.md` — Flying Snake: храмовый летун на Bat AI.
- `npc_antlion_larva.md` — Antlion Larva: мелкий быстрый пустынный fighter.
- `npc_angry_dandelion.md` — Angry Dandelion: стационарный цветок с семенами.
- `npc_beetles.md` — Cochineal/Cyan/Lac Beetle: три жука с общим Fighter AI.
- `npc_yeti.md` — Yeti: Frost Moon ape-fighter.
- `npc_nutcracker.md` — Nutcracker и Spinning Nutcracker: превращение
  при HP < 55%.
- `npc_krampus.md` — Krampus: рослый fighter Frost Moon.
- `npc_elf_archer.md` — Elf Archer: стрелок Frost Moon (общий Skeleton
  Archer AI).
- `npc_present_mimic.md` — Present Mimic: мимик-подарок Frost Moon.
- `npc_santa_nk1.md` — Santa-NK1: мини-босс Frost Moon с четырьмя оружиями.
- `npc_flocko.md` — Flocko: снежинка-миньон Ice Queen.
- `npc_mourning_wood.md` — Mourning Wood: мини-босс Pumpkin Moon с двумя
  видами пламени.
- `npc_headless_horseman.md` — Headless Horseman: наездник Pumpkin Moon
  с тыквой.
- `npc_elf_copter.md` — Elf Copter: летающий стрелок Frost Moon.
- `npc_pirate_captain.md` — Pirate Captain: стрелок пиратского вторжения.
- `npc_parrot.md` — Parrot: летающий попугай вторжения.
- `npc_crimslime.md` — Crimslime: Crimson-слизень с Darkness.
- `npc_toxic_sludge.md` — Toxic Sludge: слизень Corruption с Poisoned.
- `npc_umbrella_slime.md` — Umbrella Slime: слизень дождя с зонтом.
- `npc_goblin_archer.md` — Goblin Archer: лучник гоблинского вторжения.
- `npc_snowman_gangsta.md` — Snowman Gangsta: снеговик Frost Legion с ружьём.
- `npc_mister_stabby.md` — Mister Stabby: снеговик Frost Legion с ножом.
- `npc_snow_balla.md` — Snow Balla: снеговик Frost Legion, бросающий снежки.
- `npc_martian_officer.md` — Martian Officer: щит Bubble Shield.
- `npc_gigazapper.md` — Gigazapper: электрическое копьё Martian Madness.
- `npc_martian_walker.md` — Martian Walker: тяжёлая шагающая машина с лазером.
- `npc_scutlix.md` — Scutlix и Scutlix Gunner: пара «скакун + наездник».
- `npc_tesla_turret.md` — Tesla Turret: неподвижная марсианская туррель.
- `npc_gray_grunt.md` — Gray Grunt: марсианский melee-fighter.
- `npc_martian_engineer.md` — Martian Engineer: строит Tesla Turret.
- `npc_martian_probe.md` — Martian Probe: щуп, запускающий вторжение.
- `npc_ray_gunner.md` — Ray Gunner: пехотинец с лазерной винтовкой.
- `npc_brain_scrambler.md` — Brain Scrambler: болт с Confused.
- `npc_angler.md` — Angler: городской NPC рыболовных квестов.
- `npc_goblin_thief.md` — Goblin Thief: быстрый гоблин с кинжалом.
- `npc_goblin_scout.md` — Goblin Scout: поверхностный гоблин с Tattered Cloth.
- `npc_goblin_warrior.md` — Goblin Warrior: бронированный пехотинец вторжения.
- `npc_pirate_crossbower.md` — Pirate Crossbower: арбалетчица вторжения.
- `npc_pirate_deadeye.md` — Pirate Deadeye: мушкетёр вторжения.
- `npc_pirates_curse.md` — Pirate's Curse: призрак убитого капитана.
- `npc_spiked_ice_slime.md` — Spiked Ice Slime: снежный слизень с шипами.
- `npc_wolf.md` — Wolf: ночной хищник Snow biome.
- `npc_snow_flinx.md` — Snow Flinx: лёгкий обитатель ледяных пещер.
- `npc_ice_mimic.md` — Ice Mimic: сундук-обманка Snow biome.
- `npc_pixie.md` — Pixie: парящая фея Hallow.
- `npc_chaos_elemental.md` — Chaos Elemental: телепортирующийся боец Hallow.
- `npc_unicorn.md` — Unicorn: быстрый таран Hallow.
- `npc_rainbow_slime.md` — Rainbow Slime: радужный слизень под дождём.
- `npc_ghost.md` — Ghost: парящий призрак Graveyard.
- `npc_raven.md` — Raven: ворон, садящийся и пикирующий.
- `npc_hoppin_jack.md` — Hoppin' Jack: тыквенный «слизень» Halloween.
- `npc_maggot_zombie.md` — Maggot Zombie: кладбищенский зомби.
- `npc_guide.md` — Guide: стартовый городской NPC.
- `npc_merchant.md` — Merchant: первый торговец.
- `npc_nurse.md` — Nurse: городской лекарь.
- `npc_demolitionist.md` — Demolitionist: торговец взрывчаткой.
- `npc_arms_dealer.md` — Arms Dealer: торговец оружием.
- `npc_dryad.md` — Dryad: лесная жрица.
- `npc_wizard.md` — Wizard: торговец магией (Hardmode).
- `npc_mechanic.md` — Mechanic: торговка проводкой.
- `npc_steampunker.md` — Steampunker: паровой торговец Hardmode.
- `npc_party_girl.md` — Party Girl: праздничный торговец.
- `npc_tavernkeep.md` — Tavernkeep: бармен DD2.
- `npc_witch_doctor.md` — Witch Doctor: шаман джунглей.
- `npc_clothier.md` — Clothier: торговец одеждой.
- `npc_painter.md` — Painter: торговец красками.
- `npc_stylist.md` — Stylist: парикмахер.
- `npc_dye_trader.md` — Dye Trader: торговец красителями.
- `npc_princess.md` — Princess: королевская торговка поздней игры.
- `npc_golfer.md` — Golfer: торговец гольф-товарами.
- `npc_cyborg.md` — Cyborg: торговец ракетами.
- `npc_zoologist.md` — Zoologist: торговка животными и werefox.
- `npc_santa_claus.md` — Santa Claus: рождественский торговец.
- `npc_tax_collector.md` — Tax Collector: сборщик налогов.
- `npc_traveling_merchant.md` — Traveling Merchant: гость без дома.
- `npc_skeleton_merchant.md` — Skeleton Merchant: торговец пещер.
- `npc_bird.md` — Bird: летающий криттер.
- `npc_squirrel.md` — Squirrel: наземный криттер.
- `npc_mouse.md` — Mouse: мелкий криттер пещер.
- `npc_frog.md` — Frog: прыгающий криттер джунглей.
- `npc_the_groom.md` — The Groom: щеголеватый зомби Blood Moon.
- `npc_doctor_bones.md` — Doctor Bones: редкий зомби джунглей.
- `npc_the_bride.md` — The Bride: невеста-зомби Blood Moon.
- `npc_raincoat_zombie.md` — Raincoat Zombie: зомби в дождевике.
- `npc_sea_turtle.md` — Sea Turtle: морская черепаха.
- `npc_dolphin.md` — Dolphin: дельфин.
- `npc_crab.md` — Crab: океанский враг.
- `npc_seahorse.md` — Seahorse: морской конёк.
- `npc_enchanted_sword.md` — Enchanted Sword: летающий меч Hallow.
- `npc_blazing_wheel.md` — Blazing Wheel: огненное колесо Dungeon.
- `npc_crimson_axe.md` — Crimson Axe: летающий топор Crimson.
- `npc_cursed_hammer.md` — Cursed Hammer: летающий молот Corruption.
- `npc_hell_butterfly.md` — Hell Butterfly: адская бабочка.
- `npc_truffle_worm.md` — Truffle Worm: приманка Duke Fishron.
- `npc_magma_snail.md` — Magma Snail: улитка Ада.
- `npc_lavafly.md` — Lavafly: светлячок Ада.
- `npc_nebula_floater.md` — Nebula Floater: мозг Nebula Pillar.
- `npc_alien_queen.md` — Alien Queen: летающая оса Vortex.
- `npc_crawltipede.md` — Crawltipede: червь Solar с уязвимым хвостом.
- `npc_star_cell.md` — Star Cell: делящаяся клетка Stardust.
- `npc_stargazer.md` — Stargazer: лучник Stardust.
- `npc_selenian.md` — Selenian: вращающийся воин Solar.
- `npc_drakanian.md` — Drakanian: копейщик Solar.
- `npc_corite.md` — Corite: таран-метеорит Solar.
- `npc_predictor.md` — Predictor: стрелок Nebula.
- `npc_vortexian.md` — Vortexian: солдат Vortex с посмертной молнией.
- `npc_storm_diver.md` — Storm Diver: дробовик Vortex.
- `npc_twinkle_popper.md` — Twinkle Popper и Twinkle: паук Stardust.
- `npc_alien_hornet.md` — Alien Hornet: летающая стадия вортекс-инсектоида.
- `npc_alien_larva.md` — Alien Larva: личинка Alien Queen.
- `npc_brain_suckler.md` — Brain Suckler: паразит с Obstructed.
- `npc_evolution_beast.md` — Evolution Beast: таран Nebula со сферой.
- `npc_rock_golem.md` — Rock Golem: каменный голем, бросающий камни.
- `npc_flow_invader.md` — Flow Invader: медуза Stardust с миньонами.
- `npc_gnome.md` — Gnome: мелкий враг поверхности.
- `npc_milkyway_weaver.md` — Milkyway Weaver: червь Stardust.
- `npc_solar_pillar.md` — Solar Pillar: столп Solar.
- `npc_nebula_pillar.md` — Nebula Pillar: столп Nebula.
- `npc_vortex_pillar.md` — Vortex Pillar: столп Vortex.
- `npc_stardust_pillar.md` — Stardust Pillar: столп Stardust.
- `npc_firefly.md` — Firefly: светлячок.
- `npc_lightning_bug.md` — Lightning Bug: светлячок Hallow.
- `npc_glowing_snail.md` — Glowing Snail: улитка грибного биома.
- `npc_jungle_turtle.md` — Jungle Turtle: черепаха джунглей.
- `npc_biome_mimics.md` — Biome Mimics: Corrupt, Crimson, Hallowed, Jungle.
- `npc_solar_riders.md` — Solar Riders: Sroller, Drakomire, Drakomire Rider.
- `npc_snatcher.md` — Snatcher: растение поверхности джунглей.
- `npc_jungle_slime.md` — Jungle Slime: джунглевый вариант слизня.
- `npc_dragonfly.md` — Dragonfly: дневная стрекоза.
- `npc_sand_slime.md` — Sand Slime: слизень подземной пустыни.
- `npc_angry_tumbler.md` — Angry Tumbler: перекати-поле песчаной бури.
- `npc_flesh_reaver.md` — Flesh Reaver: акула Crimson-пустыни.
- `npc_old_ones_army.md` — Old One's Army: Eternia Crystal, Dark Mage, Ogre, Betsy.
- `npc_owl.md` — Owl: ночная сова.
- `npc_penguin.md` — Penguin: пингвин снегов.
- `npc_duck.md` — Duck: утка водоёмов.
- `npc_turtle.md` — Turtle: лесная черепаха.
- `npc_golden_slime.md` — Golden Slime: редкий золотой слизень.
- `npc_torch_god.md` — Torch God: событие и dummy-NPC.
- `npc_slimer.md` — Slimer: крылатый слизень Corruption.
- `npc_pinky.md` — Pinky: маленький быстрый слизень.
- `npc_boss_parts.md` — части боссов: Servant of Cthulhu, Golem Fist, Skeletron Hand, Phantasmal-снаряды.
- `player_save.md` — .plr: формат сохранения игрока.
