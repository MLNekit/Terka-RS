# Mouse

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Mouse` (internal id 364), shared `Ai::Critter`.

## Stats (Terraria NPC 300, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter | high |
| AI | Passive AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Gold Mouse — NPC 447 (1/400). Caught with Bug Net; Mouse Cage cage;
not used as bait. Enemies do not attack mice.

## Spawn

- Underground/Cavern, except Ice, Crimson, Corruption, Jungle, Hallow;
  more often near unsafe Living Wood Walls; town NPCs reduce spawns.

## Texture

- `NPC_300`: sheet **20×96**, **6 frames 20×16** (inferred from proportions).

## Implementation in the project

- `Npc::mouse`: 16×12 (provisional), 5 HP, damage 0, defense 0.
- AI: shared `Ai::Critter`.
- Sprite: `NPC_300` (20×16, 6 frames).

## Limitations and open questions

- Spawn, catching and the golden variant are not implemented.
