# 8. Behavioral identity, not structural copying

Status: accepted
Date: 2026-12-21

## Context

The original Terraria grew on an old C#/XNA stack: global state,
huge classes, fragile coupling. The developers themselves describe it as hard to
maintain. Our goal is an independent Rust implementation that is indistinguishable in
feel, and at the same time one that is easy to maintain, extend, and execute
quickly.

## Decision

1. **Identity = observable behavior.** Mechanics, timings, visual
   result, sound, and feel. The original's internal structure is not a
   model to imitate.
2. **Specifications, not code.** RE work is formalized as behavioral
   specifications (`docs/specs/`) within a clean-room process
   (`docs/CLEANROOM.md`); the implementer does not see decompiled code.
3. **Our own responsibility boundaries.** Crates by domain, deterministic
   simulation, authoritative server, message passing instead of global
   state, no cycles in the dependency graph.
4. **Performance is measured.** We optimize based on the profile of our own
   implementation, rather than porting other people's solutions.
5. **A discrepancy is either fixed or documented.** There are no hidden
   assumptions: every assumption is explicitly stated and justified in the LEDGER.

## Consequences

- The internal architecture can be changed freely as long as the behavior matches the
  original.
- Every reproducible behavior is confirmed by data or a reference.
- New systems are added as modules with tests, without edits to a shared
  common state.
