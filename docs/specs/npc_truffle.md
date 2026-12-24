# Truffle

Status: research (public wiki + 1.4.6.2 install). Implementation is partial:
Phase 1 (town NPC foundation) is done; housing/move-in, the shop and
Truffle Spore do not exist yet.

## Identification

- Terraria NPC **160**, internal name `Truffle`; projectile `Truffle Spore` —
  Projectile **590**.
- Not to be confused with Truffle Worm (critter) and Shrimpy Truffle (mount).

## Classification (Terraria)

- Town NPC, vendor, Hardmode-exclusive.
- The only NPC that requires a specific biome to move in —
  Glowing Mushroom.
- AI: Passive AI (walks around the house, "breathes", goes inside at night).
- When threatened, releases Truffle Spore (Projectile 590): spores hang in the air
  and burst into a cloud on contact with an enemy.

## Stats (secondary wiki data)

| property | value |
|---|---|
| Max Life | 250 |
| Damage | 10 |
| Defense | 15 |
| KB resist | 50% |
| Hitbox | not published |

## Shop

- Always: Mushroom Cap (2G), Strange Glowing Mushroom (45G), My Son (1G),
  Dark Blue Solution (15S).
- After any mech boss: Mushroom Spear (70G), Hammush (40G).
- After Plantera: Autohammer (1P).
- Any Pylon (10G) with a suitable biome and a second NPC nearby.

## Move-in

- Can appear homeless at the start of Hardmode.
- Can only move into a house in a surface Glowing Mushroom biome
  (once moved in, it counts as "unlocked" there and can relocate to a mushroom
  house at any height).
- ~100 tiles of Mushroom grass + Glowing Mushroom plants create the biome.

## Texture

- `NPC_160`: sheet **32×1380**, **23 frames of 32×60** (1 column), all frames
  unique by ARGB — measured by decoding.

## What is implemented and what is not

- Phase 1 (foundation): `NpcType::Truffle = 281` (Hardmode), `Ai::TownNpc`,
  passive AI (wandering within house bounds, no pursuit of the player),
  no contact damage to the player, persistence on despawn,
  sprite `NPC_160` (23 frames of 32×60).
- Phase 2: housing (flood fill), move-in every 5 s, Hardmode propagation from `.wld`.
- Phase 3a: shop data (`TRUFFLE_SHOP`, `resolve_shop`, `pay_coins`).
- Phase 3b: local shop UI (`shop.rs`): panel with rows,
  name and price, purchase on click, opening with right click, Escape.
  World progress (mech boss/Plantera) is not tracked by the client yet, so
  only the always-sold rows are visible.
- Phase 5: Truffle Spore — a friendly hazard (`ProjectileType::TruffleSpore`,
  `Projectile_590` 96×20), damaging hostile NPCs but not players, not town
  NPCs and not its owner; Truffle fires it every 2.5 s at the nearest enemy
  within 40 tiles.
- Not implemented: networked shop (Phase 4). Phase plan: ADR 0011
  (docs/adr/0011-town-npcs.md).

## Limitations and open questions

- Hitbox, numeric AI style and Truffle Spore parameters are not published.
- Per-frame semantics of the 23 frames are not published.
- Exact housing requirements for Truffle are only partially published.
