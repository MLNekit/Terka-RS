# Eyezor

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Eyezor` (internal id 237), `Ai::Eyezor`.

## Stats (Terraria NPC 251, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead), Solar Eclipse, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 1000 | high |
| Contact damage | 50 | high |
| Eye Laser damage | 60 | high |
| Defense | 30 | high |
| KB resist | 70% | high |
| Hitbox | 18×40 (secondary wiki module data) | medium |
| Debuff | applies none | medium |
| Coins | 50S | high |

Drops: Eye Spring 6.67% (10% in Expert), the paintings Eyezorhead and Ocular
Resonance at 6.67% each, banner (50 kills).

## Projectile

- **Eye Laser** (Terraria Projectile 83): a single straight beam at the
  player, damage 60 / 120 / 180 (Classic/Expert/Master), no debuff.
- Speed is not published ("high-velocity"); secondary projectile data:
  6×6, penetrate 3, timeLeft 600, extraUpdates 2, scale 1.7.

## AI

- Fighter AI: walking on the ground with gravity, jumping over obstacles,
  opening doors.
- Walk speed grows as HP drops: ≈5 mph at full, ≈10 mph at 50%, up to
  15 mph near death.
- Laser cooldown is random: 1.25–30.23 s at full HP, shrinks linearly with
  damage down to ≈0.25 s; taking damage adds up to 0.48 s.
- Does not shoot without direct line of sight, while Frozen, or while having
  vertical velocity (jump/fall).
- Firing radius 43.75 tiles.
- Expert/Master: stat scaling only and KB resist 73/76%.

## Spawn

- Solar Eclipse, surface, Hardmode (after at least one mechanical
  boss); no additional Plantera gate.
- Spawn weight ≈1/50 per secondary data; limits are not published.

## Texture

- `NPC_251`: sheet **34×144**, **3 frames of 34×48** (1 column) — measured
  by decoding `NPC_251.xnb`.
- 2×2 pixel duplication (logical frame 17×24).
- `Projectile_83` (Eye Laser): **2×60**, logically 1×30, 2×2 duplication;
  purple gradient.
- The semantics of the 3 frames as a walk cycle is a hypothesis.

## Project implementation

- `Npc::eyezor`: 18×40, 1000 HP, damage 50, defense 30, KB resist 0.70.
- `Ai::Eyezor { jump_timer, attack_timer, aiming }`: fighter with
  `max_speed = 60 + 120·(1 − HP/max)` px/s; aiming = target within 700 px,
  direct line of sight and `|vy| < 1`; cooldown `0.25 + 15.5·HP/max` s as
  an approximation of the random average.
- Laser: hazard `ProjectileType::EyeLaser`, damage 60, speed 480 px/s
  (project value), spawns at eye level; hitbox 6×6.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Eyezor)` = true.
- Sprite: `NPC_251` (34×48, 3 frames).

## Limitations and open questions

- The laser speed and spawn point are not published.
- The cooldown is implemented as a deterministic average rather than a random
  range; the penalty for taking damage is not implemented.
- Animation frame semantics are unconfirmed.
- Spawn weight is secondary, limits are not published.
- Hitbox is secondary.
