# Drakanian

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Drakanian` (internal id 391), shared `Ai::Skeleton`.

## Characteristics (Terraria NPC 518, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, Lunar Events (Solar), Hardmode | high |
| AI | Fighter AI + flaming spear | high |
| Max Life | 1000 | high |
| Contact damage | 80 | high |
| Defense | 28 | high |
| KB resist | 60% | high |
| Hitbox | not published (18×40 in the project) | low |

No coins; shared Drakomire Rider Banner. Immunities: Confused, Shimmering.

## AI

- An infantry fighter with a blazing spear at close range; can spawn
  mounted on a Drakomire (Drakomire Rider). If the Drakomire is killed first,
  the Drakanian is fully healed and continues on foot.
- Spear timings and range are not published.
- Expert/Master: stat scaling.

## Spawn

- Solar Pillar zone: share 1/7, maximum 2 at once.

## Texture

- `NPC_518`: sheet **128×680**, **10 frames 128×68** (verified via the
  alpha channel: 10 strips with a 68 step).

## Implementation in the project

- `Npc::drakanian`: 18×40 (provisional), 1000 HP, damage 80, defense 28,
  KB resist 0.60.
- AI: `Ai::Skeleton` reused; the Drakomire rider is not implemented.
- Sprite: `NPC_518` (128×68, 10 frames).

## Limitations and open questions

- Hitbox and timings are not published.
