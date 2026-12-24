# The Bride

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TheBride` (internal id 368), shared `Ai::Skeleton`.

## Stats (Terraria NPC 536, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Blood Moon/Graveyard | high |
| AI | Fighter AI | high |
| Max Life | 200 | high |
| Contact damage | 14 | high |
| Defense | 8 | high |
| KB resist | 50% | high |
| Hitbox | 18×40 (secondary data) | medium |
| Debuff | not documented | medium |
| Coins | 10S | high |

Drops: Wedding Veil and Wedding Dress (100%), Bloody Tear (20%),
banner after 10 kills. No projectiles.

## AI

- Like a regular zombie: walks toward the player, goes around obstacles, opens doors.
- No phases; timings are not published.
- Expert/Master: stat scaling.

## Spawn

- Rarely during a Blood Moon, very rarely in a Graveyard; the chance grows with
  negative luck. Weights are not published.

## Texture

- `NPC_536`: sheet **34×156**, **3 frames of 34×52** (verified via the alpha channel
  of System.Drawing; the report assumed 4×39).

## Project implementation

- `Npc::the_bride`: 18×40 (secondary data), 200 HP, damage 14, defense 8,
  KB resist 0.50.
- AI: reused `Ai::Skeleton`.
- Sprite: `NPC_536` (34×52, 3 frames).

## Limitations and open questions

- Spawn weights and the luck formula are not published; drops are not added.
