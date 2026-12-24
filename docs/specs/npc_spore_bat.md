# Spore Bat

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::SporeBat` (internal id 222), shared `Ai::Bat`.

## Stats (Terraria NPC 634, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Glowing Mushroom | high |
| AI | Bat AI (type 14) | high |
| Max Life | 16 (same as Cave Bat) | high |
| Contact damage | 13 | high |
| Defense | 2 | high |
| KB resist | 20% | high |
| Immunities | Confused | high |
| Debuff | Feral Bite 10% (Expert/Master only) | high |
| Hitbox | not published (22×18 in implementation, family estimate) | unconfirmed |
| Coins | 90C | high |

Drops: Shroomerang 2.5%, Depth Meter 1%, Bat Bat 0.33%, banner.

## AI

- Bat AI: chaotic flight toward the nearest player without gravity, tile
  collision, bounces, a "chaotic" phase, rising through liquids.
- No separate AI branch: it differs from Cave Bat in biome, palette and drops.
- No projectiles; no trail.
- Light is undocumented.

## Spawn

- Underground Glowing Mushroom biome (the player must be in the biome, threshold
  ~100 mushroom tiles according to 1.4.0.5 data).
- Hardmode not required; any time.
- Weight, `npcSlots` and caps are undocumented.

## Texture

- `NPC_634`: sheet **44×160**, **5 frames of 44×32** (1 column).
- Frame 3 is pixel-identical to frame 1; frame 4 (hanging pose) is not
  used.
- The alpha mask differs from Cave Bat / Jungle Bat by 168 px: this is not a pure
  palette swap.

## Project implementation

- `Npc::spore_bat`: 22×18, 16 HP, damage 13, defense 2, KB resist 0.20.
- AI: shared `Ai::Bat { timer }`.
- Feral Bite is not added (Expert only; the project models Classic).
- Spawn: underground roster (Glowing Mushroom is not modeled).
- Sprite: `NPC_634`, 44×32 frame, 5 frames.

## Limitations and open questions

- Hitbox, origin and scale are not published.
- Light is unconfirmed.
- The exact spawn weight and mushroom tile threshold for 1.4.6.2 are unconfirmed.
- Frame rate and exact poses have not been measured.
