# Bird

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Bird` (internal id 362), new `Ai::Bird`.

## Stats (Terraria NPC 74, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter (passive; hostile with negative luck) | high |
| AI | Bird AI: sits, flies away when approached | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 20% | high |

Variants: Blue Jay (297), Cardinal (298), Gold Bird (442, 1/400).
Caught with Bug Net; Bird Cage; not used as bait. Drops: Bird Banner.

## Spawn

- Forest/Snow/Hallow, surface, daytime; also when shaking trees
  and from a statue (cannot be caught). Exact weights are not published.

## Texture

- `NPC_74`: sheet **30×120**, **4 frames of 30×30** (1 column; inferred from size).

## Project implementation

- `Npc::bird`: 20×20 (provisional), 5 HP, damage 0, defense 0, KB resist 0.20.
- `Ai::Bird { timer }`: hovers in place, and when a player is within 10 tiles
  it flies upward away from them.
- Spawn: `FOREST_DAY` (4 entries).
- Sprite: `NPC_74` (30×30, 4 frames).

## Limitations and open questions

- Catching, cages, golden variants and exact spawn chances are not implemented.
