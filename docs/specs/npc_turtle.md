# Turtle

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Turtle` (internal id 438), shared `Ai::Critter`.

## Stats (Terraria NPC 616, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, Forest, day, ponds | high |
| AI | Passive AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 50% | high |
| Hitbox | 22×20 (secondary data) | high |

Caught with a Bug Net; Turtle Cage; not used as bait. Do not confuse
with Jungle Turtle (617) and Sea Turtle (625).

## Spawn

- Forest on the surface during the day, in water: a pond is required with depth ≥ 2 tiles
  with grass/mowed grass on the bottom. A statue yields uncatchable ones.

## Texture

- `NPC_616`: sheet **50×364**, **14 frames 50×26** (1 column; 364 = 14 × 26).

## Implementation in the project

- `Npc::turtle`: 22×20 (secondary data), 5 HP, damage 0, defense 0,
  KB resist 0.50, `Ai::Critter`.
- Sprite: `NPC_616` (50×26, 14 frames).

## Limitations and open questions

- Spawning and catching are not implemented.
