# The Groom

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TheGroom` (internal id 366), shared `Ai::Skeleton`.

## Stats (Terraria NPC 53, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Blood Moon/Graveyard | high |
| AI | Fighter AI (like a zombie) | high |
| Max Life | 200 | high |
| Contact damage | 14 | high |
| Defense | 8 | high |
| KB resist | 50% | high |
| Hitbox | not published (18×40 in the project) | low |
| Debuff | none | medium |
| Coins | 10S | medium |

Drops: Top Hat (100%), Bloody Tear (20%), banner after 10 kills.
Immunity to Confused. No projectiles.

## AI

- Regular zombie Fighter: walks toward the player, jumps; during Blood Moon
  zombies can open doors. No phases.
- Speeds and timings are not published.
- Expert/Master: stat scaling and KB resist.

## Spawn

- Rarely during Blood Moon; very rarely in a Graveyard. The chance increases with
  negative luck. Weights are not published.

## Texture

- `NPC_53`: sheet **34×162**, **3 frames 34×54** (verified via the alpha channel
  System.Drawing: three stripes of 52 rows with a step of 54).

## Implementation in the project

- `Npc::the_groom`: 18×40 (provisionally), 200 HP, damage 14, defense 8,
  KB resist 0.50.
- AI: `Ai::Skeleton` reused.
- Sprite: `NPC_53` (34×54, 3 frames).

## Limitations and open questions

- Hitbox and spawn weights are not published; drops are not added.
