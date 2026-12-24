# ADR-0006: tModLoader — native content and an optional .NET bridge

- Status: accepted
- Date: 2026-12-20

## Context

tModLoader mods come in content mods (assets and data) and code mods (C# assemblies with hooks).
Pure Rust cannot execute C# mods without .NET.

## Decision

1. We load content mods natively (`.tmod` is a zip with metadata, assets, and data).
2. Code mods are executed only through a separate .NET host (bridge), optionally,
   behind a feature flag, in a separate process with explicit IPC boundaries.
3. The native API layer implements the most popular hooks where possible without C#.
4. Limitations are documented; "all mods work" is not promised.

## Consequences

- The core remains pure Rust.
- Full compatibility with code mods depends on the external .NET host and its
  performance.
- Mod licenses remain with their authors; we do not distribute them.
