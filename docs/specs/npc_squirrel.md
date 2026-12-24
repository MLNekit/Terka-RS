# Squirrel

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Squirrel` (internal id 363), shared `Ai::Critter`.

## Characteristics (Terraria NPC 299, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter | high |
| AI | Passive AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Variants: Red Squirrel (538), Gold Squirrel (539, 1/400).
Caught with the Bug Net; cage: Squirrel Cage; not used as bait.

## Spawn

- Forest, and when shaking Forest/Pearlwood trees; not caught from a statue.
  Limits are not published.

## Texture

- `NPC_299`: sheet **50×192**, **6 frames 50×32** (by transparent rows).

## Implementation in the project

- `Npc::squirrel`: 20×16 (provisional), 5 HP, damage 0, defense 0.
- AI: shared `Ai::Critter`.
- Spawn: `FOREST_DAY`.
- Sprite: `NPC_299` (50×32, 6 frames).

## Limitations and open questions

- Catching, cages and the golden variant are not implemented.
