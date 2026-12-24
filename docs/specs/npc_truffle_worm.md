# Truffle Worm

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TruffleWorm` (internal id 379), shared `Ai::Critter`
without collision.

## Stats (Terraria NPC 374, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, Glowing Mushroom, Hardmode | high |
| AI | Passive Worm AI (flees from the player) | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Item (Item 2673): bait power **666**, use time 15, sells for 10G, placeable
in a Terrarium/Truffle Worm Cage. As bait it works **only in the Ocean** and
summons **Duke Fishron**, always consumed (Tackle Box does not help).
The related NPC 375 `TruffleWormDigger` (Worm AI, KB 100%) is not described publicly.

## Spawn

- Hardmode, Mushroom grass in the Glowing Mushroom biome: 2/3 chance of a «mushroom»
  entity, then 1/5 that it is a Truffle Worm; depends on Luck.

## Texture

- `NPC_374`: sheet **38×144**, **4 frames 38×36** (1 column).

## Implementation in the project

- `Npc::truffle_worm`: 24×12 (provisionally), 5 HP, damage 0, defense 0,
  no collision, `Ai::Critter`.
- Sprite: `NPC_374` (38×36, 4 frames).

## Limitations and open questions

- Summoning Duke Fishron with this bait is not implemented; item 2673 is not registered.
