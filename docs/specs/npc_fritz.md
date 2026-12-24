# Fritz

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Fritz` (internal id 238), `Ai::Fritz`.

## Stats (Terraria NPC 462, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Solar Eclipse, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 270 | high |
| Contact damage | 70 | high |
| Defense | 14 | high |
| KB resist | 30% | high |
| Hitbox | not published (18×30 in the implementation) | unconfirmed |
| Debuff | none applied | unconfirmed |
| Coins | 6S | high |

Drops: Midnight Sun painting 1.67%, banner (50 kills). Immunity to
Bleeding, Hemorrhage, Poisoned.

## AI

- Fighter AI: very fast running on the ground and a jump at the player to attack.
- Walk speed ≈20 mph (secondary data).
- No projectiles; contact attack only.
- No separate phases or timings are documented.
- Expert/Master: only stat scaling and KB resist 37/44%.

## Spawn

- Solar Eclipse, surface, Hardmode; the «base» event group without
  an additional Plantera or all-mech-bosses gate.
- Spawn weight and limits are not published.

## Texture

- `NPC_462`: sheet **34×342**, **9 frames 34×38** (1 column) — measured
  by decoding `NPC_462.xnb`.
- 2×2 pixel duplication (logical frame 17×19).
- The semantics of the 9 frames are unconfirmed; there is no green unused variant
  in the sheet.

## Implementation in the project

- `Npc::fritz`: 18×30 (provisionally), 270 HP, damage 70, defense 14,
  KB resist 0.30.
- `Ai::Fritz { jump_timer }`: `update_ground_fighter` with the spec
  `FRITZ_FIGHTER` (240 px/s = 20 mph, acceleration 400, standard jumps).
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Fritz)` = true.
- Sprite: `NPC_462` (34×38, 9 frames).

## Limitations and open questions

- Hitbox is not published.
- The 20 mph speed is secondary; internal movement constants are not published.
- The semantics of the animation frames are unconfirmed.
- Spawn weight and limits are not published.
