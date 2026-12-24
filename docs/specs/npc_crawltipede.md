# Crawltipede

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::CrawltipedeHead/Body/Tail` (internal ids 384–386),
via `GameState::add_worm_chain`.

## Stats (Terraria NPC 412–414, Classic)

| segment | Life | Contact damage | Defense |
|---|---|---|---|
| Head (412) | 10000 | 120 | 1000 |
| Body (413) | 10000 | 80 | 1000 |
| Tail (414) | 10000 | 50 | 0 |

Shared health pool of the worm; the tail is the only vulnerable part and takes
**×10 damage**. KB resist is contradictory across sources (100% vs 0).
No coins; banner only. Immunities: Confused, Shimmering.

## AI

- Worm AI without gravity or collisions, 31 segments. Targets only a **player
  in the air** (rectangle 5×16 tiles), ignores players on the ground.
- Very high speed and sharp turns.
- Expert/Master: stat scaling.

## Spawn

- Solar Pillar zone: chance 1/7, maximum 1.

## Texture

- `NPC_412/413/414`: **44×60** each, one frame.

## Implementation in the project

- Head: 20×20, 10000 HP, damage 120, defense 1000, no collision, `Ai::Flying`.
- Body: 20×20, 10000 HP, damage 80, defense 1000, `Ai::WormSegment`.
- Tail: 20×20, 10000 HP, damage 50, defense 0, `Ai::WormSegment`; in
  `take_damage` any damage is multiplied by 10 for the tail.
- Spawn: `add_worm_chain(CrawltipedeHead, CrawltipedeBody, Some(CrawltipedeTail), ...)`.
- Sprites: `NPC_412/413/414` (44×60, 1 frame).

## Limitations and open questions

- Head/body invulnerability is modeled with defense 1000 rather than full
  immunity.
- Targeting only a player in the air is not implemented: the worm follows
  the player always.
