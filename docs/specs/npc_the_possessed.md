# The Possessed

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Possessed` (internal id 236), `Ai::Climber`.

## Characteristics (Terraria NPC 469, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Solar Eclipse, Hardmode | high |
| AI | Fighter AI + wall climbing ("spider-type") | high |
| Max Life | 600 | high |
| Contact damage | 68 | high |
| Defense | 28 | high |
| KB resist | 55% | high |
| Hitbox | not published (18×40 in the implementation) | unconfirmed |
| Debuff | applies none (itself immune to Confused) | high |
| Coins | 13S | high |

Drops: Steak 1%, painting `This Is Getting Out Of Hand` 1.67%, banner
(25 kills). First appeared in 1.3.0.1.

## AI

- On the ground — regular Fighter AI: walks toward the player, jumps over obstacles,
  opens doors.
- Can climb onto background walls and move along them like a spider; on a wall
  it is immune to knockback and faster (≈23 mph plus 1 mph for every 3.75
  tiles of distance — secondary data).
- Ground speed ≈17 mph (secondary data).
- No attacks of its own: contact damage only. No projectiles.
- Expert/Master: stat scaling only and KB resist 60/64%.

## Spawn

- Solar Eclipse, surface, Hardmode (after at least one mechanical
  boss).
- Belongs to the group that appears even before all three mech bosses are killed.
- Spawn weight and limits are not published.

## Texture

- `NPC_469`: sheet **52×720**, **12 frames of 52×60** (1 column) — measured
  by decoding `NPC_469.xnb`.
- 2×2 pixel duplication (effective frame 26×30).
- Frames 2–5 (arms raised) are presumably wall climbing (the wiki has
  a 4-frame "wall" gif), the rest are walking (7 frames). Semantics
  are unconfirmed.

## Implementation in the project

- `Npc::possessed`: 18×40 (provisional), 600 HP, damage 68, defense 28,
  KB resist 0.55.
- `Ai::Climber`: on the ground — fighter (`POSSESSED_FIGHTER`, 200 px/s),
  on a background wall — climbing toward the target at `CLIMB_SPEED`, like spiders.
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Possessed)` = true;
  the gate on mechanical bosses is not modeled.
- Sprite: `NPC_469` (52×60, 12 frames).

## Limitations and open questions

- Hitbox is not published.
- Speeds are taken from secondary data; internal movement constants
  are not published.
- Knockback immunity on walls is not implemented separately.
- Animation frame semantics are unconfirmed.
- Spawn weight and limits are not published.
