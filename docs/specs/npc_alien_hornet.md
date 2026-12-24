# Alien Hornet

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::AlienHornet` (internal id 399), shared `Ai::Flying`.

## Stats (Terraria NPC 427, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Vortex), Hardmode | high |
| AI | Fighter AI (flying) | high |
| Max Life | 500 | high |
| Contact damage | 75 | high |
| Defense | 20 | high |
| KB resist | 50% | high |
| Hitbox | not published (24×20 in project) | low |

No coins; banner. Immune to Shimmering. No projectiles.

## AI

- Flying chaser; spawns from Vortex Pillar portals in pairs, and also
  via regular spawning.
- Grows into an Alien Queen if not killed. Timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- Vortex Pillar zone: 2/9 chance, no cap.

## Texture

- `NPC_427`: sheet **48×396**, **9 frames of 48×44** (boundaries are multiples of 44).

## Project implementation

- `Npc::alien_hornet`: 24×20 (provisional), 500 HP, damage 75, defense 20,
  KB resist 0.50, `Ai::Flying`.
- Sprite: `NPC_427` (48×44, 9 frames).

## Limitations and open questions

- Hitbox and growth timings are not published; growth into Queen is not implemented.
