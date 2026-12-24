# Martian Walker

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MartianWalker` (internal id 310), `Ai::MartianWalker`.

## Stats (Terraria NPC 520, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI + laser | high |
| Max Life | 2000 | high |
| Contact damage | 60 | high |
| Defense | 40 | high |
| KB resist | 100% | high |
| Hitbox | not published (project uses 60×90 provisional) | low |
| Debuff | undocumented | medium |
| Coins | not published (field empty) | low |

Drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill / Anti-Gravity
Hook / Charged Blaster Cannon 0.13% each, banner. Immunities: Poisoned,
Hemorrhage, On Fire!, Shimmering, Hellfire, Bleeding, Confused.

## Projectiles

- Laser Ray, Projectile 592 (measured: **6×46**): damage 70.
- Speed, lifetime and hitbox are not published.

## AI

- Walks at 20 mph, stops 25 tiles from the player,
  fires every 15 ticks (0.25 s) at range up to 43.75 tiles with direct
  line of sight, only while standing on the ground (not jumping/falling).
- A hit resets the attack cooldown (stunlock).
- Expert/Master: stat scaling only.
- Only one Walker can be alive at a time.

## Spawn

- Martian Madness only: groups A 44/315 and B 1/7.

## Texture

- `NPC_520`: sheet **100×912**, **8 frames 100×114** (1 column).

## Implementation in the project

- `Npc::martian_walker`: 60×90 (provisional), 2000 HP, damage 60, defense 40,
  KB resist 1.0.
- `Ai::MartianWalker { jump_timer, attack_timer, aiming }`: fighter movement
  (`WALKER_FIGHTER`, 240 px/s), laser every 0.25 s when the target is ≤700 px,
  with line of sight and while grounded.
- Server: `ProjectileType::MartianWalkerLaser` (67), damage 70, 600 px/s
  (speed is not published).
- Sprites: `NPC_520` (100×114, 8 frames), `Projectile_592` (6×46).
- Spawn: `MARTIAN_MADNESS_ENEMIES`, Hardmode flag.

## Limitations and open questions

- Hitbox and laser speed are not published.
- Stopping at 25 tiles and the "one Walker" limit are not implemented.
- Stunlock cooldown reset is not implemented.
