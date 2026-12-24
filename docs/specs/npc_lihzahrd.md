# Lihzahrd and Lihzahrd (Crawler Form)

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Lihzahrd` (internal id 267),
`NpcType::LihzahrdCrawler` (268), shared `Ai::Lihzahrd`.

## Characteristics (Terraria NPC 198/199, Classic)

| form | Life | Damage | Defense | KB resist | Sprite |
|---|---|---|---|---|---|
| Lihzahrd (198) | 400 | 38 | 20 | 60% | `NPC_198`, 40×56, 16 frames |
| Crawler Form (199) | 400 | 60 | 30 | 100% | `NPC_199`, 66×50, 8 frames |

- Type: Enemy, Jungle Temple, Fighter AI.
- Hitboxes: 18×40 and 42×30 (secondary data from the wiki module).
- Coins: 6S 50C.
- Drops: Lihzahrd Power Cell 2%, Lizard Egg 0.1%, Solar Tablet Fragment
  14.29%, banner.
- No contact debuff. Immunities: Bleeding, Hemorrhage, Poisoned.
- Expert/Master: stat scaling only.

## AI

- Fighter AI: chases the player, jumps, walks along platforms, opens
  doors and Tall Gates.
- At HP below 55% (220/400) transforms into Crawler Form: faster
  (up to 20 mph vs 8), higher damage and defense, knockback immunity,
  but a lower jump.
- If the transformation happens next to a wall, it can "phase" through it
  (not implemented).
- Exact speeds, jumps, and timings are not published.

## Spawn

- Jungle Temple, in front of unsafe Lihzahrd Brick Wall; Lihzahrd Brick or
  Wooden Spike tiles. Available even before Hardmode.
- Selection order in the temple: first Flying Snake (1/3), then Lihzahrd.
- For the temple: spawn rate ×0.8, max spawns ×1.2.
- Spawn weight and limits are not published.

## Textures

- `NPC_198`: sheet **40×896**, **16 frames of 40×56** (1 column) — measured.
- `NPC_199`: sheet **66×400**, **8 frames of 66×50** (1 column) — measured.

## Implementation in the project

- `Npc::lihzahrd`: 18×40, 400 HP, damage 38, defense 20, KB resist 0.60.
- `Npc::lihzahrd_crawler`: 42×30, 400 HP, damage 60, defense 30, KB resist 1.0.
- `Ai::Lihzahrd { jump_timer }`: fighter; form 198 at HP < 55%
  calls `transform(NpcType::LihzahrdCrawler)` while preserving current
  health. Specs: `LIHZAHRD_FIGHTER` (96 px/s) and `LIHZAHRD_CRAWLER_FIGHTER`
  (240 px/s, lower jump).
- Spawn: both added to `UNDERGROUND` without a Hardmode gate (Jungle Temple
  is not modeled).
- Sprites: `NPC_198` (40×56, 16 frames), `NPC_199` (66×50, 8 frames).

## Limitations and open questions

- Hitboxes are secondary.
- The exact threshold inequality and HP inheritance are not detailed (<55%
  with preserved health is used).
- Phasing through a wall on transformation is not implemented.
- Animation and AI timings are not published.
