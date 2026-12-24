# Duck

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Duck` (internal id 436), shared `Ai::Critter`.

## Stats (Terraria NPC 362–365, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, surface, water bodies | high |
| AI | Passive AI (ground) / Duck AI (flying) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |
| Hitbox | 22×26 (ground), 28×22 (flying) | high |

Variants: Mallard Duck (362/363), White Duck (364/365). Caught with a Bug Net;
Duck Cage; not usable as bait; sells for 7S 50C.

## Spawn

- The middle three thirds of the above-ground world or near an NPC's house when water
  is present; appears only in water bodies. The limit is not published.

## Texture

- `NPC_362`–`NPC_365`: sheets **52×600**, **15 frames 52×40**
  (ground and flying variants share a sheet in pairs).

## Implementation in the project

- `Npc::duck`: 22×26 (secondary data), 5 HP, damage 0, defense 0,
  `Ai::Critter`.
- Sprite: `NPC_362` (52×40, 15 frames).

## Limitations and open questions

- Switching between the ground/flying form and the other color variants
  are not implemented.
