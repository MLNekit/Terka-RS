# Terka-RS release

> **Unofficial project — not affiliated with Re-Logic.** Terraria, its assets and its trademarks
> belong to Re-Logic. This archive contains **no game assets, saves or original game code**.
> You must own a legal copy of Terraria to run the engine or extract assets.

## What is in this archive

- `terka-launcher.exe` — Windows mini launcher: finds your Terraria installation, verifies
  structural ownership evidence, extracts assets locally, builds the client from a source
  checkout and launches it.
- `terka-client.exe` — game client from this build.
- `terka-tools.exe` - asset verification, XNB decoding and parity comparison CLI.
- `LICENSE`, `THIRD_PARTY_NOTICES.md`, `TRADEMARK.md`, `licenses/fonts/`, `README.md`,
  `docs/LAUNCHER.md`, `docs/LEGAL.md` and `CHANGELOG.md`.

## Quick start

1. Install Terraria from Steam (app id `105600`).
2. Run `terka-launcher.exe`; confirm the Terraria folder with **Verify license**.
3. To rebuild from source, point **Source** at a clone of the repository and click
   **Prepare (extract + build)** (requires Rust 1.95+). Otherwise use **Extract assets** and
   place/use the prebuilt `terka-client.exe`.
4. Pick a world or a seed and click **Launch game**.

## Verification and checksums

Verify the archive with the attached `.sha256` file:

```powershell
Get-FileHash .\terka-windows-x64.zip -Algorithm SHA256
Get-Content .\terka-windows-x64.zip.sha256
```

## Notes

- This is an early-stage reimplementation; full parity with the original game is not yet
  proven. See `CHANGELOG.md` and the repository `docs/ROADMAP.md` for status and known gaps.
- The launcher's license check is structural evidence, not cryptographic proof of ownership.
- Never redistribute extracted assets, game saves or modified builds of the original game.
