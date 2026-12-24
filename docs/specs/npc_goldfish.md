# Goldfish

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Goldfish` / `CorruptGoldfish` / `ViciousGoldfish`
(internal ids 203–205), shared `Ai::Swimmer`.

## Variants

| variant | Terraria NPC id | HP | damage | def | KB | role |
|---|---|---|---|---|---|---|
| Goldfish | 55 | 5 | 0 | 0 | 50% | critter, caught with Bug Net |
| Goldfish Walker | 230 | 5 | 0 | 0 | 0% | walks in rain (Passive AI) |
| Corrupt Goldfish | 57 | 100 | 30 | 6 | 0% | Corruption enemy |
| Vicious Goldfish | 465 | 110 | 31 | 7 | 0% | Crimson enemy |
| Gold Goldfish | 592 | 5 | 0 | 0 | 50% | rare critter (1/400) |
| Gold Goldfish Walker | 593 | 5 | 0 | 0 | 0% | walking form |

There is no Hallow variant. Three main ones are implemented: 55, 57, 465; walker- and
gold-variants are not covered.

## AI

- Swimming AI (16): swim back and forth in water, turn around at blocks.
- Corrupt/Vicious chase the player in water; regular and gold Goldfish do not
  chase.
- Out of water they flop in place without losing HP; in rain they turn into
  Walkers and walk.
- Timings and speeds are not published.
- No projectiles; no debuffs.

## Spawn

- Goldfish: water in any biome (replaced by Walker in rain).
- Corrupt/Vicious: water in Corruption/Crimson, conversion on Blood Moon,
  powder, statue.
- Gold Goldfish: 1/400 on spawn.
- Weights and limits are not published.

## Textures

- `NPC_55/57/465/592`: sheets **38×168**, **6 frames 38×28** (1 column).
- `NPC_230/593`: sheets **25×180**, **6 frames 25×30**.
- Frames 0–3 — swimming, 4–5 — "flop" on the ground (hypothesis from appearance).

## Implementation in the project

- `Npc::goldfish`: 26×22, 5 HP, damage 0, KB resist 0.50.
- `Npc::corrupt_goldfish`: 26×22, 100 HP, damage 30, defense 6.
- `Npc::vicious_goldfish`: 26×22, 110 HP, damage 31, defense 7.
- Hitboxes are safety values (the original ones are not published).
- AI: shared `Ai::Swimmer { timer }`.
- Spawn: all three in the underground roster (water and biomes are not modeled).
- Sprites: `NPC_55/57/465`, frame 38×28, 6 frames.

## Limitations and open questions

- Walker- and Gold-variants (230/592/593) are not implemented.
- Flop/rain conversion and out-of-water behavior are approximated by the shared Swimmer.
- Hitboxes are not published.
- Animation timings and semantics of frames 4–5 are unconfirmed.
