# Bee

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Bee` / `SmallBee` (internal ids 196/197), shared
`Ai::Flying`.

## Stats (Terraria NPC 210/211, Classic)

| property | Bee (210) | Small Bee (211) | confidence |
|---|---|---|---|
| Max Life | 20 | 10 | high |
| Contact damage | 20 | 15 | high |
| Defense | 5 | 2 | high |
| KB resist | 50% | 50% | high |
| Immunities | Bleeding, Confused, Poisoned, Hemorrhage | same | high |
| Hitbox | not public (16×16 / 10×10 in the implementation) | unconfirmed | unconfirmed |
| Coins | probably none | probably none | medium |

The Poisoned debuff is applied only in Expert/Master (2–6 s); it is absent in
Classic. The wiki does not list any unique drops.

## AI

- Flying AI (aiStyle 5): flies toward the target, turns to face it, no gravity;
  normal tile collision.
- Contact attack only.
- Since 1.4.0.1 the bee also attacks the nearest enemy (other than itself and
  Queen Bee), taking contact damage from it; in the project the target is the
  player only.
- Max speed and acceleration are not published.

## Spawn

- Bee Hive / Jungle / Underground Jungle; also found in Hardmode.
- Sources: destroying hives, Hive traps (2–3 bees), summoning Queen Bee,
  Shaking a Mahogany tree, natural spawn.
- Weights and limits are not published.

## Textures

- `NPC_210`: sheet **16×72**, **4 frames 16×18** (1 column).
- `NPC_211`: sheet **10×48**, **4 frames 10×12**.
- Frame semantics (wing flap) are unconfirmed.

## Implementation in the project

- `Npc::bee`: 16×16, 20 HP, damage 20, defense 5, KB resist 0.50.
- `Npc::small_bee`: 10×10, 10 HP, damage 15, defense 2, KB resist 0.50.
- AI: shared `Ai::Flying`.
- Contact Poisoned is not added: it does not exist in Classic.
- Spawn: both variants are in the underground roster (hives and Jungle are not modeled).
- Sprites: `NPC_210`/`NPC_211`, 4 frames each.

## Limitations and open questions

- Hitboxes are not published.
- AI numbers are unconfirmed.
- Bees attacking enemies are not modeled (player only as target).
- Spawning from hives/traps and from Queen Bee is not modeled.
- Animation timing is unconfirmed.
