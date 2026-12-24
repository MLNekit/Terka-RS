# Sand Slime

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SandSlime` (internal id 426), shared `Ai::Slime`.

## Characteristics (Terraria NPC 537, Classic)

| property | value | confidence |
|---|---|---|
| Type | Slime, Underground Desert, pre-Hardmode | high |
| AI | Slime AI | high |
| Max Life | 50 | high |
| Contact damage | 15 | high |
| Defense | 5 | high |
| KB resist | 30% | high |
| Hitbox | not published (24×18 in the project) | low |

Coins 75C. Drops: Gel 2–3 (100%), Slime Staff 0.013%, banner.
Immunities: Bleeding, Hemorrhage, Poisoned. Royal Gel makes it passive.

## AI

- Regular Slime AI: the "2 regular jumps + high jump" cycle, cooldowns 2 and 3.33 s
  (secondary data from the code).
- Expert/Master: stat scaling and KB resist.

## Spawn

- Underground Desert; effective NPC count 2. Weight is not published.

## Texture

- `NPC_537`: sheet **38×84**, **2 frames 38×42** (overlay frames).

## Implementation in the project

- `Npc::sand_slime`: 24×18 (provisional), 50 HP, damage 15, defense 5,
  KB resist 0.30, `Ai::Slime`.
- Sprite: `NPC_537` (38×42, 2 frames).

## Limitations and open questions

- Hitbox and spawn weight are not published; Gel/Slime Staff are not added.
