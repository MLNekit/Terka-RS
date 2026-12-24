# Project Goal

A full rewrite of Terraria in Rust: client, server, asset pipeline, and compatibility with
the original saves and multiplayer. The original game is used as a data source and a
behavioral reference, but not as a source of code or assets for publication.

## Acceptance Criteria

Each criterion has a "how we verify" and a status. Status: `not started`, `in progress`,
`done` (with evidence).

| # | Requirement | How we verify | Status |
|---|---|---|---|
| 1 | All project code is Rust | `cargo test --workspace`; no C#/C++ sources in the repository | in progress (M0–M1) |
| 2 | Modern security and code quality standards | `#![forbid(unsafe_code)]`, checked reads without panics, `cargo clippy -D warnings`, parser fuzz tests | in progress |
| 3 | Modern extensible architecture | [ARCHITECTURE.md](ARCHITECTURE.md) + ADR; crate boundaries and ban on dependency cycles | in progress |
| 4 | Fast operation and hardware utilization | per-frame/tick benchmarks, profiling, multithreaded subsystems | not started (late stages) |
| 5 | Full preservation of the game's feel (visuals, sound, mechanics) | byte-by-byte behavioral comparison with the original, playtests, constant verification | not started (late stages) |
| 6 | Do not violate the license; do not publish own code and assets | [LEGAL.md](LEGAL.md); structural installation check in `terka-assets`; assets in `.gitignore` | in progress: structural check present (ownership not independently verified) |
| 7 | Compatibility of world and character saves, migration | round-trip tests on real saves, comparison with the original | in progress (M2; synthetic round-trips done, real-file validation pending) |
| 8 | High-quality multiplayer | protocol tests, packet fuzzing, load tests, no desyncs | in progress (M6) |
| 9 | tModLoader compatibility preserved | loading `.tmod`, bridge for C# mods | not started (M9, depends on M7) |

## Non-goals for the First Version

- Distribution of game assets or modified builds.
- Support for console versions of Terraria.
- Support for older versions of Terraria, except save migration.

## Working Agreements

- Project working folder: the local repository checkout (artifacts and caches stay inside it,
  except launcher settings in `%APPDATA%` and temporary client logs).
- Source materials (read-only): a legally installed copy of Terraria (and optionally tModLoader).
- Original Terraria code is not copied; behavior is reproduced from observations,
  file formats, and documentation (see LEGAL.md).
