# Wandering Eye

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::WanderingEye` (internal id 227), shared `Ai::Flying`,
frame switching via `frame_override`.

## Characteristics (Terraria NPC 133, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Hardmode | high |
| AI | Demon Eye AI (type 2) | high |
| Max Life | 300 | high |
| Contact damage | 40 | high |
| Defense | 20 | high |
| KB resist | 20% | high |
| Immunities | not specified | medium |
| Debuff | none | high |
| Hitbox | not published (46×32 in the implementation) | unconfirmed |
| Coins | 5S | high |

Drops: Black Lens 1% OR Lens 33% (one of the two), Kite 4% in wind, banner.

## AI

- Demon Eye AI: flies toward the player, bounces off walls in an arc, slowly
  turns around; does not pass through blocks; does not enter water.
- Highly susceptible to knockback.
- **Second form at HP < 50%**: the pupil "falls out", a mouth with teeth opens;
  the NPC accelerates, behavior is otherwise unchanged.
- Flees at sunrise and disappears off-screen.
- Acceleration, max speed, turn rate, and bounce are not published.

## Spawn

- Surface, night, only after Hardmode.
- On new moon nights it spawns noticeably more often.
- Individual weight and limit are not published (shared spawn limits).

## Texture

- `NPC_133`: sheet **56×176**, **4 frames of 56×44** (1 column).
- Frames 0–1 are the first form (46×32), 2–3 are the second form with a mouth (42×32).
- Content is right-aligned (10–14 px padding on the left).

## Implementation in the project

- `Npc::wandering_eye`: 46×32, 300 HP, damage 40, defense 20, KB resist 0.20.
- AI: shared `Ai::Flying`.
- Second form: `frame_override` returns frame 2 when life < 50%
  (second-form acceleration is not implemented).
- Spawn: added to `FOREST_NIGHT`; `requires_hardmode(WanderingEye)` = true.
- Sprite: `NPC_133`, frame 56×44, 4 frames; form 1 animation — frames 0–1.

## Limitations and open questions

- Hitbox is not published.
- Acceleration/max speed of both forms, turn rate, and bounce are not
  published.
- Acceleration in the second form is not implemented.
- Individual spawn weights and the biome list are not published.
- Frame timing and frame-to-state mapping are unconfirmed.
