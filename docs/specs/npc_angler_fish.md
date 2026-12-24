# Angler Fish

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::AnglerFish` (internal id 209), shared `Ai::Swimmer`,
`BuffKind::Bleeding` (id 17).

## Stats (Terraria NPC 102, Classic)

| property | value | confidence |
|---|---|---|
| Type | Aquatic enemy, Hardmode | high |
| AI | Swimming AI (16) | high |
| Max Life | 90 | high |
| Contact damage | 80 | high |
| Defense | 22 | high |
| KB resist | 0% | high |
| Immunities | Confused | high |
| Debuff | Bleeding, 20% chance, 45 s | high |
| Hitbox | not published (in implementation 38×24) | unconfirmed |
| Coins | 5S | high |

Drops: Robot Hat 0.4%, Adhesive Bandage 1%, banner.

## AI

- Swimming AI: swims in water, chases the player in water; **faster than Piranha**
  (exact px/s value not published).
- Out of water it flops around and remains dangerous.
- The lure on its head gives a faint light.
- No projectiles; only contact damage + Bleeding.
- Timings, acceleration and max speed are not described.

## Spawn

- Hardmode, Cavern layer; in Jungle on any layer.
- Requires water; minimum depth is not documented.
- Weights and limits are not documented.

## Texture

- `NPC_102`: sheet **48×168**, **6 frames of 48×28** (1 column).
- Content area 38×26 (x 4..41); the face is probably to the left (lure at the left edge).
- The semantics of the 6 frames (swim cycle) are not confirmed.

## Implementation in the project

- `Npc::angler_fish`: 38×24, 90 HP, damage 80, defense 22, KB resist 0.
- AI: shared `Ai::Swimmer { timer }`.
- Contact: 1/5 chance to apply `BuffKind::Bleeding` for 45 s.
- `BuffKind::Bleeding` (id 17): blocks natural regeneration (the
  Regeneration buff and accessory regeneration) while active.
- Spawn: underground roster (water, Cavern and Jungle are not modeled).

## Limitations and open questions

- The hitbox is not published.
- The speed relative to Piranha/Shark in px/s is not confirmed: the shared
  Swimmer uses a single speed for all fish.
- Spawn weights and water body requirements are not documented.
- Animation timing and the purpose of the 6 frames are not confirmed.
