# Skeleton Merchant

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SkeletonMerchant` (internal id 361), shared
`Ai::TownNpc`; **not included** in move-in (it is not a town NPC).

## Characteristics (Terraria NPC 453, Classic)

| property | value | confidence |
|---|---|---|
| Type | Merchant NPC in the Cavern, wandering | high |
| AI | Passive AI (Bone) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 30 | high |
| KB resist | 50% | high |

## Shop

The assortment changes at dawn and depends on the moon phase: boomerang 1G,
Umbrella 1G, Wand of Sparking 1G, Magic Dagger 50S, Step Stool 2G50S,
Aglet/Climbing Claws/Guide to Plant Fiber Cordage/Radar at 2G50S each, potions,
Bone Torch, arrows, counterweights 5G, skates 10G, Hardmode goods
(Gradient 20G, Yoyo Glove 50G, Magic String 1P, Slap Hand 25G,
Magic Lantern 10G). These items do not exist in the project, so the shop is empty.

## Appearance

- Randomly in the Cavern; despawns when it goes off-screen; does not occupy a house.
  Spawning is not modeled.

## Texture

- `NPC_453`: sheet **44×1456**, **26 frames of 44×56** (1 column; 1456/56 = 26).

## Implementation in the project

- `Npc::skeleton_merchant`: 24×40 (provisional), 250 HP, damage 10,
  defense 30, KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_453` (44×56, 26 frames).

## Limitations and open questions

- Spawn/despawn, moon-phase assortment, and the shop are not implemented.
