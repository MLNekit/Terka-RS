# Jungle Slime

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::JungleSlime` (internal id 425), shared `Ai::Slime`.

## Stats (Terraria NPC "-10", Classic)

| property | value | confidence |
|---|---|---|
| Type | Slime, Jungle, daytime, pre-Hardmode | high |
| AI | Slime AI | high |
| Max Life | 60 | high |
| Contact damage | 18 | high |
| Defense | 6 | high |
| KB resist | 0% | high |
| Hitbox | not published (24×18 in the project) | low |

Drops: Gel 1–2 (100%), Slime Staff 0.01%, coins, banner,
bonus drops from the bonus pool. The negative original ID (-10) means
it is a variant of the base slime: the sprite is stored as grayscale and
tinted at runtime.

## AI

- Regular Slime AI: jumping, swimming, platforms.
- During the day on the surface it does not chase until it takes damage.
- Expert/Master: stat scaling and KB resist.

## Spawn

- Only in the jungle during the day, pre-Hardmode. Weights are not published.

## Texture

- Shared sheet `NPC_1` (32×52, 2 frames of 32×26); the variant has no separate
  texture.

## Project implementation

- `Npc::jungle_slime`: 24×18 (provisional), 60 HP, damage 18, defense 6,
  `Ai::Slime`.
- Sprite: `NPC_1` (same as the regular Slime); variant tinting is not implemented.

## Limitations and open questions

- The color tint and the bonus drop pool are not implemented.
