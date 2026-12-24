# Security Policy

Terraria-RS is an early-stage project and receives best-effort security maintenance.

## Reporting a vulnerability

Please do **not** open a public issue for security problems. Use GitHub's private vulnerability
reporting (Security → Report a vulnerability) for this repository, or contact the maintainers
privately. Include:

- affected crate/version and platform;
- steps to reproduce or a minimal proof of concept;
- impact assessment (for example crash, memory/CPU exhaustion, path traversal, arbitrary file
  write, save corruption);
- any suggested fix.

Please avoid attaching copyrighted game files, personal saves or secrets.

## Scope

Security-relevant areas include:

- parsing untrusted `.wld`, `.map`, `.plr` and XNB files (bounds checks, allocation limits);
- the launcher's filesystem operations, path handling, asset extraction and process spawning;
- the network protocol implementation (`terraria-net`, `terraria-server`);
- handling of malformed multiplayer packets.

The launcher's license check is structural evidence, not a security boundary; bypassing it is not
a vulnerability. The project does not include the proprietary Steamworks SDK or game assets.

## Safety practices

- Workspace crates forbid `unsafe` code by default.
- Parsers use checked reads and bounded allocations; see `docs/ARCHITECTURE.md`.
- Never commit secrets, API keys, tokens or user save files.
