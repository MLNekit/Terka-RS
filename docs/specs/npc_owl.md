# Owl

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Owl` (internal id 437), shared `Ai::Critter`.

## Stats (Terraria NPC 611, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, Forest/Hallow, night, near town | high |
| AI | Bird AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 20% | high |
| Hitbox | 18×34 (secondary data) | medium |

Caught with Bug Net; Owl Cage; not used as bait; sells for 10S.
Owl Mimic (NPC 689, 1%) — separate entity, not implemented.

## Spawn

- Surface, Forest or Hallow, at night, not during rain, near a town NPC;
  also when shaking trees (1.3675%). Statue gives uncatchable ones.

## Texture

- `NPC_611`: sheet **40×520**, **13 frames 40×40** (boundaries by transparent rows).

## Implementation in the project

- `Npc::owl`: 18×34 (secondary data), 5 HP, damage 0, defense 0,
  KB resist 0.20, `Ai::Critter`.
- Sprite: `NPC_611` (40×40, 13 frames).

## Limitations and open questions

- Spawn and catching are not implemented; Owl Mimic is not added.
