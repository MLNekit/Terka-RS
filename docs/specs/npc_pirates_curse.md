# Pirate's Curse

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::PiratesCurse` (internal id 323), shared `Ai::Flying`
with collision disabled.

## Characteristics (Terraria NPC 662, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead/Flying Enemy, Pirate Invasion, Hardmode | high |
| AI | Pirate's Curse AI (passes through blocks) | high |
| Max Life | 500 | high |
| Contact damage | 75 | high |
| Defense | 22 | high |
| KB resist | 80% | high |
| Hitbox | not published (24×40 provisionally in the project) | low |
| Debuff | none; immune to all except whip debuffs | high |
| Coins/drops | none | high |

## AI

- Flies through blocks, slowly drifts toward the player, completely ignores
  traps. Disappears if the player dies.
- Appears one at a time on Pirate Captain death and is not part of the waves.
- No phases; speeds and timings are not published.
- Expert/Master: only stat scaling.

## Texture

- `NPC_662`: sheet **50×232**, **4 frames 50×58** (1 column).

## Implementation in the project

- `Npc::pirates_curse`: 24×40 (provisional), 500 HP, damage 75, defense 22,
  KB resist 0.80, `no_collision`, AI `Flying`.
- Spawn: on Pirate Captain death, in the death-processing loop it is added
  to `babies` (like Slimelings for Corrupt Slime).
- Sprite: `NPC_662` (50×58, 4 frames).

## Limitations and open questions

- Hitbox and timings are not published; disappearing on player death
  is not modelled separately.
