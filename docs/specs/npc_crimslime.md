# Crimslime

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Crimslime` (internal id 301), shared `Ai::Slime`.

## Stats (Terraria NPC 183, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Slime, The Crimson, Hardmode | high |
| AI | Slime AI | high |
| Max Life | 200 | high |
| Contact damage | 60 | high |
| Defense | 26 | high |
| KB resist | 0% | high |
| Hitbox | 44×33 (secondary data; texture frame 44×34) | medium |
| Debuff | Darkness 25%, 15 s | high |
| Coins | 4S | high |

Spawn sizes 85/100/115% with separate variants LittleCrimslime (-24)
and BigCrimslime (-25); their stats are not modeled.
Drops: Gel 2–4 (100%), Blindfold 1%, Meat Grinder 0.5%, Monster Meat 0.07%,
banner. Immunity to Bleeding, Hemorrhage, Poisoned. Royal Gel makes it passive.

## AI

- Slime AI: jumps at the player, swims, jumps onto platforms, does not jump off.
- No phases or projectiles; jump timings are not published.
- Expert/Master: only stat scaling, KB resist and Darkness duration.

## Spawn

- Hardmode, The Crimson. Weights and limits are not published.
- In the project: `UNDERGROUND` (Crimson is not modeled), a comment in the table.

## Texture

- `NPC_183`: sheet **44×68**, **2 frames 44×34** (1 column) — measured.

## Implementation in the project

- `Npc::crimslime`: 44×33 (secondary data), 200 HP, damage 60, defense 26.
- Contact: Darkness with a 25% chance for 15 s.
- Sprite: `NPC_183` (44×34, 2 frames). Spawn: `UNDERGROUND`, Hardmode flag.

## Limitations and open questions

- The hitbox is secondary; Slime AI timings are not published.
- Size variants (Little/Big) are not implemented.
