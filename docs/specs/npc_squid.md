# Squid

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Squid` (internal id 279), shared `Ai::Jellyfish`.

## Stats (Terraria NPC 221, Classic)

| property | value | confidence |
|---|---|---|
| Type | Enemy (Aquatic), Ocean | high |
| AI | Jellyfish AI (style 18) | high |
| Max Life | 30 | high |
| Contact damage | 20 | high |
| Defense | 2 | high |
| KB resist | 0% | high |
| Hitbox | not published (20×24 in implementation) | unconfirmed |
| Debuff | none | high |
| Coins | 1S | high |

Drops: Black Ink (100%), banner for 50 kills. Immunity to Confused.

## AI

- Jellyfish AI: drifts back and forth under water; if the player is in water, it makes
  short dashes/pushes toward them.
- Out of water it can neither move nor chase the player.
- Can jump out of the water.
- Does not "electrify" in Expert Mode (along with Fungo Fish).
- Exact timings, speed and aggro distance are not published.
- Expert/Master: stat scaling only.

## Spawn

- Ocean, rare enemy (≈1/18 roll with the caveat that the real chance is lower).
- Spawn weight and limits are not published.

## Texture

- `NPC_221`: sheet **40×352** — measured; splitting into 8 frames of `40×44`
  is derived (not officially published).

## Project implementation

- `Npc::squid`: 20×24 (provisional), 30 HP, damage 20, defense 2; the shared
  `Ai::Jellyfish { drift, vertical }` is used.
- Spawn: added to `UNDERGROUND` (Ocean is not modeled).
- Sprite: `NPC_221` (40×44, 8 frames).

## Limitations and open questions

- Hitbox is not published.
- Texture frame splitting is unconfirmed.
- Spawn weights and limits are not published.
- AI timings and speed are not published.
