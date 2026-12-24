# Pirate Crossbower

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::PirateCrossbower` (internal id 324), shared `Ai::SkeletonArcher`.

## Stats (Terraria NPC 215, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Pirate Invasion, Hardmode | high |
| AI | Fighter AI + crossbow | high |
| Max Life | 350 | high |
| Contact damage | 35 | high |
| Arrow damage | 70 | high |
| Defense | 20 | high |
| KB resist | 65% | high |
| Hitbox | not published (18×40 provisional in the project) | low |
| Debuff | On Fire! from arrows only (1/3, 7 s) | high |
| Coins | 15S | high |

Drops from the pirate pool (Coin Gun 0.025%, Cutlass 0.5%, Eye Patch and
clothing 0.2% each, banner, etc.).

## Projectiles

- Flaming Arrow, Projectile 82: damage 70, 1/3 ignition chance, speed and
  range are not published.

## AI

- Fighter AI: walks toward the player, periodically stops and shoots.
- No phases; exact timings are not published.
- Expert/Master: scaling of stats and debuff duration.

## Spawn

- Pirate Invasion only: shares 8.35% / 8.79% / 8.64% / 9.09% by groups
  A/B/C/D; 1 event point.

## Texture

- `NPC_215`: sheet **60×1200**, **20 frames 60×60** (1 column).

## Implementation in the project

- `Npc::pirate_crossbower`: 18×40 (provisional), 350 HP, damage 35,
  defense 20, KB resist 0.65.
- AI: reused `Ai::SkeletonArcher`; the server shoots `Arrow`
  (damage 70, 360 px/s, On Fire! 7 s with 1/3 chance). There is no separate "flaming"
  projectile kind.
- Spawn: `PIRATE_ENEMIES` (6 entries), Hardmode flag.
- Sprite: `NPC_215` (60×60, 20 frames).

## Limitations and open questions

- Hitbox, arrow speed and shooting timings are not published.
