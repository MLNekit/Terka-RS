# 0009. Parallel research lanes and batch implementation

## Context

- One new NPC cost ~10 manual edits in shared files (`npc.rs`,
  `game.rs`, `npc_sprites.rs`, tests), so implementation was strictly
  sequential, even when the reports were already ready.
- Clean-room research does not depend on implementation and is already parallelized
  by subagents (one agent per system).
- Recurring mistakes: wrong NPC ids in research, mixed line endings
  in scripted replacements, accidentally replacing an existing test instead of
  adding a new one.

## Decision

1. Maintain a permanent queue of 4–5 clean-room research tasks (explorer),
   so implementation never waits for a report.
2. Design architectural improvements with a separate oracle agent
   in parallel with implementation.
3. Perform implementation in batches by family: one verifiable replacement script,
   each replacement must match exactly once (taking LF/CRLF into account), and write
   only if all pairs matched.
4. Verify every report: confirm ids and texture sizes against local
   assets or a second source, and explicitly mark anything unconfirmed.
5. Write the spec immediately after the report: it stores a summary and survives
   context compaction.
6. Until the data-driven NPC registry is introduced, the shared `npc.rs` remains the
   serialization point for implementation.

## Consequences

- Throughput grows thanks to research and architecture
  agents, but not by weakening verification.
- Context grows with reports, so the batch is limited to 5, and specs are written
  immediately.
- After the NPC registry, we can move to parallel implementation in worktrees.
