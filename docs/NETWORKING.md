# Networking

Goal: our own client/server in Rust with the Terraria protocol and safe handling of
untrusted data.

## Implemented (`terraria-net`)

### Frame

```
u16 little-endian length   // length of the entire frame, including these 2 bytes and the id
u8  message id
..  payload
```

- Minimum frame: 3 bytes.
- Maximum: 65,535 bytes (`u16` limit).
- Read: length validation, exact payload read, `None` only on clean EOF.
- Write: reject if the frame does not fit in `u16`.

### Payload primitives

- Little-endian integers.
- .NET `7BitEncodedInt`.
- String: 7-bit length + UTF-8.
- All reads are bounds-checked; extra bytes after parsing a field are rejected.

### Handshake

The first exchange is implemented:

```
client -> server: ConnectRequest(1)   [string "Terraria<release>"]
server -> client: ContinueConnecting(3) [u8 slot, u8 server flags]
```

- The server checks the release and assigns a slot.
- The client accepts the slot.
- TCP transport: blocking `TcpStream`, timeouts in the test, localhost.

The release for 1.4.6.2 is currently passed as a parameter (329 in tests); the exact value
of `Main.curRelease` still needs to be confirmed against the original.

### World Info (7)

The stable prefix is parsed: time, day/moon flags, moon phase, world dimensions,
spawn, surface/rock layer, world id, name, game mode. The rest of the payload is preserved
unchanged and written back, so the message round-trips
byte-for-byte.

### Tile Section (10)

- Header is read: compressed flag, start X/Y, width/height.
- Dimensions are validated; the product is limited to 32M tiles.
- When `compressed`, the payload is decompressed by a zlib decoder with a 64 MiB limit.
- The tile stream is decoded row by row with RLE:
  - 1–4 flag bytes;
  - block id (`u8` or `u16`), frame X/Y for frame-important blocks;
  - wall id (`u8` + optional high byte), paint, coating;
  - liquid (water/lava/honey), wires, slope/half-block, actuator.
- Chests and signs are parsed into typed records.
- Tile entities: count and payload are stored in the section; typed parsing
  is available via `TileSection::tile_entities(version)`.
- Original stored bytes are retained, so writing does not depend on repeated
  compression.
- `TileSection::rebuild` rebuilds the payload from the model:
  - RLE runs are split by the `i16` limit (up to 32,768 tiles);
  - one-byte/two-byte RLE is chosen by length;
  - flags, block/wall, frame, paint, coating, liquid, wires, slope, actuator
    are encoded back;
  - chests/signs and the tile-entity tail are written from the model;
  - when `compressed`, the data is compressed with zlib again.
- `TileSection::new` builds a section from the tile model, after which `rebuild`
  prepares the payload for sending.

### World synchronization

The server encodes its world into `WorldInfo` + `TileSection` frames
(`terraria-server::world_sync`):

- sections of 200×150 tiles, row-major;
- chest records transmit position and name; chest contents go separately;
- `GameServer::publish_world` stores the frames in `SessionServer`, and every
  new client receives them immediately after the session response, before the entity
  snapshot;
- the client (`--connect`) applies the sections to the local world and recalculates lighting once
  after the series of sections;
- wires (red/blue/green/yellow), block shape (half-block/slopes), actuator,
  actuated, paint, and coating (echo/illuminant of block and wall) are mapped from
  packed flags to Tile Section fields and back
  (`SectionTile::from_tile`/`as_tile`); coating travels in the fourth flag byte;
- extended wall id is transferred in full: `Tile.wall` and `SectionTile.wall`
  are a single 16-bit id; the high byte travels as a separate Tile Section field;
- `TILE_FRAMES (247, extension)`: `u16 count` + bitset; the server sends it
  before the sections if it knows the bitset, and the client's reader applies it to
  subsequent Tile Sections, so block frame coordinates survive transmission;
- without the bitset, frame coordinates are not synchronized.

## Robustness and limits

- Network parsers validate all lengths and do not panic on truncated data.
- Mutation tests shuffle valid frames/Tile Sections and require parsing
  to finish with `Ok` or a typed error.
- `TokenBucket` (packet rate limiting): burst, time-based refill, rejection when
  cost is greater than burst.
- `Server` loop: `bind`, `accept`, `serve_handshake`.
  - the connection bucket limits new connections;
  - a separate packet bucket is issued per connection;
  - the handshake reads and writes one packet at a time, each consuming a token.

### Update Player (13)

The prefix is parsed and written: player slot, control/pulley/misc/sleeping flags,
selected item, `f32` position, and optional velocity (with pulley bit 2).
The rest of the payload is preserved losslessly.

The client encodes movement in `control` (left/right/up/down/jump bits) and appends
a `u32` sequence to the tail of the message (our extension). The session layer stores the
last `PlayerSync` of a slot in `SessionRegistry` (position, control, sequence).

`GameServer::tick` applies connected sessions' inputs to `GameState`
(creating the player from the first sync if it does not exist yet), simulates a step, and publishes an
authoritative `PlayerSync` for each network slot with the last processed
sequence. For its own slot, the client discards acknowledged inputs and
replays unacknowledged ones from the authoritative position/velocity
(client-side prediction + reconciliation); positions of other slots
are smoothed by interpolation.

