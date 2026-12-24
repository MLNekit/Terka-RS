# Map (M5): data, reveal, minimap

Status: research + first implementation. The 1.4.6.2 reference is not found on disk, so
behavioral details are marked as hypotheses where necessary.
Implementation: `crates/terraria-client/src/map.rs`, rendering in `minimap.rs` and `app.rs`.

## Data model

| property | value | confidence |
|---|---|---|
| Grid | width × height in world tiles | confirmed (`.map` format) |
| Resolution | 1 cell = 1 tile | confirmed |
| Cell | type (palette index), light 0–255, paint | confirmed (API) |
| Classification | Unknown, Tile, Wall, Water, Lava, Honey, SkyOrHell, DirtOrRock | confirmed |
| Explored | non-zero type; stores the maximum light seen | partial (hypothesis about the predicate) |

## Reveal

| property | value | confidence |
|---|---|---|
| Area | visible camera area (depends on zoom) | confirmed (wiki) |
| Budget | 1000 cells per pass | confirmed (API) |
| Light | without light a cell does not enter the map; light darkens the color | confirmed |

## Colors and rendering

- In the original, the palette is built from tile/wall textures; in the project there are
  fixed colors by classification for now (`minimap::cell_rgba`).
- Modes: portrait (minimap), overlay, hidden, fullscreen; portrait frame
  `MinimapFrame.xnb` 256×264 (inner area ≈224×216), zoom ±, markers of
  players/NPCs/bosses.

## Relation to `.map`

The codec `crates/terraria-saves/src/map.rs` already reads/writes the header with 6 palette
counters, variant bitsets and RLE cell data (classification, type, paint, light).
The client's live map repeats this model; saving the live map to `.map` is not
connected yet. A real `.map` sample from 1.4.6.2 is absent, so the format version
is not verified.

## Implementation (first slice)

- `MapState { width, height, cells }` with `reveal(world, lighting, area, budget)`,
  `cell(x, y)`, `explored(x, y)`.
- Every fixed tick the client reveals visible tiles (budget 1000) and stores the
  maximum light; classification: liquid → block → wall → background (sky/rock by
  depth).
- The HUD draws a minimap panel 148×98 (70×45 tiles at 2 px) in the top-right corner
  with colored rectangles in the UI pass; the frame is a semi-transparent background.
- Verified: `reveal_records_classifications`, `reveal_stops_at_the_budget`,
  `explored_cells_keep_the_brightest_light`; a screenshot with `--ticks 10` shows
  a filled panel; workspace tests and clippy are green.

## Fullscreen map

- The M key opens/closes the map, Escape closes it; `+`/`−` change zoom
  (2–24 px per tile), arrows pan. While the map is open, player input
  is disabled (in the original the game does not pause).
- Only the visible window of tiles is drawn, centered on the player, with the player marker
  in the center; the panel background covers the screen.
- The `--map-open` flag opens the map immediately (for captures).
- Verified: a screenshot with the map open covers the entire 1280×720 area;
  workspace tests and clippy are green.

## Palette from textures

- `MapCell.tile_type` stores the block id; `map::Palette` caches the color by id,
  `map::average_color` computes the average color of opaque pixels of a texture.
- The client lazily loads `Images/Tiles_<id>.xnb` for visible cells, 4 colors
  per tick (budget), and darkens them with the map light. A failure is cached as a miss
  so the file is not loaded again.
- Walls use a separate cache and textures `Wall_<id>` (`MapCell::is_wall`
  distinguishes them by classification). On a surface capture there is no difference:
  there are no walls in the visible area.
- Verified: `average_color_ignores_transparent_pixels`,
  `the_palette_caches_colors_and_misses`; a screenshot with `--ticks 60` shows
  changed colors of the minimap panel; workspace tests and clippy are green.

## Minimap frame

- A pass of screen texture sprites (`EntitySprite` with
  the UI camera, under the HUD) was added to the renderer: `ui_sprites`.
- `MinimapFrame` is taken from `Images/UI/Minimap/Default/MinimapFrame.xnb`
  (not from `Images/MinimapFrame.xnb`), drawn at half scale
  (128×132) around the cell window of 56×54 tiles; the inner area of the frame is taken
  as (16, 24, 224, 216) — an approximation.
- Verified: a screenshot with `--ticks 10` yields +1 draw call (the frame sheet) and a diff
  exactly in the minimap area; workspace tests and clippy are green.

## Not implemented

- Paint/coating, NPC/boss markers on the full map, full map background.
- Reveal radius and the exact explored predicate (hypotheses).
