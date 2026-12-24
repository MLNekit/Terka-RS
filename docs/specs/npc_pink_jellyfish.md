# Pink Jellyfish

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::PinkJellyfish` (internal id 210), shared
`Ai::Jellyfish` via `Npc::jellyfish`.

## Stats (Terraria NPC 64, Classic)

| property | value | confidence |
|---|---|---|
| Family | Jellyfish (Blue 63, Pink 64, Green 103, Blood Jelly 242, Fungo Fish 256) | high |
| Max Life | 70 | high |
| Contact damage | 30 | high |
| Defense | 6 | high |
| KB resist | 0% | high |
| Immunities | Confused | high |
| Hitbox | **26×26** | high |
| Debuff | none (Green applies Silenced) | high |

Drops: Glowstick 1–4 (100%), Jellyfish Necklace 1%, Pink Jellyfish Kite 2%
(with wind), banner. Coins: base 1S.

## AI

- Jellyfish AI: in water the tentacle turns toward a visible player, speed
  decays ×0.98 per tick; at speed <0.2 px/tick it dashes toward the player's
  center at 7 px/tick.
- Without a target: slight drift, vertical bobbing, avoiding the water
  surface and bottom.
- Out of water: its own gravity, friction, pursuit is impossible.
- Collides with blocks, does not pass through blocks.
- Electrification only in Expert+: charge 420 ticks → 120 ticks of
  invulnerability with a counter-hit ×1.3 contact damage.
- Frames: normal 0–3 at 6 ticks each, electrified 4–6 at 4 ticks each.
- Center light (pink, brighter when electrified).

## Spawn

- Ocean, in water, above a sand tile; layer above rockLayer.
- Hardmode not required.
- Weight: fallback branch of ocean water spawn (≈55% within the branch).
- `npcSlots` 1, no separate limit.

## Texture

- `NPC_64`: sheet **56×322**, **7 frames 56×46** (1 column).
- Useful area of normal frames is 26×26 (matches the hitbox).
- Vertical pixel-row duplication noticed in the XNB itself (same as
  NPC_63/103); how the game compensates for it during rendering is unclear.
- Semantics: 0–3 normal swimming, 4–6 electrification.

## Implementation in the project

- `Npc::pink_jellyfish`: 26×26, 70 HP, damage 30, defense 6, KB resist 0
  (shared `Npc::jellyfish`).
- AI: shared `Ai::Jellyfish { drift, vertical }`.
- Electrification (Expert+) is not implemented: the project models Classic.
- Contact debuff not added (Pink has none).
- Spawn: underground roster (Ocean and water are not modeled).

## Limitations and open questions

- Electrification, light and electrification frames are not implemented.
- Spawn weights and the contradictory coin row on the wiki are unconfirmed.
- Vertical texture row duplication and the way to compensate for it
  are unclear.
