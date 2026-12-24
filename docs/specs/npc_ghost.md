# Ghost

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Ghost` (internal id 334), shared `Ai::Wraith`.

## Stats (Terraria NPC 316, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Graveyard/Cavern | high |
| AI | Hovering AI (hovers through blocks) | high |
| Max Life | 50 | high |
| Contact damage | 15 | high |
| Defense | 4 | high |
| KB resist | 50% | high |
| Hitbox | not published (project 24×36) | low |
| Debuff | not published | low |
| Coins | 90C | high |

Drops: banner only. Immunities: Bleeding, Confused, Poisoned, On Fire!,
Ichor, Shadowflame, Frostburn, Hellfire, Cursed Inferno and others.
No projectiles.

## AI

- Floats through solid tiles toward the player (like Wraith), max 10 mph.
- From a gravestone: 1/8 chance (Expert 1/4, Master 1/2) when < 2 living
  Ghosts.
- No phases; timings not published.
- Expert/Master: stat scaling and KB resist.

## Spawn

- Graveyard mini-biome on the surface and in the Cavern; weights not published.

## Texture

- `NPC_316`: sheet **40×224**, **4 frames 40×56** (1 column; inferred from 224/4).

## Implementation in the project

- `Npc::ghost`: 24×36 (provisional), 50 HP, damage 15, defense 4,
  KB resist 0.50, no collision, `Ai::Wraith`.
- Sprite: `NPC_316` (40×56, 4 frames).
- Spawn: the Graveyard biome is not modeled; Hardmode flag is false.

## Limitations and open questions

- Hitbox and string internal name are not published.
- Spawning from gravestones is not implemented.
