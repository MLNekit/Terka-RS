# Alien Larva

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AlienLarva` (internal id 398), shared `Ai::Skeleton`.

## Stats (Terraria NPC 428, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Vortex), Hardmode | high |
| AI | Fighter AI (crawls slowly) | high |
| Max Life | 200 | high |
| Contact damage | 50 | high |
| Defense | 6 | high |
| KB resist | 0% | high |
| Hitbox | not published (20×14 in the project) | low |

No coins; banner. Immunities: Confused, Shimmering. No projectiles.

## AI

- Crawls slowly along the ground; does not spawn naturally, appears in a group
  of 2–3 on the death of Alien Queen; grows into Alien Hornet. Growth timings
  are not published.
- Expert/Master: stat scaling only.

## Spawn

- Only from Alien Queen (spawn chance from the pillar n/a).

## Texture

- `NPC_428`: sheet **44×170**, **5 frames 44×34** (1 column).

## Implementation in the project

- `Npc::alien_larva`: 20×14 (provisional), 200 HP, damage 50, defense 6,
  KB resist 0, `Ai::Skeleton`.
- Sprite: `NPC_428` (44×34, 5 frames).

## Limitations and open questions

- Spawning from Alien Queen and growing into Hornet are not implemented.
