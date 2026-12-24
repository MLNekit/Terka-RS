# Corrupt Slime and Slimeling

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::CorruptSlime` (internal id 257), `NpcType::Slimeling`
(id 258), shared `Ai::Slime`.

## Stats (Terraria NPC 81 and Slimeling, Classic)

Corrupt Slime:

| property | value | confidence |
|---|---|---|
| Type | Enemy (Slime), Corruption/Underground Corruption, Hardmode | high |
| AI | Slime AI | high |
| Max Life | 170 | high |
| Contact damage | 55 | high |
| Defense | 20 | high |
| KB resist | 0% | high |
| Hitbox | 44×33 (secondary data, scale 1.1) | medium |
| Debuff | Darkness, 25% chance, 15 s | high |
| Coins | 4S | high |

Slimeling: 90 HP, 45 damage, defense 10, KB resist −20%, hitbox 24×18,
scale 0.6, same Darkness (25%, 15 s).

Drops: Gel 2–4 (100%), Meat Grinder 0.5%, Blindfold 1%, Monster Meat 0.07%;
banner. Immunities: Bleeding, Hemorrhage, Poisoned.

## AI

- Slime AI: hops toward the player, stays on water and moves faster in it,
  jumps up onto platforms but does not jump down from them.
- Passive on the surface during the day until damaged.
- Expert/Master: stat scaling only.

## Splitting

- On death, a Corrupt Slime spawns **2–3 Slimelings**; the exact distribution
  is not published.
- On spawn, the children may briefly "pass" through blocks.

## Spawn

- Corrupt Slime: Corruption and Underground Corruption, Hardmode only;
  spawn weight and caps are not published.
- Slimeling: no natural spawning, appears only from its parent.

## Texture

- `NPC_81`: sheet **44×68**, **2 frames of 44×34** (1 column) — measured
  by decoding.
- There is no separate texture for Slimeling (`NPC_-1.xnb` is absent): the original
  draws it with the same texture at scale 0.6.

## Project implementation

- `Npc::corrupt_slime`: 44×33, 170 HP, damage 55, defense 20;
  `Npc::slimeling`: 24×18, 90 HP, damage 45, defense 10; both `Ai::Slime`.
- Contact debuff Darkness (1/4 chance, 15 s) for both.
- Splitting: on Corrupt Slime death the server spawns 2–3 Slimelings via the
  shared "babies" mechanism (previously hard-wired to Baby Slime).
- Spawn: Corrupt Slime added to `UNDERGROUND` + `requires_hardmode`;
  Slimeling is available only from its parent.
- Sprites: both use `NPC_81` (44×34, 2 frames).

## Limitations and open questions

- Hitboxes are secondary or not published.
- The exact 2-versus-3 Slimeling distribution is not published.
- Scale 0.6 for Slimeling is not applied.
- Spawn weight and caps are not published.
