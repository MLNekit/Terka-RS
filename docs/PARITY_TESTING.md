# Strict Parity Testing System

Original: Terraria 1.4.6.2 (installed copy). Implementation:
`terraria-client`/`terraria-server`. Comparison tool: `terraria-parity`.

## Principles

1. **Strict by default.** The difference threshold is zero. Any tolerance must be
   explicitly specified in the command and justified in the LEDGER checkpoint.
2. **Both sides from one input.** The original and our implementation receive the same
   `.wld` (a copy) and identical frame parameters.
3. **The original is not instrumented or modified.** Its side is captured by the
   user manually; everything else is automated.
4. **Every discrepancy is localized.** For images, a heatmap and
   bounding box are saved; for worlds, tile coordinates with a description of the changed fields.
5. **References are not committed.** Captures of the original game live in `.cache/parity/`
   (already in `.gitignore`, as is `*.png`).

## Fast iteration without launching the original

The original is launched **only to capture the reference** and, where possible, once per
scenario. After that, all work proceeds against static PNGs:

1. The reference is stored at `.cache/parity/reference/<scenario>.png` (not committed).
2. Our client renders a frame without a window and without the game environment:
   `--screenshot --no-hud --no-entities --ticks 0` (world rendering only).
3. `terraria-parity image` prints the fraction of differing pixels and the **average
   channel delta per band** (`--bands N`) — it shows which layer
   (sky, background, surface, underground) still diverges.
4. Parameters (sky color, background tint, parallax, lighting) are changed in code and
   recomputed without involving the game; comparisons can be repeated as many times as needed.

This separates subpixel and color differences from entities: first the world and
background are brought to the reference, then parts are added one at a time (trees, player,
NPC) and each is verified in the same way.

## Rendering scenario

All frame variables are fixed:

| Variable | Value |
|---|---|
| World | copy of `.wld`, the same for both sides |
| Resolution | 1280×720 (client window default) |
| Zoom | 1.0 (`--zoom 1.0`) |
| Camera | centered on the spawn point (no player movement) |
| Time | fixed (no day/night change during the frame) |
| Entities | no bosses or events; NPCs/drops are the same on both sides |

### Capturing the reference (user-only step)

1. Copy the source `.wld` to a separate directory (do not modify the original).
2. Launch Terraria 1.4.6.2 and load the copy of the world.
3. Pause the game without touching the character (it stands at spawn).
4. Take a screenshot of the game window at 1280×720 and crop it to the client area
   (without the window frame).
5. Save the PNG as `.cache/parity/reference/<scenario>.png`.

### Our frame

```powershell
cargo run -q -p terraria-client -- --world <copy.wld> --install <game> `
  --zoom 1.0 --ticks <N> --screenshot .cache\parity\actual\<scenario>.png
```

### Simulation checkpoints (`--ticks`)

`--ticks N` runs exactly `N` fixed steps (60 per second) with no keyboard
input and only then captures the frame. This yields a frozen state "at different
points" of the same simulation: one scenario = one world + one `N`.

Determinism rules:

- The original and we start from **the same `.wld`**; on the original's side,
  the user loads the copy, does not touch controls, and waits the same
  game time `N/60` seconds before the screenshot.
- **Natural spawning is disabled** in the client; the scenario must not have
  a server or events enabled that spawn random NPCs.
- If the scenario needs randomness, its seed is fixed and recorded in the
  scenario name; without this, the scenario is not considered parity.
- The same `N` yields the same frame on a repeated run (verified by
  recapturing and `terraria-parity image` with zero tolerance).

Comparison by world seed will become meaningful only after worldgen parity:
until our generator reproduces the original algorithm, the common input must
be the same world file.

### Comparison

```powershell
cargo run -q -p terraria-parity -- image `
  .cache\parity\reference\<scenario>.png `
  .cache\parity\actual\<scenario>.png `
  --bands 6 --regions 8 `
  --diff .cache\parity\reports\<scenario>-diff.png
