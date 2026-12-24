# Possessed Armor

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::PossessedArmor` (internal id 225), shared
`Ai::Skeleton`.

## Characteristics (Terraria NPC 140, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 260 | high |
| Contact damage | 55 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Immunities | Poisoned, On Fire!, Hellfire, Bleeding, Hemorrhage | high |
| Debuff | none | high |
| Hitbox | not published (32×48 in the implementation) | unconfirmed |
| Coins | 4S | medium |

No unique drops besides the banner; it does **not** drop Armor Polish.

## AI

- Fighter AI: walks on the ground under gravity, collides with tiles,
  jumps over obstacles, walks along platforms.
- Does not fly and does not pass through blocks.
- Opens doors and Tall Gates always (does not require a Blood Moon).
- Maximum speed 1.5 px/tick.
- Acceleration, jump and fall timings are not published.
- No projectiles; a visual blur trail when moving.

## Spawn

- Hardmode.
- Surface: at night only (including Forest).
- Underground: at any time.
- Weights and limits are not published.

## Texture

- `NPC_140`: sheet **40×840**, **15 frames of 40×56** (1 column).
- Useful area x 4–35, y 10–53 (32×44 maximum).
- Semantics by the general Fighter rule: 0 idle, 1 air, 2–14 walking.

## Implementation in the project

- `Npc::possessed_armor`: 32×48, 260 HP, damage 55, defense 28, KB resist 0.60.
- AI: shared `Ai::Skeleton { jump_timer }` (fighter with doors).
- Spawn: added to `FOREST_NIGHT` and to the underground roster;
  `requires_hardmode(PossessedArmor)` = true.
- Sprite: `NPC_140`, frame 40×56, 15 frames.

## Limitations and open questions

- Hitbox is not published.
- Acceleration and jump and door timings have not been measured separately for this NPC.
- Spawn weights and interaction with the Blood Moon are not published.
- The coin value in Master is unconfirmed.
- Semantics of the 13 walking frames are inferred from the general Fighter rule.
