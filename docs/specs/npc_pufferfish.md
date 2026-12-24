# Pufferfish

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Pufferfish` (internal id 208), shared `Ai::Swimmer`.

## Stats (Terraria NPC 688, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter (not hostile) | high |
| Max Life | 5 | high |
| Contact damage | 0 | high |
| Defense | 0 | high |
| KB resist | 50% | high |
| Immunities | Confused | high |
| Debuff | none | high |
| Hitbox | **32×16** | high |
| Gravity | none (`noGravity`) | high |
| Drops/coins | none (caught with Bug Net, item 5511) | high |

Introduced in 1.4.5.0. Bestiary registration counts by proximity, not by killing it.

## AI

- Swimming AI (16): swims left/right in water, turns at walls,
  slight zigzag.
- Out of water it **puffs up** (frames 4–5) and, once puffed, rises to the surface;
  it also puffs up when hit.
- Exact speeds and timings are undocumented.
- Whether it follows the player in water is not ruled out by the AI summary, but is unconfirmed.

## Spawn

- Ocean, in water; Hardmode not required; a "rare critter".
- Weights, caps, time and weather are undocumented.

## Texture

- `NPC_688`: sheet **46×252**, **6 frames of 46×42** (1 column).
- Frames 0–3 — normal swimming (content exactly within the 32×16 hitbox),
  4–5 — puffed state (sprite 42×38 is larger than the hitbox).

## Project implementation

- `Npc::Pufferfish`: 32×16, 5 HP, damage 0, defense 0, KB resist 0.50.
- AI: shared `Ai::Swimmer { timer }`.
- Spawn: underground roster (Ocean and water are not modeled).
- Sprite: `NPC_688`, 46×42 frame, 6 frames (shared cycle animation; puffing frames
  are not selected separately).

## Limitations and open questions

- Puffing up and rising are not implemented separately.
- Exact frame semantics and timing are unconfirmed.
- Whether the hitbox changes when puffed is undocumented.
- Spawn weights and caps are undocumented.
