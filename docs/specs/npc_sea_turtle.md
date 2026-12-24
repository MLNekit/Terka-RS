# Sea Turtle

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SeaTurtle` (internal id 370), shared `Ai::Swimmer`.

## Characteristics (Terraria NPC 625, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter (Aquatic), Ocean | high |
| AI | Passive AI (swims, slowly crawls) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 50% | high |

Cannot be caught with the Bug Net (no item, cage, or bait power) and drops nothing.

## Spawn

- Ocean. Chance, water depth, time of day, and limits are not published.

## Texture

- `NPC_625`: sheet **56×360**, **12 frames of 56×30** (boundaries by transparent rows).

## Implementation in the project

- `Npc::sea_turtle`: 30×18 (provisional), 5 HP, damage 0, defense 0,
  KB resist 0.50, `Ai::Swimmer`.
- Sprite: `NPC_625` (56×30, 12 frames).

## Limitations and open questions

- Ocean spawn is not modeled; catching is impossible in the original too.
