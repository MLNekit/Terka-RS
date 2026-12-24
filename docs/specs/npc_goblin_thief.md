# Goblin Thief

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GoblinThief` (internal id 320), shared `Ai::Skeleton`.

## Stats (Terraria NPC 27, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Goblin Army, pre-Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 80 | high |
| Contact damage | 20 | high |
| Defense | 6 | high |
| KB resist | 30% | high |
| Hitbox | not published (unofficial 17.1×36.1; project uses 17×36) | low |
| Debuff | none | medium |
| Coins | 2S | medium |

Drops: Spiky Ball 1–5 (49.75%), Harpoon (0.5%), banner. No projectiles.

## AI

- Fighter AI: faster than other goblins, jumps high, opens Tall Gate
  faster.
- Opens doors/Tall Gates with hits (~2 hits for a door, gate on the 4th hit);
  progress resets when stepping away.
- In Expert can pick up dropped coins.
- Expert/Master: stat scaling and KB resist.

## Spawn

- Goblin Army only: 928/6075 (group A) or 64/405 (group B),
  roughly every sixth goblin; each kill gives 1 event point.

## Texture

- `NPC_27`: sheet **40×896**, **16 frames 40×56** (1 column).

## Implementation in the project

- `Npc::goblin_thief`: 17×36 (unofficial data), 80 HP, damage 20,
  defense 6, KB resist 0.30.
- AI: `Ai::Skeleton` reused.
- Spawn: `GOBLIN_ENEMIES` (5 entries), Hardmode flag false.
- Sprite: `NPC_27` (40×56, 16 frames).

## Limitations and open questions

- Hitbox is not officially published; speeds and timings either.
- Coin stealing in Expert is not modeled.
