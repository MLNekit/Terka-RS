# Spiked Ice Slime

Status: research (public wiki + install 1.4.6.2).
Implementation: `NpcType::SpikedIceSlime` (internal id 326), shared
`Ai::SpikedSlime`.

## Stats (Terraria NPC 184, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Slime, Underground Snow, pre-Hardmode | high |
| AI | Slime AI + ice spikes | high |
| Max Life | 60 | high |
| Contact damage | 12 | high |
| Spike damage | 18 | high |
| Defense | 8 | high |
| KB resist | 0% | high |
| Hitbox | not published (24×18 in the project) | low |
| Debuff | Chilled 100% 20 s; Frozen ~6.67% 1 s | high |
| Coins | 2S | high |

Drops: Gel 100%, Ice Cream 0.67%, banner. Immunities: Poisoned,
Frostburn, Bleeding, Frostbite, Hemorrhage.

## Projectiles

- Ice Spike, Projectile 174: damage 18; speed is not published.
- Classic: one spike roughly every 1.5 s; Expert: 6–8 spikes around it.

## AI

- Slime AI: jumps toward the player, bounces off blocks, swims.
- Royal Gel makes it passive. Timings are not published.
- Expert/Master: stat and debuff scaling.

## Spawn

- Ice biome (Underground Snow / Cavern). Weights and limits are not published.

## Texture

- `NPC_184`: sheet **48×64**, **2 frames of 48×32** (1 column).

## Implementation in the project

- `Npc::spiked_ice_slime`: 24×18 (provisional), 60 HP, damage 12, defense 8,
  KB resist 0 (default).
- AI: reuses `Ai::SpikedSlime` (jumps + spikes).
- Contact: Chilled 20 s, Frozen 1 s with a 1/15 chance.
- Server: `ProjectileType::IceSpike` (shared with Deerclops), damage 18, 240 px/s
  (speed is not published).
- Spawn: `UNDERGROUND` (the Snow biome is not modeled), Hardmode flag false.
- Sprite: `NPC_184` (48×32, 2 frames).

## Limitations and open questions

- The hitbox, spike speed and exact timings are not published.
- The Expert spike fan is not implemented.
