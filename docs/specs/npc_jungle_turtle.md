# Jungle Turtle

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::JungleTurtle` (internal id 414), shared `Ai::Critter`.

## Stats (Terraria NPC 617, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, Jungle | high |
| AI | Passive AI (crawls, swims) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 50% | high |
| Hitbox | 22×20 (secondary data) | high |

Caught with Bug Net; Jungle Turtle Cage; not used as bait; sells for 10S.
Statue gives uncatchable ones.

## Spawn

- Jungle surface, in or near water, at any time of day.
  Exact weights are not published.

## Texture

- `NPC_617`: sheet **50×364**, **7 frames 50×52** (364 = 7 × 52).

## Implementation in the project

- `Npc::jungle_turtle`: 22×20 (secondary data), 5 HP, damage 0, defense 0,
  KB resist 0.50, `Ai::Critter`.
- Sprite: `NPC_617` (50×52, 7 frames).

## Limitations and open questions

- Spawn and catching are not implemented.
