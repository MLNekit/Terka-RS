# Unicorn

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Unicorn` (internal id 332), shared `Ai::Skeleton`.

## Stats (Terraria NPC 86, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, The Hallow, Hardmode | high |
| AI | Unicorn AI (acceleration and ramming jumps) | high |
| Max Life | 400 | high |
| Contact damage | 65 | high |
| Defense | 30 | high |
| KB resist | 70% | high |
| Hitbox | 46×42 (secondary data) | medium |
| Debuff | none | high |
| Coins | 10S | high |

Drops: Unicorn Horn (100%), Blessed Apple 2.5%, Unicorn on a Stick 1%,
Unicorn Kite 4% (in wind), banner. Immune to Confused. No projectiles.

## AI

- Very fast ground creature: accelerates, jumps roughly 7 tiles
  high and 20 wide, trying to trample the player.
- Exact speeds and timings are not published.
- Expert/Master: scaling of stats and KB resist only.

## Spawn

- Hardmode only, surface Hallow, on Hallowed grass/Pearlstone/
  Pearlsand/Pink Ice. Weights are not published.

## Texture

- `NPC_86`: sheet **126×1312**, **16 frames 126×82** (1 column).

## Implementation in the project

- `Npc::unicorn`: 46×42 (secondary data), 400 HP, damage 65, defense 30,
  KB resist 0.70.
- AI: reused `Ai::Skeleton`; the Unicorn AI acceleration-ram is not modeled.
- Sprite: `NPC_86` (126×82, 16 frames).
- Spawn: the Hallow biome is not modeled; Hardmode flag.

## Limitations and open questions

- Exact AI parameters and spawn weights are not published.
- Drops are not added.
