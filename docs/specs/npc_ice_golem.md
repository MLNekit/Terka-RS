# Ice Golem and Frost Beam

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::IceGolem` (internal id 170), `Ai::IceGolem`,
`ProjectileType::FrostBeam` (internal id 35), `BuffKind::Chilled`/`Frozen`.

## Stats (Terraria NPC 243, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 4000 | high |
| Contact damage | 60 | high |
| Defense | 32 | high |
| KB resist | 95% | high |
| Immunities | Poisoned, Frostburn, Confused, Frostbite, Bleeding, Hemorrhage | high |
| Hitbox | not published (60×126 in the implementation, from visible content) | unconfirmed |
| Drops | Frost Core 100%, Ice Feather 33.3% | high |
| Coins | 1G 50S | high |

## AI

- Fighter AI: walks slowly along the ground, jumps over obstacles.
- Speed grows as HP drops (wiki prose).
- Fires Frost Beam when it has line of sight to the player, if the player is not Frozen
  and the golem is not airborne.
- Shooting cooldown depends on health: at full HP 1.0–15.48 s,
  at 50% — 0.75–7.99 s; on taking damage a 1/3 chance to add up to 0.5 s to the cooldown.
- No separate stomp attack is described: contact + beam.

## Frost Beam (Projectile 257)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_257` → 2×120, one frame (vertical beam) | measured |
| Damage | 64 (Classic) | high |
| Chilled | 100%, 45 s | high |
| Frozen | 20%, 1 s | high |
| Speed | "high-velocity", number not published (600 px/s in the implementation) | unknown |
| Gravity / lifetime | not published (2 s in the implementation) | unknown |
| Blocks | not published; in the implementation stops at tiles | hypothesis |

## Spawn

- Snow biome, Blizzard event, Hardmode; only one
  Ice Golem at a time; chance ≈1/20 with the luck modifier.

## NPC Texture

- `NPC_243`: sheet **78×1920**, **15 frames of 78×128** (1 column).
- Frames 0–11 — walk cycle, 12–14 — attack/swing (hypothesis).
- Content area across frames up to 60×126.

## Implementation in the project

- `Npc::ice_golem`: 60×126, 4000 HP, damage 60, defense 32, KB resist 0.95.
- `Ai::IceGolem { jump_timer, attack_timer, aiming }`: fighter walking with
  jumps and doors; on the ground, when the target is within 700 px and in the line
  of sight, it stops.
- Shot cooldown: `0.5 + 15·(HP/max HP)` seconds — a linear approximation of the
  published range.
- `ProjectileType::FrostBeam`: hazard 8×8, damage 64, 600 px/s, stops
  at tiles, Chilled 45 s; a 20% chance to additionally apply Frozen (1 s).
- `BuffKind::Chilled` (id 13) halves movement speed; `Frozen` (id 14)
  blocks control, like Stoned.
- Spawn: added to `SNOW_NIGHT` (Hardmode/Blizzard are not modeled).
- Sprites: `NPC_243` (15 frames, walk 0–11), `Projectile_257` (2×120,
  rotated by velocity).

## Limitations and open questions

- The NPC hitbox, Frost Beam speed/lifetime/collision are not confirmed.
- The shooting cooldown is simplified (linear formula without random spread).
- Blizzard, Hardmode and the "one Ice Golem" limit are not modeled.
- Attack frames 12–14 are not played separately.
