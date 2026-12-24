# Pixie

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Pixie` (internal id 330), shared `Ai::Flying`.

## Characteristics (Terraria NPC 75, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, The Hallow, Hardmode | high |
| AI | Hovering AI (hovers ≤ ~4 tiles above the ground, climbs walls) | high |
| Max Life | 150 | high |
| Contact damage | 55 | high |
| Defense | 20 | high |
| KB resist | 40% | high |
| Hitbox | not published (20×20 provisional in the project) | low |
| Debuff | Silenced 10% 7 s; Slow 12.5% 15 s | high |
| Coins | 3S 50C | medium |

Drops: Pixie Dust 1–3 (100%), Fast Clock 1%, Megaphone 1%,
Enchanted Pixie Dust 0.5% (after a mech boss), banner. Immune to Confused.
No projectiles.

## AI

- Hovers and bobs, climbs walls toward the player.
- Exact Hovering AI speeds and timings are not published.
- Expert/Master: stat scaling and debuff durations.

## Spawn

- Common in the Hallow on the surface in Hardmode; weights are not published.

## Texture

- `NPC_75`: sheet **54×136**, **4 frames of 54×34** (1 column; inferred from height).

## Implementation in the project

- `Npc::pixie`: 20×20 (provisional), 150 HP, damage 55, defense 20,
  KB resist 0.40.
- AI: shared `Ai::Flying` (the hover height limit is not modeled).
- Contact: Silenced 7 s (1/10) and Slow 15 s (1/8).
- Sprite: `NPC_75` (54×34, 4 frames).
- Spawn: the Hallow biome is not modeled, so there is no natural spawn; Hardmode flag.

## Limitations and open questions

- Hitbox and Hovering AI parameters are not published.
- Drops are not added.
