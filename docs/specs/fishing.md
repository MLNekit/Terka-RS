# Fishing

Status: research (public wiki). Implementation: **partial**.
`terraria-entities::fishing`: Fishing Power, catch counter, bite, bait,
line break, water body size, bobber state machine, catch categories, biome crates,
Blood Moon substitution, biome catch tables, Angler quests (41 fish,
daily pick, state, rewards).
Client: bobber session (cast, bite, catch into inventory), Angler quest panel
with turn-in and rewards, networked fishing `FISHING_SYNC` (server owns the bobber,
checks inventory and water, and awards the catch).
Missing: full weights within fish groups, critter bait, and networked Angler
quests.
Sources: terraria.wiki.gg (Fishing, Fishing catches, Bait, Crates).

## Cast cycle

- A fishing pole and at least one bait are required.
- Use/Attack throws the bobber; there is no bite if the bobber is not in liquid.
- Minimum liquid: 75 connected tiles (Ocean 1001, honey 50),
  optimal 300+ (Ocean 1001, honey 200). The width of the top row
  under the bobber and the depth beneath it are counted.
- In Shimmer fishing is cancelled with the Shimmering debuff.

## Catch counter and bite

- The catch counter grows every tick by an average of `2.5 + 23 · FP / 600`.
- When the counter > 660, a bite check runs with a chance of
  `(75 + FP) / 2` percent (100% at FP 123); the counter is reset.
- On a bite the bobber twitches 2–3 times; during this window
  Use/Attack must be pressed.
- Reel-in time: `FP + random(91..240)` ticks, decreasing each tick by
  `random(1..4)`; being late resets the bite.
- Bait is consumed on a successful reel-in with a chance of
  `1 / (1 + bait power / 6)` (Tackle Box: `1 / (2 + bait power / 6)`).
- Without High Test Fishing Line and equivalents: a 1/7 chance of line break.

## Fishing Power

`FP = pole power + bait power + item/potion bonuses`, then
multipliers and flat bonuses:

- Time: 4:30–6:00 ×1.3; 9:00–15:00 ×0.8; 18:00–19:30 ×1.3;
  21:18–2:42 ×0.8.
- Weather: Cloudy ×1.1, Rain ×1.2 (they stack).
- Moon: Full ×1.1, Gibbous ×1.05, Crescent ×0.95, New ×0.9, Blood Moon ×1.1.
- Water body size: penalty from −75% (75 tiles) to 0 (300+); wiki formula
  `(tiles / (n · atmo)) · FP`, n = 300 (water) / 200 (honey), atmo accounts for
  the height above the surface.
- Chum Bucket: +11 / +17 / +20 (1/2/3), not multiplied by time/weather/moon,
  but depends on water body size.
- Items: Angler Tackle Bag +10, Lavaproof Tackle Bag +10, Angler Earring
  +10, Angler/Captain armor +5 per piece, Fishing Potion +15, Fishing Bobber
  +10, Gummy Worm +3, Inner Tube/Mollusk Whistle +5 in liquid, Tipsy +5,
  sitting +5.
- Sonar and Crate Potion give no FP (Sonar shows the catch, Crate changes
  the crate chance 1/10 → 1/4).
- Luck secretly changes FP by ±10–40%.
- Maximum FP per wiki: 374.

## Gear

### Fishing poles

All poles have Use time 8 (Insanely fast). There are no bites without bait.

| Pole | Power | Source |
|---|---|---|
| Wood Fishing Pole | 5 | craft: 8 Wood |
| Reinforced Fishing Pole | 15 | craft: 8 Iron/Lead Bar |
| Fisher of Souls | 20 | craft: 8 Demonite Bar |
| Fleshcatcher | 22 | craft: 8 Crimtane Bar |
| Chum Caster | 25 | 1/8 from Wandering Eye Fish/Zombie Merman |
| Scarab Fishing Rod | 30 | 1/8 from Oasis/Mirage Crate |
| Fiberglass Fishing Pole | 30 | 1/15 Ivy Chest; 19% Jungle/Bramble Crate |
| Mechanic's Rod | 35 | sold by Mechanic for 20 Gold |
| Sitting Duck's Fishing Pole | 40 | Traveling Merchant for 35 Gold |
| Hotline Fishing Hook | 45 | 1% from Angler (Hardmode, 25 quests) |
| Golden Fishing Rod | 50 | Angler: 30 quests or 1/250 after 75 |

Hotline Fishing Hook is the only one that fishes in lava without Lavaproof Fishing Hook.
Chum Caster doubles the enemy chance during Blood Moon (1/6 → 1/3).

### Bait

