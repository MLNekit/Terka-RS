# Solar Riders (Sroller, Drakomire, Drakomire Rider)

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Sroller` (id 420), `Drakomire` (421),
`DrakomireRider` (422).

## Characteristics (Terraria NPC 417, 415, 416, Classic)

| parameter | Sroller (417) | Drakomire (415) | Rider (416) |
|---|---|---|---|
| Max Life | 700 | 800 | 800 |
| Contact damage | 80 (144 while spinning) | 55 | 80 |
| Defense | 34 (68 while spinning) | 32 | 28 |
| KB resist | 100% | 80% | 80% |

## Sroller

- Tortoise AI: walks toward the player, curls into a spiky ball and rolls;
  upon hitting a block it explodes with AoE contact damage; increased defense
  and damage while spinning.
- No coins; banner. Immune to Shimmering.
- Texture `NPC_417`: **56×72**, 15 frames (analyzed pixel by pixel).

## Drakomire

- Quadruped Fighter: rams and stops to fire a volley of three
  Solar Flare (damage 100; NPC 516, 1 HP, destroyed by a single hit).
  Cooldown 3–7.5 s (2 s after a hit), does not shoot when there are > 6 spheres.
- Texture `NPC_415`: **102×560**, 10 frames of 102×56 (by strips).

## Drakomire Rider

- A "Drakanian + Drakomire" pair: the rider and the mount are killed separately;
  if the Drakomire is killed first, the Drakanian receives full health.
- Texture `NPC_416`: **138×800**, 10 frames of 138×80 (by transparent rows).

## Spawn

- Solar Pillar zone: Sroller 9/56 (no limit), Drakomire 9/56 (max 2),
  Rider 9/56 (max 1).

## Implementation in the project

- `Npc::sroller`: 40×40 (provisional), 700 HP, damage 80, defense 34, KB 1.0,
  Tortoise AI.
- `Npc::drakomire`: 60×40 (provisional), 800 HP, damage 55, defense 32,
  KB 0.80, archer AI (Solar Flare is not registered as a separate hazard).
- `Npc::drakomire_rider`: 60×40 (provisional), 800 HP, damage 80, defense 28,
  KB 0.80, fighter AI; the rider link and healing are not implemented.

## Limitations and open questions

- Hitboxes are not published; the Sroller spin, Solar Flare, and the pair
  mechanic are documented but not modeled.
