# Sea Snail

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::SeaSnail` (internal id 280), `Ai::SeaSnail`.

## Stats (Terraria NPC 220, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Aquatic), Ocean | high |
| AI | Fighter AI | high |
| Max Life | 40 | medium |
| Contact damage | 20 | medium |
| Defense | 10 | medium |
| KB resist | 0% | medium |
| Hitbox | not published (20×16 in the implementation) | unconfirmed |
| Debuff | none | high |
| Coins | 60C | medium |

Drops: Purple Mucus (100%), banner. Immune to Confused.

## AI

- Fighter AI: slowly crawls along the ocean floor, chases the player,
  jumps over pits.
- In water it behaves as a swimming enemy; out of water gravity applies.
- Speed, jump, and timings are not published.
- Expert/Master: stats scaling only.
- No projectiles.

## Spawn

- Ocean, underwater; the rarest ocean enemy (1/3 of the Squid chance).
- Per the current wiki, pre-Hardmode (in older versions it could have been Hardmode-only).
- Weights and limits are not published.

## Texture

- `NPC_220`: sheet **46×56**, **2 frames 46×28** (1 column) — measured
  by decoding.

## Implementation in the project

- `Npc::sea_snail`: 20×16 (provisional), 40 HP, damage 20, defense 10.
- `Ai::SeaSnail { jump_timer }`: `update_fighter` with `SEASNAIL_FIGHTER`
  (40 px/s, acceleration 120, reduced jump).
- Spawn: added to `UNDERGROUND` (Ocean is not modeled), without a
  Hardmode gate (pre-Hardmode per the current wiki).
- Sprite: `NPC_220` (46×28, 2 frames).

## Limitations and open questions

- Hitbox is not published.
- Speed, jump, and timings are not published.
- Spawn weights and limits are not published.
- Frame animation semantics are unconfirmed.
