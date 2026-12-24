# Changelog

All notable changes to Terka-RS are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions use
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Windows mini launcher (`terka-launcher`): auto-detects a Steam Terraria installation, verifies
  structural installation layout markers (app id, manifest, executable, content; not ownership verification), extracts original assets
  to a local ignored folder, builds `terka-client` in release mode and launches it with a
  selected world or generated seed.
- English release documentation: rewritten README, launcher guide, release guide, contributing,
  security and code-of-conduct documents, third-party notices and font license texts.
- GitHub Actions CI, tagged release workflow, issue templates and repository hygiene script.
- Steam manifest lookup also accepts the standard `steamapps/appmanifest_105600.acf` layout.

### Changed

- All project documentation translated to English; code base continues to follow the clean-room
  workflow with specifications in `docs/specs/`.
- Workspace minimum Rust version is 1.95 (required by the launcher UI stack).
- Renamed the project from Terraria-RS to **Terka-RS**: GitHub repository `terka-rs`, Cargo
  workspace `terka` (packages `terka-*`), binaries `terka-client.exe` / `terka-launcher.exe` /
  `terka-tools.exe`, settings `%APPDATA%\Terka\launcher.json`, log `terka-client.log`, archive
  `terka-windows-x64.zip`, and source env var `TERKA_ROOT`. Added `TRADEMARK.md`; the word
  Terraria is now used only referentially for compatibility with the original game.
- Removed misleading "license verified/OK" wording: the launcher and tools now report
  "installation detected; ownership not independently verified" because the checks are structural
  layout markers only (no Steamworks or account-entitlement check). Added source-backed
  `docs/legal/LEGAL_REVIEW.md` and explicit trademark-name clearance flag (Terka-RS name not
  cleared; see review).

## [0.1.0] - 2026-12-24

Initial public pre-release snapshot.

### Added

- Rust workspace with asset pipeline, save parsers (`.wld`, `.map`, `.plr`), chunked world,
  lighting/liquids, world generation, entities and NPC registry, combat, bosses, events, fishing,
  town NPCs and shops, networking/server simulation, winit/wgpu client and audio.
- `terka-tools` CLI for installation verification, XNB checks and decoding, XACT banks and
  parity image comparison.
- Clean-room specification archive in `docs/specs/`, reference notes in `docs/reference/`,
  architecture decision records in `docs/adr/` and chronological checkpoint log in
  `docs/LEDGER.md`.
