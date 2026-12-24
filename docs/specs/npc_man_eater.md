# Man Eater

Status: research (public wiki, 1.4.5.8 reference in footnotes; read-only 1.4.6.2
install). Implementation: none yet.

## Stats

| property | value | confidence |
|---|---|---|
| Terraria NPC id | 43 | high |
| AI | Plant AI, style 13 | high |
| Max Life | 110 (Classic) | high |
| Contact damage | 34 (Classic) | high |
| Defense | 10 | high |
| KB resist | 100% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |

## Behavior

- Spawns anchored to a block; the anchor block is invulnerable (since 1.3.3).
- The body is an extendable stem, passive (deals and takes no damage,
  can be walked through); only the pincers deal and take damage.
- Passes through blocks, is not knocked back, pulls its head toward the player.
- States: normal 5 s, max 15.6 tiles from the anchor; extended 2.5 s,
  max 20.3 tiles.
- Exact extension speed/acceleration are not published.

## Spawn and drops

- Underground Jungle, spawn on Jungle grass below the middle of the Underground layer.
- Drops: coins, Vine 50%, Ancient Cobalt (one of three items, 0.33% each),
  Coffee 3.33%, Man Eater Kite 4% in strong wind.
- Relatives: Snatcher (56, jungle surface), Angry Trapper (Hardmode).

## Texture

- NPC_43, 52×108, 3 frames of 52×36 (1 column).
- Semantics: 0 mouth almost closed, 1 open, 2 fully open;
  cycle 0→1→2→1 (from the wiki GIF).
- The texture contains only the pincers: the stem is drawn by the client as a separate chain
  of segments from the anchor to the head.

## Clarification (1.4.6.2)

- Acceleration toward the target 0.035 px/tick² (126 px/s²), plus 0.0525 when moving
  away from the target; max speed 3 px/tick (180 px/s).
- Aim point: player center minus half the NPC size, clamped by distance
  from the anchor: 250 px in normal (5 s), 325 px in extended (2.5 s), cycle 7.5 s.
- No gravity or collision; the anchor is the center of the tile.
- Stem: `Chain4` (16×28), step 28 px, the last segment shortens,
  gap ≈12 px to the anchor; angle `atan2(anchor − head) − π/2`, origin (8, 14),
  drawn under the head, lit per segment.
- Pincer hitbox 30×30; head origin (26,18), frame 52×36.
- Frames: 0→1→2→1, 6/6/6/5 ticks, cycle 23 ticks (independent of AI).

## Implementation

- `Npc::man_eater`, `Ai::Plant { anchor_x, anchor_y, timer }` in
  `terraria-entities`: 110 HP, damage 34, defense 10, KB resist 1.0, hitbox 30×30,
  no tile collision.
- Client: NPC_43 sheet (52×36, 3 frames, ping-pong at 6 ticks) and a stem of
  `Chain4` segments from the head to the anchor.
- Death on destruction of the anchor tile is implemented: if the tile under the anchor is not
  active, the NPC is removed on the next tick.
- Spawn: the server underground table (`UNDERGROUND`).
- Head origin: the sprite is shifted 1 px down from the hitbox center
  (`npc_sprites::sprite_offset`), as in vanilla.

## Open questions

- Whether the Jungle biome is required for the player to spawn it (unconfirmed).
- The exact aim point on Y (player center vs top of the hitbox).
