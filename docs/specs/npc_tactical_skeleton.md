# Tactical Skeleton and Deadeye Bullet

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TacticalSkeleton` (internal id 179),
`Ai::TacticalSkeleton`, `ProjectileType::DeadeyeBullet` (internal id 40);
movement is shared with Commando/Sniper via `update_marksman`.

## Stats (Terraria NPC 292, Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 60 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Hitbox | not published (implementation 18×40) | low |
| Coins | 10S | high |

Drops: Tactical Shotgun 8.33%, SWAT Helmet 8.33%, BBQ Ribs 4.76%,
banner.

## AI

- Fighter AI: walks toward the player, jumps over obstacles.
- Attack range 700 px with line of sight; shoots only while on the ground.
- **Fan of 4 bullets** every 2 s; the first fan 1 s after entering range.
- After hitting an NPC the cooldown resets to 1.5 s (stun-lock).
- Fan angles and bullet speed are not published (implementation ±0.15/±0.05
  rad, 900 px/s).

## Deadeye Bullet (hostile, Projectile 180)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_180` → 2×20, 1 frame | medium-high |
| Hitbox | 4×4 | high |
| Speed | not published (shared by several sources) | unknown |
| Damage | 100 Classic | high |
| Gravity | probably 0 | medium |
| Blocks | collides | high |
| Lifetime | timeLeft 180 at extraUpdates 1 ≈ 1.5 s | medium-high |
| Debuff | not documented | medium |
| Rotation | by velocity, vertical sprite (+90°) | medium |

## Spawn

- Dungeon, Hardmode + Plantera; most often at Tiled walls.
- Weight and limit are not published.

## NPC texture

- `NPC_292`: sheet **60×1260**, **21 frames 60×60** (1 column).
- Useful area X 2–43; semantics per Fighter convention: 0 idle,
  1 airborne, 2–20 walking.

## Implementation in the project

- `Npc::tactical_skeleton`: 18×40, 400 HP, damage 60, defense 28, KB resist 0.60.
- `Ai::TacticalSkeleton { jump_timer, attack_timer, aiming }`: shared
  `update_marksman`; first fan after 1 s, cycle 2 s, a hit resets to 1.5 s.
- `ProjectileType::DeadeyeBullet`: 4 projectiles at angles ±0.15/±0.05 rad at
  900 px/s, damage 100, 4×4, no gravity, 1.5 s lifetime.
- Spawn: underground roster (post-Plantera not modeled).
- Sprites: `NPC_292` (21 frames), `Projectile_180` (2×20, rotation by velocity).

## Limitations and open questions

- The NPC hitbox is not published.
- Fan angles and bullet speed are not published (hypotheses).
- Gravity and lifetime are derived from data fields rather than observation.
- The timings are documented on the wiki for 1.4.5.6 and have not been
  re-verified for 1.4.6.2.
