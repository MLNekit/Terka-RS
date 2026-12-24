# Third-Party Notices

Terka-RS original source code and documentation are licensed under the MIT License (see
`LICENSE`). The MIT License does not grant rights to Terraria, its assets, music, fonts, code,
trademarks or other third-party material. This file summarizes third-party components used by
the project. It does not list game assets: no Terraria assets are included in this repository or
its release archives.

## Rust dependencies

Dependencies are pinned in `Cargo.lock`; their exact versions and license expressions can be
inspected with:

```powershell
cargo metadata --format-version 1 --locked
```

The dependency graph consists of permissively licensed crates, primarily under one of:

- MIT
- Apache-2.0
- MIT OR Apache-2.0
- BSD-2-Clause / BSD-3-Clause
- ISC
- Zlib
- Unlicense
- Unicode-3.0
- OFL-1.1 / Ubuntu Font License 1.0 (default egui fonts, see below)

Dual-licensed crates such as `r-efi` (MIT OR Apache-2.0 OR LGPL-2.1-or-later) and `self_cell`
(Apache-2.0 OR GPL-2.0-only) are used under their permissive options (MIT and Apache-2.0,
respectively); no copyleft option is selected.

Key direct dependencies:

| Crate | License |
|---|---|
| `wgpu` | MIT OR Apache-2.0 |
| `winit` | Apache-2.0 |
| `eframe` / `egui` | MIT OR Apache-2.0 |
| `rfd` | MIT |
| `clap` | MIT OR Apache-2.0 |
| `cpal` | Apache-2.0 |
| `png` | MIT OR Apache-2.0 |
| `flate2` | MIT OR Apache-2.0 |
| `lzxd` | MIT |
| `aes` / `cbc` | MIT OR Apache-2.0 |
| `thiserror` | MIT OR Apache-2.0 |
| `serde_json` | MIT OR Apache-2.0 |
| `bytemuck` | Zlib OR Apache-2.0 OR MIT |
| `pollster` | MIT OR Apache-2.0 |

## Bundled launcher fonts (`epaint_default_fonts`)

The launcher uses `eframe`/`egui` with its default font set, which embeds fonts shipped by the
`epaint_default_fonts` crate (version 0.37.0):

- **Hack** — Hack Open Font License (see `licenses/fonts/Hack-Regular.txt`)
- **Noto Emoji** — SIL Open Font License 1.1 (see `licenses/fonts/OFL.txt`)
- **Ubuntu Light** — Ubuntu Font Licence 1.0 (see `licenses/fonts/UFL.txt`)
- **emoji-icon-font** — MIT license (see `licenses/fonts/emoji-icon-font-mit-license.txt`)

Those license texts are included in the `licenses/fonts/` directory so they can be redistributed
with the compiled launcher.

## No game assets or original code

Terraria, its assets and its trademarks belong to Re-Logic. This project is unofficial and not
affiliated with Re-Logic. The project does not include or redistribute any Terraria assets, save
files, executables or original C# source code. The original game is only read from a user's own
installation for interoperability and asset decoding at runtime.

## Trademarks and third-party names

Product names, logos and brands mentioned in documentation are the property of their respective
owners. Use of "Terraria" is descriptive and indicates compatibility only.
