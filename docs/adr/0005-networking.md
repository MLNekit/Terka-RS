# ADR-0005: Networking — original protocol compatibility first

- Status: accepted
- Date: 2026-12-20

## Context

Terraria uses its own binary protocol over TCP (port 7777) and Steam P2P.
tModLoader extends the protocol. Our own "better" protocol would break compatibility.

## Decision

- `terraria-net` implements the original messages and handshake order; the goal is
  to connect to vanilla and tML servers and accept their clients.
- Packet parsers: checked reads, size limits, fuzz tests.
- Our own optimizations (prediction, compression) only behind a feature flag and only between
  our client and server.
- Steam P2P is connected later through Steamworks, as an optional transport replacement for TCP.

## Consequences

- Compatibility takes priority over internal API convenience.
- Fixtures of real packets and integration tests against the original server are needed.
