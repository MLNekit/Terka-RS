# Elf Archer

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::ElfArcher` (internal id 292), shared
`Ai::SkeletonArcher`.

## Stats (Terraria NPC 350, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Frost Moon, Hardmode, post-Plantera | high |
| AI | Fighter AI + bow shooting | high |
| Max Life | 900 | high |
| Contact damage | 70 | high |
| Flaming Arrow damage | 90 | high |
| Defense | 30 | high |
| KB resist | 55% | high |
| Hitbox | not published (18×40 in implementation) | unconfirmed |
| Debuff | On Fire! from the arrow (1/3 chance, 7 s) | high |
| Coins | 9S | high |

Drops: banner only. Immune to Confused. 3 Frost Moon points.

## Projectile

- Flaming Arrow (Terraria Projectile 82): damage 90/180/270, On Fire!
  (33.33% chance, 7/14/17.5 s).
- Speed, firing interval and aiming pattern are not published.

## AI

- Fighter AI: walks on the ground, jumps, periodically shoots at the player
  when in line of sight, like Skeleton Archer.
- Appears from wave 2 of Frost Moon.
- Expert/Master: stat and debuff-duration scaling only.

## Textures

- `NPC_350`: sheet **46×960**, **20 frames of 46×48** (1 column) — measured.
- `Projectile_82`: **14×32**, one frame.

## Project implementation

- `Npc::elf_archer`: 18×40 (provisional), 900 HP, damage 70, defense 30,
  KB resist 0.55.
- AI: reuses `Ai::SkeletonArcher { jump_timer, attack_timer, aiming }`.
- Projectile: the Elf Archer server branch fires `ProjectileType::Arrow`
  (visually Flaming Arrow), damage 90, 480 px/s, On Fire! for 7 s
  with 1/3 probability.
- Spawn: added to `FROST_MOON_ENEMIES` (6 entries); Hardmode flag
  in the registry entry.
- Sprite: `NPC_350` (46×48, 20 frames).

## Limitations and open questions

- Hitbox is not published.
- Arrow speed and firing interval are not published (480 px/s is a
  project value).
- Wave binding is not modeled.
- Animation frame semantics are unconfirmed.
