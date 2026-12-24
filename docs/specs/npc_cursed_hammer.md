# Cursed Hammer

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::CursedHammer` (internal id 377), shared `Ai::Flying`
without collision.

## Characteristics (Terraria NPC 83, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Underground Corruption, Hardmode | high |
| AI | Flying Weapon AI | high |
| Max Life | 200 | high |
| Contact damage | 80 | high |
| Defense | 18 | high |
| KB resist | 60% | high |
| Hitbox | not published (40×40 in the project) | low |
| Debuff | Cursed 33%, 4 s | high |
| Coins | 10S | high |

Drops: Meat Grinder 0.5%, Nazar 1%, Eater Of Life 0.5%, Wicked Armlet 4%,
banner. Immunities: Poisoned, Hemorrhage, On Fire!, Hellfire, Bleeding,
Confused. No projectiles.

## AI

- Like Enchanted Sword/Crimson Axe: spins, then lunges at the player through
  blocks; taking damage cancels the attack.
- Expert/Master: stat scaling and Cursed duration.
- Number of spins and timings are not published.

## Spawn

- Hardmode, Corrupt blocks (Corrupt grass, Ebonstone, Ebonsand, Purple Ice),
  special conditions "the player was recently active". Individual weight is not
  published.

## Texture

- `NPC_83`: sheet **82×492**, **6 frames of 82×82** (1 column).

## Implementation in the project

- `Npc::cursed_hammer`: 40×40 (provisional), 200 HP, damage 80, defense 18,
  KB resist 0.60, no collision, `Ai::Flying`.
- Contact: Cursed 4 s with 1/3 chance.
- Sprite: `NPC_83` (82×82, 6 frames).

## Limitations and open questions

- Hitbox and timings are not published; spin/lunge are simplified.
