# Snatcher

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::Snatcher` (internal id 423), shared `Ai::Plant`.

## Stats (Terraria NPC 56, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, surface Jungle | high |
| AI | Plant AI (stalk with a mouth) | high |
| Max Life | 60 | high |
| Contact damage | 25 | high |
| Defense | 10 | high |
| KB resist | 100% | high |
| Hitbox | not published (30×30 in the project) | low |

Drops: Coffee 3.33%, banner. Immune to Confused.
Does not drop Vines or Ancient Cobalt armor (unlike Man Eater).

## AI

- Anchored plant: its stalk can extend 9.4 tiles (5 s) or
  12.2 tiles (2.5 s) in a random cycle; passes through blocks.
  Only the "head" deals damage.
- Exact timings are not published.
- Expert/Master: stat scaling only.

## Spawn

- On Jungle grass above the middle of the Underground layer; the player's biome is not required.
  Weights are not published.

## Texture

- `NPC_56`: sheet **52×108**, **3 frames of 52×36** (1 column; inferred from the image).

## Project implementation

- `Npc::snatcher`: 30×30 (provisional), 60 HP, damage 25, defense 10,
  KB resist 1.0, no collision, `Ai::Plant` with an anchor.
- Sprite: `NPC_56` (52×36, 3 frames).

## Limitations and open questions

- Hitbox and spawn weights are not published; Coffee is not added.
