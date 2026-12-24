# Scutlix and Scutlix Gunner

Status: research (public wiki + 1.4.6.2 installation).
Implementation: `NpcType::Scutlix` (internal id 311) and `NpcType::ScutlixGunner`
(312), AI `Ai::ScutlixMount` and `Ai::ScutlixGunner`.

## Stats

**Scutlix** (Terraria NPC 391, mount, Classic):

| property | value | confidence |
|---|---|---|
| Type | Enemy, Martian Madness, Hardmode | high |
| AI | Fighter AI | high |
| Max Life | 600 | high |
| Contact damage | 85 | high |
| Defense | 30 | high |
| KB resist | 90% | high |
| Hitbox | 60×40 (secondary data) | medium |
| Coins | 12S | high |

**Scutlix Gunner** (NPC 390, rider, Classic):

| property | value | confidence |
|---|---|---|
| AI | Rider AI | high |
| Max Life | 350 | high |
| Contact damage | 65 | high |
| Laser damage | 60 | high |
| Defense | 30 | high |
| KB resist | 0% | high |
| Hitbox | 18×40 (secondary data) | medium |
| Coins | 12S | high |

Rider drops: Martian Conduit Plating 8–20 (12.5%), Laser Drill /
Anti-Gravity Hook / Charged Blaster Cannon 0.13% each, Martian Costume
(3 pieces 0.5% each), Brain Scrambler 3.33%, banner.

## Pair mechanics

- The mount and the rider have independent HP and separate health bars.
- While both are alive, the rider sits on the mount (its position is attached).
- If the mount dies, the rider continues fighting on foot (in the original it
  turns into a Ray Gunner); if the rider dies, the mount continues fighting.
- In the original the pair takes up one spawn slot.

## Projectiles

- Laser Ray, Projectile 438 (measured: **6×46**), damage 60.
- Speed and lifetime are not published. Scutlix itself does not shoot.

## Spawn

- Martian Madness only: 209/3150 (groups A and C) or 1/14 (B and D).

## Textures

- `NPC_391` (Scutlix): sheet **90×324**, **4 frames 90×81** (1 column).
- `NPC_390` (Gunner): sheet **32×260**, **5 frames 32×52** (1 column).

## Implementation in the project

- `Npc::scutlix`: 60×40 (secondary data), 600 HP, damage 85, defense 30,
  KB resist 0.90.
- `Npc::scutlix_gunner`: 18×40 (secondary data), 350 HP, damage 65,
  defense 30, KB resist 0.
- Link: `MountPair { mount, rider }` in `GameState` (modeled on `prime_arms`);
  `add_npc` immediately creates the rider when spawning Scutlix, `update_mounts`
  attaches it to the mount and removes the pair when either side dies
  (the surviving rider receives `dismount()` and moves on its own).
- Laser: `ProjectileType::ScutlixLaser` (68) based on `Projectile_438`, damage 60,
  600 px/s; interval 0.67 s (extrapolated from Ray Gunner).
- Spawn: `Scutlix` in `MARTIAN_MADNESS_ENEMIES` (5 entries); the rider is
  created via the link rather than the table, so the event counts one death.

## Limitations and open questions

- Exact Rider AI timings, laser speed and mount offset are not published.
- The rider's transformation into a Ray Gunner is not modeled: it remains a
  Scutlix Gunner on foot.
- The pair can exceed `MAX_NPCS` by one (like Prime arms).
