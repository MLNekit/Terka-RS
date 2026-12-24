# Wandering Eye Fish

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::WanderingEyeFish` (internal id 278), shared `Ai::Flying`.

## Stats (Terraria NPC 587, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying, Aquatic), Blood Moon | high |
| AI | Flying Fish AI (style 44) | high |
| Max Life | 300 | high |
| Contact damage | 35 | high |
| Defense | 18 | high |
| KB resist | 100% | high |
| Hitbox | 32×18 (secondary wiki module data) | medium |
| Debuff | not documented | medium |
| Coins | 10S | high |

Drops: Chum Bucket 4–6 (50%), Vampire Frog Staff 12.5%, Blood Rain Bow
12.5%, Chum Caster 12.5%, Money Trough 6.67%, Bloody Tear 4%; banner after
50 kills. Immune to Confused.

## AI

- Flying Fish AI: flies straight at the player; very fast, but with a limited
  turning radius (wiki tip: circle around it).
- Does not receive knockback; can enter water, but slows down underwater.
- The wiki describes no separate phases or timings.
- Expert/Master: stat scaling only.
- No projectiles.

## Spawn

- Fishing in water during a Blood Moon: 1/6 chance of an enemy instead of a fish (1/3
  with Chum Caster); in pre-Hardmode Zombie Merman and Wandering Eye Fish are 50% each.

## Texture

- `NPC_587`: sheet **40×128**, **4 frames of 40×32** (1 column) — measured by
  decoding.

## Implementation in the project

- `Npc::wandering_eye_fish`: 32×18 (secondary data), 300 HP, damage 35,
  defense 18, KB resist 1.0.
- AI: shared `Ai::Flying` (direct flight to the target with collision); the limited
  turning radius is not implemented.
- Spawn: added to `BLOOD_MOON` (fishing is not modeled); the Blood Moon
  test is extended with id 278.
- Sprite: `NPC_587` (40×32, 4 frames).

## Limitations and open questions

- The hitbox is secondary.
- The limited turning radius and water slowdown are not implemented.
- Speed and timings are not published.
- Fishing is not modeled.
- The animation frame semantics are not confirmed.
