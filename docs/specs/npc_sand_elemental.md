# Sand Elemental and Ancient Storm

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SandElemental` (internal id 174),
`Ai::SandElemental { attack_timer }`, `ProjectileType::AncientStorm`
(internal id 36).

## Stats (Terraria NPC 541, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Hardmode | high |
| AI | Sand Elemental AI (aiStyle 102, unique) | high |
| Max Life | 5000 | high |
| Contact damage | 40 | high |
| Tornado damage | 60 | high |
| Defense | 30 | high |
| KB resist | 95% (>50% HP), 100% at ≤50% | high |
| Hitbox | 30×76 | high (data module) |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Drops | Forbidden Fragment 100% | high |
| Coins | 1G 50S | high |

## AI

- Flies toward the player along a non-linear path; does not pass through blocks.
- Speed increases as HP drops.
- Periodically summons **3 Ancient Storm** at random points around the player.
- No explicit phases (the only change at ≤50% HP is KB resist 100%).
- Summon timings and cooldown are not published; since 1.4.5.7 there is an
  attack range limit.

## Ancient Storm (Projectile 657 hostile)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_657` → 60×60 (visual 30×30, stretched 2×) | measured |
| Hitbox | 10×10 | high |
| Damage | 60 | high |
| AI | 127 | high |
| Lifetime | 5 s (stays in place) | high |
| penetrate | −1 | high |
| Debuff | not documented | unknown |

There is also `Projectile_658` Ancient Storm Mark (72×72, hitbox 14×14) —
presumably a telegraph of the spawn point; not used in the implementation.

## Spawn

- Hardmode, Desert during a Sandstorm.
- Chance ~1/20; requires a valid sand block and ≥40 sand tiles nearby.
- Only one Sand Elemental at a time.

## NPC texture

- `NPC_541`: sheet **78×1586**, **13 frames of 78×122** (1 column).
- Usable area ~76×110; frame semantics are undefined.

## Project implementation

- `Npc::sand_elemental`: 30×76, 5000 HP, damage 40, defense 30, KB resist 0.95.
- `Ai::SandElemental { attack_timer }`: flight toward the target with smoothing,
  speed `100 + 150·(1 − HP/max)`, tile collision and bouncing.
- `ProjectileType::AncientStorm`: hazard 10×10, damage 60, stationary,
  lifetime 5 s, sprite `Projectile_657` (60×60).
- Attack (`take_ranged_attack`) every 4 s: the server creates 3 tornadoes around
  the player's position with a random spread of ±80/±60 px.
- Spawn: added to `DESERT_DAY` and `DESERT_NIGHT` (Hardmode and Sandstorm
  are not modeled).
- NPC sprite: `NPC_541`, frame 78×122, 13 frames.

## Limitations and open questions

- Exact summon timings, attack range and tornado point selection are
  unconfirmed.
- Tornado damage periodicity and i-frames are not modeled: the hazard
  deals damage once.
- Ancient Storm Mark (658) is not reproduced.
- Sandstorm, Hardmode and the "one Sand Elemental" limit are not modeled.
- The semantics of the 13 NPC frames is unconfirmed.
