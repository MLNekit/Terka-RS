# ADR-0003: XNB and LZX

- Status: accepted
- Date: 2026-12-20

## Context

Terraria content is shipped in XNB (XNA 4.0 Content Pipeline), and most files
are compressed with LZX (XMemCompress). We need our own container parser and reliable decompression.

## Decision

- We implement the container and readers (Texture2D, etc.) ourselves in `terraria-assets`: byte-by-byte
  size checks, no panics on corrupted data.
- We take LZX decompression from the `lzxd` crate (MIT/Apache-2.0): it has been verified on XNB,
  supports 32 KiB frames and a 64 KiB window. We do not write our own LZX decoder
  while there is no reason (licensing or performance).
- We reject the LZ4 variant of XNB: Terraria does not use it.

## Consequences

- Less risk of bugs in a complex algorithm.
- The dependency is pinned in the workspace; if needed, it can be replaced without changing the API.
