# Giant Fungi Bulb and Fungi Spore

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::GiantFungiBulb` (internal id 261), `Ai::Plant`;
the spore is `ProjectileType::FungiSpore`.

## Characteristics (Terraria NPC 260, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Glowing Mushroom biome, Hardmode | high |
| AI | Plant AI (style 13), anchor to a block | high |
| Max Life | 300 | high |
| Contact damage | 70 | high |
| Defense | 20 | high |
| KB resist | 100% | high |
| Hitbox | 36×36 (secondary data) | medium |
| Debuff | inflicts none | medium |
| Coins | 12S 50C | high |

Drops: banner only (shared Fungi Bulb Banner). Immunities: Bleeding,
Confused, Poisoned, Hemorrhage; also lava.

## Projectile: Fungi Spore (Terraria NPC 261, Projectile NPC)

| property | value |
|---|---|
| AI | Spore AI (style 50) |
| Damage | 80 / 160 / 240 (post-Plantera 144 / 216) |
| Max Life | 1 (killed by a single hit) |
| Defense | 0 |
| Hitbox | 12×12 |

Flies toward the target, breaks on blocks, glides down in a "serpentine"; in Expert
it moves more chaotically.

## AI

- A plant attached to an anchor block: stretches its stem toward the player through blocks.
- Cycle: "normal" up to 21.9 tiles (5 s), "extended" up to 28.4 tiles (2.5 s).
- With direct line of sight it releases a spore once every 2.5 s; a hit on the plant
  resets the cooldown.
- Expert/Master: stats only; in Expert the spore moves more chaotically.
- Since 1.3.3 the anchor block cannot be destroyed.

## Spawn

- Hardmode, Glowing Mushroom biome (surface and underground).
- `npcSlots` = 0.3; spawn weight and limits are not published.

## Texture

- `NPC_260`: sheet **46×92**, presumably **2 frames 46×46** — measured
  by decoding; the split is secondary.
- `NPC_261` (spore): **12×18**, one frame.

## Implementation in the project

- `Npc::giant_fungi_bulb`: 36×36, 300 HP, damage 70, defense 20, KB resist 1.0,
  `no_collision`, `Ai::Plant` with an anchor at the bottom center.
- `Ai::Plant` is extended with the fields `attack_timer` and `aiming` (shared by shooting
  plants — will also be useful for Clinger); for Man Eater, Angry Trapper and Fungi Bulb
  the timer is disabled.
- Firing: when the target is within 448 px (28 tiles) and there is direct line of sight, once
  every 2 s a spore is released.
- Projectile: hazard `ProjectileType::FungiSpore`, damage 80, 12×12,
  speed toward the player 120 px/s horizontally and 180 px/s downward.
- Spawn: added to `UNDERGROUND` + `hardmode` in the registry entry.
- Sprites: `NPC_260` (46×46, 2 frames), spore `NPC_261` (12×18).

## Limitations and open questions

- The plant hitbox is secondary.
- Timings, spore speeds and the exact "serpentine" mechanics are not published.
- Frame semantics are not confirmed.
- Spawn weight and limits are not published.
