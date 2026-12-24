# Antlion Charger

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AntlionCharger` / `GiantAntlionCharger` (internal ids
180/181), `Ai::AntlionCharger { jump_timer }` via the shared
`update_ground_fighter` (fighter without opening doors).

## Variants

| variant | Terraria NPC id | HP | damage | def | KB | texture |
|---|---|---|---|---|---|---|
| Antlion Charger | 580 | 80 | 25 | 10 | 50% | `NPC_580`, 66×32, 6 frames |
| Giant Antlion Charger | 508 | 110 | 38 | 16 | 60% | `NPC_508`, 84×40, 6 frames |

Both: Fighter AI, Underground Desert, shared banner and drops. They differ
in size and stats.

## AI

- Ground Fighter AI: walks, falls, jumps over obstacles and pits,
  walks on platforms.
- While moving it accelerates and rams the player; a hit almost does not
  interrupt the dash (KB resist). The wiki notes a super-speed bug with a long
  chase without a target — not documented numerically.
- Does not open doors.
- Exact acceleration/max speed/timers are not published.
  In the implementation speed is 120 px/s, acceleration 252 px/s².

## Spawn

- Underground Desert (both variants), time of day unrestricted.
- Surface Desert in Sandstorm: after Eye of Cthulhu (pre-Hardmode).
- "Can spawn anywhere when Hardened Sand Walls are present".
- Weights and limits are not published.

## Implementation in the project

- `Npc::antlion_charger`: 62×28, 80 HP, damage 25, defense 10, KB resist 0.50.
- `Npc::giant_antlion_charger`: 80×36, 110 HP, damage 38, defense 16, KB 0.60.
  Hitboxes are by visible content (the original ones are not published).
- Shared `update_ground_fighter` with the `CHARGER_FIGHTER` spec (the same helper
  as Lamia; the function was renamed from `update_lamia`).
- Spawn: both variants in the underground roster.
- Sprites: `NPC_580`/`NPC_508`, 6 frames, cycle 0–5.

## Limitations and open questions

- Hitboxes and exact dash constants are not confirmed.
- The super-speed bug is not reproduced.
- The Sandstorm spawn and the Eye of Cthulhu condition are not modelled.
- Immunities in the wiki data are empty (not confirmed).
