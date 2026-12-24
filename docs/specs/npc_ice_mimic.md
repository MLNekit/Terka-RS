# Ice Mimic

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::IceMimic` (internal id 329), shared `Ai::Mimic`.

## Stats (Terraria NPC 629, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Ice biome, Hardmode | high |
| AI | Mimic AI (chest disguise, jumps) | high |
| Max Life | 500 | high |
| Contact damage | 80 | high |
| Defense | 30 | high |
| KB resist | 70% | high |
| Hitbox | not published (24×24 in the project, like Mimic) | low |
| Debuff | none | high |
| Coins | 10G | high |

Drops (exactly one): Toy Sled 5%, Frostbrand / Flower of Frost /
Heavy Sling / Ice Bow at 23.75% each. Shared Mimic Banner. Immunities:
Poisoned, Frostburn, Confused, Frostbite, On Fire!, Hellfire, Bleeding,
Hemorrhage. No projectiles.

## AI

- Sits disguised as a Frozen Chest until the player approaches
  (7 tiles) or hits it; then jumps at the player with varying heights.
- Does not pass through blocks (unlike Biome Mimic).
- Exact speeds and timings are not published.
- Expert/Master: stat and coin scaling.

## Spawn

- Below the surface (Underground/Cavern/Underworld), Hardmode only:
  ~1/75 total chance for a Mimic, then a type is chosen; in the Ice biome
  it rolls Ice Mimic. Exact weights and luck are not published.

## Texture

- `NPC_629`: sheet **32×276**, **6 frames of 32×46** (1 column).

## Project implementation

- `Npc::ice_mimic` = `Self::mimic`: 24×24, 500 HP, damage 80, defense 30,
  KB resist 0.70, `Ai::Mimic`.
- Spawn: not wired in (the rare 1/75 chance in the shared table is not modeled);
  Hardmode flag in the registry.
- Sprite: `NPC_629` (32×46, 6 frames).

## Limitations and open questions

- Hitbox and AI timings are not published.
- Drops (Frostbrand etc.) are not added.
