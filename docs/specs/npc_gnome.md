# Gnome

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Gnome` (internal id 404), shared `Ai::Skeleton`.

## Stats (Terraria NPC 624, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy, surface/Living Trees | high |
| AI | Fighter AI | high |
| Max Life | 25 | high |
| Contact damage | 10 | high |
| Defense | 0 | high |
| KB resist | 0% | high |
| Hitbox | not published (16×24 in the project) | low |
| Debuff | none | medium |

No drops or coins. Banner. Immunity to Confused. No projectiles.

## AI

- Small jumping fighter; during the day on the surface outside a wall
  it turns into the furniture item **Garden Gnome** (+0.2 Luck in the area).
- Spawn weights depend on dirt/grass/Living Wood walls and luck.
- Expert/Master: only stat scaling.

## Texture

- `NPC_624`: sheet **32×462**, **14 frames 32×33** (1 column).

## Implementation in the project

- `Npc::gnome`: 16×24 (provisionally), 25 HP, damage 10, defense 0,
  KB resist 0 (by default), `Ai::Skeleton`.
- Sprite: `NPC_624` (32×33, 14 frames).

## Limitations and open questions

- Petrification in sunlight, Garden Gnome and spawn conditions are not implemented.
