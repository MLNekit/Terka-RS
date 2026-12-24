# Zoologist

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Zoologist` (internal id 357), shared `Ai::TownNpc`.

## Stats (Terraria NPC 633, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, animal goods vendor | high |
| AI | Passive AI (Strike) | high |
| Max Life | 250 | high |
| Damage | 15 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

During a full moon and Blood Moon she turns into a werefox until 4:30 (visually,
with no gameplay differences except the attack color).

## Shop

The assortment depends on Bestiary progress: Guide to Critter Companionship
5G, pet licenses 5G, Squirrel Hook 2G, Leather Whip 5G, Koi Kite 2G,
Critter Shampoo 10G, Mollusk Whistle 20G, saddles 25G, Jousting Lance 6G,
Digging Molecart 50G, Rabbit Perch 15G, globes 3G, Lightning Carrot 50G,
Ball O' Fuse Wire 50G, Universal Pylon 1P (Bestiary 100%), ears/tails 3G,
pylons. These items and the Bestiary do not exist in the project, so the shop is empty.

## Move-in

- A valid house and Bestiary ≥ 10% (not modeled).

## Texture

- `NPC_633`: sheet **42×1334**, **23 frames 42×58** (verified via transparent
  rows). Alt-1/Alt-2 — werefox form, Credits — human.

## Implementation in the project

- `Npc::zoologist`: 24×40 (provisionally), 250 HP, damage 15, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_633` (42×58, 23 frames).

## Limitations and open questions

- Bestiary, transformation, the shop and the move-in condition are not implemented.
