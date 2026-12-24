# Wolf

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Wolf` (internal id 327), shared `Ai::Skeleton`.

## Stats (Terraria NPC 155, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Snow biome, night, Hardmode | high |
| AI | Unicorn AI (dashes and jumps) | high |
| Max Life | 300 | high |
| Contact damage | 65 | high |
| Defense | 30 | high |
| KB resist | 70% | high |
| Hitbox | not published (60×40 provisional in the project) | low |
| Debuff | not published | low |
| Coins | 10S | medium |

Drops: Lilith's Necklace 3.33% (Expert 4%), banner. No projectiles.

## AI

- Unicorn AI: wind-up and leaping ram at the player, very high speed.
- Exact speeds and timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- Surface Snow biome, at night, in Hardmode. Weights and limits
  are not published.

## Texture

- `NPC_155`: sheet **90×676**, **13 frames of 90×52** (1 column; the slicing
  is not published).

## Project implementation

- `Npc::wolf`: 60×40 (provisional), 300 HP, damage 65, defense 30,
  KB resist 0.70.
- AI: reused `Ai::Skeleton`; the Unicorn AI ram dash is not modeled.
- Spawn: `SNOW_NIGHT` (5 entries), Hardmode flag.
- Sprite: `NPC_155` (90×52, 13 frames).

## Limitations and open questions

- Hitbox, speeds and timings are not published.
- Lilith's Necklace is not added as an item.
