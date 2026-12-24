# Hell Butterfly

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::HellButterfly` (internal id 378), shared `Ai::Bird`.

## Characteristics (Terraria NPC 653, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, The Underworld | high |
| AI | Butterfly AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Can be caught only with the Lavaproof/Golden Bug Net; a regular net deals 1 damage and
applies On Fire! for 5 s. The bottled version is the Hell Butterfly Jar; bait power 15.

## Spawn

- Underworld during the day, one at a time; when shaking an Ash tree; 1% when
  breaking wild Ash grass (limit of 7 nearby). The exact rate is not published.

## Texture

- `NPC_653`: sheet **24×72**, **3 frames 24×24** (1 column).

## Implementation in the project

- `Npc::hell_butterfly`: 16×16 (provisional), 5 HP, damage 0, defense 0,
  `Ai::Bird`.
- Sprite: `NPC_653` (24×24, 3 frames).

## Limitations and open questions

- Catching, bait and spawning are not implemented.
