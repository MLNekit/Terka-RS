# Mushi Ladybug

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MushiLadybug` (internal id 259), `Ai::MushiLadybug`.

## Stats (Terraria NPC 258, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Glowing Mushroom biome | high |
| AI | Fighter AI + short flight | high |
| Max Life | 220 | high |
| Contact damage | 60 | high |
| Defense | 16 | high |
| KB resist | 70% | high |
| Hitbox | not published (implementation 30×24) | unconfirmed |
| Debuff | none | medium |
| Coins | 15S | high |

Drops: banner only, after 50 kills.

## AI

- Fighter AI: walks toward the player on the ground, jumps over obstacles; can
  fly briefly (the sprite has flight frames with wings).
- Phases, timings and speed are not published.
- Expert/Master: stat scaling only and KB resist 73/76%.
- No projectiles.

## Spawn

- Glowing Mushroom biome: on the surface at any time, underground in Hardmode.
- Spawn weight and limits are not published.

## Texture

- `NPC_258`: sheet **46×228**, **6 frames 46×38** (1 column) — measured by
  decoding.
- Presumably 3 walking frames + 3 flight frames (unconfirmed).

## Implementation in the project

- `Npc::mushi_ladybug`: 30×24 (provisional), 220 HP, damage 60, defense 16,
  KB resist 0.70.
- `Ai::MushiLadybug { jump_timer }`: `update_fighter` with the `MUSHI_FIGHTER`
  spec (150 px/s).
- Spawn: added to `UNDERGROUND` + `requires_hardmode` (the underground variant
  is Hardmode in the original; the surface pre-Hardmode one is not modeled).
- Sprite: `NPC_258` (46×38, 6 frames).

## Limitations and open questions

- Hitbox is not published.
- Speed, jump and flight timings are not published.
- Spawn weight and limits are not published.
- Frame semantics (walking/flight) not confirmed.
