# Pigron

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::PigronCorruption` / `PigronHallow` / `PigronCrimson`
(internal ids 145/146/147), `Ai::Pigron { phasing, blocked }`.

## Identification

| variant | Terraria NPC id | texture |
|---|---|---|
| Corruption (purple) | 170 | `NPC_170` |
| Hallow (pink) | 171 | `NPC_171` |
| Crimson (red) | 180 | `NPC_180` |

One enemy with three cosmetic variants: stats and behavior are identical.

## Stats (Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Hardmode | high |
| Max Life | 210 | high |
| Contact damage | 70 | high |
| Defense | 16 | high |
| KB resist | 50% | high |
| Debuff | none | high |
| Coins | 20S | high |
| Hitbox | not published (90×66 in the implementation, per frame) | unconfirmed |

Drops: Bacon 6.67%, Pigron Minecart 1%, Pigron Kite 4%, Ham Bat 4%,
Eater Of Life 0.5% (Corrupt/Crimson), Crystallize 0.5% (Hallow).

## AI

- Base Demon Eye AI (type 2): flies, chases the player, bounces off
  walls, turns slowly.
- **Phasing**: if the line of sight to the player is blocked by blocks for a long time,
  the Pigron becomes transparent and flies through solid blocks; when
  it resumes attacking it becomes visible again.
- Acceleration, max speed, and phase timings are not published.
  In the implementation: speed 110 px/s, smoothing 2/s, phase after 1.5 s without
  line of sight.
- No projectiles, contact damage only.

## Spawn

- Hardmode required; Cavern layer.
- Player in Corruption, Crimson, or Hallow; snow/ice under the spawn tile.
- No town NPC nearby, no safe wall, the player moved recently;
  Shadow Candle cancels the restrictions.
- Statue spawns a random variant.

## Textures

- `NPC_170/171/180`: sheets **90×924**, **14 frames 90×66** (1 column).
- The frames are fully opaque: Pigron transparency is drawn via alpha on top,
  not baked into the sheet.
- A 14-frame wing-flap cycle; the frame order matches the wiki GIF,
  the purpose of individual frames is unconfirmed. Tempo ≈4 ticks per frame
  (hypothesis).

## Implementation in the project

- `Npc::pigron`: 90×66, 210 HP, damage 70, defense 16, KB resist 0.50.
- `Ai::Pigron { phasing, blocked }`: flight toward the target with smoothing,
  bouncing off walls; with no line of sight for 1.5 s, `no_collision`
  is enabled and the NPC passes through blocks; phasing holds while
  the body intersects a block, and turns off when line of sight is clear.
- Spawn: the three variants are added to the underground roster (the ice biome and
  Corruption/Crimson/Hallow are not modeled).
- Sprites: `NPC_170/171/180`, frame 90×66, 14 frames, flight cycle 0–13.

## Limitations and open questions

- Hitbox not published: 90×66 is the upper bound from the frame.
- Phase timings, accelerations, and turn speed are unconfirmed.
- Visual transparency while phasing is not reproduced (no
  sprite alpha change).
- Hardmode gating, the ice biome, and the evil/hallow biomes are not modeled;
  immunities are not published.
