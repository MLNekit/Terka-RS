# Dragonfly

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Dragonfly` (internal id 424), shared `Ai::Bird`.

## Characteristics (Terraria NPC 595–601, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, surface, day | high |
| AI | Dragonfly AI (short flight away from the player) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Seven color variants (NPC 595–601, Gold 601). Caught with Bug Net;
Dragonfly Jar; bait power 20 (Gold 50); sells for 10S (Gold 10G).

## Spawn

- During the day, wind < 20 mph, near cattail; the color depends on the neighboring tile
  (sand/grass). Gold 1/400. A statue spawns uncatchable ones.

## Texture

- `NPC_597` (green; all variants have the same geometry): **20×48**,
  **4 frames 20×12** (by strips).

## Implementation in the project

- `Npc::dragonfly`: 12×12 (provisional), 5 HP, damage 0, defense 0, `Ai::Bird`.
- Sprite: `NPC_597` (20×12, 4 frames).

## Limitations and open questions

- The other colors, spawn and catching are not implemented.
