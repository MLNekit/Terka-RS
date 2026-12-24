# Stylist

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Stylist` (internal id 352), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 353, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, hairdresser | high |
| AI | Passive AI (Stylish Scissors) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

Webbed Stylist (NPC 354) — the rescued form from a Spider Nest (Cavern).
On death, a 12.5% chance to drop Stylish Scissors.

## Shop and services

Hair Dyes (Depth 5G, Life 5G at 400 HP, Mana, Money 10G at 1 platinum,
Time, Team, Party 7G50S, Biome, Speed, Rainbow 15G, Martian/Twilight 30G),
Gentleman's Beard 5G, Hair Dye Remover 2G, Pretty Mirror 1G, pylons.
Haircut 10G, hair dye 2G (with the happiness multiplier). The project has none
of these items or services.

## Housing

- A valid house; Webbed Stylist is rescued first. Not modelled.

## Texture

- `NPC_353`: sheet **40×1288**, **23 frames 40×56** (1 column; 1288/56 = 23).

## Implementation in the project

- `Npc::stylist`: 24×40 (provisional), 250 HP, damage 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_353` (40×56, 23 frames).

## Limitations and open questions

- Webbed Stylist, haircut services and the shop are not implemented.
