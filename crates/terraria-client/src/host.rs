//! Embedded authoritative server used by `--host`.
//!
//! The server runs on a loopback port in a background thread: it accepts the
//! local client, then ticks the simulation until the handle is dropped. Only
//! one client is expected in host mode.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use terraria_entities::collision::TileRegistry;
use terraria_entities::item::ItemRegistry;
use terraria_net::server::{ServerConfig, ServerError};
use terraria_net::session::SessionRegistry;
use terraria_net::world_info::WorldInfo;
use terraria_server::world_sync::WorldSyncError;
use terraria_server::{GameServer, GameState};
use terraria_world::world::World;

use crate::multiplayer::RELEASE;

/// Seconds between server ticks in host mode.
const TICK: Duration = Duration::from_millis(15);

/// Errors while starting the embedded server.
#[derive(Debug, thiserror::Error)]
pub enum HostError {
    /// The server failed to bind.
    #[error(transparent)]
    Server(#[from] ServerError),
    /// The world snapshot failed to encode.
    #[error(transparent)]
    WorldSync(#[from] WorldSyncError),
    /// The socket address could not be read.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// A loopback server ticking in the background.
pub struct EmbeddedServer {
    address: String,
    running: Arc<AtomicBool>,
}

impl EmbeddedServer {
    /// Starts the server for `world` and returns once it is listening.
    ///
    /// `frame_important` is the loader's bitset, so block frames survive the
    /// world snapshot.
    pub fn start(
        world: &World,
        tile_registry: &TileRegistry,
        frame_important: &[u8],
        info: &WorldInfo,
        hard_mode: bool,
    ) -> Result<Self, HostError> {
        let mut game = GameState::new(world.clone(), tile_registry.clone());
        // A world saved in Hardmode keeps it when hosted.
        game.set_hardmode(hard_mode);
        // The server validates and picks up drops with the same item table
        // the client displays.
        game.set_item_registry(ItemRegistry::prototype());
        game.set_spawning(true);
        game.set_frame_important(frame_important.to_vec());
        game.set_spawn_point(
            u16::try_from(info.spawn_x).map_or(0.0, f32::from) * 16.0,
            u16::try_from(info.spawn_y).map_or(0.0, f32::from) * 16.0,
        );
        let mut server = GameServer::bind(
            "127.0.0.1:0",
            ServerConfig::default(),
            SessionRegistry::new(4, 5.0),
            RELEASE,
            game,
        )?;
        server.publish_world(info)?;
        let address = server.local_addr()?.to_string();
        let running = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&running);
        thread::spawn(move || {
            // The local client connects right after start; accept it, then
            // tick. Further connections are not accepted in host mode.
            let _ = server.spawn_one(0.0);
            let mut last = Instant::now();
            while flag.load(Ordering::Relaxed) {
                let now = Instant::now();
                let dt = (now - last).as_secs_f32().min(0.25);
                last = now;
                if server.tick(dt).is_err() {
                    break;
                }
                thread::sleep(TICK);
            }
        });
        Ok(Self { address, running })
    }

    /// Address the local client connects to.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }
}

impl Drop for EmbeddedServer {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::RecvTimeoutError;

    use terraria_core::Tile;
    use terraria_net::client::{NetClient, ServerMessage};
    use terraria_net::player_sync::PlayerSync;

    use super::*;

    #[test]
    fn the_embedded_server_ticks_and_syncs() {
        let mut world = World::new(40, 20).unwrap();
        world.set_tile(
            5,
            10,
            Tile {
                active: true,
                block: 21,
                frame_x: 36,
                frame_y: 18,
                ..Tile::default()
            },
        );
        let registry = TileRegistry::new(true);
        let info = WorldInfo::new(0, 0, 0, 40, 20, (20, 5), 8, 12, 0, "Hosted", 0);
        let host =
            EmbeddedServer::start(&world, &registry, &[0, 0, 0b0010_0000], &info, false).unwrap();
        let client = NetClient::connect(host.address(), RELEASE).unwrap();
        let (mut sender, receiver) = client.into_split().unwrap();

        // The world snapshot arrives with the framed chest tile.
        let mut synced = World::new(40, 20).unwrap();
        let mut world_info = false;
        let mut sections = 0;
        let deadline = Instant::now() + Duration::from_secs(5);
        while !world_info || sections == 0 {
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(ServerMessage::WorldInfo(got)) => {
                    assert_eq!(got.world_name, "Hosted");
                    world_info = true;
                }
                Ok(ServerMessage::TileSection(section)) => {
                    let width = section.width as usize;
                    for (index, tile) in section.tiles.iter().enumerate() {
                        synced.set_tile(
                            section.start_x as usize + index % width,
                            section.start_y as usize + index / width,
                            tile.as_tile(),
                        );
                    }
                    sections += 1;
                }
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => panic!("reader disconnected"),
            }
            assert!(Instant::now() < deadline, "no world snapshot");
        }
        let tile = synced.tile(5, 10).unwrap();
        assert_eq!((tile.frame_x, tile.frame_y), (36, 18));

        // A player sync makes the ticking thread publish an authoritative state.
        sender
            .send_player(&PlayerSync::new(0, 100.0, 100.0))
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(ServerMessage::Player(sync)) => {
                    assert_eq!(sync.slot, 0);
                    break;
                }
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => panic!("reader disconnected"),
            }
            assert!(Instant::now() < deadline, "no player sync");
        }

        sender.shutdown().unwrap();
    }
}
