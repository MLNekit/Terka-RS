# ADR-0002: Assets only from a legal installation, never in the repository

- Status: accepted
- Date: 2026-12-20

## Context

Terraria and its assets belong to Re-Logic. Publishing extracted sprites/sounds
violates the EULA and copyright. At the same time, the game is impossible without the original assets.

## Decision

- Assets do not go into git (`.gitignore` for `extracted/`, `*.png`, `*.wav`).
- At runtime, assets are read from the installed game after verifying the license
  (`TerrariaInstall`).
- The structural check (steam_appid, appmanifest, exe, Content) is supplemented by
  a Steamworks ownership check in the distributed build.
- The user's original saves are not overwritten.

## Consequences

- The repository can be published without distributing third-party content.
- Running requires a legal copy of the game.
- Tests on real data depend on the installation (`TERRARIA_DIR`).
