# Tavernkeep

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Tavernkeep` (internal id 348), shared `Ai::TownNpc`.

## Characteristics (Terraria NPC 550, Classic)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, bartender (DD2 crossover) | high |
| AI | Passive AI (throws Ale) | high |
| Max Life | 250 | high |
| Damage | 24 | high |
| Defense | 15 | high |
| KB resist | 50% | high |

Unconscious Man (NPC 579) — the "sleeping" form, woken by an action.
On death a 12.5% chance to drop the Ale Tosser.

## Shop

Ale 1S, Eternia Crystal 25S–4G (by progress), Eternia Crystal Stand 1G;
for Defender Medals: Defender's Forge 50 DM, sentry rods 5 DM, canes 15 DM,
staffs 60 DM, armor 15/50 DM per piece. In the project Defender Medals and the items
are absent, the shop is empty.

## Move-in

- Valid house; appears as the Unconscious Man after defeating the Eater of
  Worlds or Brain of Cthulhu (no boss-kill tracker is kept). All-One's-Army
  is not implemented.

## Texture

- `NPC_550`: sheet **46×1350**, **25 frames 46×54** (1 column; inferred from 1350/54).

## Implementation in the project

- `Npc::tavernkeep`: 24×40 (provisional), 250 HP, damage 24, defense 15,
  KB resist 0.50, `Ai::TownNpc`.
- Sprite: `NPC_550` (46×54, 25 frames).

## Limitations and open questions

- Old One's Army, Defender Medals and the shop are not implemented.
