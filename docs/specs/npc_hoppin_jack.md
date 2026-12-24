# Hoppin' Jack

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::HoppinJack` (internal id 336), shared `Ai::Slime`.

## Characteristics (Terraria NPC 304, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Halloween/Graveyard, Hardmode | high |
| AI | Slime AI (but not counted as a slime) | high |
| Max Life | 175 | high |
| Contact damage | 80 | high |
| Defense | 20 | high |
| KB resist | 50% | high |
| Hitbox | 37×30 (secondary data) | medium |
| Debuff | not published | low |
| Coins | 5S | high |

Drops: coins and the banner only (no Gel).
Immunities: Bleeding, Hemorrhage, Poisoned. No projectiles.

## AI

- Jumps at the player: two regular jumps, then a high one (up to 3.56 and 6.42
  tiles); cooldowns 1 s / 1.67 s drop to 0.17 / 0.28 s after taking damage.
- Royal Gel does not pacify it (it is not counted as a slime).
- Expert/Master: stat scaling.

## Spawn

- Forest at night during the Halloween season; Graveyard year-round.
  Weights and limits are not published.

## Texture

- `NPC_304`: sheet **48×80**, **2 frames 48×40** (1 column; inferred from 80/2).

## Implementation in the project

- `Npc::hoppin_jack`: 37×30 (secondary data), 175 HP, damage 80,
  defense 20, KB resist 0.50.
- AI: shared `Ai::Slime` (the "2 regular + high jump" cycle is not modelled).
- Sprite: `NPC_304` (48×40, 2 frames).
- Spawn: Halloween/Graveyard are not modelled; the Hardmode flag is true.

## Limitations and open questions

- Spawn weights, exact jump timings and debuffs are not published.
