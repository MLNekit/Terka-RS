# ADR-0004: Save compatibility through versioned parsers and migration

- Status: accepted
- Date: 2026-12-20

## Context

The `.plr`/`.wld` formats have changed dozens of times. Users want to open old worlds and
players, as well as return to the original game.

## Decision

- One parser per format, branching on the version from the file header.
- Read → canonical model → write to a version (including old ones for backward compatibility).
- Migration always goes to a new file (`*.migrated`), the original is preserved.
- Tests: round-trip on real files, fuzz tests for truncation/mutation.

## Consequences

- Complexity is concentrated in `terraria-saves`; the other crates see a clean model.
- Reference files from the user are needed (locally only, not in the repository).
