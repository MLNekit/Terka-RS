# Trademark and Naming Policy

## Project name

The name of this project is **Terka-RS**:

- repository: `terka-rs`
- Cargo workspace: `terka` (packages `terka-*`)
- client: `terka-client` / `terka-client.exe`
- launcher: `terka-launcher` / `terka-launcher.exe`
- tools: `terka-tools` / `terka-tools.exe`
- settings: `%APPDATA%\Terka`
- client log: `terka-client.log`
- release archive: `terka-windows-x64.zip`

The Terka-RS name is intended to identify this independent project only. It does not include
the Terraria name or logo. **Name clearance is not established:** a live exact `TERKA` trademark
exists in Nice class 9 in China (TMview record CN500006186511809) and third-party `terka`
software/app uses exist. See `docs/legal/LEGAL_REVIEW.md`. Do not treat this name as cleared or
approved for publication; consult an IP lawyer before publishing or commercial use.

## Terraria trademark

**Terraria** and the Terraria logo are registered trademarks of **Re-Logic, Inc.** Terka-RS is
not affiliated with, sponsored by or endorsed by Re-Logic.

The word "Terraria" is used in this repository only for **referential, nominative purposes**:

- to say that Terka-RS is an unofficial reimplementation **compatible with Terraria**;
- to refer to the original game, its files (`Terraria.exe`, `Content`, `steam_appid.txt`,
  save formats) and required installation;
- to state ownership of the trademark and that this project is unaffiliated.

When referencing the original game in documentation, README files, releases or community posts:

1. Do not use "Terraria" as part of the project name, repository name, package/crate name,
   executable name, window title, domain, social handle or logo.
2. Do not use the Terraria logo, official sprites, artwork, fonts or other brand assets.
3. Make the reference factual and secondary, for example:
   "Terka-RS is an unofficial Rust engine compatible with Terraria."
4. Keep the disclaimer: "Terraria is a trademark of Re-Logic, Inc. Terka-RS is not affiliated
   with or endorsed by Re-Logic."
5. Do not imply endorsement, sponsorship or official status.

## Game assets and code

No Terraria assets, saves or original game code are distributed with Terka-RS. The project reads
assets from a legally acquired copy of Terraria on the user's own machine. See `docs/LEGAL.md`
and `docs/CLEANROOM.md`.

## Contact

If Re-Logic or a representative has a concern about a name or reference in this project, please
open an issue or contact the maintainers so it can be corrected promptly.
