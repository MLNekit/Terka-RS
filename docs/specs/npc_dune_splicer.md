# Dune Splicer

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DuneSplicerHead` / `DuneSplicerBody` / `DuneSplicerTail`
(internal ids 185/186/187), Worm AI (head `Ai::Flying`, segments
`Ai::WormSegment`), chain via `GameState::add_dune_splicer`.

## Identification

| property | value |
|---|---|
| Terraria NPC id | 510 head, 511 body, 512 tail |
| Internal names | DuneSplicerHead/Body/Tail |
| Type | Burrowing Enemy, Worm AI |

## Characteristics (Classic)

| property | head | body | tail | confidence |
|---|---|---|---|---|
| Max Life (shared pool) | 500 | 500 | 500 | high |
| Contact damage | 58 | 54 | 50 | high |
| Defense | 18 | 28 | 34 | high |
| KB resist | 100% | 100% | 100% | high |

Other: a single HP pool per individual (segments share the counter), Confused immunity,
passes through all blocks, no gravity. Segment hitboxes are not published.
Drops: coins 7S + banner only.

## AI

- The worm chases the player, goes around obstacles and passes through blocks.
- Turns very quickly.
- In a sandstorm it gets a speed bonus (the second fastest worm after
  Phantasm Dragon).
- Exact Worm AI constants are not published.
- 13–21 segments in total.
- No projectiles; contact damage only.

## Spawn

- Hardmode, Underground Desert (minimum from 100 tiles below the surface),
  also surface desert in Sandstorm (up to 4 individuals).
- Special chance 1/65 (1/55 in cavern, 1/32 in the lower 2/3 of the zone).
- Requirements: no town NPCs nearby, no safe wall at the player's center,
  the player moved recently (Shadow Candle removes the restrictions).

## Textures

- `NPC_510`/`511`/`512`: sheets **50×48**, of **2 frames 50×24** (inferred from
  alpha, not confirmed by metadata).
- Useful area: head 46–50×24, body 50×18, tail 46×18.

## Implementation in the project

- `Npc::dune_splicer_head`: 46×24, 500 HP, damage 58, defense 18, KB resist 1.0;
  `dune_splicer_body`: 50×18, damage 54, defense 28; `dune_splicer_tail`:
  46×18, damage 50, defense 34. Hitboxes are by visible content.
- `GameState::add_dune_splicer`: the chain "head + 16 bodies + tail"
  (18 segments, within the 13–21 range) via the shared `add_worm_chain`.
- Spawn: `DuneSplicerHead` added to the underground roster; the spawn dispatcher
  creates the chain.
- Sprites: `NPC_510/511/512`, frame 50×24, 2 frames.

## Limitations and open questions

- Segment hitboxes are not published.
- Exact Worm AI constants and the sandstorm bonus are not confirmed.
- Splitting the sheets into 2 frames is inferred from alpha.
- Frame semantics, pace and head orientation are not confirmed.
