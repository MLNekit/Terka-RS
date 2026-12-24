# Herpling

Status: research (public wiki + 1.4.6.2 installation + behavior reference).
Implementation: `NpcType::Herpling` (internal id 194), shared `Ai::Derpling`
(Herpling AI, style 41).

## Stats (Terraria NPC 174, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Hardmode | high |
| AI | Herpling AI (style 41) | high |
| Max Life | 220 | high |
| Contact damage | 65 | high |
| Defense | 26 | high |
| KB resist | 70% | high |
| Immunities | Confused | high |
| Debuff | none | high |
| Hitbox | 52×26 (reference 1.4.5.6, not officially published) | high |
| Coins | 4S 50C | high |

Drops: Meat Grinder 0.5%, Monster Meat 0.07%, banner.

## AI

- Herpling AI: ground jumper with normal gravity and collision; does not
  fly and does not pass through blocks.
- Accelerates via a series of low jumps and air "strafing" toward the player;
  every 4th jump is higher and longer.
- Reference details: jump charge +5/tick (distance bonus up to +30),
  normal jump −5, strong −9, air control +0.2 to X when
  |X| < 3, friction ×0.8, gravity 0.3 px/tick², max fall 10.
- No projectiles; contact damage only.

## Spawn

- The Crimson (surface and underground), Hardmode required.
- Crimson grass, Crimstone, Red Ice, Crimsand; Crimtane in Underground Crimson.
- The chance in the Crimson branch depends on a chain of conditions; exact weights are not published.

## Texture

- `NPC_174`: sheet **70×230**, **5 frames 70×46** (1 column).
- Frames by state: 0 — on ground, 1 — rising, 2 — apex, 3 — falling,
  4 — Bestiary only.

## Implementation in the project

- `Npc::herpling`: 52×26, 220 HP, damage 65, defense 26, KB resist 0.70.
- AI: `Ai::Derpling` reused (the same Herpling AI); jump constants
  simplified and shared with Derpling, stats differ.
- Spawn: underground roster (Crimson not modeled).
- Sprite: `NPC_174`, frame 70×46; animation idle 0, rise/fall 2, walk 1–3.

## Limitations and open questions

- Exact Herpling jump constants (different from Derpling) were not ported.
- Hitbox is not officially published.
- Spawn weights and limits are not published.
