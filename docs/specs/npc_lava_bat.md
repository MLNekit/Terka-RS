# Lava Bat

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::LavaBat` (internal id 219), shared `Ai::Bat`.

## Stats (Terraria NPC 151, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, The Underworld | high |
| AI | Bat AI (type 14) | high |
| Max Life | 160 | high |
| Contact damage | 50 | high |
| Defense | 16 | high |
| KB resist | 40% | high |
| Hitbox | not published (22×18 in the implementation, family estimate) | unconfirmed |
| Immunities | On Fire!, Hellfire | high |
| Debuff | none (info box) | high |
| Coins | 4S | medium |

Drops: Magma Stone 2% (three times more frequent than Hellbat), Bat Bat 0.33%, banner.

## AI

- Bat AI: erratic flight toward the nearest player, no gravity,
  collision with tiles, bounces off walls/floor/ceiling, a «chaotic» phase,
  rising in liquid.
- No separate «lava» behavior branch is described: the difference from Hellbat is
  only stats, sprite and drops.
- No projectiles.

## Spawn

- The Underworld, any time, **Hardmode and after defeating at least one
  mechanical boss**.
- Weights and limits are not published.

## Texture

- `NPC_151`: sheet **52×192**, **4 frames 52×48** (1 column).
- Useful area per frame 28–46×18–30; there is no «hanging» frame (unlike
  Hellbat/Cave Bat with the 5th unused frame).
- The semantics of the cycle 0→1→2→3 (wing flap) are derived geometrically; the tempo is
  unconfirmed.

## Implementation in the project

- `Npc::lava_bat`: 22×18, 160 HP, damage 50, defense 16, KB resist 0.40.
- AI: shared `Ai::Bat { timer }`.
- `requires_hardmode(LavaBat)` = true: does not spawn before Hardmode.
- Spawn: underground roster (Underworld is not modeled).
- Sprite: `NPC_151`, frame 52×48, 4 frames.

## Limitations and open questions

- Hitbox, origin and render scale are not documented.
- The interpretation of KB resist (resistance fraction) is not unified with the game field.
- Whether Lava Bat emits light is unconfirmed.
- The «after a mechanical boss» condition is not modeled: there is only Hardmode.
