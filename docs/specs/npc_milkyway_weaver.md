# Milkyway Weaver

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::MilkywayWeaverHead/Body/Tail` (internal ids 405–407),
via `GameState::add_worm_chain`.

## Characteristics (Terraria NPC 402–404, Classic)

| segment | Life | Contact damage | Defense |
|---|---|---|---|
| Head (402) | 1200 | 80 | 10 |
| Body (403) | 1200 | 0 | 0 |
| Tail (404) | 1200 | 0 | 0 |

Only the head is vulnerable; the body and tail take no damage and deal none.
KB resist 100%. No coins; banner only. Immunities: Confused, Shimmering.

## AI

- Worm with no gravity or collisions, 10–14 freely connected segments,
  flies after the player in any position (unlike the Crawltipede).
- 1.4.4 cycle: ~5.42 s chase → ~4.58 s charge → summon the Stardust Pillar
  enemy → chase again.
- Expert/Master: stat scaling only.

## Spawn

- Stardust Pillar zone: 1/8 chance, no limit.

## Texture

- `NPC_402/403/404`: **20×18**, **20×18**, **20×22**, one frame each.

## Implementation in the project

- Head: 20×18, 1200 HP, damage 80, defense 10, no collision, `Ai::Flying`.
- Body/Tail: 1200 HP, damage 0, defense 0, `Ai::WormSegment`.
- Spawn: `add_worm_chain(MilkywayWeaverHead, MilkywayWeaverBody, Some(MilkywayWeaverTail), ...)`.
- Sprites: `NPC_402`, `NPC_403`, `NPC_404`.

## Limitations and open questions

- The charge/summon cycle and exact segment connections are not implemented;
  the hitbox is not published.
