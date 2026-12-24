# Twinkle Popper

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::TwinklePopper` and `NpcType::Twinkle` (internal ids
396/397), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 409/410, Classic)

| parameter | Twinkle Popper (409) | Twinkle (410) |
|---|---|---|
| Max Life | 800 | 200 |
| Contact damage | 70 | 80 |
| Defense | 40 | 10 |
| KB resist | 60% | 70% |
| Hitbox | 34×42 (secondary) | 22×22 (secondary) |

No coins; banners only. Immune to Shimmering.

## AI

- The Popper walks slowly (~10 mph); with the player at ≤43.75 tiles and a clear
  line of sight, it stops and once per second "spits out" a Twinkle
  (not while jumping/falling).
- The Twinkle runs fast (~31 mph), explodes after ~4 s or under the player,
  releasing 3 sparks (Projectile 538, ~0.87 s). If killed before exploding it does not explode.

## Spawn

- Stardust Pillar zone: Popper chance 2/8, no limit; Twinkle does not spawn
  naturally.

## Texture

- `NPC_409`: **46×420**, 11 frames of 38 px (verified via the alpha channel).
- `NPC_410`: **26×100**, 5 frames of 20 px.

## Implementation in the project

- `Npc::twinkle_popper`: 34×42 (secondary data), 800 HP, damage 70,
  defense 40, KB resist 0.60, `Ai::Skeleton`.
- `Npc::twinkle`: 22×22 (secondary data), 200 HP, damage 80, defense 10,
  KB resist 0.70, `Ai::Skeleton`.
- The Twinkle spawn from the Popper and the explosion with sparks are not implemented.
- Sprites: `NPC_409` (46×38, 11), `NPC_410` (26×20, 5).

## Limitations and open questions

- Hitbox and timings are not published; offspring spawning and the explosion are not modelled.
