# Legal Policy

## What We Do

We are rewriting Terraria in Rust. This is an independent implementation: the project's code is
written from scratch in Rust. The original game is not modified or distributed.

## Game Assets

- Terraria assets (sprites, sounds, music, fonts, data) **are not part of** the repository and are not
  published in any form. `.gitignore` excludes extracted files.
- The game reads assets from a legally installed copy at runtime.
- Terraria and its assets belong to Re-Logic and are distributed under the game's EULA. The user
  must own a license for the game.

## License Verification

The implementation (`terka-assets::TerrariaInstall`) checks structural signs of a legal
installation:

1. `steam_appid.txt` contains `105600`, or `appmanifest_105600.acf` is present in the Steam
   library (`steamapps/` or next to `common/`);
2. the game executable (`Terraria.exe`) exists;
3. the `Content` folder with assets exists.

The mini launcher (`terka-launcher`) adds further checks: the Steam manifest's `appid`
field must be `105600` when the manifest is present, and `Content/Images/NPC_1.xnb` plus
`Content/Sounds` must exist.

This is **not** cryptographic proof of ownership: files can be forged. No proprietary
Steamworks SDK is bundled or linked in the repository, and no cryptographic ownership check is
performed. The structural check is an interoperability gate and a reminder that the user must
own the game. A future optional Steamworks integration (`BIsSubscribedApp`/`SteamUser`) is
documented as a possible enhancement, not a current feature. Do not use the launcher or asset
extraction with a copy you do not legally own.

## Extracted Assets

- The launcher decodes original assets into a local `extracted/` folder (or a folder chosen by
  the user). This folder is ignored by git and is for local use only.
- Extracted PNG/WAV/FX files, XACT banks, `.wld`/`.plr` saves and any other game data must
  never be committed, attached to issues or included in GitHub releases.
- The release workflow packages only project executables, licenses and documentation.

## Clean Room

- Original Terraria C# code is not copied into the project.
- tModLoader and decompiled assemblies are acceptable only as a behavioral reference:
  observed file formats, constant values, scenarios. Porting code (including
  automatic C# → Rust one-to-one translation) is prohibited.
- Formats and protocols are reconstructed from data (save files, packets, assets) and
  open descriptions.
- Every non-trivial guess about behavior is confirmed by experiment/data and
  recorded in `docs/reference/`.
- The role-separation workflow is described in `docs/CLEANROOM.md`: the RE agent writes a
  behavioral specification in `docs/specs/`, and the implementer works only from it.

## Dependencies

- MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0 are allowed (dynamic linking is not required).
- GPL/LGPL/AGPL are permissible only as dev tools not included in the shipped binaries.
- Proprietary SDKs: Steamworks (under its license), as optional integration only.
- Every new dependency is justified in a PR/ADR.

## Client and Launcher Dependencies

- `wgpu` 31: MIT OR Apache-2.0.
- `winit` 0.30: Apache-2.0.
- `pollster` 1: MIT OR Apache-2.0.
- `bytemuck` 1: Zlib OR Apache-2.0 OR MIT.
- `cpal` 0.18: Apache-2.0.
- `eframe` / `egui` 0.37: MIT OR Apache-2.0.
- `rfd` 0.18: MIT.
- `png`, `thiserror`, `clap`, `serde_json`: MIT OR Apache-2.0.

All are within the allowed list of permissive licenses. Transitive dependencies are pinned in
`Cargo.lock` and checked before release. The launcher's default egui fonts are covered by the
OFL-1.1, Ubuntu Font License 1.0, Hack license and a MIT emoji font license; their texts are
bundled in `licenses/fonts/` and summarized in `THIRD_PARTY_NOTICES.md`.

## User Saves

- Saves belong to the user. Migration is performed on copies;
  originals are not overwritten without explicit confirmation and a backup.
- We do not publish other people's saves and do not include them in the repository.

## tModLoader and Mods

- Mods are installed by the user; the project does not distribute them.
- Mod content is subject to the licenses of its authors.
- Compatibility is implemented as a loader/bridge, not as repackaging of third-party code.

## Trademark

- The project's own name is **Terka-RS** (repository `terka-rs`, Cargo crates `terka-*`). The name
  does not include the Terraria trademark.
- Terraria and the Terraria logo are registered trademarks of Re-Logic, Inc. Terka-RS is an
  independent, unofficial project and is not affiliated with, sponsored by or endorsed by
  Re-Logic.
- The word "Terraria" is used only referentially to identify the original game, describe
  compatibility ("compatible with Terraria") or explain required files (`Terraria.exe`,
  `Content`, save formats). It is not used in the project name, repository name, crate names,
  executable names, window titles, domains or social handles.
- Do not use Terraria logos, official artwork, fonts or trade dress in project branding. See
  `TRADEMARK.md` for the naming rules.
