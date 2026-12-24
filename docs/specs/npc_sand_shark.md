# Sand Shark

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SandShark` (internal id 269), `Ai::SandShark`.

## Stats (Terraria NPC 542, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Aquatic), Desert, Sandstorm, Hardmode | high |
| AI | Sand Shark AI (style 103) | high |
| Max Life | 360 | high |
| Contact damage | 50 | high |
| Defense | 20 | high |
| KB resist | 10% | high |
| Hitbox | 100×24 (secondary data from the wiki module) | medium |
| Debuff | none | medium |
| Coins | 4S | high |

Drops: Nachos 3.33%, Shark Fin 12.5%, Sand Shark Kite 4% (when wind is
≥20 mph). Immunity to Confused. Variants 543–545 (Bone Biter, Flesh Reaver,
Crystal Thresher) have the same AI and different textures.

## AI

- Hides in sand and periodically dashes at the player; «swims»
  in Sand/Hardened Sand/Sandstone blocks, but collides with other
  blocks.
- In water it behaves like a Shark (Swimming AI), but always targets the player.
- Exact timings, dash speed and aggro radius are not published.
- Expert/Master: only stats (KB resist 19/28%).

## Spawn

- Hardmode, Desert, during a Sandstorm; requires ≥40 connected sand
  blocks within a 9×9 square.
- Spawn weight and limits are not published.

## Texture

- `NPC_542`: sheet **120×296**, **4 frames 120×74** (1 column) — measured
  by decoding `NPC_542.xnb`.

## Implementation in the project

- `Npc::sand_shark`: 100×24 (secondary data), 360 HP, damage 50, defense 20,
  KB resist 0.10.
- `Ai::SandShark { dash_timer, dashing }`: cruise at 120 px/s; at distance
  <500 px, dash at 420 px/s for 0.4 s, then a pause of 1.6 s; while the center is in sand
  (block id 53), collisions are ignored, otherwise the normal `move_x`/`move_y`.
- Spawn: added to `DESERT_DAY` and `DESERT_NIGHT` (Sandstorm is not modeled);
  a Hardmode flag in the registry entry.
- Sprite: `NPC_542` (120×74, 4 frames).

## Limitations and open questions

- The hitbox is secondary.
- «Swimming» recognizes only regular sand (block 53), not Hardened
  Sand/Sandstone.
- Sandstorm is not modeled.
- Exact AI parameters are not published.
- Variants 543–545 are not implemented.
