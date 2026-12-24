# Terka-RS

Unofficial community Rust reimplementation of Terraria.

Terka-RS is an independent, non-commercial, clean-room reimplementation of Terraria written in
Rust. It requires a legally acquired copy of Terraria to obtain game assets locally. No original
game assets are distributed with this repository.

> **Trademark notice.** Terraria and its logo are trademarks of Re-Logic, Inc. Terka-RS is not
> affiliated with, sponsored by or endorsed by Re-Logic. The word Terraria is used only to
> describe compatibility with the original game. This repository does not contain or distribute
> any game assets or original game code; the engine reads assets from a legally installed copy
> of the game at runtime after a structural installation check. Ownership and Steam
> entitlement are not independently verified. Trademark clearance for the Terka-RS name has
> not been established; see [docs/legal/LEGAL_REVIEW.md](docs/legal/LEGAL_REVIEW.md),
> [docs/LEGAL.md](docs/LEGAL.md) and [TRADEMARK.md](TRADEMARK.md).

## Project status

Terka-RS is an early-stage work in progress. It is a real, buildable and testable engine, but
it is **not** a finished drop-in replacement for the original game yet.

Implemented so far:

- **Asset pipeline** (`terka-assets`, `terka-tools`): structural installation layout checks
  (ownership is not independently verified), XNB container/LZX decompression, `Texture2D`,
  `DynamicSpriteFont`, `SoundEffect` and `Effect` decoding, XACT banks and local PNG/WAV
  extraction.
- **Saves** (`terka-saves`): `.wld` world files (v329), `.map` explored-map files, and `.plr`
  player files (parse and write, AES-128-CBC encrypted).
- **World** (`terka-world`): chunked tile storage, lighting, liquids, deterministic world
  generation, weather and time.
- **Entities** (`terka-entities`): player physics, NPC registry with several hundred enemy and
  town-NPC definitions, combat, bosses, critters, projectiles, inventory, crafting, fishing, town
  NPC shops and AI families.
- **Networking and server** (`terka-net`, `terka-server`): framing, handshake, TCP transport,
  authoritative world/entity simulation and synchronization for players, NPCs, projectiles, items,
  tiles, shops and fishing.
- **Client** (`terka-client`): winit + wgpu window, world rendering, sky, camera, mini-map,
  HUD, inventory, NPC/projectile sprites and audio playback.
- **Audio** (`terka-audio`): XNB sound decoding, XACT music/sound banks and `cpal` output.
- **Mini launcher** (`terka-launcher`): finds the original Terraria installation, checks its
  structural layout markers (not ownership), extracts assets locally, builds the client and
  launches it from one small Windows window. See [docs/LAUNCHER.md](docs/LAUNCHER.md).

Known gaps and limitations are tracked in [docs/LEDGER.md](docs/LEDGER.md) and
[docs/ROADMAP.md](docs/ROADMAP.md). Full parity with the original game has not been proven yet.

## Quick start (mini launcher)

The launcher is the easiest way to prepare and start the game on Windows.

1. Install the original **Terraria** from Steam (app id `105600`).
2. Get the launcher executable:
   - download `terka-launcher.exe` from the GitHub Releases page, or
   - build it from source (see below): `target/release/terka-launcher.exe`.
3. Start `terka-launcher.exe`. The launcher automatically looks for Terraria in your Steam
   libraries, or use **Browse...** to select the folder containing `Terraria.exe`.
4. Click **Check installation**. The launcher checks the Steam app id, the Steam manifest (when
   present), `Terraria.exe` and the `Content` folder. This is a structural layout check only; it
   does not verify ownership or Steam entitlement.
5. Click **Prepare (extract + build)**. This decodes the original assets into the local
   `extracted/` folder (ignored by git) and runs
   `cargo build --release -p terka-client`. A Rust toolchain (stable 1.95 or newer) and the
   source checkout are required for the build step. Use the **Source** field to point at your
   clone of this repository if it is not found automatically.
6. Choose a saved world from your Terraria `Worlds` folder or enter a numeric seed to generate a
   new world, then click **Launch game**.

The launcher remembers paths and the last world in `%APPDATA%\Terka\launcher.json`.
Client stdout/stderr are written to `%TEMP%\terka-client.log`.

The launcher only detects installation layout markers; it does **not** independently verify
ownership or Steam entitlement, and files can be forged. There is no Steamworks integration in
the repository. Details and limitations are in [docs/LEGAL.md](docs/LEGAL.md) and
[docs/legal/LEGAL_REVIEW.md](docs/legal/LEGAL_REVIEW.md).

## Building from source

Requirements:

- Rust **1.95+** (stable, edition 2024; verified with Rust 1.100).
- Windows 10/11 is the primary platform. Build tools for `wgpu`/`winit` come from Cargo.
- The original Terraria installation is only needed to run the game or real-data tests; unit
  tests use synthetic data.

```powershell
# Build the whole workspace
cargo build --workspace

# Run the full test suite and lints
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check

# Build the launcher and the client in release mode
cargo build --release -p terka-launcher -p terka-client
```

If `cargo` is not on your `PATH`, add the Rust toolchain bin directory first (for example
`$env:USERPROFILE\.cargo\bin`) or use the full path to `cargo.exe`.

### Running the client without the launcher

