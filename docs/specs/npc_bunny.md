# Bunny (critter)

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::bunny`, `Ai::Critter`.

## Characteristics (Terraria NPC 46)

| property | value |
|---|---|
| AI | Passive AI (style 7) |
| Max Life | 5 |
| Contact damage | 0 |
| Defense | 0 |
| KB resist | 0% (full knockback) |
| Hitbox | 18×20 |
| Gravity / collision | yes / yes |
| Catch | Bug Net → Bunny item (2019), sells for 5 silver |
| Banner | Bunny Banner for 50 kills |

## AI

- Walks and jumps semi-randomly, jumps over pits, takes knockback.
- Exact jump speed/height and deliberate fleeing are not publicly described.
- Despawn: starting timer 15.62 s, resets while the player is in the Timer region
  (120×75 tiles + hitbox); disappears instantly outside the Active region 504×315.

## Variants

Gold Bunny (443, 1/400), Slimed/Xmas/Party Bunny (seasonal), Corrupt Bunny
(47, Blood Moon), Vicious Bunny (464), Explosive Bunny (614, explodes),
Gem Bunnies (646–652). Squirrel (299) and Bird (74) are related critters.

## Spawn and drops

- Surface, day (4:30–19:29), on grass/snow/ice; not Graveyard and not water.
- Base spawn rate Surface Day 1/600 per tick, max spawns 5; Bunny is the
  pool fallback at 1/1. No coin drops.

## Texture

- NPC_46, 48×280, 7 frames of 48×40 (1 column).
- "Jump/run/idle" frame semantics are unconfirmed.

## Implementation

- `NpcType::Bunny = 137`, 18×20, 5 HP, 0 damage, `Ai::Critter { timer }`:
  jumps on the ground, flees away from the player when closer than 8 tiles.
- NPC_46 sheet (7 frames), daytime forest spawn table.
- Verified: `the_bunny_is_harmless_and_flees` (0 contact damage, 5 HP,
  flees from the player); workspace tests and clippy are green.

## Limitations

- Exact jump/flee parameters are unconfirmed (the implementation is deterministic).
- Despawn timer is not implemented.
- Variants (Gold/Corrupt/Explosive, etc.) are not added.