46 kinds. Bait power adds to Fishing Power and reduces consumption.
Examples: Monarch Butterfly 5; Grasshopper/Scorpion/Snail/Stinkbug/Sulphur
Butterfly 10; Apprentice Bait 15; Ladybug/Water Strider 17; Firefly/Dragonfly
20; Maggot 22; Julia Butterfly 25; Worm/Sluggy 25; Journeyman Bait 30;
Purple Emperor/Lightning Bug/Enchanted Nightcrawler 35; Buggy 40;
Master Bait and golden critters 50; Truffle Worm 666 (Duke Fishron only,
always consumed).

- Consumption: `1/(1 + bp/6)`; with Tackle Box `1/(2 + bp/6)`.
- Exceptions: Truffle Worm always; Gold Worm 1/20 unaffected by Tackle Box.

### Accessories and bonuses

| Item | Effect |
|---|---|
| Angler Earring | +10 FP |
| Angler Tackle Bag | +10 FP + High Test Fishing Line + Earring + Tackle Box |
| Lavaproof Tackle Bag | same + Lavaproof Fishing Hook |
| Tackle Box | bait consumption `1/(2 + bp/6)` |
| High Test Fishing Line | line never breaks |
| Fishing Bobber | +10 FP |
| Angler/Captain armor | +5 FP per piece |
| Fishing Potion | +15 FP |
| Gummy Worm | +3 FP (permanent) |
| Inner Tube/Mollusk Whistle | +5 FP in liquid |
| Tipsy | +5 FP |
| Sitting (chair/throne/…) | +5 FP |
| Crate Potion | crate chance 1/10 → 1/4 |
| Sonar Potion | shows the catch before reeling in |

Three items (Earring, Angler Tackle Bag, Lavaproof Tackle Bag) stack:
+30 FP in total.

## Catch

- Catch quality slots (checked independently): Plentiful 100%,
  Common `1/floor(150/FP)`, Uncommon `1/floor(300/FP)`,
  Rare `1/floor(1050/FP)`, Very Rare `1/floor(2250/FP)`,
  Extremely Rare `1/floor(4500/FP)`.
- Junk is possible only with a size penalty and FP < 49:
  chance `((49 − FP) / 50)^2`.
- Crate: 1/10 (1/4 under Crate Potion); the type depends on FP and biome.
- Blood Moon: in water a 1/6 chance of an enemy instead of a fish (Chum Caster 1/3),
  then:
  - Pre-Hardmode: Zombie Merman 1/2, Wandering Eye Fish 1/2;
  - Hardmode: Dreadnautilus 1/10, the other four 9/40 each
    (Hemogoblin Shark, Blood Eel, Zombie Merman, Wandering Eye Fish).
- The enemy spawns at the bobber position.

### Fish by biome (quality slot)

| Biome | Catch |
|---|---|
| Forest/Pure | Bass (Plentiful), Trout (Plentiful), Salmon (Common, only ≥1000 tiles) |
| Underground/Cavern | Specular Fish (Plentiful + Uncommon), Armored Cavefish (Uncommon), Stinkfish (Rare), Rockfish (Very Rare), Golden Carp (Extremely Rare, Pre-HM), Green/Blue Jellyfish (Rare, HM) |
| Desert | Rock Lobster/Flounder (Plentiful), Oyster (Uncommon), Brasilian Skies (Extremely Rare; 1/1 in Hallowed Desert) |
| Snow | Atlantic Cod (Common), Frost Daggerfish (Common + Uncommon), Frost Minnow (Uncommon) |
| Jungle | Neon Tetra (Common), Double Cod/Variegated Lardfish (Uncommon), Barnacle Staff (Extremely Rare, HM) |
| Ocean | Trout (Plentiful), Tuna (Common), Red Snapper (Common), Shrimp (Uncommon), Swordfish (Rare), Reaver/Sawtooth Shark (Very Rare), Pink Jellyfish (Rare) |
| Corruption | Ebonkoi (Uncommon), Purple Clubberfish (Rare), Toxikarp (Extremely Rare, HM) |
| Crimson | Crimson Tigerfish (Common), Hemopiranha (Uncommon), Bladetongue (Extremely Rare, HM) |
| Hallow | Princess Fish (Uncommon), Prismite (Rare), Chaos Fish (Very Rare), Crystal Serpent/Lady of the Lake (Extremely Rare, HM) |
| Glowing Mushroom | Amanita Fungifin (Uncommon, quest) |
| Dungeon | Alchemy Table / Bewitching Table (Very Rare) |
| Honey | Honeyfin (Rare 100% / Uncommon 50%), Bumblebee Tuna (quest) |
| Lava | Obsidian/Hellstone Crate (Plentiful), Obsidifish (Rare), Flarefin Koi (Very Rare), Obsidian Swordfish and consulars (Extremely Rare) |

Quest fish are caught in the Uncommon slot, only in the required biome/layer, when
the Angler is alive and it is today's quest. Junk: Joja Cola 1/8, Old Shoe/Seaweed/
Tin Can equally.

