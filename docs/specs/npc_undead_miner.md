# Undead Miner

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::UndeadMiner` (internal id 223), shared `Ai::Skeleton`.

## Stats (Terraria NPC 44, Classic)

| property | value | confidence |
|---|---|---|
| Type | Undead Enemy, Cavern | high |
| AI | Fighter AI | high |
| Max Life | 70 | high |
| Contact damage | 22 | high |
| Defense | 9 | high |
| KB resist | 50% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Hitbox | not published (18×40 in the implementation, by analogy with humanoids) | unconfirmed |
| Debuff | none | high |

Drops: Steak 10%, Bone Pickaxe 5%, Mining Helmet 5%, a group (Hook 4% /
Mining Shirt 12% / Mining Pants 12% / Bomb 1–3 72%), coins 2S 50C.

## AI

- Fighter AI: walks toward the player, jumps over obstacles and up to the player's height,
  passes through platforms; normal gravity and collision.
- Does not throw pickaxes or dynamite (no projectiles).
- Opens doors and Tall Gates during Blood Moon (or 1/60 in a Graveyard);
  the shared Fighter rule: a door from the 2nd hit, a Tall Gate from the 5th.
- Mining Helmet gives a small light radius (the number is not published).
- Speed/acceleration are not published.

## Texture

- `NPC_44`: sheet **40×840**, **15 frames 40×56** (1 column).
- Useful width 30 px (x 4–33), useful height 46–48 px.
- 2×2 pixel duplication: logical grid 20×28 per frame.
- Semantics: frame 0 — rest/air, 1–14 — walking cycle (hypothesis).

## Implementation in the project

- `Npc::undead_miner`: 18×40, 70 HP, damage 22, defense 9, KB resist 0.50.
- AI: shared `Ai::Skeleton { jump_timer }` (fighter with doors).
- Helmet light is not implemented.
- Spawn: underground roster (Cavern is not singled out separately).
- Sprite: `NPC_44`, frame 40×56, 15 frames; animation idle 0, air 1,
  walking from the 2nd.

## Limitations and open questions

- Hitbox is not published.
- Speed/jump and frame timing are unconfirmed.
- The Mining Helmet light radius is numerically unknown and not implemented.
- The exact wording of the coin drop in the infobox is ambiguous.
