# Corruptor

Status: research (public wiki + 1.4.6.2 installation read-only).
Implementation: `Npc::corruptor`, `Ai::Corruptor`, `ProjectileType::VileSpit`.

## Characteristics

| property | value |
|---|---|
| Terraria NPC id | 94 |
| AI | Flying AI (style 5) |
| Max HP | 230 (Classic) |
| Contact damage | 60 |
| Defense | 32 |
| KB resist | 45% (game field knockBackResist = 0.55) |
| Immunities | Confused |
| Hitbox | 44×44 |

## AI

- Flies toward the player, stays airborne (no gravity), collides with blocks.
- Every 180 ticks (3 s) spits Vile Spit if there is a line of sight;
  taking damage resets the cooldown.
- Leaves an afterimage while moving.
- Exact flight speed/acceleration are not published.

## Vile Spit

- In the original it is **NPC 112**, not a projectile (`Projectile_112` is another
  projectile, 32×216).
- Texture `NPC_112.xnb`, 16×16, one frame.
- Speed exactly 7 px/tick (420 px/s), straight line, breaks on any block.
- Damage 65 (Classic), 1 HP, 0 defense, KB resist 100%.
- Inflicts **Weak** (buff 33) with a 5% chance for 5 minutes (longer in Expert/Master).
  Not Corruption.
- Dies from a single hit with any damaging weapon.

## Spawn and drops

- Hardmode, The Corruption / Underground Corruption, any time of day.
- Drops: coins, Rotten Chunk 33.33%, Meat Grinder 0.5%, Vitamins 1%,
  Eater Of Life 0.5%, Monster Meat 0.07%, banner.

## Texture

- NPC_94, 64×282, 3 frames of 64×94 (content 52×86).
- Three different flight frames (wing-flap cycle), no separate attack frame.
- Animation timing is not confirmed.

## Implementation

- `NpcType::Corruptor = 113` (internal space), 44×44, 230 HP,
  damage 60, defense 32, KB resist 0.45, no gravity, with collision.
- `Ai::Corruptor { attack_timer, aiming }`: flight toward the target via
  `update_flying`, firing via `take_ranged_attack` only with a line of
  sight; a hit resets the timer.
- `ProjectileType::VileSpit = 25`; the sprite is taken from NPC sheet 112
  (`SpriteKey::Npc`), the server sends a hazard at 420 px/s with damage 65.
- Underground spawn table (Corruption and Hardmode are not modelled).
- Verified: `the_corruptor_spits_only_with_line_of_sight` (spits; a wall
  blocks both visibility and the shot); workspace tests and clippy are green.

## Limitations

- The Weak debuff is not implemented: the buff model has no damage-weakening effect.
- Afterimage, exact speed/acceleration and frame timing are not implemented.
