# Blood Squid and Blood Shot

Status: research (public wiki + 1.4.6.2 install).
Implementation: `NpcType::BloodSquid` (internal id 228), `Ai::BloodSquid`,
`ProjectileType::BloodShot` (internal id 47).

## Stats (Terraria NPC 619, Classic)

| property | value | confidence |
|---|---|---|
| Type | Flying Enemy, Blood Moon | high |
| AI | Flying AI (type 5) | high |
| Max Life | 750 | high |
| Contact damage | 60 | high |
| Defense | 16 | high |
| KB resist | 100% | high |
| Immunities | Confused | high |
| Debuff | none | medium |
| Hitbox | not public (40×60 in implementation) | unconfirmed |
| Coins | 5S | high |

No item drops, only a banner. Summoned by Dreadnautilus's attack (NPC 618);
not part of the natural spawn pool.

## AI

- Flying AI: flies, turns toward the player, pursues; no gravity.
- Fires Blood Shot once every 2 s at range up to 25 tiles with line of sight.
- Each hit on a Blood Squid reduces the cooldown by 0.17 s.
- If there is no LoS or the player is far away when it is time to fire, the cooldown resets to 1.17 s.
- Knocks back after firing; water slows flight.
- At daybreak it flies up and disappears.
- Exact speeds/accelerations are not public.

## Blood Shot (Projectile 811)

| property | value | confidence |
|---|---|---|
| Texture | `Projectile_811` → 72×72 (content 64×64) | measured |
| Damage | 70 | high |
| Blocks | does not pass (unlike Dreadnautilus's Blood Shot) | high |
| Frames | 1 | high |
| Speed, KB, lifetime | not public | unknown |

## NPC Texture

- `NPC_619`: sheet **48×444**, **6 frames of 48×74** (1 column).
- Usable width is 40 px; frame semantics are undocumented
  (hypothesis: flight/tentacle-waving cycle).

## Project implementation

- `Npc::blood_squid`: 40×60, 750 HP, damage 60, defense 16, KB resist 1.0.
- `Ai::BloodSquid { attack_timer, aiming }`: movement via shared
  `update_flying`, fires once every 2 s when the target is within 25 tiles and in line of sight;
  a hit reduces the timer by 0.17 s.
- `ProjectileType::BloodShot`: hazard 12×12, 300 px/s, damage 70, no
  gravity, collides with tiles.
- **No spawn entry added**: in the original, Blood Squid does not spawn
  naturally (only summoned by Dreadnautilus, which is not implemented yet).
- Sprites: `NPC_619` (6 frames), `Projectile_811` (72×72).

## Limitations and open questions

- Hitbox is not public.
- Flight speeds and Blood Shot parameters are not public.
- Semantics of the 6 frames are unconfirmed.
- Absence of a debuff is taken from the wiki and has not been verified in code.
- Dreadnautilus (the summoner) is not implemented.
