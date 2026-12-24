# Lavafly

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Lavafly` (internal id 381), shared `Ai::Bird`.

## Stats (Terraria NPC 654, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, The Underworld | high |
| AI | Firefly AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Caught only with a Lavaproof/Golden Bug Net; bait power 25 (allows fishing in
lava); Lavafly in a Bottle; sells for 20S.

## Spawn

- Underworld at night, "occasionally"; when shaking an Ash tree; 1% when
  destroying wild Ash grass (limit 7 nearby). Exact chances not published.

## Texture

- `NPC_654`: sheet **14×64**, **4 frames 14×16** (inferred from dimensions).

## Implementation in the project

- `Npc::lavafly`: 14×14 (provisional), 5 HP, damage 0, defense 0, `Ai::Bird`.
- Sprite: `NPC_654` (14×16, 4 frames).

## Limitations and open questions

- Catching, bait and spawning are not implemented; the string internal name is
  not published.
