# Lightning Bug

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::LightningBug` (internal id 412), shared `Ai::Bird`.

## Stats (Terraria NPC 358, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, The Hallow at night | high |
| AI | Firefly AI (flies) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |
| Hitbox | 12×12 (secondary data) | high |

Caught with Bug Net; Lightning Bug in a Bottle; bait power 35; no drops.

## Spawn

- At night on the surface, on Hallowed grass (not in Graveyard, wind < 20 mph).
  Groups of 1–5, more often at new moon.

## Texture

- `NPC_358`: sheet **14×64**, **4 frames 14×16** (verified by rows).

## Implementation in the project

- `Npc::lightning_bug`: 12×12 (secondary data), 5 HP, damage 0, defense 0,
  `Ai::Bird`.
- Sprite: `NPC_358` (14×16, 4 frames).

## Limitations and open questions

- Spawn, catching and bait are not implemented.
