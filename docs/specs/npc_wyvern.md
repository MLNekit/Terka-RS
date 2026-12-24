# Wyvern

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: the server's segmented system (`GameState::add_wyvern`),
`NpcType::WyvernHead/Body/Tail`.

## Characteristics (Classic)

| property | value |
|---|---|
| Shared HP pool | 4000 |
| Head / body and tail damage | 80 / 40 |
| Head / body and tail defense | 10 / 20 |
| KB resist | 100% |
| Immunities | Confused |
| Liquids/lava | do not slow it, lava does not hurt |

## Segments

- Terraria NPC id: head 87, legs 88, bodies 89/90/91, tail 92.
- 15 in total: head, 2 "legs" (segments 3 and 10), 8–9 bodies, a tail of the last 3 segments.
- One shared pool per individual; drops and kill count from the head.

## Movement

- Worm AI: flies through blocks, no gravity, pursues the player.
- If the player goes underground, it turns around and eventually despawns.
- Speed ~56 mph (≈657 px/s) per the wiki's measurement; exact constants are not published.

## Spawn and drops

- Space (high layer), Hardmode only, not in the Dungeon; no town NPC nearby,
  no safe wall at the player's center.
- Drops: Soul of Flight 5–10 (100%), Kite 4% in strong wind, coins,
  banner.

## Textures

| NPC | file | canvas | content | frames |
|---|---|---|---|---|
| 87 head | NPC_87 | 76×156 | 36×100 | 1 |
| 88 legs | NPC_88 | 76×156 | 54×50 | 1 |
| 89 body | NPC_89 | 76×156 | 32×44 | 1 |
| 90 body 2 | NPC_90 | 76×156 | 28×44 | 1 |
| 91 body 3 | NPC_91 | 76×156 | 24×44 | 1 |
| 92 tail | NPC_92 | 76×156 | 18×96 | 1 |

## Implementation

- `NpcType::WyvernHead/Body/Tail = 134/135/136`; hitboxes based on visible
  content (36×100, 32×44, 18×96) — preliminary; no collision.
- `add_wyvern`: head, 13 bodies, and tail via `add_worm_chain` (shared pool);
  the head flies toward the target through blocks.
- The server's underground spawn table (Space as a layer is not modeled).
- Verified: `a_wyvern_spawns_as_a_chain_with_a_tail` (15 NPCs, one tail);
  workspace tests and clippy are green.

## Limitations

- The "legs" (NPC 88) and the three body variants are not modeled: the chain uses one
  body type.
- Hitboxes and exact Worm AI constants are unconfirmed.
