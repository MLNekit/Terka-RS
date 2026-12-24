# Crimson Axe

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::CrimsonAxe` (internal id 376), shared `Ai::Flying`
without collision.

## Characteristics (Terraria NPC 179, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Underground Crimson, Hardmode | high |
| AI | Flying Weapon AI | high |
| Max Life | 200 | high |
| Contact damage | 80 | high |
| Defense | 18 | high |
| KB resist | 60% | high |
| Hitbox | not published (40×40 in the project) | low |
| Debuff | Cursed 33%, 4 s | high |
| Coins | 10S | medium |

Drops: Meat Grinder 0.5%, Nazar 1%, Eater Of Life 0.5%, Wicked Armlet 4%,
banner. Immunities: Poisoned, Hemorrhage, On Fire!, Hellfire, Bleeding,
Confused. No projectiles.

## AI

- Ignores gravity and collision, spins, then dashes toward the player;
  taking damage cancels the attack and starts a new spin.
- Expert/Master: stat scaling and Cursed duration scaling.
- Timings are not published.

## Spawn

- Hardmode, on Crimson blocks (Crimson grass, Crimstone, Crimsand, Red Ice)
  even outside the biome; special conditions "the player recently acted".
  Weights are not published.

## Texture

- `NPC_179`: sheet **68×330**, **5 frames of 68×66** (boundaries by transparent rows).

## Implementation in the project

- `Npc::crimson_axe`: 40×40 (provisional), 200 HP, damage 80, defense 18,
  KB resist 0.60, no collision, `Ai::Flying`.
- Contact: Cursed 4 s with a 1/3 chance (shared branch with Enchanted Sword and
  Cursed Hammer).
- Sprite: `NPC_179` (68×66, 5 frames).

## Limitations and open questions

- Hitbox and timings are not published; spinning/dashing are simplified.
