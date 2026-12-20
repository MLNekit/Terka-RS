//! Networked server loop that owns a [`GameState`].

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use terraria_entities::npc::Npc;
use terraria_net::server::{ServerConfig, ServerError, SessionServer};
use terraria_net::session::{SessionRegistry, SessionResponse};

use crate::game::GameState;

/// Authoritative game plus its network session loop.
pub struct GameServer {
    net: SessionServer,
    game: GameState,
}

impl GameServer {
    /// Binds a listening socket around `game`.
    pub fn bind(
        address: &str,
        config: ServerConfig,
        sessions: SessionRegistry,
        release: i32,
        game: GameState,
    ) -> Result<Self, ServerError> {
        Ok(Self {
            net: SessionServer::bind(address, config, sessions, release)?,
            game,
        })
    }

    /// Listening address.
    pub fn local_addr(&self) -> std::io::Result<SocketAddr> {
        self.net.local_addr()
    }

    /// Shared session registry.
    #[must_use]
    pub fn sessions(&self) -> &Arc<Mutex<SessionRegistry>> {
        self.net.sessions()
    }

    /// Simulation state.
    #[must_use]
    pub fn game(&self) -> &GameState {
        &self.game
    }

    /// Mutable simulation state.
    pub fn game_mut(&mut self) -> &mut GameState {
        &mut self.game
    }

    /// Accepts one client and starts its handler.
    pub fn spawn_one(
        &mut self,
        now: f64,
    ) -> Result<Option<JoinHandle<Result<SessionResponse, ServerError>>>, ServerError> {
        self.net.spawn_one(now)
    }

    /// Adds a server-owned NPC and publishes it immediately.
    ///
    /// Returns the NPC's index in the simulation.
    pub fn spawn_npc(&mut self, npc: Npc) -> Result<usize, ServerError> {
        let index = self.game.add_npc(npc);
        self.publish_entities()?;
        Ok(index)
    }

    /// Advances the game and broadcasts NPC snapshots.
    ///
    /// Returns the number of NPC frames published.
    pub fn tick(&mut self, dt: f32) -> Result<usize, ServerError> {
        self.game.tick(dt);
        self.publish_entities()
    }

    fn publish_entities(&mut self) -> Result<usize, ServerError> {
        let npcs = self.game.npc_snapshots();
        let items = self.game.item_snapshots();
        let count = npcs.len() + items.len();
        for npc in npcs {
            self.net.broadcast_npc(&npc)?;
        }
        for item in items {
            self.net.broadcast_item(&item)?;
        }
        Ok(count)
    }
}
