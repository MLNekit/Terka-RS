# Devourer

Status: research (public wiki + install 1.4.6.2 read-only).
Implementation: the server's segmented system (`GameState::add_devourer`),
`NpcType::DevourerHead/Body/Tail`.

## Stats (Classic)

| property | value |
|---|---|
| Shared HP pool | 100 |
| Head / body / tail damage | 31 / 16 / 13 |
| Head / body / tail defense | 2 / 6 / 10 |
| KB resist | 100% |
| Immunities | Confused, knockback; liquids and lava do not affect it |

## Segments

- Terraria NPC id: head 7, body 8, tail 9.
- 10–14 segments in total (head + 8–12 bodies + tail); 11 in the implementation.
- One shared pool per individual, no separate HP per segment; when the pool
  dies, all die. Drops and the kill count come from the head.

## Movement

- Worm AI: the head leads, the segments follow in a chain; it passes through blocks,
  has no gravity, and chases the player.
- Outside Corruption/Crimson it dives down and despawns.
- Exact speed/acceleration and hitboxes are not published.

## Spawn and drops

- The Corruption and Underground Corruption, any depth, all difficulties.
- Drops: coins, Worm Tooth 100% (3–8), Rotten Chunk 33.33%,
  Tentacle Spike 0.19%, Monster Meat 0.07%.

## Textures

| NPC | file | canvas | content | frames |
|---|---|---|---|---|
| 7 head | NPC_7 | 30×48 | 30×36 | 1 |
| 8 body | NPC_8 | 30×48 | 22×26 | 1 |
| 9 tail | NPC_9 | 30×48 | 22×32 | 1 |

## Implementation

- `Npc::devourer_head/body/tail`: hitboxes follow the visible content (30×36,
  22×26, 22×32) — preliminary, the official ones are not published; no collision.
- `add_devourer`: a head, nine bodies and a tail via a single `add_worm_chain` with a shared
  pool; the head flies to the target through blocks (`Ai::Flying`).
- Server underground spawn table (Corruption as a biome is not modeled).
- Verified: `a_devourer_spawns_as_a_chain_with_a_tail` (11 NPCs, one tail),
  the updated underground spawn roster; workspace tests and clippy are green.
