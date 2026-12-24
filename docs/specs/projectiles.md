# Projectiles: taxonomy and rendering

Status: partially confirmed (ids and texture sizes measured; rotation and frames
partially). Sources: terraria.wiki.gg (Projectile IDs), read-only game install,
XNB decoding with the project's tools.

## Asset convention

- `Content/Images/Projectile_<TerrariaId>.xnb`; in the client this is
  `SpriteKey::Projectile(id)`.
- The frame size is taken from the texture (`Main.projFrames`), not from the hitbox:
  the hitbox of `Projectile` 8×8 and `Hazard` 12×12 does not define the sprite size.

## Our types → Terraria

Internal `ProjectileType` ids do not match Terraria ids.

| our projectile | Terraria id | texture | size | frame × count | rotation | confidence |
|---|---|---|---|---|---|---|
| Arrow | 1 Wooden Arrow | Projectile_1 | 14×32 | 14×32 × 1 | by velocity, +90° | id correct; frame is a hypothesis |
| EyeLaser | 83 Eye Laser | Projectile_83 | 2×60 | 2×60 × 1 | by velocity, +90° | analogue, unconfirmed |
| Feather | 38 Harpy Feather | Projectile_38 | 14×24 | 14×24 × 1 | by velocity, +90° | high |
| Stinger | 55 Stinger | Projectile_55 | 10×18 | 10×18 × 1 | by velocity, +90° | high |
| WaterSphere | 33 Water Sphere (NPC projectile) | NPC_33 | 16×16 | 16×16 × 1 | no rotation | high |
| ShadowBeam | 290 Shadow Beam | Projectile_290 | 1×1 | 4×4 (stretched) | by velocity | medium |
| Javelin | 508 Javelin (hostile) | Projectile_508 | 16×68 | 16×68 × 1 | by velocity, +90° | high |
| FrostBlast | 128 Frost Blast | Projectile_128 | 16×16 | 16×16 × 1 | no rotation | high |
| PaladinsHammer | 300 Paladin's Hammer (hostile) | Projectile_300 | 38×38 | 38×38 × 1 | by velocity | high |
| InfernoBolt | 291 Inferno Bolt (hostile) | 1×1 transparent (surrogate Projectile_295) | 12×12 | 12×12 × 1 | no rotation | medium |
| DesertCurse | 596 Desert Spirit's Curse | Projectile_596 | 20×120 | 20×20 × 6 | no rotation | medium |
| FrostBeam | 257 Frost Beam | Projectile_257 | 2×120 | 2×120 × 1 | by velocity, +90° | medium |
| AncientStorm | 657 Ancient Storm (hostile) | Projectile_657 | 60×60 | 60×60 × 1 | no rotation | high |
| LostSoul | 293 Lost Soul (hostile) | Projectile_293 (transparent) → surrogate Projectile_295 | 12×12 | 12×12 × 1 | no rotation | medium |
| Rocket | 303 Rocket (Skeleton Commando) | Projectile_303 | 14×20 | 14×20 × 1 | by velocity, +90° | high |
| SniperBullet | 302 Sniper Bullet | Projectile_302 | 2×136 | 2×136 × 1 | by velocity, +90° | medium-high |
| DeadeyeBullet | 180 Deadeye Bullet | Projectile_180 | 2×20 | 2×20 × 1 | by velocity, +90° | medium-high |
| RuneBlast | 129 Rune Blast | Projectile_129 | 16×16 | 16×16 × 1 | no rotation | medium |
| DemonSickle | 44 Demon Sickle (hostile) | Projectile_44 | 48×48 | 48×48 × 1 | by velocity | medium |
| UnholyTrident | 115 Unholy Trident (hostile) | Projectile_115 | 48×48 | 48×48 × 1 | by velocity, +45° | high |
| BloodShot | 811 Blood Shot | Projectile_811 | 72×72 | 72×72 × 1 | no rotation | high |
| JungleSpike | 176 Jungle Spike | Projectile_176 | 10×20 | 10×20 × 1 | by velocity, +90° | high |
| Nail | 498 Nail (hostile) | Projectile_498 | 6×14 | 6×14 × 1 | by velocity, +90° | high |
| PoisonSpit | 572 Poison Spit | Projectile_572 (transparent) | 16×16 | 16×16 × 1 | no rotation | high |
| Shadowflame | 299 Shadowflames (hostile) | Projectile_299 (transparent) | 1×1 | 1×1 × 1 | no rotation | medium |
| Skull | 270 Skull | Projectile_270 | 26×90 | 26×30 × 3 | by velocity | high |

