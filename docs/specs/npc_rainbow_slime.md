# Rainbow Slime

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::RainbowSlime` (internal id 333), shared `Ai::Slime`.

## Stats (Terraria NPC 244, Classic)

| property | value | confidence |
|---|---|---|
| Type | Slime, The Hallow + Rain, Hardmode | high |
| AI | Slime AI | high |
| Max Life | 400 | high |
| Contact damage | 85 | high |
| Defense | 26 | high |
| KB resist | 70% | high |
| Hitbox | not published (24×18 in the project) | low |
| Debuff | none | medium |
| Coins | 20S | high |

Drops: Gel 1–20 and Rainbow Brick 30–60 (100%), banner.
Immunities: Bleeding, Hemorrhage, Poisoned, Shimmering.
Royal Gel makes it passive. No projectiles.

## AI

- Slime AI: jumps toward the player, swims, jumps onto platforms.
- Rainbow coloring is applied at runtime (the texture is gray).
- Timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- Hardmode, Hallow blocks and rain; chance 1/10 taking luck into account.
  Weights and limits are not published.

## Texture

- `NPC_244`: sheet **74×208**, **4 frames 74×52** (1 column, vertically).

## Implementation in the project

- `Npc::rainbow_slime`: 24×18 (provisional), 400 HP, damage 85, defense 26,
  KB resist 0.70.
- AI: shared `Ai::Slime`.
- Sprite: `NPC_244` (74×52, 4 frames).
- Spawn: the Hallow biome is not modeled; Hardmode flag.

## Limitations and open questions

- Hitbox, weights and timings are not published.
- Runtime rainbow recoloring is not implemented.
