# Spiked Jungle Slime

Status: research (public wiki + 1.4.6.2 installation + 1.4.6.2 reference).
Implementation: `NpcType::SpikedJungleSlime` (internal id 218), `Ai::SpikedSlime`,
`ProjectileType::JungleSpike` (internal id 46).

## Stats (Terraria NPC 204, Classic)

| property | value | confidence |
|---|---|---|
| AI | Slime AI | high |
| Max Life | 65 | high |
| Contact damage | 28 | high |
| Spike damage | 26 | high |
| Defense | 8 | high |
| KB resist | 0% | high |
| Immunities | Bleeding, Hemorrhage, Poisoned | high |
| Hitbox | **24×18** | high |
| Debuff | Poisoned from a spike: 25% → 20 s, 37.5% → 5 s | high |

Drops: Gel 1–2 (100%), Stinger 50%, Slime Staff 0.01%, coins 3S.

## AI

- Slime AI: jumps at the player, pauses after a jump, swims, does not fall through
  platforms.
- Shooting: on the ground, not in water, with line of sight and without Royal Gel.
  Classic: 1 spike, cooldown 65 ticks (1.08 s), range <400 px.
  Expert: a fan of 5 spikes at <200 px, cooldown 80 ticks; 200–400 px — a single spike.
- Spike speed: 7 px/tick (420 px/s); aimed at the player with spread.

## Jungle Spike (Projectile 176)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_176` → 10×20, 1 frame | high |
| Hitbox | 6×6 | high |
| AI | 1 (arrow-like) | high |
| Blocks | collides | high |
| Gravity | unconfirmed | low |
| Debuff | Poisoned (see above) | high |

## Spawn

- Underground Jungle; time of day is unrestricted.
- Pre-Hardmode, but the stat table contains Hardmode values.
- Weights and limits are not published.

## NPC Texture

- `NPC_204`: sheet **40×32**, **2 frames 40×32** (1 column, 2 rows).
- Frame 0 useful area 40×28, frame 1 — 36×30; semantics (rest/jump) are hypothetical.
- The visual frame 40×32 is larger than the hitbox 24×18.

## Implementation in the project

- `Npc::spiked_jungle_slime`: 24×18, 65 HP, damage 28, defense 8, KB resist 0.
- `Ai::SpikedSlime { jump_timer, attack_timer, aiming }`: movement via
  the shared `update_slime`, shooting when the target is <400 px, on the ground and in
  line of sight; cooldown 65 ticks.
- `ProjectileType::JungleSpike`: hazard 6×6, 420 px/s, damage 26, collides
  with tiles; Poisoned on a 2/8 roll for 20 s, 3/8 for 5 s, otherwise nothing.
- Spawn: underground roster (Underground Jungle is not modeled).
- Sprites: `NPC_204` (2 frames), `Projectile_176` (10×20, rotated by velocity).

## Limitations and open questions

- The spike's gravity and lifetime are unconfirmed.
- The Expert fan of 5 spikes is not implemented (Classic is modeled).
- The exact Slime AI jumps for NPC 204 are unconfirmed.
- The semantics of the two NPC frames and the animation tempo are unconfirmed.
