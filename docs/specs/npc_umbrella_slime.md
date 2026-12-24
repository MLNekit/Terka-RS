# Umbrella Slime

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::UmbrellaSlime` (internal id 303), shared `Ai::Slime`.

## Stats (Terraria NPC 225, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Slime, Rain + Day (surface), pre-Hardmode | high |
| AI | Slime AI | high |
| Max Life | 35 | high |
| Contact damage | 10 | high |
| Defense | 5 | high |
| KB resist | 25% | high |
| Hitbox | not published (project 24×18 provisional) | low |
| Debuff | none | high |
| Coins | 2S | high |

Drops: Gel 2–6 (97.78%; the Slimes table says 2–5), Umbrella Hat 2.22%,
banner. Immune to Bleeding, Hemorrhage, Poisoned. Royal Gel makes it passive.
Expert/Master: Pre-HM → HM → Post-Plantera progression (secondary data).

## AI

- Slime AI: jumps toward the player, swims, hops onto platforms.
  The claim "can jump down from platforms" is marked on the wiki as [Verify].
- The umbrella is cosmetic, no mechanic is described; no phases or projectiles.
- Jump timings are not published.

## Spawn

- During rain in the daytime on the surface. Weights and limits not published.
- In the project: added to the pool when `weather.is_raining()` on the surface
  (Snow excluded by analogy with Angry Nimbus; Blizzard spawning not confirmed).

## Texture

- `NPC_225`: sheet **48×120**, Color. The frame grid is not stored in the
  asset; 2 columns × 4 rows (frame 24×30, 8 frames) — an inference by analogy,
  not a fact.

## Implementation in the project

- `Npc::umbrella_slime`: 24×18 (provisional), 35 HP, damage 10, defense 5,
  KB resist 0.25.
- Sprite: `NPC_225` (24×30, 2×4).

## Limitations and open questions

- Hitbox not published; frame grid not confirmed.
- Umbrella Hat and Expert/Master progression are not implemented.
