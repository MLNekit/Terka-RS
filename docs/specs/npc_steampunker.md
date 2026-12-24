# Steampunker

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Steampunker` (internal id 346), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 178, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, vendor, Hardmode condition | high |
| AI | Passive AI (High Velocity Bullet) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

## Shop

Clentaminator 2P, Steampunk costume 1G50S, Jetpack 40G, Steampunk Wings 3P,
Static Hook 50G, Logic Gates 2G, Conveyor Belts 5S, Blend-O-Matic 10G,
themed stations 10G, Solutions 15S (Green/Purple/Red/Blue), Cog 7S,
pylons. Of these, only Dark Blue Solution (Truffle) is registered in the project,
so the shop is empty.

## Move-in

- A valid house and defeating a mechanical boss (not modeled;
  the registry's Hardmode flag is used).

## Texture

- `NPC_178`: sheet **40×1334**, **23 frames of 40×58** (the same size as the Mechanic,
  where the frame step was verified via the alpha channel).

## Implementation in the project

- `Npc::steampunker`: 24×40 (provisional), 250 HP, damage 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`, move-in via `update_town_npcs`.
- Sprite: `NPC_178` (40×58, 23 frames).

## Limitations and open questions

- The shop and the move-in condition are not implemented.
