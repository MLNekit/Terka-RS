# Elf Copter

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::ElfCopter` (internal id 298), `Ai::ElfCopter`.

## Characteristics (Terraria NPC 347, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Frost Moon, Hardmode, post-Plantera | high |
| AI | Elf Copter AI (style 62), no gravity or collisions | high |
| Max Life | 1200 | high |
| Contact damage | 60 | high |
| Bullet damage | 64 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Hitbox | 50×50 (secondary data from the wiki module) | medium |
| Debuff | not specified | medium |
| Coins | 10S | high |

Drops: banner only. Immune to Confused. 8 Frost Moon points.

## Projectile

- Deadeye Bullet (Terraria Projectile 180): damage 64/128/192, 4×4,
  simple ballistic flight.
- The same projectile is used by Pirate Deadeye, Tactical Skeleton, and Santa-NK1.

## AI

- Flies through blocks, no gravity.
- Fires quickly and often with direct line of sight.
- Firing frames in the sprite are not used (per the wiki).
- Flies away at dawn.
- Expert/Master: stat and point scaling only.
- Timings, speeds, and pattern are not published.

## Spawn

- Frost Moon starting from wave 6 (waves 6, 8, 9, 10, 13, 15, 17).
- Weights and limits are not published.

## Texture

- `NPC_347`: sheet **84×480**, **8 frames of 84×60** (1 column) — measured.

## Implementation in the project

- `Npc::elf_copter`: 50×50 (secondary data), 1200 HP, damage 60,
  defense 28, KB resist 0.60, `no_collision`.
- `Ai::ElfCopter { attack_timer, aiming }`: flies toward the player through blocks
  (140 px/s), fires once per 0.6 s when the target is ≤700 px away and in direct
  line of sight.
- Projectile: `ProjectileType::DeadeyeBullet` (already existed, texture
  `Projectile_180`), damage 64, 480 px/s.
- Spawn: added to `FROST_MOON_ENEMIES` (10 entries); Hardmode flag
  in the registry entry.
- Sprite: `NPC_347` (84×60, 8 frames).

## Limitations and open questions

- Hitbox is secondary.
- Timings and firing rate are not published.
- Wave limits are not implemented.
- Animation frame semantics are unconfirmed.
