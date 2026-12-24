# Zombie Merman

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::ZombieMerman` (internal id 275), `Ai::ZombieMerman`.

## Characteristics (Terraria NPC 586, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Undead, Aquatic), Blood Moon | high |
| AI | Fighter AI | high |
| Max Life | 400 | high |
| Contact damage | 40 | high |
| Defense | 20 | high |
| KB resist | 100% | high |
| Hitbox | not published (18×40 in the implementation) | not confirmed |
| Debuff | not documented | medium |
| Coins | 10S | medium |

Drops: Chum Bucket 4–6 (50%), Vampire Frog Staff 12.5%, Chum Caster 12.5%,
Blood Rain Bow 12.5%, Money Trough 6.67%, Bloody Tear 4%; banner after
25 kills. Immunities: Bleeding, Hemorrhage, Poisoned.

## AI

- Fighter AI: walks slowly but is very mobile in liquids and leaps high
  out of water; during a Blood Moon it opens doors.
- Walking speed grows as HP is lost: ≈8 mph at full, ≈17 mph at 50%,
  up to ≈28 mph when nearly dead; swimming ≈26 mph regardless of HP.
- Timings and jump parameters are not published.
- Expert/Master: only stat scaling.
- No projectiles.

## Spawn

- Fishing in water during a Blood Moon: 1/6 chance of an enemy instead of a fish (1/3
  with Chum Caster); in pre-Hardmode only Zombie Merman and Wandering Eye Fish,
  at 50% each.

## Texture

- `NPC_586`: sheet **60×840** — measured by decoding.
- The frame split is not confirmed: probably 14 frames 60×60 (hypothesis).

## Implementation in the project

- `Npc::zombie_merman`: 18×40 (provisional), 400 HP, damage 40, defense 20,
  KB resist 1.0.
- `Ai::ZombieMerman { jump_timer }`: `update_fighter` with a dynamic spec
  `96 + 240·(1 − HP/max)` px/s (8→28 mph); swimming is not implemented separately.
- Spawn: added to `BLOOD_MOON` (fishing is not modelled, the blood moon table
  replaces it); the blood moon test was extended with id 275.
- Sprite: `NPC_586` (60×60, 14 frames — hypothesis).

## Limitations and open questions

- Hitbox is not published.
- The frame split of the texture is not confirmed.
- Swimming is not implemented separately.
- Fishing is not modelled.
- Coins and drops are not implemented.
