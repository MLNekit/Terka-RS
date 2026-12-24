# Werewolf

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Werewolf` (internal id 224), shared `Ai::Skeleton`.

## Stats (Terraria NPC 104, Classic)

| property | value | confidence |
|---|---|---|
| Type | Fighter, night enemy | high |
| AI | Fighter AI (aiStyle 3) | high |
| Max Life | 350 | high |
| Contact damage | 70 | high |
| Defense | 38 | high |
| KB resist | 60% | high |
| Immunities | Confused | high |
| Debuff | Bleeding 20% (45 s) | high |
| Hitbox | not published (38×52 in the implementation, from visible content) | unconfirmed |
| Coins | 10S | medium |

Drops: Moon Charm 1.67%, Adhesive Bandage 1%, banner.
Silver Bullets deal 3× damage to it.

## AI

- Fighter AI: walks under gravity, tile collision, jumps over
  obstacles; at close range it lunges at the player. Opens doors.
- Max speed 10 mph (≈2 px/tick per wiki data).
- Acceleration, jump timings, and lunge range are not published.
- No projectiles; contact damage only.

## Spawn

- Hardmode, surface, **night + full moon**.
- Blood Moon only if it coincides with a full moon.
- Weights and limits are not published.

## Texture

- `NPC_104`: sheet **40×896**, **16 frames 40×56** (1 column).
- Useful width 34–38 px, height 50–52 px.
- Semantics by the general Fighter rule: 0 idle, 1 air, 2–15 walk.

## Implementation in the project

- `Npc::werewolf`: 38×52, 350 HP, damage 70, defense 38, KB resist 0.60.
- AI: shared `Ai::Skeleton { jump_timer }` (fighter with doors).
- Contact: 1/5 chance to apply Bleeding (45 s); combined with Angry Fish
  in a single `damage_player` arm.
- Spawn: added to `FOREST_NIGHT`; `requires_hardmode(Werewolf)` = true.
  Moon phase is not modeled.
- Sprite: `NPC_104`, frame 40×56, 16 frames.

## Limitations and open questions

- Hitbox is not published.
- Acceleration, jump, and lunge are unconfirmed.
- Moon phase and full moon are not modeled.
- The coin value in Master is unconfirmed.
- Frame semantics are inferred from the general Fighter rule and were not measured.
