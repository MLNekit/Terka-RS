# Yeti

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Yeti` (internal id 288), `Ai::Yeti`.

## Stats (Terraria NPC 343, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Frost Moon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 3500 | high |
| Contact damage | 140 | high |
| Defense | 50 | high |
| KB resist | 100% | high |
| Hitbox | not published (38×48 in implementation) | unconfirmed |
| Debuff | not published | unconfirmed |
| Coins | 30S | high |

Drops: banner only (50 kills); 18 Frost Moon points per kill.
Immune to Frostburn and Frostbite.

## AI

- Fighter AI: walks on the ground, jumps over obstacles, pursues the player.
- Does not attack the player if they are three blocks above its head (wiki
  tip; not modeled).
- Timings and speeds are not published.
- Expert/Master: stat scaling only.

## Spawn

- Frost Moon starting from wave 12 (waves 12, 14–19).
- Spawn weights and caps are not published.

## Texture

- `NPC_343`: sheet **82×900**, **10 frames of 82×90** (1 column) — measured
  by decoding.

## Project implementation

- `Npc::yeti`: 38×48 (provisional), 3500 HP, damage 140, defense 50,
  KB resist 1.0.
- `Ai::Yeti { jump_timer }`: `update_fighter` with `YETI_FIGHTER` (120 px/s).
- Spawn: added to `FROST_MOON_ENEMIES`; Hardmode flag in the registry entry.
- Sprite: `NPC_343` (82×90, 10 frames).

## Limitations and open questions

- Hitbox is not published.
- Wave binding is not modeled (shared event table).
- Timings and speeds are not published.
- Animation frame semantics are unconfirmed.
