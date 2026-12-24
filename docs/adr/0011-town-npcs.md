# 0011. Town NPCs

## Context

The project only had hostile NPCs. Truffle (original NPC 160) requires a
town system: passive AI, move-in via housing with a biome condition, a shop,
a defensive attack. The id spaces are different: the registry id of Truffle (281) is not equal to
the original 160, which remains only the texture id `NPC_160`.

## Decision

- Reuse `Npc` with a new `Ai::TownNpc(TownState)` instead of a separate
  entity: `Npc` already has physics, collision, networking, and rendering.
- `TownState` stores the house bounds, the wandering timer, and the attack cooldown.
- Passive AI: gravity, slow walking, turning around at a wall/house boundary,
  without chasing the player.
- Housing is checked in a simplified way: bounded flood fill around the player, a room by
  area/walls/entrance/floor; mushroom residents require ≈100 tiles of
  mushroom grass near the house.
- Move-in once every 5 s: if the species is available (Hardmode), none is alive, and a house is found,
  the NPC appears in the house. The homeless state is not modeled.
- Shop: `shop_entries(kind)` data + world progress; network exchange
  by the `SHOP_SYNC` extension module (id 255).
- Truffle Spore: a friendly hazard that hits hostile NPCs, not players.

## Phases

0. ADR, spec, LEDGER.
1. Foundation: `Ai::TownNpc`, `Npc::truffle`, passive AI, exclusion from
   despawn/limit, sprite, golden.
2. Housing + move-in + passing Hardmode through from the save.
3. Shop: data, coins, local UI.
4. Networked shop.
5. Truffle Spore.

## Consequences

- Original ids from `.wld` (`TownNpc.id`) must not be passed to
  `NpcType::from_id` — an explicit mapping is needed.
- Assumptions (hitbox, spore cooldown, biome threshold, housing rules) are marked
  in the LEDGER per ADR 0008.
- `Truffle.hardmode() == true` changes the Hardmode golden list.
