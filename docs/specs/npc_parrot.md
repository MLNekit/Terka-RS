# Parrot

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Parrot` (internal id 300), shared `Ai::Flying`.

## Characteristics (Terraria NPC 252, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Pirate Invasion, Hardmode | high |
| AI | Flying AI (style 5) | high |
| Max Life | 100 | high |
| Contact damage | 80 | high |
| Defense | 12 | high |
| KB resist | 30% | high |
| Hitbox | 32×32 (secondary data from the wiki module) | medium |
| Debuff | not specified | medium |
| Coins | 5S | high |

Drops: banner only. Immune to Confused.

## AI

- Flying AI: flies toward the player and deals contact damage; when not
  chasing, it may occasionally perch on blocks (like Raven
  and Vulture).
- No gravity, but has collision.
- No phases; speeds and timings are not published.
- Expert/Master: stat scaling only.
- No projectiles.

## Spawn

- Pirate Invasion; share in enemy selection ≈9–10% depending on the group.
- No separate limit is published.

## Texture

- `NPC_252`: sheet **44×220**, **5 frames of 44×44** (1 column) — measured.

## Implementation in the project

- `Npc::parrot`: 32×32 (secondary data), 100 HP, damage 80, defense 12,
  KB resist 0.30.
- AI: shared `Ai::Flying` (direct flight toward the target with collision); "perching
  on blocks" is not implemented.
- Spawn: added to `PIRATE_ENEMIES` (4 entries); Hardmode flag in the registry.
- Sprite: `NPC_252` (44×44, 5 frames).

## Limitations and open questions

- Hitbox is secondary.
- The "perching" mechanic on blocks is not implemented.
- Speeds and timings are not published.
- Animation frame semantics are unconfirmed.
