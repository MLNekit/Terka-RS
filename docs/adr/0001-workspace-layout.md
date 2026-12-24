# ADR-0001: Repository layout and crate boundaries

- Status: accepted
- Date: 2026-12-20

## Context

The Terraria reimplementation is huge: assets, saves, world, entities, networking, rendering, audio, UI,
mods. A single monolithic crate can neither be tested nor developed in parallel.

## Decision

A Cargo workspace with small crates by responsibility (`terraria-assets`,
`terraria-saves`, `terraria-world`, …). Dependency direction: client/server → subsystems
→ `terraria-world` → `terraria-core`; `terraria-assets` and `terraria-saves` depend only on
`terraria-core`. Cycles are forbidden.

## Consequences

- Clear boundaries for subagents and parallel work.
- More Cargo.toml files, but the build is incremental.
- Shared types must live in `terraria-core`, otherwise duplication will appear.
