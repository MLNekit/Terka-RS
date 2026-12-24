# Slimer

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Slimer` (internal id 441), shared `Ai::Bat`.

## Stats (Terraria NPC 121, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy + Slime, Corruption, Hardmode | high |
| AI | Bat AI (winged form) → Slime AI (wingless, NPC −2) | high |
| Max Life | 60 (winged) / 90 (wingless) | high |
| Contact damage | 45 | high |
| Defense | 20 | high |
| KB resist | 20% (winged) / −20% (wingless) | high |
| Debuff | Darkness (wingless form) 15 s | medium |

Drops: Gel 2–4 (100%), Meat Grinder 0.5%, Monster Meat 0.07%,
Blindfold 1% (the distribution between forms is not published).
Immunities: Bleeding, Poisoned, Hemorrhage.

## AI

- The winged form flies chaotically toward the player (Bat AI); when HP runs out
  it «falls» and continues the fight without wings (Slime AI). Exact transformation
  timings are not published.
- Expert/Master: stat scaling and KB resist.

## Spawn

- Hardmode only, Corruption/Underground Corruption. Weight is not published.

## Texture

- `NPC_121`: sheet **90×168**, **4 frames 90×42** (verified via the alpha channel:
  4 stripes).

## Implementation in the project

- `Npc::slimer`: 40×24 (provisionally), 60 HP, damage 45, defense 20,
  KB resist 0.20, `Ai::Bat`.
- Sprite: `NPC_121` (90×42, 4 frames).

## Limitations and open questions

- Transformation into the wingless form and Darkness are not implemented; the hitbox
  is not published.
