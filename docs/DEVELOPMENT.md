# Development

## Environment

- Windows 10/11 with PowerShell (`pwsh`) is the primary supported development environment.
- Rust **1.95+** (stable, edition 2024). Verified with Rust 1.100. Install from
  <https://rustup.rs> or make sure the toolchain `bin` directory is on `PATH`:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

- Optional: keep the Cargo cache inside a project-local folder to avoid touching the user profile:

```powershell
$env:CARGO_HOME = "$PWD\.cache\cargo"
```

- Original game data (read-only) for real-data tests and running the client. The standard Steam
  location on Windows is `...\steamapps\common\Terraria`. Point `TERRARIA_DIR` at it:

```powershell
$env:TERRARIA_DIR = "D:\SteamLibrary\steamapps\common\Terraria"
```

## Commands

```powershell
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo doc --workspace --no-deps

# Release launcher and client
cargo build --release -p terraria-launcher -p terraria-client

# Launcher GUI (with an explicit installation and source checkout)
cargo run -p terraria-launcher -- --install $env:TERRARIA_DIR --source .

# Headless launcher checks (debug build prints to the terminal)
cargo run -p terraria-launcher -- --install $env:TERRARIA_DIR --check
```

Run `pwsh -File scripts/check_repo_hygiene.ps1` before committing to verify that no game assets,
saves, binaries or C# sources are tracked.

## Test levels

1. **Unit/synthetic** — always, without external data (building XNB in memory, synthetic saves,
   launcher tests with temporary installations).
2. **Real-data** — enabled by `TERRARIA_DIR`; without it the test prints `skipping ...` and
   passes. They read installation files read-only.
3. **Heavy check** — `terraria-tools assets check --install <dir> --all`: parse all files of the
   installation and report errors.
4. **Launcher check** — `terraria-launcher --install <dir> --check --report report.txt` and a
   headless extraction into an ignored folder.

## Code rules

- `#![forbid(unsafe_code)]` for workspace libraries; no `unsafe` without a separate ADR.
- `unwrap`, `expect`, `panic!` are forbidden in libraries; errors are `thiserror` enums.
- External bytes are read only through `ByteReader` with bounds checks.
- Do not allocate memory based on a size from an untrusted header without an upper bound.
- Public items are documented; modules start with a format description.
- Formatting: `cargo fmt` (default rustfmt style), workspace lints (`clippy::pedantic` enabled).
- Dependencies: permissive licenses only (see `LEGAL.md`), added deliberately.
- Documentation and comments are in English.

## Working with subagents and clean-room research

Available agents: `explorer` (reconnaissance, search, documentation), `fixer` (mechanical
multi-file edits), `oracle` (architecture, complex decisions), `designer` (UI/UX).

- Run independent research in parallel (file formats, protocol, NPC AI).
- Research reports describe the original game from public documentation and read-only asset
  inspection; never copy or mechanically translate original C# code.
- Record findings as specifications in `docs/specs/` and raw observations in `docs/reference/`.
- Implementation works from specifications; update the spec if new facts are discovered.
- Large changes are designed first (ADR/plan), then implemented.

## Launcher development

- The launcher lives in `tools/terraria-launcher` as a library plus a GUI binary
  (`src/app.rs` uses eframe/egui).
- Library modules: `detect` (Steam discovery and ownership evidence), `extract` (XNB decoding to
  PNG/WAV/FX), `build` (Cargo discovery and release build), `launch` (world discovery and child
  process), `config` (settings in `%APPDATA%`).
- Keep core logic testable in the library and avoid Windows-only APIs outside `cfg(windows)`
  helpers.
- See `docs/LAUNCHER.md` for user-facing behaviour and `docs/RELEASE.md` for release checks.

## Documentation

- `docs/GOAL.md` — requirements and their verification.
- `docs/ARCHITECTURE.md` — crates and invariants.
- `docs/ROADMAP.md` — stages.
- `docs/COMPATIBILITY.md` — formats, saves, network, tML.
- `docs/LEGAL.md` — legal framework.
- `docs/LAUNCHER.md` — mini launcher guide.
- `docs/RELEASE.md` — release checklist and release workflow.
- `docs/LEDGER.md` — checkpoints: done/verified/next.
- `docs/adr/` — adopted decisions.
- `docs/reference/` — collected facts about the game (without assets or third-party code).
- `docs/specs/` — clean-room behavioural specifications.

## Commits

Small, meaningful commits: `M1: XNB container + LZX`, `docs: architecture`. Use English for
commit messages and keep a consistent style within a change. Append a checkpoint entry to
`docs/LEDGER.md` after each verified stage.
