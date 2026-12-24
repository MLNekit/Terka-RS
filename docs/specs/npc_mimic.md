# Mimic

Status: research (public wiki + 1.4.6.2 installation + reference for behavior facts).
Implementation: `Npc::mimic`, `Ai::Mimic`, `Npc::frame_override`.

## Stats (Terraria NPC 85)

| property | value |
|---|---|
| AI | Mimic AI (style 25) |
| Max Life | 500 (Classic) |
| Contact damage | 80 |
| Defense | 30 |
| KB resist | 70% (field 0.3 of received knockback) |
| Hitbox | 24×24 (32 px in the sprite; AI aligns the position by +8) |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage |
| Coins | 10 Gold |
| Gravity / collision | yes / yes |

## Disguise

- The disguise and the active form are **one NPC 85**; only the state (`ai[0]`) and the frame change. There is no separate id.
- Appearance: Wood Chest on the surface, Gold Chest in caves, Shadow Chest in the Underworld (frame groups 0–5 / 6–11 / 12–17).
- Reveal: the player is within a ±100 px rectangle in X and Y from the hitbox, OR damage is taken, OR the Mimic moves/falls.
- Opening it as a chest does not trigger the reveal.

## Jumping AI after reveal

- While on the ground, a counter runs; threshold 20 ticks (12 on the first jump), then it jumps.
- Jumps alternate: first `vy = −4`, `vx = dir·3.5`; second `vy = −8`, `vx = dir·2.5` (px/tick).
- In the air, velocity approaches the target at 0.1 px/tick², minimum ±1.
- Gravity and collision are normal.

## Variants

Ice Mimic (629, 6 frames), Biome Mimics (473–476: Corrupt/Crimson/Hallowed/Jungle, 3500 HP, AI 87).

## Spawn and drops

- Hardmode, below the surface (Underground/Cavern/Underworld), chance ~1/75.
- Drop: exactly one of six (Dual Hook, Magic Dagger, Philosopher's Stone, Titan Glove, Star Cloak, Cross Necklace) at 16.67% each, coins, banner.

## Texture

- NPC_85, 32×828, 18 frames of 32×46.
- The frame group is set by spawn height; within it: frame 0 — closed chest, 1–5 — jump animation.

## Implementation

- `NpcType::Mimic = 125`, `Npc::mimic` (24×24, 500 HP, damage 80, defense 30,
  KB resist 0.70), `Ai::Mimic { revealed, jumps, timer }`.
- `frame_override()`: frame 6 (Gold Chest) while disguised, 7–11 when jumping; the App
  uses it instead of the regular animation.
- NPC_85 sheet (18 frames), underground spawn table (Hardmode gating is not
  modeled).
- Verified: `the_mimic_disguises_then_jumps` (a distant target does not reveal it,
  a nearby one reveals it and it jumps); workspace tests and clippy are green.

## Limitations

- The wooden/shadow chest by height is not implemented: always Gold Chest.
- Biome Mimics and Ice Mimic are not added.
