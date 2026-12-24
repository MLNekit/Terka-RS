# Angry Trapper

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AngryTrapper` (internal id 201), shared `Ai::Plant`
(Plant AI, aiStyle 13), stem `Chain14`.

## Stats (Terraria NPC 175, Classic)

| property | value | confidence |
|---|---|---|
| Max Life | 300 | high |
| Contact damage | 100 | high |
| Defense | 30 | high |
| KB resist | 75% (the only one of the three plants that gets knocked back) | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | high |
| Debuff | none (Poisoned is in the immunity list — it cannot be poisoned) | high |
| Hitbox | not published (40×40 in the implementation, family estimate) | unconfirmed |
| Coins | 6S 50C | high |

Drops: Coffee 3.33%, Uzi 1%, Angry Trapper Kite 4%, banner.

## AI

- Rooted to an anchor block; the "pincer" head stretches on a stem toward the
  player, passes through blocks, no gravity.
- 7.5 s cycle: normal 5 s (at most 31.2 tiles from the anchor), extended 2.5 s
  (40.6 tiles).
- Damage only from the head; the stem is harmless.
- Acceleration 0.035 px/tick² (0.0525 when moving away from the target),
  max 3 px/tick (shared Plant AI constants, measured on Man Eater).
- No projectiles.

## Spawn

- Jungle and Underground Jungle, Hardmode.
- Bound to a block (probably Jungle grass); weights and limits are not published.

## Texture

- `NPC_175`: sheet **56×141**, **3 frames 56×47** (1 column).
- Semantics: maw 0 (almost closed) → 1 (open) → 2 (maximally open),
  order 0→1→2→1 (ping-pong).
- Stem: `Chain14` (24×28), segment step 28 px.

## Implementation in the project

- `Npc::angry_trapper`: 40×40, 300 HP, damage 100, defense 30, KB resist 0.75,
  anchored to the anchor point (bottom center).
- AI: shared `Ai::Plant`; reach is chosen by NPC type: 31.2/40.6 tiles
  vs 15.6/20.3 for Man Eater.
- Client: sprite `NPC_175` (3 frames, ping-pong), stem `Chain14`
  (width 24) instead of the shared `Chain4`.
- Spawn: underground roster (Jungle and Hardmode are not modeled).

## Limitations and open questions

- Hitbox is not published.
- Head rotation along the stem is unconfirmed.
- Whether the plant dies when the anchor block is destroyed — accepted as "yes", as with Man Eater.
- Exact frame durations and For the Worthy scaling are unconfirmed.
