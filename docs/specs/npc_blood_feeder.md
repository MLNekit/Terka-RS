# Blood Feeder

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::BloodFeeder` (internal id 229), shared `Ai::Swimmer`.

## Stats (Terraria NPC 241, Classic)

| property | value | confidence |
|---|---|---|
| Type | Aquatic enemy, The Crimson, Hardmode | high |
| AI | Swimming AI (16) | high |
| Max Life | 150 | high |
| Contact damage | 50 | high |
| Defense | 20 | high |
| KB resist | 0% | high |
| Immunities | Confused | high |
| Debuff | not documented (probably none) | medium |
| Hitbox | not public (32×24 in the implementation) | unconfirmed |
| Coins | 5S | high |
| Effective NPC count | 0.5 | high |

Drops: Monster Meat 0.07%, banner.

## AI

- Swimming AI: swims back and forth in water, turns around at walls,
  slight zigzag.
- Chases the player **only if the player is in water**.
- Out of water it «flops»: thrashes/jumps, contact damage remains.
- Speeds, acceleration and timings are not public.
- No projectiles.

## Spawn

- Hardmode, The Crimson, in water bodies.
- Blood Moon is not required.
- The layer is not documented separately; spawn weight is not published.
- Effective NPC count 0.5 (two occupy one slot).

## Texture

- `NPC_241`: sheet **36×180**, **6 frames 36×30** (1 column).
- Useful width 32 px; frames 0 and 2 are pixel-identical.
- Semantics: 0–3 swimming cycle, 4–5 presumably «flop» (hypothesis).

## Implementation in the project

- `Npc::blood_feeder`: 32×24, 150 HP, damage 50, defense 20, KB resist 0.
- AI: shared `Ai::Swimmer { timer }`.
- Contact debuff is not added (not documented in the wiki).
- Spawn: underground roster; `requires_hardmode(BloodFeeder)` = true.
- Sprite: `NPC_241`, frame 36×30, 6 frames.

## Limitations and open questions

- Hitbox is not public.
- Swimming AI speeds/acceleration and animation timing are unconfirmed.
- The «player in water» check is implemented by the shared Swimmer logic.
- Spawn weight and the surface/underground Crimson distinction are not documented.
- The semantics of frames 4–5 are unconfirmed.
