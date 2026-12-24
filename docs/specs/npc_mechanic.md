# Mechanic

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Mechanic` (internal id 345), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 124, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, wiring vendor | high |
| AI | Passive AI (Mechanic's Wrench) | high |
| Max Life | 250 | high |
| Damage | 11 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

Bound Mechanic (NPC 123) — the bound form in the Dungeon (Cavern and below),
released after Skeletron.

## Shop

Red/Blue/Green/Yellow Wrench 2G each, Wire Cutter 2G, Wire 5S, Lever 30S,
Switch 20S, Pressure Plates 50S, Teal Pressure Pad 2G, Booster Track 50S,
Actuator 10S, Teleporter 2G50S, Junction Box 2S, Pixel Box 2S,
Mechanical Ruler/Lens 1G, Engineering Helmet 1G, Wire Bulb 5G, timers
1G–2G, Mechanic's Rod 20G (requires Angler), Spectre Goggles 10G,
pylons.

## Housing

- A valid house; Bound Mechanic is rescued first (Skeletron). In the project
  Bound Mechanic is not implemented, housing happens via `update_town_npcs`.

## Texture

- `NPC_124`: sheet **40×1334**, **23 frames 40×58** (verified via the
  System.Drawing alpha channel: 23 strips with a 58 step).

## Implementation in the project

- `Npc::mechanic`: 24×40 (provisional), 250 HP, damage 11, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Shop: `MECHANIC_SHOP` (6 rows for items that already exist:
  Red/Blue/Green/Yellow Wrench 2G, Lever 30S, 1 Second Timer 1G).
- Sprite: `NPC_124` (40×58, 23 frames).

## Limitations and open questions

- Bound Mechanic and most of the goods are not implemented.
