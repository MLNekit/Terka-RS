# Jungle Bat

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::JungleBat` (internal id 221), shared `Ai::Bat`.

## Stats (Terraria NPC 51, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Jungle | high |
| AI | Bat AI (type 14) | high |
| Max Life | 34 | high |
| Contact damage | 20 | high |
| Defense | 4 | high |
| KB resist | 20% | high |
| Immunities | Confused | high |
| Hitbox | not published (implementation 22×18, family estimate) | unconfirmed |
| npcSlots | 0.5 | high |
| Debuff | Feral Bite 10% (30–90 s) Expert only; none in Classic | high |
| Coins | 80C | high |

Drops: Depth Meter 1%, Bat Bat 0.33%, banner.

## AI

- Bat AI: chaotic flight toward the nearest player without gravity, tile
  collision, bounces, a "chaotic" phase, rising in liquid.
- Does not enter water; does not pass through blocks.
- No separate AI branch: stats, drops, biome and palette differ.
- No projectiles.

## Spawn

- Jungle (rarely Underground Jungle), the key condition is the player being
  in the jungle; Jungle grass is not required.
- Hardmode not required; any time (plus a small chance from a Shaking Mahogany
  tree at night).
- `npcSlots` 0.5; the table weight is not published.

## Texture

- `NPC_51`: sheet **44×160**, **5 frames 44×32** (1 column).
- Frame 3 is pixel-identical to frame 1; frame 4 (hanging pose) is not used.
- The alpha mask matches Cave Bat and Hellbat: a palette swap.

## Implementation in the project

- `Npc::jungle_bat`: 22×18, 34 HP, damage 20, defense 4, KB resist 0.20.
- AI: shared `Ai::Bat { timer }`.
- Feral Bite not added (Expert only, the project models Classic).
- Spawn: added to `JUNGLE_DAY` and `JUNGLE_NIGHT` (the biome layer is already
  modeled via jungle grass).
- Sprite: `NPC_51`, frame 44×32, 5 frames.

## Limitations and open questions

- Hitbox and render scale are not published.
- Exact spawn weight and limits not confirmed.
- Animation pace and frame semantics not confirmed.
- The discrepancy with `npc_sprites.md` regarding the Cave Bat grid (5×32 vs
  4×40) is noted in the report and unresolved.
