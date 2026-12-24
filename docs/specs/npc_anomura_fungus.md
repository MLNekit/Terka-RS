# Anomura Fungus

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AnomuraFungus` (internal id 260), `Ai::AnomuraFungus`.

## Characteristics (Terraria NPC 257, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Glowing Mushroom biome | high |
| AI | Fighter AI | high |
| Max Life | 230 | high |
| Contact damage | 38 | high |
| Defense | 24 | high |
| KB resist | 70% | high |
| Hitbox | not published (32×22 in the implementation) | unconfirmed |
| Debuff | none | medium |
| Coins | 13S | high |

Drops: only the banner for 50 kills.

## AI

- Fighter AI: walks along the ground toward the player, jumps over obstacles,
  does not fly and does not pass through blocks.
- Speed and timings are not published.
- Expert/Master: stat scaling only and KB resist 73/76%.
- No projectiles.

## Spawn

- Glowing Mushroom biome: on the surface at any time, underground
  in Hardmode. Effective NPC count 0.3.
- Spawn weight and limits are not published.

## Texture

- `NPC_257`: sheet **54×210**, **5 frames of 54×42** (1 column) — measured
  by decoding `NPC_257.xnb`.

## Implementation in the project

- `Npc::anomura_fungus`: 32×22 (provisional), 230 HP, damage 38, defense 24,
  KB resist 0.70.
- `Ai::AnomuraFungus { jump_timer }`: `update_fighter` with the
  `ANOMURA_FIGHTER` spec (120 px/s; speed is not documented).
- Spawn: added to `UNDERGROUND`; the `hardmode` flag is set in the registry entry.
- Sprite: `NPC_257` (54×42, 5 frames).
- The first NPC added through the registry: one registry entry instead of five
  match arms.

## Limitations and open questions

- Hitbox is not published.
- Speed and timings are not published.
- Spawn weight and limits are not published.
- Animation frame semantics are unconfirmed.
