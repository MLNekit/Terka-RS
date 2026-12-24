# Cyborg

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Cyborg` (internal id 356), shared `Ai::TownNpc`.

## Stats (Terraria NPC 209, Classic, 1.4.5+)

| property | value | confidence |
|---|---|---|
| Type | Town NPC, rocket vendor, Hardmode (after Plantera) | high |
| AI | Passive AI (Grenade/Rocket/Proximity Mine) | high |
| Max Life | 500 (since 1.4.5.0; previously 250) | high |
| Damage | 10 | high |
| Defense | 30 (since 1.4.5.0; previously 15) | high |
| KB resist | 75% (since 1.4.5.0; previously 50%) | high |
| Hitbox | 18×40 | high |

## Shop

Rocket I 50C, Rocket II 2S50C (Blood Moon), Rocket III 1S (night/eclipse),
Rocket IV 5S (eclipse), Dry Rocket 50S, Proximity Mine Launcher 35G,
Nanites 15S, Cluster Rockets, Cyborg costume 3G (Halloween), HiTek
Sunglasses/Night Vision Helmet 5G, Portal Gun Station 10G, Echo Block 10S,
Spectre Goggles 10G, Kwad Racer Drone/Wall Racer Car/FPV Goggles 10G,
Toybreaker Brick 2S, CRT/Retro Monolith 25G, pylons. The project does not have these
items, so the shop is empty.

## Moving in

- A valid house and defeating Plantera (not modeled, Hardmode flag).

## Texture

- `NPC_209`: sheet **40×1456**, **26 frames 40×56** (1 column).
- There are also `NPC_209_Alt_1` (same grid), `Glow_209` (20 frames) and `Extra_209`.

## Implementation in the project

- `Npc::cyborg`: 18×40 (published hitbox), 500 HP, damage 10,
  defense 30, KB resist 0.75, `Ai::TownNpc`.
- Sprite: `NPC_209` (40×56, 26 frames).

## Limitations and open questions

- The rocket shop, mines and the move-in condition are not implemented.
