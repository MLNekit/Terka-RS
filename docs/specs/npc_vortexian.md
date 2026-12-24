# Vortexian

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Vortexian` (internal id 394), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 429, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Vortex), Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 700 | high |
| Contact damage | 90 | high |
| Defense | 34 | high |
| KB resist | 40% | high |
| Hitbox | 22×56 (secondary data) | medium |

No coins; banner only. Immune to Shimmering.

## AI

- Ground walking soldier (~20 mph), pursues the player.
- On death leaves a portal that after 1.5 s strikes lightning at the place where the
  player was (damage 100). The portal position is checked by rules (20 tiles,
  >7 tiles above the player, direct line of sight, etc.).
- Expert/Master: stat scaling only.

## Spawn

- Vortex Pillar zone: chance 4/9, maximum 4.

## Texture

- `NPC_429`: sheet **46×660**, **10 frames of 46×66** (1 column).

## Implementation in the project

- `Npc::vortexian`: 22×56 (secondary data), 700 HP, damage 90,
  defense 34, KB resist 0.40.
- AI: reused `Ai::Skeleton`; the portal lightning on death
  is not implemented.
- Sprite: `NPC_429` (46×66, 10 frames).

## Limitations and open questions

- Hitbox, timings, and lightning parameters are not published.
