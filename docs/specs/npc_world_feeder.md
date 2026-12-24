# World Feeder

Status: research (public wiki + 1.4.6.2 installation read-only).
Implementation: server segment system (`GameState::add_world_feeder`),
`NpcType::WorldFeederHead/Body/Tail`.

## Stats

| property | value |
|---|---|
| Shared HP pool (Classic/Expert/Master) | 500 / 1000 / 1500 |
| Head / body / tail damage | 70 / 55 / 40 (Classic) |
| Head / body / tail defense | 36 / 40 / 44 |
| KB resist | 100% |
| Immunities | Confused, knockback; liquids, including lava |

## Segments

- Terraria NPC id: head 98, body 99, tail 100.
- 22–27 total (head + 20–25 bodies + tail); in the implementation 25.
- A single pool per worm; at 0 all die; drops from the head.

## Movement

- Worm AI: passes through blocks, no normal gravity, chases the player.
- Exact speed/acceleration not published.

## Spawn and drops

- The Corruption / Underground Corruption, **Hardmode only**, with no depth or
  time-of-day restriction; in Hardmode 75% of spawns instead of Devourer.
- Drops: coins, Cursed Flame 100% (2–5), Meat Grinder 0.5%,
  Eater Of Life 0.5%, Monster Meat 0.07%, Kite 4% in strong wind.

## Textures

| NPC | file | canvas | content | frames |
|---|---|---|---|---|
| 98 head | NPC_98 | 34×48 | 34×38 | 1 |
| 99 body | NPC_99 | 34×48 | 26×26 | 1 |
| 100 tail | NPC_100 | 34×48 | 22×32 | 1 |

## Implementation

- `Npc::world_feeder_head/body/tail`: hitboxes by visible content (34×38,
  26×26, 22×32) — preliminary; no collision.
- `add_world_feeder`: head, 23 bodies and tail via `add_worm_chain`
  (shared pool), the head flies toward the target through blocks.
- The `MAX_WORM_SEGMENTS` ceiling is raised from 10 to 26 for long worms.
- Server underground spawn table (Corruption and Hardmode not modeled).
- Verified: `a_world_feeder_spawns_as_a_long_chain` (25 NPCs, one tail),
  updated underground spawn roster; workspace tests and clippy green.
