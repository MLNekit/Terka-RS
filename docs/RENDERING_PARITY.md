# Rendering Parity

Original: Terraria 1.4.6.2. Implementation: `terraria-client` on `wgpu` 31 and `winit` 0.30.

## What has already been reproduced

- Window 1280×720, orthographic camera in world pixels (tile = 16 px).
- Nearest-neighbor sampling, sRGB textures, no antialiasing.
- Tiles and walls are drawn from original XNB atlases via `AssetCache`.
- Atlas cell size measured: 18×18 px = 16×16 content + 2 px padding
  (confirmed by the alpha structure of `Tiles_0` and the dimensions of `Wall_1`).
- For frame-important blocks, the stored `frameX`/`frameY` are used
  (they are already in 18-pixel grid coordinates).
- Walls are drawn before blocks; missing textures have a debug fallback.
- All 16,005 XNB files of the installation decode; in the first viewport,
  10 unique textures were loaded without errors.
- Basic lighting: per-tile RGB, sky light, attenuation through blocks/walls,
  BFS from torches and lava; light is multiplied by tile color during rendering.
- Text HUD on decoded `DynamicSpriteFont` (Mouse_Text): glyphs
  are taken from page 0; glyph/crop/kerning metrics, scale, and color are applied.
- Item icons from `Images/Item_*.xnb` in the hotbar; textures are cached on the
  GPU, scaled while preserving aspect ratio, and drawn in separate draw
  calls by unique item id.
- Sky by time of day: zenith/horizon gradient, night color measured from
  a capture of the original; sky light in lighting is scaled by time
  (`Lighting::compute_with_sky`).
- Parallax background from `Background_*`; the set of layers and offsets are being refined via
  `terraria-parity locate` (bg_7 confirmed at `(581,13)` at spawn).
- Trees from save data: crown style from tree-top variations, crown variant
  from `frameY`, branches from `frameX 44/66`, trunk 20×20 in biome group `Tiles_5`.
- Star field at night: deterministic by cell hash, brightness in the measured
  range of the reference.

## Known discrepancies

- Framing of ordinary blocks is a 3×3 neighbor heuristic, not the exact Terraria algorithm.
- The wall frame grid has not been recovered; the source is selected by a heuristic and
  constrained by texture dimensions.
- Lighting is a first approximation: per-tile, without the exact Terraria model
  (pixel transitions, color sources, wall absorption).
- No clouds, moon, shadows, liquid animation, particles, or weather effects.
- Parallax coefficients and vertical anchors of background layers are heuristic;
  the actual set of layers is still being identified against the reference.
- No batching into a single atlas: one draw call per unique texture.
- The player is drawn as a colored rectangle instead of an animated sprite.
- Text HUD is limited to ASCII/page 0 of one font; there is no full set of
  languages, effects, or exact layout of the original UI.
- Reference frames of the original were captured for day and night (`.cache/parity/`,
  not committed); the current world-only comparison with the player area excluded:
  night mean 4.194, day mean 13.287 (see `docs/PARITY_TESTING.md`).

## How it is verified

- `cargo test -p terraria-client` — camera, UV, layer order, world loading.
- `cargo run -p terraria-client -- --world <world> --install <game> --frames 2`
  prints the number of loaded/missing textures and draw calls.
- `terraria-tools assets check --all` verifies asset decoding.
- `terraria-client --screenshot <out.png>` renders one frame into an offscreen
  texture, reads it back, and saves a PNG without showing a window.
- `terraria-parity image <expected.png> <actual.png> [--diff out.png]
  [--bands N] [--regions N] [--ignore x,y,w,h]` compares screenshots: dimensions,
  number of differing pixels, mean/max deltas, bounding box, average
  delta by band, and the largest connected regions of difference with colors and
  signed offset; returns a non-zero code when differences exist.
- `terraria-parity locate <reference.png> <template.png>` finds the position of
  a texture in the reference by normalized correlation.
- `terraria-parity world <expected.wld> <actual.wld>` compares worlds by
  tiles and prints coordinates and fields of discrepancies.

## How the parity run works

The original is launched only to capture the reference (isolated `-savedirectory`,
fixed resolution, copy of the world). After that, comparison proceeds against static
PNGs: our client renders a frame without a window and without entities, player, or physics
(`--screenshot --no-hud --no-entities --ticks 0`), and `terraria-parity` measures
discrepancies. Details and protocol: `docs/PARITY_TESTING.md`.

## Next steps

1. Identify the actual set of background layers and their offsets against the reference.
2. Add clouds and the moon, then compare the night and day sky.
3. Recover exact tile framing and wall framing from the original's behavior.
4. Move from draw-per-texture to an atlas/batching after profiling.
