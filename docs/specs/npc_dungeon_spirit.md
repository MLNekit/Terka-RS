# Dungeon Spirit

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::DungeonSpirit` (internal id 244), `Ai::DungeonSpirit`.

## Stats (Terraria NPC 288, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying), Dungeon, Hardmode, post-Plantera | high |
| AI | Dungeon Spirit AI (style 56) | high |
| Max Life | 200 | high |
| Contact damage | 70 | high |
| Defense | 30 | high |
| KB resist | 80% | high |
| Hitbox | 20×20 (secondary source) | medium |
| Debuff | none applied; immune to all debuffs except whip itself | high |
| Coins | 5S | high |

Drop: Ectoplasm 1–2 (100%), banner at 50 kills.

## AI

- Flies, ignores gravity and passes through blocks.
- Flies straight toward the player, building inertia; emits bluish particles.
- No projectiles: contact attack only.
- Exact acceleration, max speed and turn rate are not published.
- Expert/Master: only stat scaling and KB resist 82/84%.

## Appearance

- No natural spawn: appears from the remains of a killed Dungeon enemy
  under certain conditions (Hardmode post-Plantera; enemy with >100 max HP;
  drops coins; killed against a natural Dungeon Brick Wall; not another Dungeon Spirit).
- Chance 1/13 (Expert 1/9), depends on the nearest player's luck.
- Not modeled in the project: there is no Dungeon biome detection.

## Texture

- `NPC_288`: sheet **28×102**, **3 frames 28×34** (1 column) — measured by
  decoding `NPC_288.xnb`.
- 2×2 pixel duplication (logical frame 14×17).
- Semantics of the 3 frames (hover cycle) are unconfirmed.

## Implementation in the project

- `Npc::dungeon_spirit`: 20×20, 200 HP, damage 70, defense 30, KB resist 0.80,
  `no_collision`.
- `Ai::DungeonSpirit`: pursuit with inertia (acceleration 360 px/s²,
  max 240 px/s), through blocks, limited only by world bounds.
- No natural spawn (as in the original), not added to spawn tables;
  accessible via the debug `--spawn-npc`.
- Sprite: `NPC_288` (28×34, 3 frames).

## Limitations and open questions

- Exact AI parameters are not published — project values are used.
- Hitbox is secondary.
- The appearance-from-remains mechanic is not modeled.
- Frame animation semantics are unconfirmed.
- Ectoplasm drop is not implemented (as are drops in general).
