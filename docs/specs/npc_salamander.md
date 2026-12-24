# Salamander

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Salamander` (internal id 182), `Ai::Salamander`,
`ProjectileType::PoisonSpit` (internal id 41).

## Variants

Original: NPC 498–506 — nine variants of one enemy differing **only
in palette** (texture alpha masks are identical; stats, hitbox, AI, biome and drops
are shared). The project implements one type with the base texture `NPC_498`:
the prototype's internal id space does not have to repeat 9 cosmetic ids.

## Stats (Classic)

| property | value | confidence |
|---|---|---|
| AI | Fighter AI | high |
| Max Life | 65 | high |
| Contact damage | 18 | high |
| Projectile damage | 14 | high |
| Defense | 10 | high |
| KB resist | 55% | high |
| Hitbox | 24×44 | high |
| Debuff | Poisoned (via projectile) | high |
| Coins | 1S 20C | high |

Drops: Rally 6.5%, Potato Chips 1.33%, Depth Meter 1.25%, Compass 1.23%.

## AI

- Fighter AI: walks, jumps, normal gravity and collision; **does not
  open doors**.
- Attack: on the ground with direct line of sight and distance **<190 px**
  starts a **70-tick** cycle; exactly one shot, at the **35th tick** (0.58 s).
- During the spit it stands still (speed ×0.5, then ×0.9/tick) and faces the target.
- Reset: jump/fall, taking a hit, or the end of the timer.
- Projectile speed **7 px/tick (420 px/s)**; aims at the player's center with
  an offset of −8 px, height lead, and ±12 px spread.
- Walking 60 px/s, acceleration 0.07 px/tick².

## Poison Spit (Projectile 572)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_572` → 16×16, **fully transparent** | measured |
| Hitbox | 10×10 | high |
| Speed | 420 px/s (set by the NPC) | high |
| Damage | 14 (Classic) | high |
| Gravity | none | high |
| Blocks | collides and is destroyed | high |
| Debuff | Poisoned, chance 66%, 2–4 s | high |
| Visuals | invisible: rendered as green dust (Dust 40) | high |

## Spawn

- Cavern, normal spawn; exclusivity of the Crawdad/Giant Shelly/
  Salamander trio: the world picks 2 of 3.
- In the underground branch: 1/3 for the trio table, 1/2 for the family, 1/3 for
  the variant → 1/18 for a specific variant.

## NPC texture

- `NPC_498..506`: sheets **40×594**, **11 frames 40×54** (1 column).
- Frames 0–7 — walking, 8–9 — spit, 10 — airborne.

## Implementation in the project

- `Npc::salamander`: 24×44, 65 HP, damage 18, defense 10, KB resist 0.55.
- `Ai::Salamander { jump_timer, attack_timer, fired }`: walking via
  `update_ground_fighter` (no doors); with the target within 190 px and in
  line of sight a 70-tick cycle starts; `take_ranged_attack` yields one
  shot in the middle of the cycle.
- `ProjectileType::PoisonSpit`: hazard 10×10, 420 px/s, damage 14,
  no gravity, collides with tiles, 2/3 chance of Poisoned for 3 s.
- Spawn: underground roster.
- Sprites: `NPC_498` (11 frames; walk 0–7, airborne 10), `Projectile_572`
  (invisible, as in the original).

## Limitations and open questions

- The other 8 palette variants are not represented by separate types.
- Spit frames 8–9 are not played as a separate animation.
- Dust (Dust 40) is not drawn.
- Exact coin drop variation by world progression is unconfirmed.
