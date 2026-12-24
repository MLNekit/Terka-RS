# Dolphin

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Dolphin` (internal id 371), shared `Ai::Swimmer`.

## Characteristics (Terraria NPC 615, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter (Aquatic), Ocean | high |
| AI | Swimming AI (swims, leaps above water) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 50% | high |

Cannot be caught with the Bug Net (no item, cage or bait power), no drops.

## Spawn

- Ocean. Chance, water depth and limits are not published.

## Texture

- `NPC_615`: sheet **66×210**, **5 frames 66×42** (210/42 = 5).

## Implementation in the project

- `Npc::dolphin`: 40×20 (provisional), 5 HP, damage 0, defense 0,
  KB resist 0.50, `Ai::Swimmer`.
- Sprite: `NPC_615` (66×42, 5 frames).

## Limitations and open questions

- Spawning in the Ocean and leaping above water are not modelled.
