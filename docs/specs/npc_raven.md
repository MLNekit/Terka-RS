# Raven

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Raven` (internal id 335), shared `Ai::Vulture`.

## Stats (Terraria NPC 301, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Surface Graveyard | high |
| AI | Vulture AI (roosts, then flies and dives) | high |
| Max Life | 35 | high |
| Contact damage | 12 | high |
| Defense | 2 | high |
| KB resist | 15% | high |
| Hitbox | not published (project uses 30×24) | low |
| Debuff | not published | low |
| Coins | 50C | high |

Drop: Raven Feather 10% (since 1.4.5.0), banner.
Immune to Confused. No projectiles.

## AI

- Vulture AI: roosts until the player comes within ~5 blocks or
  the NPC takes damage; then flies, hovers above the player and dives.
- Timings and speeds are not published.
- Expert/Master: stat scaling.

## Spawn

- Graveyard mini-biome; also Forest at night during Halloween.
  In the "Night, Graveyard or Blood Moon" table the chance is 1/12.

## Texture

- `NPC_301`: sheet **44×270**, **5 frames 44×54** (1 column; boundaries
  verified by opaque rows).

## Implementation in the project

- `Npc::raven`: 30×24 (provisional), 35 HP, damage 12, defense 2,
  KB resist 0.15.
- AI: `Ai::Vulture` reused (roost → fly → dive).
- Sprite: `NPC_301` (44×54, 5 frames).
- Spawn: Graveyard/Halloween are not modeled; Hardmode flag false.

## Limitations and open questions

- Hitbox and exact timings are not published.
- Raven Feather is not added as an item.
