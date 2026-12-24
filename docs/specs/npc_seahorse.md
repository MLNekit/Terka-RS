# Seahorse

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Seahorse` (internal id 373), shared `Ai::Swimmer`.

## Stats (Terraria NPC 626, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter (Aquatic), Ocean | high |
| AI | Seahorse AI (darts in water) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Gold Seahorse — NPC 627 (1/400). Caught with Bug Net; Seahorse Cage;
not used as bait; sells for 15 silver.

## Spawn

- Ocean, in water. Weight and cap are not published.

## Texture

- `NPC_626`: sheet **20×132**, **6 frames of 20×22** (empty rows every 22).

## Project implementation

- `Npc::seahorse`: 14×18 (provisional), 5 HP, damage 0, defense 0,
  `Ai::Swimmer`.
- Sprite: `NPC_626` (20×22, 6 frames).

## Limitations and open questions

- Spawning, catching and the golden variant are not implemented.
