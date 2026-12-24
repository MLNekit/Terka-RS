# Gigazapper

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Gigazapper` (internal id 309), shared `Ai::SkeletonArcher`.

## Characteristics (Terraria NPC 389, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI + electric spear | high |
| Max Life | 600 | high |
| Contact damage | 75 | high |
| Defense | 38 | high |
| KB resist | 70% | high |
| Hitbox | not published (30×44 provisional in the project) | low |
| Debuff | Electrified from the spear only | high |
| Coins | 12S | medium |

Drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill / Anti-Gravity
Hook / Charged Blaster Cannon at 0.13% each, Martian Uniform (3 parts at 0.5% each),
banner. Immune to Shimmering.

## Projectiles

- Gigazapper Spearhead, Projectile 437 (measured: **14×16**): damage 50,
  applies Electrified for 4–8 s, at most once per 0.5 s.
- Speed, lifetime and hitbox are not published.

## AI

- An infantry fighter: chases, jumps; throws the spear at short range.
- No phases. Expert/Master: stat scaling only.

## Spawn

- Martian Madness only: shares by group A 44/315, B 1/7, C 176/945,
  D 4/21.

## Texture

- `NPC_389`: sheet **42×414**, vertically **9 frames 42×46**
  (the exact grid is not published).

## Implementation in the project

- `Npc::gigazapper`: 30×44 (provisional), 600 HP, damage 75, defense 38,
  KB resist 0.70.
- AI: `Ai::SkeletonArcher` reused (stops and throws when the target is
  in sight).
- Server: `ProjectileType::GigazapperSpear` (66), damage 50, 360 px/s
  (speed not published), Electrified debuff for 6 s (midpoint of 4–8 s).
  `BuffKind::Electrified` was added; the "movement hurts" effect is not wired in.
- Sprites: `NPC_389` (42×46, 9 frames), `Projectile_437` (14×16).
- Spawn: `MARTIAN_MADNESS_ENEMIES`, Hardmode flag.

## Limitations and open questions

- Hitbox, spear speed and exact timings are not published.
- In the original the spear range is short; the project uses the shared
  archer range.
- The Electrified effect does not deal damage while moving.
