# Santa-NK1

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SantaNK1` (internal id 294), `Ai::SantaNK1`.

## Stats (Terraria NPC 346, Classic)

| property | value | confidence |
|---|---|---|
| Type | Boss (mini-boss), Frost Moon, Hardmode, post-Plantera | high |
| AI | Santa-NK1 AI (style 61) | high |
| Max Life | 18000 | high |
| Contact damage | 120 | high |
| Defense | 56 | high |
| KB resist | 100% | high |
| Hitbox | 112×140 (secondary data) | medium |
| Debuff | not specified | medium |
| Coins | 1G | high |

Drops: Elf Melter or Chain Gun (one of the two), trophy, Toy Tank and Relic
(Master), coins. Immunities: Poisoned, Frostburn, Confused, Frostbite,
Bleeding, Hemorrhage. 100 Frost Moon points.

## Projectiles (Terraria Projectile 180/350/351/352)

| ID | name | damage |
|---|---|---|
| 180 | Deadeye Bullet | 72 |
| 350 | Missile | 84 |
| 351 | Present | 100 |
| 352 | Spike | 160 |

Projectile debuffs are not specified; speeds are not published.

## AI

- Four independent attacks: chain gun (bullets), spike drop, rocket volleys,
  presents on parachutes.
- The rate increases at 75/50/25% HP thresholds; below 50% the mask tears off
  (second phase).
- Expert/Master: stats, drops and wave points only.
- Appears from wave 7; the limit of simultaneously alive ones grows by waves (1–5).

## Textures

- `NPC_346`: sheet **126×1440** — measured; frame slicing is not published
  (the project assumes a hypothesis of 8 frames of 126×180).
- `Projectile_180`: 2×20; `Projectile_350`: 16×32; `Projectile_351`:
  46×116 (2 frames 46×58); `Projectile_352`: 30×30.

## Implementation in the project

- `Npc::santa_nk1`: 112×140 (secondary data), 18000 HP, damage 120,
  defense 56, KB resist 1.0.
- `Ai::SantaNK1 { attack_timer }`: hovers toward the player at 80 px/s;
  attack interval `0.13 + 0.14·HP/max` s (faster at low HP).
- Server: for each attack a weighted roll of one of the four weapons
  (12/20 bullet, 4/20 rocket, 3/20 present, 1/20 spike) with damage 72/84/100/160
  and speed 360 px/s.
- New `ProjectileType`: Missile (58), Present (59), Spike (60);
  `DeadeyeBullet` (40) already uses the `Projectile_180` texture.
- Spawn: added to `FROST_MOON_ENEMIES` (8 entries); Hardmode flag
  in the registry entry.
- Sprites: `NPC_346` (8-frame hypothesis), `Projectile_350/351/352`.

## Limitations and open questions

- The hitbox is secondary.
- Four independent timers are simplified into one shared one with a weighted
  weapon choice.
- Projectile speeds are not published (360 px/s is a project value).
- The present's parachute and the spike settling on the ground are not implemented.
- The `NPC_346` frame slicing is unconfirmed.
- Wave limits are not implemented.
