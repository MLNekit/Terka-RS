# Demon and Demon Sickle

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Demon` (internal id 214), `Ai::Demon`,
`ProjectileType::DemonSickle` (internal id 44).

## Identification

| property | Terraria id |
|---|---|
| Demon | NPC 62 |
| Voodoo Demon (variant) | NPC 66 |
| Demon Sickle (hostile) | Projectile 44 |
| Demon Scythe (weapon) | Projectile 45, Item 272 |
| Darkness | Buff 22 |

Demon Eye (NPC 2) is a different creature with a different AI, not a Demon variant.

## Stats (Classic)

| property | Demon (62) | Voodoo Demon (66) | confidence |
|---|---|---|---|
| Max Life | 120 | 140 | high |
| Contact damage | 32 | 32 | high |
| Defense | 8 | 8 | high |
| KB resist | 20% | 20% | high |
| Immunities | On Fire!, Confused, Shadowflame, Hellfire, lava | same | high |
| Coins | 3S | 10S | medium |

Demon drops: Demon Scythe 2.86% (1/35), banner. Voodoo Demon always drops
Guide Voodoo Doll.

## AI

- Bat AI (aiStyle 14): chaotic flight toward the player, no gravity,
  tile collision (does not pass through blocks).
- Attack: volleys of **4** spinning scythes that accelerate toward the player;
  fires during approaches when the player is visible, does not fire if the path
  is blocked by a block.
- Volley timings, range and speeds are **not published**.

## Demon Sickle (Projectile 44)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_44` 48×48 (content 48×28), pixel-identical to 45 | high |
| Frames | probably 1 | medium |
| Damage | 42 Classic | high |
| Blocks | stopped by any block | high |
| Destructibility | cannot be knocked down with a weapon | high |
| Rotation | rotates | high |
| Debuff | Darkness, 33%, 15 s | high |
| Speed/gravity/lifetime | not published | unknown |

## Spawn

- The Underworld, any time; Demon is a pre-Hardmode enemy.
- Weights and caps are not published; Voodoo Demon ~1/70 on spawn.

## NPC Texture

- `NPC_62`: sheet **86×310**, **5 frames of 86×62** (1 column).
- Order 0→1→2→3→4 confirmed by a wiki GIF; the in-game timing is not published.

## Project implementation

- `Npc::demon`: 60×48 (hitbox not published), 120 HP, damage 32,
  defense 8, KB resist 0.20.
- `Ai::Demon { timer, attack_timer, aiming }`: Bat AI movement (shared
  `update_bat`), fires every 3 s when the target is within 700 px and in line of sight.
- Server: 4 Demon Sickles at angles ±0.3/±0.1 rad, 300 px/s, damage 42,
  1/3 chance of Darkness for 15 s.
- Spawn: underground roster (the Underworld is not modeled).
- Sprites: `NPC_62` (5 frames), `Projectile_44` (48×48, rotated by velocity).

## Limitations and open questions

- The Demon hitbox is not published.
- Bat AI speeds/accelerations and volley timings are not published.
- Scythe speed, gravity, lifetime and rotation speed are not
  confirmed.
- Voodoo Demon is implemented as a separate type (140 HP, same Bat AI + scythes); Guide Voodoo Doll is not added (no item id assigned).
