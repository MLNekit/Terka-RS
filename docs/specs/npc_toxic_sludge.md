# Toxic Sludge

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::ToxicSludge` (internal id 302), shared `Ai::Slime`.

## Stats (Terraria NPC 141, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Slime, Underground/Cavern, Hardmode | high |
| AI | Slime AI | high |
| Max Life | 150 | high |
| Contact damage | 50 | high |
| Defense | 18 | high |
| KB resist | 20% | high |
| Hitbox | 37×30 at scale 1.1 (secondary data) | medium |
| Debuff | Poisoned 50%, 10 s | high |
| Coins | 4S | high |

Drops: Gel 1–2 (100%), Slime Staff 0.01%, Bezoar 1%. Immune to Poisoned.
Royal Gel makes it passive.

## AI

- Slime AI: jumps toward the player, swims, jumps onto platforms, does not jump off them.
- No phases or projectiles; jump timings are not published.
- Expert/Master: scaling of stats, KB resist and Poisoned duration only.

## Spawn

- Hardmode, Underground/Cavern, "instead of regular slimes"; in the Underground
  group after Possessed Armor the probability is 1/2. No numeric weight.
- In the project: `UNDERGROUND` (Corruption is not modeled), a comment in the table.

## Texture

- `NPC_141`: sheet **60×108**, **3 frames 60×36** (1 column) — measured.

## Implementation in the project

- `Npc::toxic_sludge`: 37×30 (secondary data), 150 HP, damage 50, defense 18,
  KB resist 0.20.
- Contact: Poisoned with 50% chance for 10 s.
- Sprite: `NPC_141` (60×36, 3 frames). Spawn: `UNDERGROUND`, Hardmode flag.

## Limitations and open questions

- The hitbox is secondary; Slime AI timings and spawn weight are not published.
