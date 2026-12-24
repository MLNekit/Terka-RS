# Present Mimic

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::PresentMimic` (internal id 293), shared `Ai::Mimic`.

## Stats (Terraria NPC 341, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Frost Moon, Hardmode | high |
| AI | Mimic AI (style 25) | high |
| Max Life | 900 | high |
| Contact damage | 100 | high |
| Defense | 32 | high |
| KB resist | 75% | high |
| Hitbox | 24×24 (secondary data from the wiki module) | medium |
| Debuff | not specified | medium |
| Coins | 20S | high |

Drops: Heart 5–10 (100%), Present (100% during Christmas), banner.
Immunities: Poisoned, Bleeding, On Fire!, Hellfire, Confused.

## AI

- Disguises itself as a motionless gift; reveals itself when the player
  approaches or it takes damage (for regular mimics the radius is ≈7 tiles).
- After revealing, it jumps toward the player and chases them.
- Spawns off-screen and waits until the player approaches or hits it, hence it
  appears less often than other Frost Moon enemies.
- Does not flee at dawn.
- No separate phases or alternative attacks published.
- Expert/Master: stat and wave-point scaling only.
- No projectiles.

## Spawn

- Frost Moon: can appear on any wave in place of a wave-appropriate enemy if
  there are fewer than four living Present Mimics.
- Weights and the exact chance are not published.

## Texture

- `NPC_341`: sheet **32×288**, **9 frames 32×32** (1 column) — measured;
  frame 0 is a closed box with a bow, followed by opening and teeth.

## Implementation in the project

- `Npc::present_mimic`: 24×24 (secondary data), 900 HP, damage 100,
  defense 32, KB resist 0.75; reuses `Ai::Mimic` (disguise, reveal, jumps).
- `frame_override` now accounts for type: Present Mimic shows frame 0 while
  disguised and frames 1–5 when revealed, the regular Mimic keeps the previous
  behavior.
- Spawn: added to `FROST_MOON_ENEMIES` (7 entries); Hardmode flag in the
  registry entry.
- Sprite: `NPC_341` (32×32, 9 frames).

## Limitations and open questions

- The hitbox is secondary.
- The reveal radius specifically for Present Mimic is not published (the
  shared mimic one is used).
- The limit of 4 living mimics and the spawn weights are not implemented.
- The contact debuff is not confirmed.
- Frame animation semantics not confirmed.
