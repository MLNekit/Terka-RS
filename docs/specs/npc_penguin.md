# Penguin

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Penguin` (internal id 435), shared `Ai::Critter`.

## Stats (Terraria NPC 148/149, Classic)

| property | value | confidence |
|---|---|---|
| Type | Critter, Snow biome | high |
| AI | Passive AI | high |
| Max Life | 5 | high |
| Damage | 0 | high |
| Defense | 0 | high |
| KB resist | 0% | high |

Two color variants: Blue (NPC 148) and Black (149). Caught with Bug Net; Penguin Cage;
not used as bait; sells for 12S 50C. On a Blood Moon it turns
into a Corrupt/Vicious Penguin.

## Spawn

- Snow biome; caps are not published. A statue produces uncatchable ones.

## Texture

- `NPC_148`/`NPC_149`: sheets **28×504**, **18 frames of 28×28** (1 column).

## Project implementation

- `Npc::penguin`: 16×20 (provisional), 5 HP, damage 0, defense 0,
  `Ai::Critter`; sprite is the Blue variant `NPC_148`.
- Sprite: `NPC_148` (28×28, 18 frames).

## Limitations and open questions

- Hitbox is not officially published; the Black variant and the
  Blood Moon transformation are not added.
