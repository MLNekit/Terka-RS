# Red Devil and Unholy Trident

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::RedDevil` (internal id 216), `Ai::RedDevil`,
`ProjectileType::UnholyTrident` (internal id 45).

## Stats (Terraria NPC 156, Classic)

| property | value | confidence |
|---|---|---|
| AI | Bat AI (type 14) | high |
| Max Life | 600 | high |
| Contact damage | 50 | high |
| Trident damage | 160 | high |
| Defense | 40 | high |
| KB resist | 50% | high |
| Hitbox | 28×48 | high (reference) |
| Immunities | On Fire!, Confused, Shadowflame, Hellfire, lava | high |
| Coins | 12S | high |

Drops: Hotdog 3.33%, Unholy Trident 3.33%, Fire Feather 2%, banner.

## AI

- Bat AI: flight without gravity, tile collision (velocity reflection ×−0.5),
  acceleration toward the target X 0.1 up to 4 px/tick and Y 0.04 up to 1.5.
- The "chaotic" phase adds dashes after ~200 ticks.
- Attack: a volley of **5 tridents** with an interval of **20 ticks** (the whole volley ~1.67 s),
  only with direct line of sight; cycle 4.17–8.33 s.
- The range is effectively the screen; the projectile spawn point is offset from the center.

## Unholy Trident (hostile, Projectile 115)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_115` 48×48, 1 frame | high |
| Hitbox | 16×16 | high |
| Initial speed | 0.2 px/tick accelerating ×1.125 per tick (0.5 s) | high |
| Final speed | ≈6.09 px/tick ≈ 365 px/s | high |
| Gravity | none | high |
| Blocks | collides and disappears | high |
| Lifetime | 300 ticks = 5 s | high |
| Damage | 160 Classic (internal base 80) | high |
| Debuff | none | high |
| Rotation | along velocity + 45° | high |

## Spawn

- The Underworld, Hardmode and any mechanical boss defeated.
- Branch: 1/7 "demonic", inside it 1/10 Voodoo Demon, otherwise 4/5 Red Devil.
- `npcSlots` 2; max ~6 at once in Classic.

## NPC texture

- `NPC_156`: sheet **104×500**, **5 frames 104×100** (1 column).
- Useful area x 4–103, y 26–89 (100×64).
- A 5-frame wing cycle at 4 ticks each (20 ticks per cycle).

## Implementation in the project

- `Npc::red_devil`: 28×48, 600 HP, damage 50, defense 40, KB resist 0.50.
- `Ai::RedDevil { timer, attack_timer, shots, aiming }`: Bat AI (shared
  `update_bat`), a volley of 5 tridents with a 0.33 s interval and a 6 s cycle after
  the volley ends.
- `ProjectileType::UnholyTrident`: hazard 16×16, 365 px/s, damage 160,
  no gravity, collides with tiles, 5 s lifetime.
- Spawn: underground roster (Underworld and progression are not modeled).
- Sprites: `NPC_156` (5 frames), `Projectile_115` (48×48, rotation +45°).

## Limitations and open questions

- Exact volley timing and cycle are confirmed by the reference, but not by a 1.4.6.2 capture.
- Damage 160 vs base 80 is explained by a ×2 multiplier for hostile projectiles.
- Trident acceleration is approximated by a constant speed of 365 px/s.
- The NPC hitbox is taken from the reference; it is not published on the wiki.
