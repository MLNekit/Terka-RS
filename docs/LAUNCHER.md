# Mini Launcher

`terka-launcher` is a small Windows desktop application (eframe/egui) that prepares and starts
Terka-RS from a user-supplied installation of the original game. It is an independent, unofficial
project, not affiliated with or endorsed by Re-Logic.

## What it does

1. **Finds the original game.** On startup it looks for Terraria in:
   - the `TERRARIA_DIR` environment variable;
   - the Steam path stored in the Windows registry;
   - common Steam roots (`Program Files (x86)\Steam`, `Program Files\Steam`,
     `%LOCALAPPDATA%\Steam`, `C:\Steam`, `D:\Steam`);
   - every library listed in each Steam root's `steamapps\libraryfolders.vdf`
     (modern `"path" "..."` and legacy `"1" "D:\\..."` formats).
   You can also use **Browse...** to pick the folder containing `Terraria.exe`.

2. **Checks installation layout (not ownership).** The launcher uses
   `terka-assets::TerrariaInstall::open` and additionally checks that:
   - `steam_appid.txt` contains `105600`, or a nearby `appmanifest_105600.acf` is present;
   - when the Steam manifest exists, its `"appid"` field is `105600`;
   - `Terraria.exe` exists;
   - `Content/Images/NPC_1.xnb` and `Content/Sounds` exist and the `Content` tree is present.

   These are structural layout markers that the directory resembles a Steam-installed Terraria
   copy. The launcher does **not** verify Steam account entitlement or ownership; files can be
   forged and no Steamworks SDK is bundled. The displayed status is "installation detected;
   ownership not independently verified". See `docs/LEGAL.md` and `docs/legal/LEGAL_REVIEW.md`.

3. **Extracts assets.** **Extract assets** decodes every file under `Content` into a local
   output folder (default: `<source checkout>/extracted`, ignored by git):
   - textures -> PNG (preserving relative paths);
   - fonts -> one PNG per atlas page under a folder named after the font;
   - sounds -> WAV;
   - effects -> FX bytecode;
   - non-XNB files (XACT banks/settings) -> copied unchanged;
   - a summary is written to `extraction-manifest.json`.

   Extracted files are for local use only. Never commit, upload or redistribute them. The client
   still reads the original installation directly (including XACT banks); extraction produces a
   human-inspectable local asset tree and checks that decoding succeeds.

4. **Builds the game.** **Build game** runs
   `cargo build --release -p terka-client` in the selected source checkout and streams Cargo
   output into the launcher log. **Prepare (extract + build)** runs both steps in order.

   Requirements for this step:
   - a clone of this repository (the **Source** field; auto-detected when the launcher lives in
     `target/release` or the working directory is inside the checkout);
   - a Rust toolchain with Cargo 1.95+; the launcher looks at `CARGO`, `PATH`, `~/.cargo/bin` and
     rustup toolchains.

5. **Launches the game.** Choose an existing `.wld` world from
   `Documents\My Games\Terraria\Worlds` (or the OneDrive equivalent), or choose
   **Generate new world from seed** and enter a numeric seed. **Launch game** starts
   `terka-client.exe --install <dir> --world <file>` or `--generate <seed>`.

   Client stdout/stderr go to `%TEMP%\terka-client.log`. The launcher stays open so you
   can launch again or rebuild.

## Settings

Settings are stored in `%APPDATA%\Terka\launcher.json` (install folder, source checkout,
extraction folder, last world and seed). Deleting the file resets the launcher.

## Troubleshooting

- **"Installation check failed"**: make sure you selected the Terraria folder that directly
  contains `Terraria.exe` and `Content` (usually `...\steamapps\common\Terraria`). If your copy
  was installed outside Steam without `steam_appid.txt` or a Steam manifest, the structural
  check will not find the expected markers. Passing the check does not prove ownership.
- **"Terka-RS source checkout not found"**: click **Browse...** next to **Source** and select
  the repository root (the folder containing the workspace `Cargo.toml` and `crates/`).
- **Cargo build fails with "rustc not found"**: install Rust from <https://rustup.rs> or run the
  launcher with the toolchain `bin` directory on `PATH`.
- **"The game is not built yet"**: run **Build game** or **Prepare** first.
- **Client starts and closes**: inspect `%TEMP%\terka-client.log` and confirm the world file
  exists and the installation path is correct.
- **Extraction fails on one file**: check the failure count and the log; re-run **Extract
  assets**. All 16,005 XNB files of a standard 1.4.6.2 installation are expected to decode.

## Command-line mode

The same binary supports headless actions for scripts and CI:

```
terka-launcher --install <TerrariaDir> --check --report report.txt
terka-launcher --install <TerrariaDir> --extract <OutDir> --report report.txt
terka-launcher --source <repo> --build --report report.txt
terka-launcher --install <TerrariaDir> --launch-world <world.wld>
terka-launcher --install <TerrariaDir> --launch-seed 123
```

Add `--source <repo>` if the checkout is not detected automatically. The release executable is
built as a Windows GUI application, so stdout is not attached to a console by default and
PowerShell does not wait for it unless you use `Start-Process -Wait`; use `--report <file>` to
capture the headless report (for example
`Start-Process .\terka-launcher.exe -ArgumentList @('--install', '"D:\SteamLibrary\steamapps\common\Terraria"', '--check', '--report', 'check.txt') -Wait`).
Debug builds (`cargo run -p terka-launcher -- ...`) print to the terminal and wait normally.

The GUI can be started with a preselected installation or source folder:

```powershell
cargo run -p terka-launcher -- --install "D:\SteamLibrary\steamapps\common\Terraria" --source .
```
