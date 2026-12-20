//! Server-owned world state and fixed-step simulation.

use std::collections::BTreeMap;

use terraria_entities::collision::TileRegistry;
use terraria_entities::npc::Npc;
use terraria_entities::player::{Input, Player};
use terraria_entities::projectile::Projectile;
use terraria_net::npc_sync::NpcSync;
use terraria_world::world::World;

/// Server-owned simulation state.
pub struct GameState {
    world: World,
    tile_registry: TileRegistry,
    players: BTreeMap<u8, Player>,
    npcs: Vec<Npc>,
    projectiles: Vec<Projectile>,
    time: f32,
}

impl GameState {
    /// Creates an empty simulation over `world`.
    #[must_use]
    pub fn new(world: World, tile_registry: TileRegistry) -> Self {
        Self {
            world,
            tile_registry,
            players: BTreeMap::new(),
            npcs: Vec::new(),
            projectiles: Vec::new(),
            time: 0.0,
        }
    }

    /// World.
    #[must_use]
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Accumulated simulation time.
    #[must_use]
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Adds or replaces a player slot.
    pub fn add_player(&mut self, slot: u8, player: Player) -> Option<Player> {
        self.players.insert(slot, player)
    }

    /// Removes a player slot.
    pub fn remove_player(&mut self, slot: u8) -> Option<Player> {
        self.players.remove(&slot)
    }

    /// Player by slot.
    #[must_use]
    pub fn player(&self, slot: u8) -> Option<&Player> {
        self.players.get(&slot)
    }

    /// Mutable player by slot.
    pub fn player_mut(&mut self, slot: u8) -> Option<&mut Player> {
        self.players.get_mut(&slot)
    }

    /// Connected player count.
    #[must_use]
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Adds an NPC and returns its index.
    pub fn add_npc(&mut self, npc: Npc) -> usize {
        self.npcs.push(npc);
        self.npcs.len() - 1
    }

    /// NPCs.
    #[must_use]
    pub fn npcs(&self) -> &[Npc] {
        &self.npcs
    }

    /// Adds a projectile.
    pub fn add_projectile(&mut self, projectile: Projectile) {
        self.projectiles.push(projectile);
    }

    /// Projectiles.
    #[must_use]
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    /// Advances all server-owned entities by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.25);
        if dt == 0.0 {
            return;
        }
        self.time += dt;
        for player in self.players.values_mut() {
            player.update(dt, Input::default(), &self.world, &self.tile_registry);
        }
        let targets: Vec<(f32, f32)> = self.players.values().map(Player::center).collect();

        for npc in &mut self.npcs {
            let target = nearest(npc, &targets);
            npc.update_toward(dt, &self.world, &self.tile_registry, target);
            for player in self.players.values_mut() {
                npc.damage_player(player);
            }
        }
        for projectile in &mut self.projectiles {
            projectile.update(dt, &self.world, &self.tile_registry);
            for npc in &mut self.npcs {
                projectile.hit_npc(npc);
            }
        }
        self.npcs.retain(Npc::active);
        self.projectiles.retain(Projectile::active);
    }

    /// Network snapshots of all active NPCs.
    #[must_use]
    pub fn npc_snapshots(&self) -> Vec<NpcSync> {
        self.npcs
            .iter()
            .map(|npc| {
                let mut sync = NpcSync::new(npc.id() as i16, npc.id() as i16, npc.x(), npc.y())
                    .with_life(npc.life());
                sync.vx = npc.vx();
                sync.vy = npc.vy();
                sync
            })
            .collect()
    }
}

fn nearest(npc: &Npc, targets: &[(f32, f32)]) -> Option<(f32, f32)> {
    let x = npc.x() + npc.width() / 2.0;
    let y = npc.y() + npc.height() / 2.0;
    targets.iter().copied().min_by(|a, b| {
        let da = (a.0 - x).powi(2) + (a.1 - y).powi(2);
        let db = (b.0 - x).powi(2) + (b.1 - y).powi(2);
        da.total_cmp(&db)
    })
}
