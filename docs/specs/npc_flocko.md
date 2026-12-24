# Flocko

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Flocko` (internal id 295), shared `Ai::Flying`.

## Characteristics (Terraria NPC 352, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Frost Moon, Hardmode, post-Plantera | high |
| AI | Flocko AI (style 63) | high |
| Max Life | 450 | high |
| Contact damage | 75 | high |
| Defense | 8 | high |
| KB resist | 60% | high |
| Hitbox | not published (24×24 in the implementation) | unconfirmed |
| Debuff | Chilled is mentioned by the community only | low |
| Coins | 5S | medium |

Drops: banner only. Immunities: Poisoned, Frostburn, Confused, Frostbite,
Bleeding, Hemorrhage. 5 Frost Moon points.

## AI

- Flocko AI: flies at the player at high speed while spinning; contact
  attack.
- Phases and exact parameters are not published; it flees at dawn.
- Expert/Master: stat scaling and point scaling only (×2/×2.5).
- No projectiles.

## Spawn

- Frost Moon from wave 11 onward (usually together with Ice Queen), also waves
  13 and 16.
- Spawn weights and limits are not published.

## Texture

- `NPC_352`: sheet **58×348**, **6 frames 58×58** (1 column) — measured.

## Implementation in the project

- `Npc::flocko`: 24×24 (provisional), 450 HP, damage 75, defense 8, KB resist 0.60.
- AI: shared `Ai::Flying` (direct flight to the target with collision); spinning is
  a visual detail and is not implemented separately.
- Spawn: added to `FROST_MOON_ENEMIES` (9 entries); the Hardmode flag is
  in the registry entry.
- Sprite: `NPC_352` (58×58, 6 frames).

## Limitations and open questions

- Hitbox is not published.
- Flocko AI timings and speeds are not published.
- The Chilled debuff is not confirmed and not implemented.
- Spawn weights and limits are not published.
- The semantics of the animation frames are not confirmed.
