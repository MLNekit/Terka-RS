# Cursed Skull

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::CursedSkull` (internal id 143), `Ai::CursedSkull`,
`BuffKind::Cursed` (id 6).

## Stats (Terraria NPC 34, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Flying Enemy | high |
| AI | Cursed Skull AI (aiStyle 10) | high |
| Max Life | 40 | high |
| Contact damage | 35 | high |
| Defense | 6 | high |
| KB resist | 80% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Hitbox | not published (implementation 26×28 by visible content) | unconfirmed |
| Debuff | Cursed, 33% on contact, 4 s | high |
| Coins | 1S 50C | high |

Drops: Bone 1–3 (97.09%), Golden Key 1.52%, Tally Counter 1%,
Bone Wand 0.4%, Cream Soda 1.43%, Nazar 1% (Expert).

## AI

- Flying, no gravity, **passes through tiles** (noTileCollide).
- Slowly drifts toward the player, circles around them, then performs a
  dash attack; after contact it often stays just out of reach.
- Exact accelerations, max speeds, wobble amplitude and phase timings are
  **not published publicly**. Implementation: drift 90 px/s outside 400 px,
  orbit 120 px/s (2 s), dash 300 px/s (0.6 s), speed smoothing 3/s — hypotheses.

## Projectiles

- None: contact damage and the Cursed chance only.

## Spawn

- Dungeon, at any depth within it.
- Pre-Hardmode enemy, continues to spawn in Hardmode as well.
- Most often in areas with Brick walls (unsafe 7/8/9); no special limit.

## Texture

- `NPC_34`: sheet **28×90**, **3 frames 28×30** (1 column).
- Useful frame area 26×28; all three frames are geometrically identical
  (560 opaque pixels each) and differ only in palette
  (bone, blue-gray, red-pink) — pure palette-swaps.
- Frame semantics **not confirmed** (palette cycling, Dungeon variants, or
  leftovers). In the implementation the frames are cycled.

## Implementation in the project

- `Npc::cursed_skull`: 26×28, 40 HP, damage 35, defense 6, KB resist 0.80,
  `no_collision = true`.
- `Ai::CursedSkull { timer, dashing }`: orbit and dash phases, drift toward
  the target outside 400 px; containment within the world by boundaries (not
  by tiles).
- Contact debuff: `damage_player` applies Cursed for 4 s with a 1/3 chance
  (deterministic `SplitMix64` from the player position and NPC id).
- `BuffKind::Cursed` (id 6): `Player::can_use_items()` returns false while
  the debuff is active. In this state the client does not use items with the
  left button (shooting, mining, placing/using) and does not place blocks with
  the right button, but movement, doors, chests and wiring remain available.
  No server-side validation yet.
- Spawn: added to the underground roster.
- Sprite: `NPC_34`, frame 28×30, 3 frames.

## Limitations and open questions

- AI numbers and phase timings are not confirmed (not published).
- Hitbox not published.
- The Cursed effect is implemented as a client-side lock (no server check).
- Semantics of the 3 texture frames not confirmed.
