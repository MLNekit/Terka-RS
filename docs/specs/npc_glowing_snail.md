# Glowing Snail

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GlowingSnail` (internal id 413), shared `Ai::Critter`.

## Stats (Terraria NPC 360, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, Glowing Mushroom biome | high |
| AI | Snail AI (crawls) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Caught with Bug Net; Glowing Snail Cage; bait power 15; sells for 50S;
Effective NPC count 0.5.

## Spawn

- Surface/underground Glowing Mushroom biome, "uncommon"; more often underground.
  Can appear during Blood Moon. Statue (20%) gives uncatchable ones.

## Texture

- `NPC_360`: sheet **42×144**, **6 frames 42×24** (1 column; inferred from dimensions).

## Implementation in the project

- `Npc::glowing_snail`: 20×14 (provisional), 5 HP, damage 0, defense 0,
  `Ai::Critter`.
- Sprite: `NPC_360` (42×24, 6 frames).

## Limitations and open questions

- Spawn, catching and bait are not implemented.
