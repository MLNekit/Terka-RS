# Firefly

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Firefly` (internal id 415), shared `Ai::Bird`.

## Stats (Terraria NPC 355, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, forest surface at night | high |
| AI | Firefly AI (flies) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |
| Hitbox | 10×10 (secondary data) | high |

Caught with Bug Net; Firefly in a Bottle; bait power 20; no drops.

## Spawn

- At night on the surface (not in Graveyard, wind < 20 mph), on regular/sloped
  grass. Groups of 1–5, parameters are recalculated at each sunset.
  More common at new moon. A statue yields uncatchable ones.

## Texture

- `NPC_355`: sheet **10×64**, **4 frames 10×8** (step 16, verified by pixels).

## Implementation in the project

- `Npc::firefly`: 10×10 (secondary data), 5 HP, damage 0, defense 0,
  `Ai::Bird`.
- Sprite: `NPC_355` (10×8, 4 frames).

## Limitations and open questions

- Spawning, catching and bait are not implemented.
