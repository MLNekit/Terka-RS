# Stardust Pillar

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::StardustPillar` (internal id 411), `Ai::Pillar`.

## Characteristics (Terraria NPC 493, Classic)

| property | value | confidence |
|---|---|---|
| Type | Celestial Pillar, Lunar Events | high |
| AI | Celestial Pillar AI | high |
| Max Life | 20000 | high |
| Contact damage | 0 | high |
| Defense | 20 | high |
| KB resist | 100% | high |
| Hitbox | 130×270 (secondary data) | low |

Immune to all debuffs except whip. No coins and no banner.

## Mechanics

- Shield: 100 kills of the pillar's enemies (50 after Moon Lord).
- Own attack: a "constellation" above the pillar spawns a random enemy
  (Star Cell, Milkyway Weaver or Flow Invader, subject to their limits).
- Roster: Flow Invader 1/8, Milkyway Weaver 1/8, Star Cell 1/8,
  Stargazer 3/8, Twinkle Popper 1/4, Twinkle (n/a).
- Drop: Stardust Fragment, 12–60 Classic / 24–100 Expert+.

## Texture

- `NPC_493`: **174×364**, one frame.

## Implementation in the project

- `Npc::stardust_pillar`: 130×270 (secondary data), 20000 HP, damage 0,
  defense 20, KB resist 1.0, no collision, `Ai::Pillar`.
- Sprite: `NPC_493` (174×364, 1 frame).

## Limitations and open questions

- The shield and constellation are not modelled.
