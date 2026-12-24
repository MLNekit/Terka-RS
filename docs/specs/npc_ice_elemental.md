# Ice Elemental and Frost Blast

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::IceElemental` (internal id 144), `Ai::IceElemental`,
`ProjectileType::FrostBlast` (internal id 31), `BuffKind::Frostburn`.

## Characteristics (Terraria NPC 169, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Hardmode | high |
| AI | Hovering AI | high |
| Max Life | 200 | high |
| Contact damage | 55 | high |
| Projectile damage | 90 | high |
| Defense | 20 | high |
| KB resist | 40% | high |
| Immunities | Poisoned, Frostburn, Confused, Frostbite, Bleeding, Hemorrhage | high |
| Hitbox | not published (22×54 in the implementation, from the texture frame) | unconfirmed |
| Drops | Ice Sickle 1%, Frost Staff 2% | high |
| Coins | 15S | high |

## AI

- Hovering AI: hovers above the ground (no higher than ~8 blocks), slowly moves toward
  the player, collides with blocks; no jumping.
- Attacks in melee and with the Frost Blast projectile.
- Cooldown, range, and the line-of-sight requirement are **not published**.
  In the implementation: 2 s, 600 px, line of sight required (hypotheses).

## Frost Blast (Projectile 128)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_128` → 16×16, 1 frame | measured |
| Damage | 90 (Classic) | high |
| Debuff | Frostburn, 1/3 chance, 6 s | high |
| Chilled/Frozen | does not apply | high |
| Blocks | does not pass through walls | high |
| Behavior | slow, glowing, not destroyed on hit (pierce) | high |
| Speed/gravity/lifetime | not published | unknown |

## Spawn

- Hardmode is required.
- Surface Snow — night only; underground Ice — at any time.
- Spawn weight and limit are not published.

## NPC texture

- `NPC_169`: sheet **22×216**, **4 frames of 22×54** (1 column).
- Frame semantics are unknown; probably a single hovering cycle. Timing
  is unknown.

## Implementation in the project

- `Npc::ice_elemental`: 22×54, 200 HP, damage 55, defense 20, KB resist 0.40.
- `Ai::IceElemental { attack_timer, aiming }`: hovering above the ground
  (3 tiles), horizontal chase at 80 px/s with 240 px/s² acceleration,
  firing when the target is within 600 px and in line of sight.
- `ProjectileType::FrostBlast`: hazard 12×12, damage 90, 240 px/s, no
  gravity, stops on tiles, 1/3 chance to apply Frostburn (6 s).
- `BuffKind::Frostburn` (id 7): damage over time −3 HP/s (like On Fire;
  the exact original rate is unconfirmed).
- Spawn: added to `SNOW_NIGHT` (Hardmode is not modeled).
- Sprites: `NPC_169` (4 frames, flight cycle 0–3), `Projectile_128`
  (16×16, no rotation).

## Limitations and open questions

- The NPC hitbox and the Frost Blast hitbox/speed/lifetime are unconfirmed.
- Projectile pierce is not implemented: the hazard disappears on hitting the player.
- Fire and animation timing is unconfirmed.
- Hardmode gating and underground Ice spawn are not modeled.
