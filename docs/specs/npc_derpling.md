# Derpling

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Derpling` (internal id 193), `Ai::Derpling { jump_timer }`.

## Stats (Terraria NPC 177, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Hardmode | high |
| AI | Herpling AI (style 41) | high |
| Max Life | 300 | high |
| Contact damage | 80 | high |
| Defense | 26 | high |
| KB resist | 50% | high |
| Immunities | Confused | high |
| Debuff | none | high |
| Coins | 5S | high |

Drops: Grapes 2.5%, Glommer's Flower 1%, banner.

## AI

- Herpling AI: jumps high, shifts sideways in the air, tries to
  land on the player. Ground-based, does not fly and does not pass through blocks.
- Jump height/frequency, acceleration and maximum speed are
  **not published**.
- No projectiles; contact attack only.

## Spawn

- **Surface jungle** (not Underground Jungle), Hardmode, during the day.
- Occupies the daytime Giant Flying Fox slot.
- Weights and limits are not published.

## Texture

- `NPC_177`: sheet **76×228**, **3 frames 76×76** (1 column).
- Useful area per frame: 66×62, 72×50, 66×68.
- Semantics (hypothesis): 0 — on the ground, 1 — compression/landing, 2 — jump
  phase.

## Implementation in the project

- `Npc::derpling`: 66×62 (by visible content; the original hitbox is not
  published), 300 HP, damage 80, defense 26, KB resist 0.50.
- `Ai::Derpling { jump_timer }`: high jump (520 px/s upward) on
  touching the ground, horizontal steering toward the target in the air (120 px/s,
  acceleration 252 px/s²), normal gravity and collision.
- Spawn: added to `JUNGLE_DAY` (Hardmode is not modeled).
- Sprite: `NPC_177`, frame 76×76; animation `bouncing` (ground 0, air 1,
  cycle 1–2).

## Limitations and open questions

- Hitbox is not published.
- Jump height/frequency, acceleration and maximum speed are not
  confirmed (project values were used).
- The semantics of the three frames are unconfirmed.
- Spawn weights and limits are not published.
