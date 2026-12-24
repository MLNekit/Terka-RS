# Santa Claus

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SantaClaus` (internal id 358), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 142, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, merchant, Hardmode | high |
| AI | Passive AI (Christmas Ornament) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

## Shop

Santa costume 15G each, Christmas Tree 25S, lights/toppers/garlands 5S each,
pylons (39 items). In the project these items are absent, the shop is empty.

## Move-in

- Valid house, defeated Frost Legion and an active Christmas season
  (December 15–31 or the day after the 15th Frost Moon wave); after the season he dies
  at dawn. The calendar and Frost Legion are not modelled.

## Texture

- `NPC_142`: sheet **42×1400**, **25 frames 42×56** (checked against the
  System.Drawing alpha channel: 25 strips with a step of 56).

## Implementation in the project

- `Npc::santa_claus`: 24×40 (provisional), 250 HP, damage 10, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_142` (42×56, 25 frames).

## Limitations and open questions

- The season, Frost Legion, shop and move-in condition are not implemented.
