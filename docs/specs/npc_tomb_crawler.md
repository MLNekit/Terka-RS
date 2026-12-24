# Tomb Crawler

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::TombCrawlerHead` / `TombCrawlerBody` / `TombCrawlerTail`
(internal ids 190/191/192), Worm AI (head `Ai::Flying`, segments
`Ai::WormSegment`), a chain via `GameState::add_tomb_crawler`.

## Identification

| property | value |
|---|---|
| Terraria NPC id | 513 head, 514 body, 515 tail |
| Internal names | TombCrawlerHead/Body/Tail |
| Type | Burrowing Enemy, Worm AI |

## Stats (Classic)

| property | head | body | tail |
|---|---|---|---|
| Max Life (shared pool) | 60 | 60 | 60 |
| Contact damage | 18 | 7 | 7 |
| Defense | 0 | 12 | 14 |

Other: KB resist 100% (Worm AI), immune to Confused, passes through blocks
(including sand), no gravity. Segment hitboxes are not published.
Drops: Sturdy Fossil 1–2 (50%), coins 1S 30C, banner.

## AI

- Worm AI: the head leads the chain, the segments trail behind it; it chases
  the player by ramming.
- There is no separate sand-burrowing behavior: the worm simply passes
  through blocks.
- 7–10 segments; it does not split, and when the pool is exhausted they all die.
- During a Sandstorm it is more aggressive and can spawn on the desert surface.
- Exact Worm AI constants are not published.

## Spawn

- Underground Desert (from 100 tiles below the surface), desert surface
  during a Sandstorm.
- Pre-Hardmode (the page does not mark it as Hardmode-only).
- No more than 1 Tomb Crawler at a time.
- Special chance 1/65 (1/55 in the cavern, 1/32 in the lower 2/3 of the zone).
- Requirements: no town NPCs nearby, no safe wall at the player's center,
  the player has moved recently (a Shadow Candle removes this).

## Textures

- `NPC_513/514/515`: sheets **26×32**, **1 frame** each (no animation).
- Content area: head 26×28 @ (0,2); body and tail 26×20 @ (0,10).

## Implementation in the project

- `Npc::tomb_crawler_head`: 26×28, 60 HP, damage 18, defense 0, KB resist 1.0;
  `tomb_crawler_body`: 26×20, damage 7, defense 12; `tomb_crawler_tail`:
  26×20, damage 7, defense 14. Hitboxes follow the visible content.
- `GameState::add_tomb_crawler`: the chain "head + 8 bodies + tail"
  (10 segments, within the 7–10 range) via the shared `add_worm_chain`.
- Spawn: `TombCrawlerHead` in the underground roster; the dispatcher creates the chain.
- Sprites: `NPC_513/514/515`, one frame.

## Limitations and open questions

- Segment hitboxes are not published.
- Worm AI constants, the "1 individual" limit and the storm bonus are not confirmed/not
  modeled.
- Hardmode spawning is not explicitly confirmed by the source.
