# Changelog

All notable changes to Terraria-RS are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions use
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Windows mini launcher (`terraria-launcher`): auto-detects a Steam Terraria installation, verifies
  structural ownership evidence (app id, manifest, executable, content), extracts original assets
  to a local ignored folder, builds `terraria-client` in release mode and launches it with a
  selected world or generated seed.
- English release documentation: rewritten README, launcher guide, release guide, contributing,
  security and code-of-conduct documents, third-party notices and font license texts.
- GitHub Actions CI, tagged release workflow, issue templates and repository hygiene script.
- Steam manifest lookup also accepts the standard `steamapps/appmanifest_105600.acf` layout.

### Changed

- All project documentation translated to English; code base continues to follow the clean-room
  workflow with specifications in `docs/specs/`.
- Workspace minimum Rust version is 1.95 (required by the launcher UI stack).

## [0.1.0] - 2026-12-24

Initial public pre-release snapshot.

### Added

- Rust workspace with asset pipeline, save parsers (`.wld`, `.map`, `.plr`), chunked world,
  lighting/liquids, world generation, entities and NPC registry, combat, bosses, events, fishing,
  town NPCs and shops, networking/server simulation, winit/wgpu client and audio.
- `terraria-tools` CLI for installation verification, XNB checks and decoding, XACT banks and
  parity image comparison.
- Clean-room specification archive in `docs/specs/`, reference notes in `docs/reference/`,
  architecture decision records in `docs/adr/` and chronological checkpoint log in
  `docs/LEDGER.md`.
