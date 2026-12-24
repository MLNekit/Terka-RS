# Ray Gunner

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::RayGunner` (internal id 317), `Ai::ScutlixGunner` reused
in on-foot mode (`mounted: false`).

## Stats (Terraria NPC 382, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI + laser | high |
| Max Life | 350 | high |
| Contact damage | 50 | high |
| Laser damage | 60 | high |
| Defense | 25 | high |
| KB resist | 65% | high |
| Hitbox | 18×40 (secondary data) | medium |
| Debuff | none | medium |
| Coins | 10S | high |

Drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill / Anti-Gravity
Hook / Charged Blaster Cannon at 0.13% each, Martian Costume (3 parts at 0.5% each),
banner. Immunity to Shimmering.

## Projectiles

- Laser Ray, Projectile 438 (measured: **6×46**), damage 60; at most one
  shot per 0.67 s (40 ticks).
- The projectile's speed, hitbox and penetration are not published.

## AI

- Fighter AI: walks/jumps toward the player and fires a laser no more often than 0.67 s.
- No phases. Expert/Master: only stat scaling.
- Special interaction: Scutlix Gunner turns into Ray Gunner when
  its mount is killed.

## Spawn

- Martian Madness only: 176/1575 (groups A and C) or 4/35 (B and D).

## Texture

- `NPC_382`: sheet **40×414**, **9 frames 40×46** (1 column; inferred from
  arithmetic and the visual row).

## Implementation in the project

- `Npc::ray_gunner`: 18×40 (secondary data), 350 HP, damage 50, defense 25,
  KB resist 0.65.
- AI: `Ai::ScutlixGunner { mounted: false }` — the same on-foot fighter with
  a laser once per 0.67 s (in the original the Scutlix rider literally becomes
  Ray Gunner).
- Server: shared branch with Scutlix Gunner, `ProjectileType::ScutlixLaser`
  (Laser Ray, Projectile_438), damage 60, 600 px/s (the speed is not published).
- Sprite: `NPC_382` (40×46, 9 frames).
- Spawn: `MARTIAN_MADNESS_ENEMIES` (8 entries), Hardmode flag.

## Limitations and open questions

- Hitbox, projectile speed and exact firing delay are not published.
- The transformation from Scutlix Gunner is not implemented as a type change: the on-foot mode
  already behaves the same way.
