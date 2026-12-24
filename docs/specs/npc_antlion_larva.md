# Antlion Larva

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::AntlionLarva` (internal id 283), `Ai::AntlionLarva`.

## Stats (Terraria NPC 582, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Underground Desert, pre-Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 30 | high |
| Contact damage | 10 | high |
| Defense | 2 | high |
| KB resist | 25% | high |
| Hitbox | not published (18×14 in implementation) | unconfirmed |
| Debuff | none | medium-high |
| Coins | 40C | high |

Drops: Antlion Mandible 16.67%, banner.

## AI

- Fighter AI: fast, jumps high, appears in crowds; small size.
- Speeds and jump intervals are not published.
- Expert/Master: stat scaling only (KB resist 33/40%).
- No projectiles.

## Spawn

- No regular spawn: appears only when **Antlion Eggs** are destroyed
  (2×1, clusters in the Underground Desert); several larvae can emerge from
  one egg.
- Spawn weights and limits are not applicable or not published.

## Texture

- `NPC_582`: sheet **34×144**, **4 frames of 34×36** (1 column) — measured by
  decoding.

## Project implementation

- `Npc::antlion_larva`: 18×14 (provisional), 30 HP, damage 10, defense 2,
  KB resist 0.25.
- `Ai::AntlionLarva { jump_timer }`: `update_fighter` with `LARVA_FIGHTER`
  (180 px/s, high jump).
- Spawn: not added to the tables (in the original only from eggs), available
  via `--spawn-npc`; Hardmode flag `false`.
- Sprite: `NPC_582` (34×36, 4 frames).

## Limitations and open questions

- Hitbox is not published.
- Antlion Eggs are not modeled.
- Speeds and timings are not published.
- Animation frame semantics are unconfirmed.
