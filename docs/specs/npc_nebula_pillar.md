# Nebula Pillar

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::NebulaPillar` (internal id 409), `Ai::Pillar`.

## Characteristics (Terraria NPC 507, Classic)

| property | value | confidence |
|---|---|---|
| Type | Celestial Pillar, Lunar Events | high |
| AI | Celestial Pillar AI | high |
| Max Life | 20000 | high |
| Contact damage | 0 | high |
| Defense | 20 | high |
| KB resist | 100% | high |
| Hitbox | 130×270 (secondary data) | medium |

Immune to all debuffs except whip. No coins and no banner.

## Mechanics

- Shield: 100 kills of the pillar's enemies (50 after Moon Lord).
- Nebula Pillar has no unique attacks of its own: it only spawns
  enemies and sways (the only pillar without a special action).
- Roster (4 enemies, the shortest list): Brain Suckler 3/11,
  Evolution Beast 3/11 (max 3), Nebula Floater 2/11 (max 3),
  Predictor 3/11 (max 3).
- Drop: Nebula Fragment, 12–60 Classic / 24–100 Expert+.

## Texture

- `NPC_507`: **174×364**, one frame.

## Implementation in the project

- `Npc::nebula_pillar`: 130×270 (secondary data), 20000 HP, damage 0,
  defense 20, KB resist 1.0, no collision, `Ai::Pillar`.
- Sprite: `NPC_507` (174×364, 1 frame).

## Limitations and open questions

- The shield is not modelled: the pillar is always vulnerable.
- Roster spawning is not implemented.
