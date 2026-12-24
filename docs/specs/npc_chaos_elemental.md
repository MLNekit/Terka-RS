# Chaos Elemental

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::ChaosElemental` (internal id 331), `Ai::ChaosElemental`.

## Stats (Terraria NPC 120, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Underground Hallow (Cavern), Hardmode | high |
| AI | Fighter AI + teleport | high |
| Max Life | 370 | high |
| Contact damage | 40 | high |
| Defense | 30 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 provisionally in the project) | low |
| Debuff | none | medium |
| Coins | 6S | high |

Drops: Apple Pie 0.67%, Rod of Discord 0.2% (Expert+ 0.25%),
Crystallize 0.5%. Immunities: Bleeding, Hemorrhage, Poisoned. No projectiles.

## AI

- Runs at the player (max 15 mph) and tries to teleport roughly once every 5 s.
- The timer runs only when the NPC is nearly standing still or slowing down; at speed
  above 5 mph it grows up to 3 s. A hit or contact sets the timer to 3 s.
- Teleport location: a solid block, 3×4 free space, no lava, within a 41×41 square
  around the player and more than 9 tiles away from them.
- Expert/Master: only stat and drop scaling.

## Spawn

- On Pearlstone/Pearlsand/Pink Ice in the Cavern layer, under the «player recently
  acted» conditions; spawn weight is not published.

## Texture

- `NPC_120`: sheet **38×720**, **15 frames 38×48** (1 column).

## Implementation in the project

- `Npc::chaos_elemental`: 18×40 (provisionally), 370 HP, damage 40, defense 30,
  KB resist 0.60.
- `Ai::ChaosElemental { jump_timer, teleport_timer }`: fighter; every 5 s,
  if standing or stuck, looks for a free spot 10–30 tiles from the player
  (20 attempts, 3×4 check via `rect_collision`) and jumps there.
- Sprite: `NPC_120` (38×48, 15 frames).
- Spawn: Hallow/block conditions are not modeled; Hardmode flag.

## Limitations and open questions

- Hitbox, spawn weight and exact teleport rules are not published.
- The search radius for a spot in the original is 41×41 tiles around the player — in the project it is
  10–30 tiles by distance.
