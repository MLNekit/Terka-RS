# Corite

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Corite` (internal id 392), shared `Ai::Flying`
without collision.

## Characteristics (Terraria NPC 418, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Lunar Events (Solar), Hardmode | high |
| AI | Corite AI: passes through blocks and rams the player | high |
| Max Life | 600 | high |
| Contact damage | 70 | high |
| Defense | 26 | high |
| KB resist | 80% | high |
| Hitbox | 38×38 (secondary data) | medium |

No coins; banner only. Immunities: Poisoned, Hemorrhage, On Fire!,
Shimmering, Hellfire, Bleeding, Confused.

## AI

- Flies through all blocks, sets itself on fire, and charges at the player in a dash;
  the dash starts when the player is close and above; while dashing it is immune
  to knockback and continuously accelerates.
- Since 1.4.4: a short wind-up before the dash, lower charge speed, half as frequent spawning.
- Expert/Master: stat scaling only.

## Spawn

- Solar Pillar zone: chance 1/14, no limit.

## Texture

- `NPC_418`: sheet **52×416**, **8 frames of 52×52** (1 column; 416/52 = 8).

## Implementation in the project

- `Npc::corite`: 38×38 (secondary data), 600 HP, damage 70, defense 26,
  KB resist 0.80, no collision, `Ai::Flying`.
- Sprite: `NPC_418` (52×52, 8 frames).

## Limitations and open questions

- Exact dash timings, acceleration, and hitbox are not published; the dash
  is simplified to pursuit.
