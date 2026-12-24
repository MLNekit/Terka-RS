# Golfer

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Golfer` (internal id 355), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 588, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, golf goods vendor | high |
| AI | Passive AI (Golf Ball) | high |
| Max Life | 250 | high |
| Damage | 10 | high |
| Defense | 15 | high |
| KB resist | 50% | high |
| Hitbox | 18×40 (published) | high |

Golfer Rescue (NPC 589) — the rescueable form in the Underground Desert.

## Shop

Worn Golf Clubs 10S, Pin Flags 20S, Golf Tee/Ball/Cup 1G, Golf Whistle
10G, Country Club set 2G50S, Lawn Mower 1G, and as the golf score grows:
clubs 1G–25G, trophies, paintings, Golf Cart Keys 50G. The project has none
of these items, so the shop is empty.

## Housing

- A valid house; Golfer Rescue is rescued from the Underground Desert first.
  Not modelled.

## Texture

- `NPC_588`: sheet **42×1400**, **25 frames 42×56** (verified via the
  System.Drawing alpha channel: 25 strips with a 56 step, not 35×40).

## Implementation in the project

- `Npc::golfer`: 18×40 (the published hitbox), 250 HP, damage 10,
  defense 15, KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_588` (42×56, 25 frames).

## Limitations and open questions

- Golf, the shop and the rescueable Golfer Rescue are not implemented.
