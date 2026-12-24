# Solar Pillar

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::SolarPillar` (internal id 408), `Ai::Pillar`.

## Characteristics (Terraria NPC 517, Classic)

| property | value | confidence |
|---|---|---|
| Type | Celestial Pillar (Boss/Enemy), Lunar Events | high |
| AI | Celestial Pillar AI (stationary, sways) | high |
| Max Life | 20000 | high |
| Contact damage | 0 | high |
| Defense | 20 | high |
| KB resist | 100% | high |
| Hitbox | 130×270 (secondary data) | medium |
| Solar Fragment damage | 120 | high |

Immune to all debuffs except whip. No coins and no banner.

## Mechanics

- Shield: invulnerable until 100 enemies of the pillar have been killed (50 after Moon Lord);
  the counter is not reset when the player dies, but is reset when leaving
  the world. After the shield is removed, enemies continue to spawn.
- Own attack: launches Solar Fragments (NPC 519) that fall in arcs.
- Roster: Corite 1/14, Crawltipede 1/7 (max 1), Drakanian 1/7 (max 2),
  Drakomire/Rider 9/56, Selenian 9/56, Sroller 9/56.
- Drop: Solar Fragment, 12–60 Classic / 24–100 Expert+.
- After all four pillars, the Moon Lord appears after 60 s.

## Texture

- `NPC_517`: **174×364**, one frame.

## Implementation in the project

- `Npc::solar_pillar`: 130×270 (secondary data), 20000 HP, damage 0,
  defense 20, KB resist 1.0, no collision, `Ai::Pillar` (does not move).
- Sprite: `NPC_517` (174×364, 1 frame).

## Limitations and open questions

- The shield (100 kills) is not modelled: the pillar is always vulnerable.
- Solar Fragments and roster spawning are not implemented.
