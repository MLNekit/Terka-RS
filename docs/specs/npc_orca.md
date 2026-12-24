# Orca

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Orca` (internal id 213), shared `Ai::Swimmer`.

## Characteristics (Terraria NPC 692, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Ocean, Hardmode | high |
| AI | Swimming AI (16) | high |
| Max Life | 400 | high |
| Contact damage | 50 | high |
| Defense | 20 | high |
| KB resist | 30% | high |
| Immunities | Confused | high |
| Debuff | not specified (probably none) | medium |
| Hitbox | not published (120×44 in the implementation) | not confirmed |
| Coins | 1G | high |

Drops: Shrimp Po' Boy 2%; always one of the two: Diving Helmet 5% or
Shark Fin 95%; banner.

## AI

- Swimming AI: swims in water "back and forth" and moves toward the player if the player
  is in water (detection when submerged at least 1 tile).
- Described as an "enhanced version of Shark": chases the player in water.
- Behavior out of water is not explicitly described (following Shark — no flop).
- Speed in px/s is not published; AI timings are not described.
- No projectiles; contact damage only.

## Spawn

- Ocean, Hardmode.
- Chance "similar spawning chance to Sharks"; Chum Bucket effectively ×2.78
  the Orca chance.
- Weights, limits and the map-edge restriction for Orca are not separately
  confirmed.

## Texture

- `NPC_692`: sheet **136×992**, **16 frames 136×62** (1 column).
- Useful width 126–132 px across frames; a 16-frame swimming cycle
  (matches the frame count of the wiki GIF).

## Implementation in the project

- `Npc::orca`: 120×44, 400 HP, damage 50, defense 20, KB resist 0.30.
- AI: shared `Ai::Swimmer { timer }`.
- Spawn: underground roster (Ocean and water are not modelled).
- Sprite: `NPC_692`, frame 136×62, 16 frames.

## Limitations and open questions

- Hitbox is not published.
- Swimming AI parameters (acceleration, maximum speed, drag) are not
  documented.
- Behavior out of water is not explicitly described.
- In-game animation timing is not confirmed.
