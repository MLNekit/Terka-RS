# Dr. Man Fly

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DrManFly` (internal id 235), `Ai::DrManFly`.

## Stats (Terraria NPC 468, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Solar Eclipse, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 500 | high |
| Contact damage | 65 | high |
| Defense | 24 | high |
| KB resist | 40% | high |
| Hitbox | 18×40 (wiki module data) | medium |
| Debuff | not documented | unconfirmed |
| Coins | 13S | high |

Drops: Toxic Flask 2.5%, Dr. Man Fly Mask and Lab Coat 2% each, banner
(25 kills). First appeared in 1.3.0.1.

## Projectile

- Flask, Terraria Projectile **501** (not to be confused with the Toxic Flask
  weapon clouds, 510–513).
- Damage 100 / 200 / 300 (Classic/Expert/Master).
- Flies along an arc; on impact leaves a toxic gas cloud with area
  damage.
- Debuff is not documented; exact speed and timings are not published.

## AI

- Fighter AI: walks toward the player, jumps over obstacles, opens doors.
- Moves noticeably slower than most Solar Eclipse enemies.
- Before throwing it freezes in place for a moment, then throws the flask.
- Throw cooldown, projectile speed and aiming pattern are not published.
- No specific Expert/Master mechanics are described (only scaling of
  life/damage and KB resist 46/52%).

## Spawn

- Solar Eclipse, surface, Hardmode, after Plantera.
- Spawn weight and instance limits are not published.

## Texture

- `NPC_468`: sheet **40×1040**, **20 frames 40×52** (1 column) — measured by
  decoding `NPC_468.xnb`.
- 2×2 pixel duplication (logical frame 20×26) — verified.
- Semantics of the 20 frames: presumably the standard Fighter AI cycle.
- `Projectile_501` (Flask): **14×14**, one frame, 2×2 duplication.
- `Projectile_510` (Toxic Cloud): **18×18**, one frame.

## Implementation in the project

- `Npc::dr_man_fly`: 18×40, 500 HP, damage 65, defense 24, KB resist 0.40.
- `Ai::DrManFly { jump_timer, attack_timer, aiming }`: slow fighter
  (70 px/s, acceleration 180); when the target is within 400 px and in line
  of sight it stops; on a timer (2 s) it throws the flask.
- `ProjectileType::Flask`: hazard with gravity 720 px/s²; on hitting
  a player, a tile or at the end of its lifetime it leaves `ProjectileType::ToxicGas`.
- `ProjectileType::ToxicGas`: stationary cloud 48×48, lifetime 2 s, damage 60
  (one hit per player).
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(DrManFly)` = true.
- Sprites: NPC_468 (40×52, 20 frames); Flask — Projectile_501; gas —
  Projectile_510 (hypothesis).

## Limitations and open questions

- Throw cooldown, projectile speed and the exact pattern are not published —
  project values are used.
- Gas damage, area and duration are project values.
- The exact id of the gas cloud from the enemy flask is not documented
  (Projectile_510 is taken as a representative of the Toxic Cloud set).
- The flask's debuff is unconfirmed.
- The semantics of the 20 animation frames are unconfirmed.
- Spawn weight and limits are not published.
