# Gameplay Parity

Original: Terraria 1.4.6.2. Current focus: player and collisions.

## Player

| Element | State | Note |
|---|---|---|
| AABB hitbox | prototype | 20×42 px, exact dimensions not verified |
| Gravity, fall speed | prototype | preliminary constants |
| Acceleration/friction, running | prototype | preliminary constants |
| Jump | prototype | ground only, latch against auto-jump |
| Floor/wall/ceiling collisions | implemented | axis-separated resolution, substeps |
| Tunneling protection | implemented | step ≤ 8 px |
| One-way platforms | implemented | landing from above, dropping down with `down` |
| Slopes | implemented | AABB vs triangle, SAT |
| Smooth step-up along slopes | implemented | step-up up to 16 px for slope collision only |
| Half-block | not implemented | separate format flag |
| Doors | not implemented | no open/closed state |
| Tile property registry | partial | heuristic based on frame-important bitset; platforms 19, 427, 435–439 |
| Damage to player, i-frames | implemented | 0.5 s invulnerability |
| Knockback, buffs | not implemented | — |

## NPCs, Projectiles, and Damage

| Element | State | Note |
|---|---|---|
| NPC walker and slime | prototype | gravity, patrol/jumps toward the target, turning at walls, life |
| Flying NPC (demon eye) | prototype | homing toward the target without gravity |
| Boss AI (Eye of Cthulhu) | prototype | hovering above the player, dashes, phase 2 below 50% life, summoning demon eye servants |
| Boss AI (King Slime) | prototype | jumps toward the player, teleport at long distance, phase 2, summoning slimes |
| Boss hazard projectile | prototype | Eye: 3-shot spread (damage 15); King Slime: 8-way radial (damage 12) |
| Player HP sync | implemented | `Player HP (16)` on health change |
| NPC loot table | implemented | `ItemStack`, drop via `ItemDrop` on death |
| NPC contact damage | implemented | respects player i-frames |
| Projectile | implemented | movement, lifetime, stopping against solids, hitting NPCs |
| NPC death | implemented | deactivates when life = 0 |
| AI of specific Terraria NPCs | partial | slime, demon eye, Eye of Cthulhu and King Slime; other AIs not yet |
| Loot drops | not implemented | — |
| Client combat display | prototype | NPCs and projectiles as colored rectangles |

## Inventory and Weapons

| Element | State | Note |
|---|---|---|
| Inventory slots | implemented | fixed size, stacking by `max_stack` |
| Overflow | implemented | remainder returned to caller |
| Slot selection | implemented | keys 1–0 |
| Item registry | prototype | Training Bow and Torch; preliminary IDs |
| Weapon cooldown | implemented | `use_time` from the item definition |
| Firing a weapon | implemented | projectile inherits the weapon's damage/speed |
| Inventory HUD | prototype | hotbar, highlighting, text and real icons for known item ids |
| Item icons | implemented | `Images/Item_*.xnb` via GPU cache: Wooden Bow 39, Torch 8, Gel 23 |
| Text HUD using Terraria fonts | prototype | `DynamicSpriteFont` Mouse_Text, ASCII/page 0, scale and color; HP, NPCs, drops, selected item |
| Item pickup | implemented | `ItemDrop`: gravity, pickup delay, partial pickup; server-side pickup in `Inventory` |
| Wall placement | implemented | right-click with a wall item (Wood Wall, id 45 → wall 1), synchronization via `TileEdit`, lighting recalculation |
| Drop lifetime | implemented | configurable, default 300 s |
| Boss loot | prototype | Eye of Cthulhu: Gel + Demonite Ore |
| Loot drops, crafting | not implemented | — |

## World and Weather

| Element | State | Note |
|---|---|---|
| Rain cycle | implemented | server timer: dry 120–600 s, rain 60–300 s, intensity 0.3–1.0 with smooth transitions; deterministic by seed |
| Rain synchronization | implemented | `rain` field in extension message `TimeSync` (id 244) |
| Rain display | implemented | screen-space droplet layer, alpha proportional to intensity |
| Weather state from save | implemented | `WorldInfo` reads rain and sandstorm |
| Wind, sandstorm | not implemented | state is read but not simulated |

## Verification

- `cargo test -p terraria-entities` covers falling, walking, wall,
  ceiling, jumping, tunneling, platforms, slopes and step-up, NPCs, projectiles,
  contact damage and i-frames.
- The client launches on a real world and draws the player, NPCs, and projectiles on top of
  tiles.
- Comparison with the original by numbers and behavior has not been performed yet: this is
  a parity task after reference measurements appear.

## Known Divergences

- Tile properties are incomplete: unknown blocks are considered solid if they are not
  marked frame-important. This is a heuristic, not original data.
- Player movement constants are preliminary.
- No automatic 1-tile step-up and no slope handling while walking.