```powershell
$env:TERRARIA_DIR = "D:\SteamLibrary\steamapps\common\Terraria"

# Load a saved world
cargo run -p terka-client -- --world "E:\path\to\world.wld" --install $env:TERRARIA_DIR

# Generate a world from a seed instead
cargo run -p terka-client -- --generate 123 --install $env:TERRARIA_DIR

# Render one offscreen frame to PNG (smoke test / parity capture)
cargo run -p terka-client -- --world "E:\path\to\world.wld" --install $env:TERRARIA_DIR --screenshot shot.png
```

The client accepts `--host`, `--connect host:port`, `--save-edits <file>`, `--map-in`,
`--map-out`, `--frames`, `--ticks`, `--zoom`, `--time`, `--rain`, `--spawn-npc`,
`--spawn-projectile` and other testing switches. Run `cargo run -p terka-client -- --help`
for the full list.

### Tools and verification

```powershell
# Check installation layout markers (ownership is not independently verified)
cargo run -p terka-tools -- assets verify --install $env:TERRARIA_DIR

# Deep-parse every XNB file in the installation
cargo run -p terka-tools -- assets check --install $env:TERRARIA_DIR --all

# Extract one texture or sound
cargo run -p terka-tools -- assets texture --out NPC_1.png "$env:TERRARIA_DIR\Content\Images\NPC_1.xnb"
cargo run -p terka-tools -- assets sound --out sound.wav "$env:TERRARIA_DIR\Content\Sounds\Player_Hurt.xnb"

# Compare two screenshots pixel by pixel
cargo run -p terka-tools -- parity image expected.png actual.png --diff diff.png
```

Headerless launcher commands are also available for automation (for example
`terka-launcher --check --install <dir> --report report.txt`,
`terka-launcher --extract <dir>`, `terka-launcher --build --source <repo>`, or
`terka-launcher --launch-seed 123`). See [docs/LAUNCHER.md](docs/LAUNCHER.md).

## Repository layout

```
crates/
  terka-core/       shared types: tiles, liquids, RNG, time
  terka-assets/     structural installation checks, XNB decoding, asset catalog/cache
  terka-saves/      .wld, .map and .plr save formats
  terka-world/      chunked world model, lighting, liquids, world generation
  terka-entities/   player, NPCs, AI, combat, projectiles, inventory, fishing, town NPCs
  terka-audio/      XNB sound decoding, XACT banks, audio mixer and cpal output
  terka-net/        network framing, packets, handshake, sync messages
  terka-server/     authoritative server simulation and spawn logic
  terka-client/     winit + wgpu client, renderer, HUD, controls, audio
tools/
  terka-tools/      CLI for asset verification, decoding, extraction and parity checks
  terka-launcher/   Windows mini launcher (eframe/egui)
  terka-parity/     parity helper crate
docs/
  adr/                 architecture decision records
  specs/               clean-room behavioural specifications
  reference/           observed format and data references
  LEDGER.md            chronological checkpoint log
  ROADMAP.md           milestones M0-M9
.github/               CI, release workflow and issue templates
scripts/               repository hygiene checks
licenses/              third-party license texts for bundled launcher fonts
```

## Documentation

| Document | Contents |
|---|---|
| [docs/LAUNCHER.md](docs/LAUNCHER.md) | Mini launcher guide, CLI flags and troubleshooting |
| [docs/GOAL.md](docs/GOAL.md) | Project goal and acceptance criteria |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Layers, crates and invariants |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Milestones M0-M9 and exit criteria |
| [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md) | Save formats, multiplayer and tModLoader plans |
| [docs/LEGAL.md](docs/LEGAL.md) | Asset policy, installation checks, clean-room rules |
| [docs/legal/LEGAL_REVIEW.md](docs/legal/LEGAL_REVIEW.md) | Source-backed legal and trademark research audit (not legal advice) |
| [TRADEMARK.md](TRADEMARK.md) | Terka-RS naming and Terraria trademark reference policy |
| [docs/CLEANROOM.md](docs/CLEANROOM.md) | Clean-room research and implementation workflow |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | Build, tests, code rules and contribution workflow |
| [docs/RELEASE.md](docs/RELEASE.md) | Release checklist, artifact contents and audit steps |
| [docs/LEDGER.md](docs/LEDGER.md) | Checkpoint log: done, verified, next |
| [docs/specs/](docs/specs/README.md) | Clean-room specs used by the implementation |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Third-party licenses and font attributions |

## Legal and clean-room notes

- No Terraria assets, saves or original C# source code are committed. `.gitignore` excludes
  extracted assets, and CI runs [scripts/check_repo_hygiene.ps1](scripts/check_repo_hygiene.ps1)
  to reject tracked game assets or binaries.
- Research subagents describe the original game from public documentation and read-only asset
  inspection. Implementation follows the written specifications in `docs/specs/`; code is never
  copied from the original game or from decompiled assemblies.
- You must own a legal copy of Terraria to run the game or extract assets. Do not distribute
  extracted files.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and
[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) before opening a pull request. Please follow the
clean-room rules and keep all documentation in English.

## License

Project code and original documentation are licensed under the MIT License; see [LICENSE](LICENSE).
The MIT License does **not** cover Terraria, its assets, music, fonts, code, trademarks or other
third-party material; no Terraria assets are included in this repository. Third-party
dependencies and bundled default launcher fonts are described in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