The skeleton archer on the server fires a hostile arrow (`Projectile_82`,
Flaming Arrow, 14×32).

## Representative ids for shooting NPCs

| owner | Terraria id | size | frame × count |
|---|---|---|---|
| SkeletonArcher | 82 Flaming Arrow | 14×32 | 1 |
| Skeletron | 270 Skull | 26×90 | 26×30 × 3 |
| Wall of Flesh | 83 Eye Laser | 2×60 | 1 |
| The Destroyer | 100 Death Laser | 2×60 | 1 |
| Retinazer | 83 / 100 | 2×60 | 1 |
| Spazmatism | 96 Cursed Flame / 101 Eye Fire | 16×16 | 1 |
| Skeletron Prime | 102 Bomb (+100 beams) | 22×48 | 22×22 × 2 |
| Deerclops | 961 Ice Spike / 962 Debris | 200×240 / 102×136 | 200×48 × 5 / 102×34 × 4 |
| Martian Saucer | 447 Deathray / 448 Rocket / 449 Laser | 42×48 / 14×84 / 6×10 | 1 / 14×28 × 3 / 1 |
| Ice Queen | 348 Frost Wave / 349 Frost Shard | 80×48 / 12×150 | 1 / 12×30 × 5 |
| Everscream | 346 Ornament / 345 Pine Needle | 18×52 / 6×32 | 18×24 × 2 / 1 |
| Golem | 259 Eye Beam | 8×48 | 1 |
| Empress of Light | 873 Prismatic Bolt / 919 Ethereal Lance | 72×72 / 120×24 | 1 / 1 |

The remaining owners (Plantera, Duke Fishron, Moon Lord, Queen Slime, Pumpking,
Flying Dutchman, Lunatic Cultist, Martian Drone) are in the research table with
representative ids and medium confidence.

## General rendering rules

1. Frame `i` = row `i` from the top: `source = (0, i·frameHeight, width, frameHeight)`.
2. `frameCounter` increments every tick; the threshold depends on the AI.
3. Rotation is most often `atan2(vy, vx)`; for sprites drawn "upward"
   (arrows, stinger, feather, 2×60 lasers), +90° is added.
4. Mirroring: `FlipHorizontally` for a negative direction; not needed for
   symmetric projectiles (balls, water).
5. Magic orbs and water usually do not strictly follow velocity; bombs spin.
6. Origin defaults to the frame center; some projectiles have `DrawOffsetX`/
   `DrawOriginOffsetY` (not measured).

## What is needed for network synchronization

`ProjectileSpawn` already carries `id, owner, x, y, vx, vy, damage, kind`. The minimum for
identical rendering: `kind` + position + velocity (rotation is derived from
velocity). For full parity, `frame`/`frame_age`, `rotation` for
non-velocity types, `sprite_direction`, `scale` would be useful.

## Implementation

- `ProjectileType` covers 0..=23; in the 24 boss branches of the server AI the type
  is chosen once per branch (`let shot = ...`) and passed into
  `push_hazard_typed`; the `_` branch remains `Generic`.
- One representative texture per boss branch: different attacks of one branch
  (phases, fans) are not distinguished yet.
- The hazard hitbox (12×12) is not equal to the sprite size; the sprite is drawn at
  natural size around the center.

## Unconfirmed

- The number of frames in sheets without transparent separators (`Main.projFrames` is set
  by code and is not derived from the texture).
- Exact origin/DrawOffset per id.
- Rotation and mirroring per specific id (the general rule was applied).
- Eye of Cthulhu has no vanilla projectile; 83 is a pick.
- Water Sphere is "projectile NPC" 33 (not a projectile id): texture `NPC_33`,
  speed 22.5 tiles/s (≈360 px/s), passes through blocks. `Projectile_27` is
  the player's Water Bolt, not a Dark Caster projectile.
- Fully transparent `Projectile_433` and `Projectile_922` in this install.
- Animation timings and blend/lighting modes per id.