### NPC Update (23)

Parsed: NPC slot, position/velocity, target, flags 1/2, AI floats according to
the set AI bits, net id, optional multiplayer-difficulty fields,
strength multiplier, and life (1/2/4 bytes). The payload tail is preserved losslessly.

### Player HP (16)

`u8 slot`, `i16 hp`, `i16 maxHp`. The server publishes the message when a player's
health changes; the value is also stored in the snapshot state for new
connections.

### Buff Sync (243, extension)

`u8 slot, u8 count`, then `count` pairs `(u8 kind, f32 remaining)`; `kind` is
a stable `BuffKind` id (1 On Fire, 2 Poisoned, 3 Regeneration), `remaining` is
a finite number in the range 0..=60. The server is authoritative for timers: it
sends the full list of active buffs for the slot when it changes with one-second precision,
and the state snapshot is repeated to new connections. The client
replaces the local buff list for its slot (unknown kinds are ignored), so a missed
message does not leave a "stuck" buff.

### Item Drop (21)

Parsed: item slot, position/velocity, stack, prefix, no-delay flag, and
item net id. Fields are checked for exact payload consumption.

### Projectile Spawn (252, extension)

`i16 id, u8 owner`, position/velocity `f32`×4, `i32 damage`. The server checks
that numbers are finite and damage is non-negative, and queues the spawn in the session's queue;
`GameServer::tick` creates the projectile in `GameState` with its own id and owner,
substitutes `owner`/`id` with the real session values, and forwards the frame to other
clients. Every 0.1 s the server additionally broadcasts snapshots of all active
projectiles (with the same message, with the same id) to everyone except the owner;
the client updates the projectile by id or creates it. Boss attacks (hazard) go through the same
channel as server projectiles: negative ids (separate from client ones) and
`owner = 255`, removal — `PROJECTILE_REMOVE`. The client sends the message when
firing with `id = 0`; the local projectile remains visual.

### Item Pickup (253, extension)

`i16 item_id` of the stable network id of the drop. The client sends a request after
full pickup; the server removes the drop from `GameState` and broadcasts `Item Drop`
with `stack = 0`, which means removal for clients. Drop ids are issued by the server,
so they do not depend on the array index.

### Chest Sync (254, extension)
`i16 x, i16 y, u8 kind, u8 count`, then `count` pairs `(u16 item, u16 stack)`;
`(0, 0)` — empty slot, limit 64 slots. `kind = 0` — content request,
`kind = 1` — full content.

- The client sends a request when opening a chest.
- `GameServer` responds with the chest's content from its world.
- After moving an item, the client sends the full content; the server
  writes it to the world and broadcasts it to others.
- `kind = 2` removes the chest: the server sends it when a removed tile edit
  eliminated the chest, and the client removes the local record. The contents are
  then dropped as network `Item Drop`s at the chest position.

### Boss Summon (245, extension)
`u16 item, f32 x, f32 y`; item cannot be zero, coordinates must be
finite. The client uses the summon item (Slime Crown, item 15): in
multiplayer it sends a request; offline it spawns the boss locally. The server itself
decides which boss the item summons (`NpcType::from_summon_item`),
clamps the position to the world, and respects the NPC limit.

### Remote Equip (238, extension)

`u8 slot, u16 head, u16 chest, u16 legs, u16 accessory1, u16 accessory2` — what
the player is wearing, for other clients (zero = empty). The server forwards this
after validating `Equip Sync`, stores it in the snapshot, and gives it to new connections.
The client labels the remote player with item names.

### Wire Toggle (239, extension)

`u16 x, u16 y` — the client asks to toggle the lever in the tile. The server verifies that
there is indeed a lever there and starts a signal along the wire component (traps
fire toward the nearest player). No response is required: the result is visible
via normal projectiles/world edits.

### Equip Sync (240, extension)

`u16 head, u16 chest, u16 legs, u16 accessory1, u16 accessory2` — ids of equipped
items, zero for an empty slot. The client sends the state after equipping;
the server validates each id against the shared armor and accessory tables
(`terraria_entities::armor`/`accessory`) and applies it to its player (an item
foreign to the slot is ignored). Defense reduces incoming damage in
`Player::take_damage`; accessories provide defense, speed, and regeneration.

### Event Status (241, extension)

`u8 kind, u8 wave, u16 required, u16 kills`; `kind = 0` (no event),
`kind = 2` (Blood Moon) and `kind = 3` (Solar Eclipse) require zero for the other
fields, `kind = 1` (Goblin Invasion), `kind = 4` (Pumpkin Moon), `kind = 5`
(Frost Moon), `kind = 6` (Pirate Invasion), and `kind = 7` (Martian Madness) —
wave 1..20 and `kills <= required`. The server sends status at start, wave change, and event
completion; status is also included in the snapshot for new connections. The client
shows the wave and progress in the HUD.

### Consumable Use (242, extension)

