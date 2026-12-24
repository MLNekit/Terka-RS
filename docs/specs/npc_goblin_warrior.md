# Goblin Warrior

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GoblinWarrior` (internal id 322), shared `Ai::Skeleton`.

## Stats (Terraria NPC 28, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Goblin Army, pre-Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 110 | high |
| Contact damage | 25 | high |
| Defense | 8 | high |
| KB resist | 50% | high |
| Hitbox | not published (17×36 provisionally in the project) | low |
| Debuff | none | high |
| Coins | 1S 50C | high |

Drops: Spiky Ball 1–5 (49.75%), Harpoon (0.5%), banner.
Immunities: Acid Venom, Bleeding, Poisoned, Hemorrhage, Potent Acid.
No projectiles.

## AI

- Fighter AI: direct chase, jumps, platforms; opens doors
  (~2 hits) and Tall Gate (~5 hits), one hit per second.
- No phases; speeds and timings are not published.
- Expert/Master: stat scaling and KB resist (55%/60%).

## Spawn

- Goblin Army only: 1856/6075 (group A) or 128/405 (B), the most frequent
  enemy of the event («roughly every third goblin»); 1 event point.

## Texture

- `NPC_28`: sheet **40×896**, **16 frames 40×56** (1 column).

## Implementation in the project

- `Npc::goblin_warrior`: 17×36 (provisionally), 110 HP, damage 25, defense 8,
  KB resist 0.50.
- AI: `Ai::Skeleton` reused.
- Spawn: `GOBLIN_ENEMIES` (6 entries), Hardmode flag false.
- Sprite: `NPC_28` (40×56, 16 frames).

## Limitations and open questions

- Hitbox, speeds and timings are not published.
