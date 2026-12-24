# Fungi Bulb

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::FungiBulb` (internal id 256), `Ai::Plant`.

## Stats (Terraria NPC 259, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Glowing Mushroom biome | high |
| AI | Plant AI (style 13), attached to an anchor block | high |
| Max Life | 90 | high |
| Contact damage | 24 | high |
| Defense | 4 | high |
| KB resist | 100% | high |
| Hitbox | not published (26×30 in the implementation) | unconfirmed |
| Debuff | applies none | high |
| Coins | 3S 50C | medium |

Drops: banner only, after 50 kills. Immunities: Bleeding, Confused,
Poisoned, Hemorrhage; also immune to lava.

## AI

- A plant attached to an anchor block: stands in place and stretches its stem
  toward the player, like Man Eater, but less aggressively.
- Cycle: "normal" up to 6.2 tiles (5 s), "extended" up to 8.1 tiles (2.5 s).
- **Does not shoot spores** — that is done by Giant Fungi Bulb (NPC 260).
- Expert/Master: stat scaling only.
- Since 1.3.3 the anchor block cannot be destroyed (in old-gen/3DS destroying it killed the plant).

## Spawn

- Surface Glowing Mushroom biome (pre-Hardmode); in Hardmode also the
  Underground Glowing Mushroom biome. "Uncommon", effective NPC count 0.3.
- Spawn weight and limits are not published.

## Texture

- `NPC_259`: sheet **28×128**, **4 frames of 28×32** (1 column) — measured by
  decoding `NPC_259.xnb`.
- The semantics of the frames (stem extending/contracting) are not confirmed.

## Implementation in the project

- `Npc::fungi_bulb`: 26×30 (provisional), 90 HP, damage 24, defense 4,
  KB resist 1.0, `no_collision`, anchor at the bottom center.
- `Ai::Plant`: shared with Man Eater and Angry Trapper; the project's ranges are used,
  not the exact 6.2/8.1 tiles.
- Spawn: added to `UNDERGROUND` (the Glowing Mushroom biome is not modeled);
  no Hardmode gate, since on the surface the mushroom biome is available
  before Hardmode.
- Sprite: `NPC_259` (28×32, 4 frames).

## Limitations and open questions

- The hitbox is not published.
- The exact 6.2/8.1 tile ranges and cycle timings are not reproduced.
- Spawn weight and limits are not published.
- The animation frame semantics are not confirmed.
