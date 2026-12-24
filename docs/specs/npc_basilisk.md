# Basilisk

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Basilisk` (internal id 184), the shared charging
ground fighter AI (`Ai::AntlionCharger`).

## Characteristics (Terraria NPC 532 "DesertBeast", Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI | high |
| Max Life | 270 | high |
| Contact damage | 65 | high |
| Defense | 34 | high |
| KB resist | 70% | high |
| Hitbox | 32×31 | high (data module) |
| Debuff | none | high |
| Coins | 8S | high |
| npcSlots | 0.75 | high |

Drops: Sturdy Fossil 1–3 (100%), Ancient Horn 2%, banner.

## AI

- Ground Fighter AI: walks, falls, jumps over obstacles.
- Special attack: a dash/ram toward the player; high knockback
  resistance.
- No petrification, gaze, or poisonous breath (the wiki explicitly notes this).
- No projectiles.
- Exact speed/acceleration/dash timers are not documented.

## Spawn

- Underground Desert, Hardmode only; time of day is unrestricted.
- Weights and limits are not published.

## Texture

- `NPC_532`: sheet **80×320**, **8 frames of 80×40** (1 column).
- Useful area x≈4–77, y≈2–37; the sprite is noticeably wider than the hitbox.
- Frame semantics are unconfirmed (by the Fighter convention: 0 idle,
  1 air, 2–7 walking).

## Implementation in the project

- `Npc::basilisk`: 32×31, 270 HP, damage 65, defense 34, KB resist 0.70.
- AI: reused `Ai::AntlionCharger` (a charging ground fighter
  without door opening) with `CHARGER_FIGHTER` (120 px/s, 252 px/s²) — these
  are project constants, not values confirmed from the original.
- Spawn: underground roster (Hardmode is not modeled).
- Sprite: `NPC_532`, frame 80×40; animation idle 0, air 1, walking 2–7.

## Limitations and open questions

- Dash constants are unconfirmed.
- Door behavior is not documented.
- Frame semantics and the sprite origin relative to the hitbox have not been verified.
- Immunities are unconfirmed.