```

Output: the number of differing pixels and their fraction, maximum and average channel
delta, bounding box. `--bands N` adds the average delta by horizontal
bands; `--regions N` adds the largest connected regions of difference with bounding box,
fill, average colors of the reference and our frame, signed offset (reference
minus our frame), and average delta: this is a numerical description of "what diverges and where,
by shape and by color". `--ignore x,y,w,h` (can be repeated) excludes a region from
comparison — only for explicitly justified cases such as not-yet-implemented
entities; each region is printed in the report. Return codes: `0` — match,
`1` — differences, `2` — error (for example, different frame size).

### Shift calibration

```powershell
cargo run -q -p terraria-parity -- align `
  .cache\parity\reference\<scenario>.png `
  .cache\parity\actual\<scenario>.png `
  --region 0,0,1280,470 --max-shift-x 128 --max-shift-y 96
```

Finds an integer shift (coarse at 4 px, then fine at 1 px) at which
actual best matches the reference in the given region:
`expected(x, y) ~ actual(x + dx, y + dy)`. The first measurement on the sky
(0..470) at spawn: `dx = 8, dy = -3`, mean 20.640 — our layers are shifted by
8 px to the right and 3 px up relative to the original.

## World state scenario

For mechanics that change the world (liquids, grass growth, destruction, events),
a **save** is captured instead of a frame:

1. The user performs the same action in the original (for example, places
   water at a known point and waits a fixed time), then saves the world
   to a copy: `.cache/parity/reference/<scenario>.wld`.
2. We reproduce the same action with code/a script over an identical source
   copy and save our variant:
   `.cache/parity/actual/<scenario>.wld`.
3. Comparison:

```powershell
cargo run -q -p terraria-parity -- world `
  .cache\parity\reference\<scenario>.wld `
  .cache\parity\actual\<scenario>.wld `
  --samples 50
```

Output: the number of differing tiles out of the total, then the first coordinates with
field descriptions (`block 1->2`, `liquid Water 120->Water 80`, `flags 0x0->0x2`,
`frame (...)`, `paint (...)`, `wall ...`). Return codes are the same.

## Numerical parity specs

Constants that cannot be seen in a screenshot (run speed, jump height,
damage, i-frames) are verified against measurements of the original. Each row lives in
`docs/GAMEPLAY_PARITY.md` as an "element / original / ours / tolerance" table.
The original's value is taken from observations, public descriptions, or saves of
the original game; the tolerance must not hide a behavioral difference.

## Full run

```powershell
cargo test --workspace                     # our own tests
cargo clippy --workspace --all-targets -- -D warnings
cargo run -q -p terraria-client -- --generate 123 --install <game> --frames 5
# for each scenario: the image/world comparison above
```

## Initial measurements

World RustTest, spawn point, day. The reference was captured from the original 1.4.6.2 (1920×1080),
and the central 1280×720 frame was cropped from it; our frame is `--ticks 0 --no-hud`.

```text
terraria-parity image --bands 6
  rows   0..120: 100.00%
  rows 120..240:  99.66%
  rows 240..360:  99.84%
  rows 360..480:  99.11%
  rows 480..600:  24.60%
  rows 600..720:   0.72%
  total: 70.65% (651156/921600), mean 33.776 -> FAIL (strict tolerance)
```

After adding the gradient sky, the world time from the save (13500 ticks,
day), and calibrating the sky color against the captured reference, the number of differing pixels
did not change (the strict counter counts any non-zero pixel), but the average
delta dropped from 33.776 to **11.220**. The sky color now matches the original
by measurement.

Then two parallax layers were added (`Background_7` mountains, `Background_11`
conifer line; ids identified by exporting textures and matching against the reference):
differing pixels **69.61%**, average delta 14.320. The layers are visually in
place, but their parallax coefficients, anchors, and color tinting are still
heuristic, so the average delta is higher than for a flat sky: the textures
are drawn brighter than in the original.

Remaining differences: player/NPC sprites, exact tree geometry, background
tinting, and differences in tile textures.

The upper bands are almost entirely divergent: the original has a parallax background
(mountains, clouds, gradient) that we do not have. The lower band (underground)
diverges by 0.72%: tiles, walls, and lighting are already very close. The band
480..600 contains the surface and sprites (player, NPC, trees) and is the
next target.

Per-layer tolerances are not set yet: structural layers must be removed first
(background, sprites), otherwise the tolerance will hide real differences.

## Not yet covered

- `.plr` (the format is encrypted, support is blocked).
- Exact physics and damage values: measurements of the original are needed.
- Time/animation: only deterministic frames and saves are compared.
- Audio: capturing the original's audio is needed.