## Angler and quests

- Angler (NPC 369) and Sleeping Angler (NPC 376) — a friendly town NPC,
  rescued in Ocean, moves into any valid house. 250 HP, defense 15,
  KB resist 50%; throws Frost Daggerfish (damage 10).
- One quest per day, a new one at 4:30; the fish is caught only while the quest is active
  and turned in by talking. It is not caught if the same fish is already in the inventory
  (except the trash slot).
- A quest is never given for the missing "evil" biome (Corruption or
  Crimson).
- Rewards of four categories: main, decoration, coins, bait.
  - Fixed main: 5th quest Fuzzy Carrot, 10th Angler Hat, 15th
    Angler Vest, 20th Angler Pants, 25th Bottomless Water Bucket, 30th
    Golden Fishing Rod (power 50), for Bumblebee Tuna — Bottomless Honey
    Bucket or Honey Absorbant Sponge.
  - Random: Golden Fishing Rod 1/250 after 76, Hotline Fishing Hook
    1/100 after 26 (Hardmode), Fin Wings 1/70 after 11, Bottomless Water
    Bucket/Super Absorbant Sponge 1/70 each after 11, Golden Bug Net 1/80,
    Fish Hook 1/60, Minecarp 1/60, Mermaid and Fish Costume sets 1/80 each;
    otherwise potions (Fishing/Sonar/Crate Potion, 2–5).
  - Accessories: High Test Fishing Line, Angler Earring, Tackle Box,
    Fisherman's Pocket Guide, Weather Radio, Sextant, Fishing Bobber.
  - Coins always: `floor(floor(floor((Quests + 50)/2) * R * 0.0015) * 1.5)`,
    R = 50–200; ×2 Hardmode, ×2 Expert, cap 10 Gold.
  - Bait: chance `51 / floor(100 * multiplier)`, 1–7 pieces; Master Bait 1/15,
    else Journeyman 1/5, else Apprentice.
- 41 quest fish in total; the catch-location table is `QuestFish`/`QuestPlace`
  in `terraria-entities::fishing`.

## State to track

Bobber position/velocity, liquid type and coordinates; water body size
(width of the top row + depth); biome and layer at the bobber position; time,
moon phase, weather, Blood Moon, Hardmode; FP components; catch counter
and reel-in window timer; bait stock/type; active potions; flags for
quest fish / Angler / Duke Fishron / Surly Slime; line break chance.

## What already exists in the project

- Weather/rain: `Weather::is_raining()`, `set_rain`, rain rendering.
- Biomes: `Biome` (Forest/Underground/Desert/Snow/Jungle) — approximate,
  without Ocean/Corruption/Crimson/Hallow/Mushroom/Dungeon.
- Blood Moon as an event; Blood Moon fishing enemies are already registered
  (Dreadnautilus, Blood Eel, Hemogoblin Shark, Zombie Merman,
  Wandering Eye Fish) and stand as stub entries in `BLOOD_MOON`.
- Items/weapons: `use_time`, `cooldown`.
- Fishing partially: `FishingGear`, `FishingContext`, `fishing_power`,
  `catch_counter_gain`, `bite_chance`, `reel_time`, `bait_loss_chance`,
  `line_break_chance`, `water_body_tiles` (flood fill), `Bobber`
  (Idle/Waiting/Biting/Caught/Lost, 2–3 shakes, reel-in window),
  `catch_kind`/`CatchQuality`/`CatchKind`, `crate_type`/`CrateType`/
  `CatchBiome`, `blood_moon_catch` and item tables (`pole_power`,
  `bait_power`, `catch_item`), the table of 41 Angler quest fish
  (`QUEST_FISH`, `QuestFish`, `QuestPlace`, `daily_quest`, `QuestState`,
  `fixed_reward`, `coin_reward`, `bait_reward`, `MainReward`/`main_reward`,
  `ACCESSORY_POOL`), `CatchEntry`/`CatchLayer`/`catch_table`/`pick_catch`
  with Pure, Snow, Jungle, Ocean, Corruption, Crimson, Hallow,
  Honey, and Dungeon tables in `terraria-entities::fishing`;
  `terraria-client::fishing::FishingSession` (cast at the cursor into water,
  bite, reeling the catch into inventory, bait consumption) in single player,
  Angler quest panel and networked fishing `FISHING_SYNC` (cast/reel/bite/
  caught/lost; the server owns the bobber, checks inventory and water, and awards
  the catch).
  Missing: full fish weights by biome and networked fishing.

## Not published

- Exact pole use time/cooldown and bobber physics.
- Full crate type and weight table.
- Catch counter RNG details.
- Networked fishing synchronization.
- Bobber animation parameters (texture `Projectile_360` measured: 30×30).
