# Floaty Gross

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::FloatyGross` (internal id 255), `Ai::Wraith`.

## Stats (Terraria NPC 182, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Flying, Undead), Underground Crimson, Hardmode | high |
| AI | Hovering AI (style 22), passes through blocks | high |
| Max Life | 240 | high |
| Contact damage | 65 | high |
| Defense | 18 | high |
| KB resist | 30% | high |
| Hitbox | not published (implementation uses 30×50) | unconfirmed |
| Debuff | Weak, chance 4%, 2 min | high |
| Coins | 5S | high |

Drops: Vertebra 33.33%, Meat Grinder 0.5%, Vitamins 1%, Monster Meat 0.07%,
Eater of Life 0.5%; banner at 50 kills. Immunities: Bleeding, Confused,
Poisoned, Hemorrhage.

## AI

- Hovering AI: copies Fighter AI but hovers above the ground; passes through
  blocks like a Wraith.
- Horizontal speed up to ~10 mph (general data for style 22, secondary).
- Timings, accelerations and phases are not published.
- Expert/Master: only stats and KB resist 37/44%.
- No projectiles.

## Spawn

- Underground Crimson, Hardmode; special spawn rules (no town NPC
  nearby, player movement conditions, etc.) are not modeled.
- Spawn weight and limits are not published.

## Texture

- `NPC_182`: sheet **34×440**, **5 frames 34×88** (1 column) — measured by
  decoding `NPC_182.xnb`.
- Frame semantics are unconfirmed.

## Implementation in the project

- `Npc::floaty_gross`: 30×50 (provisional), 240 HP, damage 65, defense 18,
  KB resist 0.30, `no_collision`; the shared `Ai::Wraith` is used.
- Contact debuff Weak (chance 1/25, 120 s). `BuffKind::Weak` (id 19) was added
  to the project, the effect is not hooked up yet.
- Spawn: added to `UNDERGROUND`, `requires_hardmode(FloatyGross)` = true.
- Sprite: `NPC_182` (34×88, 5 frames).

## Limitations and open questions

- Hitbox is not published.
- Speeds and timings are not published.
- `Weak` has no gameplay effect (metadata and network id only).
- Frame animation semantics are unconfirmed.
- Drops are not implemented.
