# Witch Doctor

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::WitchDoctor` (internal id 349), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 228, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, merchant, Lihzahrd | high |
| AI | Passive AI (Poison Dart) | high |
| Max Life | 250 | high |
| Damage | 20 (Poison Dart) | high |
| Defense | 15 | high |
| KB resist | 50% | high |

## Shop

Imbuing Station 7G, Blowgun 5G, Water Fountains 4G, Cauldron 1G50S
(Halloween), Tiki Totem 2P (Jungle, Hardmode), Leaf Wings 1P50G (after
Plantera), Vial of Venom 15S, Tiki Armor 50G, Pygmy Necklace 20G (night),
Hercules Beetle 40G, Bewitching Table 10G (requires Wizard), pylons.
In the project these items are absent, the shop is empty.

## Move-in

- Valid house and victory over Queen Bee (no boss-kill tracker is kept).

## Texture

- `NPC_228`: sheet **50×1456**, **26 frames 50×56** (checked against the
  System.Drawing alpha channel: 26 strips with a step of 56).

## Implementation in the project

- `Npc::witch_doctor`: 24×40 (provisional), 250 HP, damage 20, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_228` (50×56, 26 frames).

## Limitations and open questions

- The shop, Poison Dart and the move-in condition are not implemented.
