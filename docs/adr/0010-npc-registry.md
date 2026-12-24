# 0010. NPC registry as the source of truth

## Context

`NpcType` (216 variants) required five manual match arms for each new
NPC plus entries in spawn tables, the test allow-list, and client sprites.
`from_id` and `requires_hardmode` end with `_ =>`, so a missing NPC there
is not caught by the compiler.

## Decision

- `macro_rules! npc_registry` in `crates/terraria-entities/src/npc/registry.rs`
  as the single source of truth: one entry per NPC (`Variant = id,
  "Name", |id, x, y| Npc::constructor(id, x, y);` with a doc comment).
- The macro generates `NtpType`, `id`, `name`, `from_id`, `spawn`.
- AI, `update_*`, and family constructors remain ordinary Rust code in
  `npc/mod.rs`, which is further split by family.
- build.rs and proc-macro are rejected: the entries need Rust expressions, and extra
  build steps and dependencies are not justified.
- `requires_hardmode` will move into the registry as a separate phase, after
  differential verification of the golden list.

## Consequences

- A new NPC with an existing AI = one entry in the registry.
- Golden snapshots of the registry and the Hardmode list pin behavior before, during, and
  after migration.
- The shared `npc.rs` remains the serialization point until behavior is split by
  family.
