# Reaper

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Reaper` (internal id 232), shared `Ai::Wraith`
(Hovering AI).

## Characteristics (Terraria NPC 253, Classic)

| property | value | confidence |
|---|---|---|
| Type | Solar Eclipse, Hardmode | high |
| AI | Hovering AI (style 22) | high |
| Max Life | 700 | high |
| Contact damage | 80 | high |
| Defense | 22 | high |
| KB resist | 40% | high |
| Immunities | all debuffs except whip debuffs; immune to lava | high |
| Debuff | none applied | high |
| Hitbox | 24×44 (third-party source; not officially published) | medium |
| Coins | 15S | high |

Drops: Death Sickle 2.5%, Requiem (painting) 1.67%, banner.
The Death Sickle is in practice available only after all three mechanical bosses,
since the Reaper does not spawn before that.

## AI

- Hovering AI: hovers above solid blocks (no higher than 2 tiles), ignores
  tiles and passes through blocks and walls; no gravity.
- Maximum horizontal speed 20 mph (4 px/tick) — faster than
  Wraith/Ghost (10 mph).
- Contact attack only, no ranged attacks.
- Does not die in lava.

## Spawn

- Solar Eclipse, surface, Hardmode.
- Only after defeating all three mechanical bosses.
- Post-Plantera is not required.
- Weights and limits are not published.

## Texture

- `NPC_253`: sheet **34×234**, **3 frames 34×78** (1 column).
- Usable area 34×76; all 3 frames differ.
- Semantics (a hovering cycle) are not confirmed.

## Implementation in the project

- `Npc::Reaper`: 24×44, 700 HP, damage 80, defense 22, KB resist 0.40,
  `no_collision = true`.
- AI: shared `Ai::Wraith` (hovers above the ground, passes through blocks,
  speed 120 px/s — same as Wraith; the original 240 px/s for the Reaper
  was not carried over).
- Spawn: added to `SOLAR_ECLIPSE`, `requires_hardmode(Reaper)` = true;
  the "all three mech bosses" gate is not modelled.
- Sprite: `NPC_253`, 34×78 frame, 3 frames.

## Limitations and open questions

- Hitbox is not officially confirmed.
- The Reaper's speed (20 mph) is not reproduced: the shared Wraith AI is slower.
- The exact Hovering AI mechanics (acceleration, vertical "floating")
  are described qualitatively by the wiki.
- Animation timing and frame semantics are not confirmed.
- Spawn weight and limits are not published.
