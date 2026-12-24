# Krampus

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Krampus` (internal id 291), `Ai::Krampus`.

## Stats (Terraria NPC 351, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Frost Moon, Hardmode, post-Plantera | high |
| AI | Fighter AI | high |
| Max Life | 2500 | high |
| Contact damage | 100 | high |
| Defense | 40 | high |
| KB resist | 90% | high |
| Hitbox | 18×90 (secondary wiki module data) | medium |
| Debuff | none | high |
| Coins | 30S | high |

Drops: banner only (plus coins). Immune to Frostburn and Frostbite.
10 Frost Moon points per kill.

## AI

- Fighter AI: walks along the ground, jumps over obstacles, chases
  the player; has gravity and collisions, does not fly despite the "wings"
  in the sprite.
- No separate phases or special attacks. Speeds and timings are not published.
- Expert/Master: stat scaling only (KB resist 91/92%).

## Spawn

- Frost Moon starting from wave 8 (waves 8, 10, 14, 17, 18).
- Spawn weights and limits are not published.

## Texture

- `NPC_351`: sheet **82×1340**, **10 frames 82×134** (1 column) — measured
  instrumentally.

## Implementation in the project

- `Npc::krampus`: 18×90 (secondary data), 2500 HP, damage 100, defense 40,
  KB resist 0.90.
- `Ai::Krampus { jump_timer }`: `update_fighter` with `KRAMPUS_FIGHTER`
  (120 px/s).
- Spawn: added to `FROST_MOON_ENEMIES` (5 entries); Hardmode flag
  in the registry entry.
- Sprite: `NPC_351` (82×134, 10 frames).

## Limitations and open questions

- The hitbox is secondary.
- Wave binding is not modeled.
- Speeds and timings are not published.
- Animation frame semantics are unconfirmed.