`u16 item` (not zero). The client asks to use a consumable item; the server itself
looks it up in the slot's authoritative inventory, deducts one copy, and applies the
shared effect from `terraria_entities::item::consumable_effect` (healing and buff),
so the client cannot dictate the effect. HP and buff changes go to
clients through the existing `Player HP` and `Buff Sync`.

### Time Sync (244, extension)

`f32 time` — seconds since the start of the cycle; the value must be finite and
non-negative. The server sends the message once per second of simulation
(shared `terraria_core::time`: day length 120 s, night is the second half).
The client applies the time to the sky color and HUD clock.
- The parser rejects an unknown kind, slot overflow, and a stack without an item.

### Tile Edit (249, extension)
`i16 x, i16 y, u8 flags, u16 block, u16 wall, u8 liquid, u8 liquid kind,
u8 wire bits`: the final state of a single tile after mining, placement, or
wire laying (`flags` bit 0 — active, wire bits: 1 red, 2 blue, 4 green,
8 yellow). The server validates non-negative coordinates, consistency of active
and block, and knowledge of the liquid type, applies the edit to its world, and
forwards it to other clients. On receiving the edit, the client writes the tile and
marks lighting for recalculation. Edits do not touch chest records.

### Inventory Sync (248, extension)

`u8 player slot, u32 sequence, u8 selected, u8 count`, then `count` pairs
`(u16 item, u16 stack)`; `(0, 0)` — empty slot, limit 100 slots, `selected`
must point inside the inventory.

- The client sends the full inventory on change (with throttling of 0.1 s);
  sequence increases with each send.
- `GameServer` replaces the inventory of the corresponding server player and
  stores the sequence.
- On connect/reconnect, the server once sends the stored inventory of the
  slot with its sequence, if it has already received the inventory of this slot; the client
  applies the copy only if its sequence is not older than the last sent one and
  there are no unsent local changes, then accepts the server's sequence.
  This allows restoring the inventory after a disconnect without overwriting the new client's
  starting inventory with an empty server copy.

### Sessions and reconnect

`SessionRegistry` stores up to 255 slots, player state (name, position, health),
and a session identity token from the OS CSPRNG (`getrandom`). If CSPRNG is unavailable,
no slot is issued (fail closed). After a disconnect, the slot is reserved for a grace period
and is not issued to new clients; reconnect is accepted only with a matching
token. After the grace period expires, the state and token are cleared, and the slot
is reused.

Protocol extension (not vanilla):

```
SessionRequest  (250): u8 hasToken, [u64 token]
SessionResponse (251): u8 slot, u64 token, u8 reconnected
```

`SessionServer` accepts connections, starts a handler thread per client,
performs the handshake and session message exchange. Then the handler reads
`Update Player` until EOF and updates the player state; on disconnect, the slot gets
grace status. Time is passed as a parameter, so the logic is deterministic.
A disconnect (RST/abort/broken pipe) is treated as a normal disconnect, not a server
error.

Each connection has a writer thread and a sender in the shared hub. Incoming
`NPC Update`/`Item Drop` messages are validated by the codec, stored in the server
`ServerEntities`, and broadcast to other connected clients (without echo
to the sender). After the session response, a new client receives a snapshot of all
known NPCs/items.

`SessionServer::tick(dt)` performs an authoritative step:
- NPC moves toward the nearest connected player at the speed from
  `SimulationConfig`;
- an item receives gravity, moves, and bounces off world boundaries;
- updated frames are broadcast to all clients.

TCP tests verify delivery from A to B, the snapshot for a late-connecting C,
and that after `tick` the client receives the state changed by the server rather than
the original client state.

## Tile entities

`tile_entity::TileEntity` encodes and decodes all types of the 1.4 format:

- TrainingDummy, ItemFrame, LogicSensor;
- DisplayDoll (items/dyes/misc, pose, extra slots by version);
- WeaponsRack, HatRack, FoodPlatter, Pylon;
- DeadCellsDisplayJar, KiteAnchor, CritterAnchor.

An unknown type and a truncated payload return a typed error.

## Security

- Frame length is limited by `u16`.
- No more payload is allocated than the declared frame.
- No panics on truncated/corrupted data: errors are typed.
- The handshake state machine rejects foreign message ids, a wrong version, and
  repeated steps.

## Tests

- Round-trip of one and two consecutive frames.
- Lengths 0/1/2 are rejected.
- Truncated payload.
- Oversized write.
- All truncations of a valid frame.
- In-memory handshake.
- Wrong version, wrong id, trailing bytes.
- Real TCP handshake on `127.0.0.1:0`.

## Not implemented

- Full parity simulation of Terraria NPCs/items (there is a basic server
  tick, but without the world, AI content, and damage under server rules).
- World-data sync is partially implemented: World Info and Tile Sections are sent and applied, but without frame-important bits, chest contents, and player prediction.
- Full compatibility with a live 1.4.6.2 server (session messages 250/251 are
  our extension).
- Steam P2P.
- Reconnection, rate limiting, protection against slow clients.
- Steam P2P and compatibility with the original server.
- Exact protocol version for 1.4.6.2.
