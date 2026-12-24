# Vortex Pillar

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::VortexPillar` (internal id 410), `Ai::Pillar`.

## Stats (Terraria NPC 422, Classic)

| property | value | confidence |
|---|---|---|
| Type | Celestial Pillar, Lunar Events | high |
| AI | Celestial Pillar AI | high |
| Max Life | 20000 | high |
| Contact damage | 0 | high |
| Defense | 20 | high |
| KB resist | 100% | high |
| Hitbox | 130×270 (secondary data) | medium |
| Vortex Lightning damage | 100 | high |

Immune to all debuffs except whip.

## Mechanics

- Shield: 100 kills of the pillar's enemies (50 after Moon Lord).
- Own attack: a portal above the player fires lightning or two
  Alien Hornets. The only pillar whose enemies and projectiles do not pass
  through blocks.
- Roster: Alien Hornet 2/9, Alien Queen 1/9 (max 3), Storm Diver 2/9
  (max 3), Vortexian 4/9 (max 4), Alien Larva does not spawn on its own.
- Drop: Vortex Fragment, 12–60 Classic / 24–100 Expert+.

## Texture

- `NPC_422`: **174×364**, one frame.

## Project implementation

- `Npc::vortex_pillar`: 130×270 (secondary data), 20000 HP, damage 0,
  defense 20, KB resist 1.0, no collision, `Ai::Pillar`.
- Sprite: `NPC_422` (174×364, 1 frame).

## Limitations and open questions

- The shield and portal lightning are not modeled.
