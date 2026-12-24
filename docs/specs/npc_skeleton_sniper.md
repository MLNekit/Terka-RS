# Skeleton Sniper and Sniper Bullet

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SkeletonSniper` (internal id 178), `Ai::SkeletonSniper`,
`ProjectileType::SniperBullet` (internal id 39); movement is shared with
Skeleton Commando through `update_marksman`.

## Characteristics (Terraria NPC 291, Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 60 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Hitbox | 18×40 | high |
| Coins | 10S | high |

Drops: Sniper Rifle 8.33%, Rifle Scope 8.33%, BBQ Ribs 4.76%, banner.

## AI

- Fighter AI: walks toward the player, jumps over obstacles.
- Attack range 700 px with line of sight; fires only while on the ground.
- Full cycle 200 ticks (3.33 s); first shot after entering the radius is
  after 100 ticks (1.67 s).
- After hitting an NPC: 130 ticks (2.17 s) until the next shot
  (stun-lock).
- Aiming: stops, turns toward the target, spread ±8 px, no laser
  telegraph.

## Sniper Bullet (hostile, Projectile 302)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_302` → 2×136, 1 frame | medium-high |
| Hitbox | 4×4 | high |
| Speed | 11 px/tick × (extraUpdates 7) → 88 px/tick | high |
| Damage | 200 Classic (internal base 100 × multiplier 2) | high |
| Gravity | 0 | high |
| Blocks | collides and is destroyed | high |
| Lifetime | 300 updates ≈ 37.5 ticks ≈ 0.63 s, range ≈3300 px | medium-high |
| Debuff | none | medium-high |
| Rotation | by velocity, sprite is vertical | high |

## Spawn

- Dungeon, Hardmode + Plantera; Slab walls are preferred, Brick less often.
- `npcSlots = 1`, no separate limit.

## NPC texture

- `NPC_291`: sheet **68×1260**, **20 frames of 68×63** (1 column).
- Useful frame area is 28–56 px wide; semantics follow the Fighter
  convention: 0 idle, 1 air, 2–19 walk.

## Implementation in the project

- `Npc::skeleton_sniper`: 18×40, 400 HP, damage 60, defense 28, KB resist 0.60.
- `Ai::SkeletonSniper { jump_timer, attack_timer, aiming }`: shared
  `update_marksman` with Commando; first shot after 1.67 s, then a
  3.33 s cycle, a hit resets it to 2.17 s.
- `ProjectileType::SniperBullet`: hazard 4×4, damage 200, 5280 px/s,
  no gravity; tile collision is computed with **eight substeps** per
  tick (an analogue of extraUpdates) so it does not pass through thin walls.
- Spawn: underground roster (post-Plantera is not modeled).
- Sprites: `NPC_291` (20 frames), `Projectile_302` (2×136, rotated by
  velocity).

## Limitations and open questions

- The NPC frame semantics have not been confirmed frame by frame.
- Timings were taken from the wiki/1.4.4.9 reference and have not been
  re-verified separately for 1.4.6.2.
- The projectile frame size is inferred from the absence of separators (matches
  High Velocity Bullet).
