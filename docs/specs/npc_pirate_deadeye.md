# Pirate Deadeye

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::PirateDeadeye` (internal id 325), shared `Ai::SkeletonArcher`.

## Stats (Terraria NPC 214, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Pirate Invasion, Hardmode | high |
| AI | Fighter AI + blunderbuss | high |
| Max Life | 225 | high |
| Contact damage | 30 | high |
| Bullet damage | 50 | high |
| Defense | 14 | high |
| KB resist | 70% | high |
| Hitbox | not published (18×40 provisional in the project) | low |
| Debuff | none | medium |
| Coins | 10S | high |

Drops from the pirate pool, banner.

## Projectiles

- Deadeye Bullet, Projectile 180 (already registered as `ProjectileType::DeadeyeBullet`,
  sprite `Projectile_180` 2×20): damage 50, fires slowly and inaccurately.
- Speed and lifetime are not published.

## AI

- Fighter AI: walks toward the player and shoots periodically.
- No phases. Expert/Master: stat scaling only.

## Spawn

- Pirate Invasion only: shares 10.6% / 11.16% / 10.97% / 11.54%
  by group; 1 event point.

## Texture

- `NPC_214`: sheet **60×1200**, **20 frames of 60×60** (1 column).

## Project implementation

- `Npc::pirate_deadeye`: 18×40 (provisional), 225 HP, damage 30, defense 14,
  KB resist 0.70.
- AI: reuses `Ai::SkeletonArcher`; the server fires
  `DeadeyeBullet` (damage 50, 360 px/s; speed is not published).
- Spawn: `PIRATE_ENEMIES` (6 entries), Hardmode flag.
- Sprite: `NPC_214` (60×60, 20 frames).

## Limitations and open questions

- Hitbox, timings and shooting accuracy are not published.
