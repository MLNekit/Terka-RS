# Release Guide

This document describes how to prepare, verify and publish a Terka-RS release.

## Release policy and legal checklist

Before every release:

- [ ] No game assets, saves, executables, DLLs, XNB/XACT files or original C# sources are tracked.
      Run `pwsh -File scripts/check_repo_hygiene.ps1`.
- [ ] The repository license is MIT (`LICENSE`) and third-party notices are current
      (`THIRD_PARTY_NOTICES.md`).
- [ ] `docs/LEGAL.md`, `docs/legal/LEGAL_REVIEW.md` and the README disclaimer are present in the
      release notes. Name/trademark clearance status must be checked before publishing.
- [ ] No secrets, API keys, tokens, personal save paths or crash logs are tracked.
- [ ] Every dependency license is permissive or permissively dual-licensed. Validate with:

  ```powershell
  cargo metadata --format-version 1 --locked | ConvertFrom-Json |
    ForEach-Object { $_.packages } |
    Where-Object { $_.source } |
    Group-Object license | Sort-Object Count -Descending |
    Select-Object Count, Name
  ```

  The current set uses MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, Unlicense and OFL/UFL
  font licenses. Dual-licensed `r-efi` and `self_cell` may be used under MIT/Apache-2.0.
- [ ] `THIRD_PARTY_NOTICES.md` and the text files in `licenses/fonts/` are included in the
      release archive together with `LICENSE`.
- [ ] Release notes state that the project is unofficial and not affiliated with Re-Logic, and
      that users must own Terraria.

## Build and test

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p terka-launcher -p terka-client
```

Expected outputs:

- `target/release/terka-launcher.exe`
- `target/release/terka-client.exe`
- `target/release/terka-tools.exe`

## Smoke checks for the launcher

With a legal Terraria installation:

```powershell
# The release executable is a GUI-subsystem binary: wait for it explicitly and read the report.
$launcher = ".\target\release\terka-launcher.exe"
$install = "D:\SteamLibrary\steamapps\common\Terraria"

# Structural installation check (not ownership verification)
Start-Process $launcher -ArgumentList @('--install', "`"$install`"", '--check', '--report', 'check.txt') -Wait
Get-Content check.txt

# Asset extraction (run to a temporary ignored folder, then delete it)
Start-Process $launcher -ArgumentList @('--install', "`"$install`"", '--extract', '".\extracted"', '--report', 'extract.txt') -Wait
Get-Content extract.txt

# Cargo rebuild through the launcher (should report the built client path)
Start-Process $launcher -ArgumentList @('--source', '.', '--build', '--report', 'build.txt') -Wait
Get-Content build.txt
```

Verify the reports contain `installation detected; ownership not independently verified`, the
extracted summary/counts, and `built ...\terka-client.exe`. Delete any temporary extraction
output before publishing; it is ignored by git but must not be attached to a release.

## GitHub release workflow

The repository ships two workflows:

- `.github/workflows/ci.yml` runs formatting, clippy, tests, the hygiene check and a release
  build on pushes and pull requests.
- `.github/workflows/release.yml` builds `terka-launcher.exe`, `terka-client.exe` and
  `terka-tools.exe` for a pushed tag (`v*`) and attaches a zip with the executables plus
  `LICENSE`, `README.md`, `CHANGELOG.md`, `THIRD_PARTY_NOTICES.md`, `TRADEMARK.md`, `docs/`
  (`LAUNCHER.md`, `LEGAL.md`, `legal/LEGAL_REVIEW.md`, release notes) and `licenses/`.

Manual release steps:

1. Update `CHANGELOG.md` and append a checkpoint to `docs/LEDGER.md`.
2. Run the full verification commands above.
3. Commit and tag: `git tag v0.1.0` (or the next semantic version).
4. Push the tag. The release workflow creates the GitHub Release with the Windows archive.
5. Review the published release assets and notes. Never attach extracted game assets or saves.

The release zip contains prebuilt executables only. The launcher's **Build game** step still
requires a source checkout and a Rust toolchain; users who only want to launch can use the
prebuilt `terka-client.exe` placed next to the launcher in `target/release` (or select the
source folder that contains a built client).
