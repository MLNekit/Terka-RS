# Raincoat Zombie

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::RaincoatZombie` (internal id 369), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 223, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Rain + Surface + Night | high |
| AI | Fighter AI | high |
| Max Life | 50 | high |
| Contact damage | 16 | high |
| Defense | 8 | high |
| KB resist | 55% | high |
| Hitbox | not published (18×40 in the project) | low |
| Debuff | none | medium |
| Coins | 70C | high |

Drops: Shackle 2%, Zombie Arm 0.4%, Spiffo Plush 0.07%, Glowstick 1–4,
Rain Hat or Rain Coat (2.5%, only one). No projectiles.
Size variants — pseudo-IDs −54 (small) and −55 (big).

## AI

- Like a regular zombie: walks toward the player, navigates obstacles; opens doors
  only during a Blood Moon. It has no Expert "Armed" variant.
- Speeds and timings are not published.
- Expert/Master: stat scaling.

## Spawn

- Surface, night, during rain. Weights and limits are not published.

## Texture

- `NPC_223`: sheet **34×144**, **3 frames of 34×48** (verified by alpha channel
  via System.Drawing: three bands of 46 rows with a step of 48).

## Implementation in the project

- `Npc::raincoat_zombie`: 18×40 (provisional), 50 HP, damage 16, defense 8,
  KB resist 0.55.
- AI: `Ai::Skeleton` reused.
- Sprite: `NPC_223` (34×48, 3 frames).

## Limitations and open questions

- Hitbox and spawn weights are not published; drops are not added.
