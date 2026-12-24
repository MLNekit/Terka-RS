# Ice Bat

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::IceBat` (internal id 220), shared `Ai::Bat`.

## Characteristics (Terraria NPC 150, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Ice biome | high |
| AI | Bat AI (type 14) | high |
| Max Life | 30 | high |
| Contact damage | 18 | high |
| Defense | 6 | high |
| KB resist | 20% | high |
| Immunities | Frostburn, Frostbite | high |
| Hitbox | not published (22×18 in the implementation, family estimate) | not confirmed |
| Light | very faint glow (color/radius not published) | medium |
| npcSlots | 0.5 | high |
| Coins | 2S 50C | medium |
| Debuffs | Chilled 50% / 15 s; Frozen 2.86% / 1 s | high |

Drops: Ice Cream 0.67%, Depth Meter 1%, Bat Bat 0.33%, banner.
In Hardmode it becomes extremely rare.

## AI

- Bat AI: chaotic flight toward the nearest player without gravity, collision
  with tiles, bounces, a "chaotic" phase, rising in liquid.
- Does not pass through blocks.
- No separate AI branch: only stats, sprite, drops and biome differ.
- No projectiles.

## Spawn

- Ice biome (underground Tundra, starting from the Cavern layer), any time.
- Hardmode not required (on the contrary, it is rare after Hardmode).
- The spawn table weight is not published; `npcSlots` 0.5.

## Texture

- `NPC_150`: sheet **52×192**, **4 frames 52×48** (1 column).
- Frames 0/2 — wings up, 1/3 — down; the order 0→1→2→3 is inferred
  geometrically.
- The alpha mask completely matches `NPC_151` (Lava Bat): palette swap.

## Implementation in the project

- `Npc::ice_bat`: 22×18, 30 HP, damage 18, defense 6, KB resist 0.20.
- AI: shared `Ai::Bat { timer }`.
- Contact: 50% Chilled (15 s) and a separate roll of ~2.86% for Frozen (1 s).
- Spawn: underground roster (Snow biome is not modelled).
- Sprite: `NPC_150`, frame 52×48, 4 frames.

## Limitations and open questions

- Hitbox and draw scale are not published.
- Exact spawn weight, glow color/radius and the order of coin values are not confirmed.
- Frame semantics (why frame 2 is shifted 10 px down) is not proven.
