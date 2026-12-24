# Goblin Scout

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GoblinScout` (internal id 321), shared `Ai::Skeleton`.

## Stats (Terraria NPC 73, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Goblin, Forest, pre-Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 80 | high |
| Contact damage | 20 | high |
| Defense | 6 | high |
| KB resist | 30% | high |
| Hitbox | not published (project 17×36 provisional) | low |
| Debuff | not published | medium |
| Coins | 2S | medium |

Drop: Tattered Cloth (item 362), 1–2, 100%; banner.
Immunities: Bleeding, Confused, Poisoned, Hemorrhage.

## AI

- Fighter AI: chases, jumps, walks on platforms, opens doors and Tall Gates.
- No phases; speeds and timings not published.
- Expert/Master: stat scaling only.

## Spawn

- Daytime only on the surface in the outer sixths of the world (east/west),
  not on sand and not on corrupted blocks; chance ~1/15, up to ~1/5 after
  destroying a Shadow Orb/Crimson Heart. Also from a statue.
- The project does not model the outer-world conditions; there is no natural
  spawn.

## Texture

- `NPC_73`: sheet **40×896**, **16 frames 40×56** (1 column; boundaries
  verified against transparent rows).

## Implementation in the project

- `Npc::goblin_scout`: 17×36 (provisional), 80 HP, damage 20, defense 6,
  KB resist 0.30.
- AI: `Ai::Skeleton` reused.
- Sprite: `NPC_73` (40×56, 16 frames).

## Limitations and open questions

- Hitbox, speeds and timings are not published.
- Spawning at the world edges and Tattered Cloth as an item are not implemented.
