# Jellyfish (Blue / Pink / Green)

Status: research (public wiki + 1.4.6.2 installation, read-only).
Implementation: `Npc::blue_jellyfish`, `Npc::green_jellyfish`, `Ai::Jellyfish`.

## Stats (Classic)

| variant | Terraria NPC id | HP | Damage | Defense |
|---|---|---|---|---|
| Blue | 63 | 34 | 25 | 4 |
| Pink | 64 | 70 | 30 | 6 |
| Green | 103 | 120 | 80 | 30 |

Common: KB resist 0%, immunity Confused, hitbox 26×26. Green applies
Silenced (20%, 7 s).

## AI

- Active in liquid (`wet`): if the player is in water and visible, the tentacle
  turns toward them and swims in bursts of 7 px/tick (Blue/Pink) or
  9 px/tick (Green), damping 0.98 per tick.
- Without a target: horizontal drift, vertical bobbing, turning around at
  the surface/bottom.
- Out of water: its own AI gravity (+0.2 px/tick², max 10 px/tick),
  does not die.
- Collides with tiles.
- Expert+: electrification (charge 420 ticks → 120 ticks of invulnerability and
  a counter-hit, frames 4–6). Not implemented in the project.
- Glows (RGB per variant); in the project NPCs do not emit light.

## Spawn and drops

- Blue: water below the surface (Underground/Cavern), 1/3 roll.
- Green: Hardmode, replaces Blue with a 2/3 chance.
- Pink: water in the Ocean.
- Drops: Glowstick 1–4 (100%), Jellyfish Necklace 1%, banner; Green also
  Megaphone 1%.

## Textures

- NPC_63/64/103: 56×322, 7 frames of 56×46.
- Frames 0–3 normal (6 ticks), 4–6 electrified (4 ticks).

## Implementation

- `NpcType::BlueJellyfish = 126`, `GreenJellyfish = 127`; Pink is not added
  (there is no ocean biome).
- `Ai::Jellyfish { drift, vertical }`: in water at speed below 12 px/s makes
  a burst toward the target (420 px/s, Green 540), damping 0.98/tick; out of water gravity.
  Wandering without a target and bobbing are not implemented.
- Sheets NPC_63/103, underground spawn table.
- Verified: `the_jellyfish_bursts_in_water_and_falls_on_land`; workspace tests
  and clippy are green.

## Limitations

- Electrification (Expert+), emitted light, wandering without a target, Pink Jellyfish
  are not implemented.
