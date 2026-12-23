//! winit application loop.

// Window and world coordinates are f32; integer sources are bounded.
#![allow(clippy::cast_precision_loss)]

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use terraria_assets::xnb::Xnb;
use terraria_assets::{Asset, AssetCache, AssetCatalog, TerrariaInstall};
use terraria_audio::xgs::XgsSettings;
use terraria_audio::xsb::CueMap;
use terraria_audio::xwb::WaveBank;
use terraria_audio::{AudioEngine, Sound};
use terraria_core::{LiquidKind, Rect, SplitMix64, Tile};
use terraria_core::time::DAY_LENGTH;
use terraria_entities::buffs::BuffKind;
use terraria_entities::collision::TileRegistry;
use terraria_entities::crafting::{CraftingRegistry, Recipe};
use terraria_entities::drop::ItemDrop;
use terraria_entities::fishing::{
    BobberState, QuestFish, QuestState, bait_power, daily_quest, pole_power, quest_fish_item,
    water_body_tiles,
};
use terraria_entities::inventory::Inventory;
use terraria_entities::item::{ItemRegistry, ItemStack, consumable_effect};
use terraria_entities::npc::town;
use terraria_entities::npc::{Npc, NpcType};
use terraria_entities::player::{Input, PLAYER_HEIGHT, PLAYER_WIDTH, Player};
use terraria_entities::projectile::{Projectile, ProjectileType};
use terraria_entities::weapon::WeaponUse;
use terraria_net::boss_summon::BossSummon;
use terraria_net::client::ServerMessage;
use terraria_net::inventory_sync::InventorySync;
use terraria_net::item_sync::ItemPickup;
use terraria_net::player_sync::{PlayerSync, sequence};
use terraria_net::projectile_sync::ProjectileSpawn;
use terraria_net::fishing_sync::{FISHING_BITE, FISHING_CAUGHT, FISHING_LOST, FishingSync};
use terraria_net::shop_sync::{SHOP_BUY, SHOP_CLOSE, SHOP_CONTENTS, SHOP_OPEN, ShopSync};
use terraria_net::tile_edit::TileEdit;
use terraria_net::world_info::WorldInfo;
use terraria_world::edits;
use terraria_world::falling;
use terraria_world::liquids::{self, TileRegion};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::boss_bar;
use crate::camera::{Camera, TILE_SIZE};
use crate::chest;
use crate::fishing::{FishingSession, quest_reward_items};
use crate::shop;
use crate::crafting;
use crate::equipment;
use crate::host::EmbeddedServer;
use crate::map;
use crate::minimap;
use crate::interaction::{self, MiningProgress};
use crate::loader::{LoadedWorld, light_emission, light_opaque};
use crate::multiplayer::{
    self, Interpolated, Multiplayer, apply_buff_sync, apply_item_sync, apply_npc_sync,
    apply_player_hp, apply_projectile_remove, apply_projectile_sync, apply_tile_edit,
    apply_tile_section,
};
use crate::npc_sprites;
use crate::player_sprites;
use crate::projectile_sprites;
use crate::render::{
    EntitySprite, ItemIcon, Overlay, Renderer, SpriteKey, TextOverlay, TreeStyles,
};
use crate::sky;

const FIXED_DT: f32 = 1.0 / 60.0;
/// Seconds between pickaxe hits.
const MINE_INTERVAL: f32 = 0.25;
/// Seconds between block placements.
const PLACE_INTERVAL: f32 = 0.15;
/// Seconds between death and respawn.
const RESPAWN_DELAY: f32 = 3.0;
/// Minimum seconds between inventory syncs.
const INVENTORY_SYNC_INTERVAL: f32 = 0.1;

/// Startup options for the client.
// Independent capture and mode switches; grouping them would hide intent.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Default)]
pub struct ClientOptions {
    /// Exit after this many rendered frames.
    pub max_frames: Option<u64>,
    /// Offscreen screenshot path.
    pub screenshot: Option<PathBuf>,
    /// Initial camera zoom.
    pub zoom: Option<f32>,
    /// Music volume input (0..1).
    pub music_volume: f32,
    /// Server to connect to.
    pub connect: Option<String>,
    /// Host an embedded server and connect to it.
    pub host: bool,
    /// Write the edited world (tiles and chests) to this path on exit.
    pub save_edits: Option<PathBuf>,
    /// Fixed simulation ticks to run before a screenshot.
    pub ticks: Option<u64>,
    /// Hide the HUD, overlays, icons and text (for parity captures).
    pub no_hud: bool,
    /// Hide entities (player, NPCs, items, projectiles) for parity captures.
    pub no_entities: bool,
    /// Rain intensity override in `0..=1`.
    pub rain: Option<f32>,
    /// Item-use animation phase override in `0..=1` (1 = just used).
    pub item_animation: Option<f32>,
    /// Spawn one projectile of this kind near the player for captures.
    pub spawn_projectile: Option<u16>,
    /// Inventory slot to select at start.
    pub selected_slot: Option<usize>,
    /// Spawn one NPC of this kind id near the player for captures.
    pub spawn_npc: Option<u16>,
    /// Load explored map cells from this `.map` file.
    pub map_in: Option<PathBuf>,
    /// Write the live map to this `.map` file.
    pub map_out: Option<PathBuf>,
    /// Open the fullscreen map at start.
    pub map_open: bool,
}

/// Runs the client until the window closes or `max_frames` frames were drawn.
pub fn run(
    loaded: LoadedWorld,
    install: TerrariaInstall,
    options: ClientOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::try_new(loaded, install, options)?;
    event_loop.run_app(&mut app)?;
    app.save_on_exit();
    Ok(())
}

/// Drops lying near the spawn point.
fn starting_drops(spawn_x: f32, spawn_y: f32) -> Vec<ItemDrop> {
    vec![
        ItemDrop::new(
            ItemStack { item: 2, stack: 10 },
            spawn_x + 3.0 * TILE_SIZE,
            spawn_y - 4.0 * TILE_SIZE,
        ),
        ItemDrop::new(
            ItemStack { item: 1, stack: 1 },
            spawn_x - 3.0 * TILE_SIZE,
            spawn_y - 4.0 * TILE_SIZE,
        ),
    ]
}

// One static recipe table; splitting it would only scatter the data.
#[allow(clippy::too_many_lines)]
fn default_recipes() -> CraftingRegistry {
    let stack = |item, count| ItemStack { item, stack: count };
    CraftingRegistry::new(vec![
        // 3 torches from wood and gel, by hand.
        Recipe {
            output: stack(2, 3),
            ingredients: vec![stack(7, 1), stack(3, 1)],
            station: None,
        },
        // A work bench from wood.
        Recipe {
            output: stack(14, 1),
            ingredients: vec![stack(7, 10)],
            station: None,
        },
        // A bow needs a work bench (tile 18) nearby.
        Recipe {
            output: stack(1, 1),
            ingredients: vec![stack(7, 10)],
            station: Some(18),
        },
        // A Slime Crown summons King Slime.
        Recipe {
            output: stack(15, 1),
            ingredients: vec![stack(3, 10), stack(12, 1)],
            station: None,
        },
        // Lesser Healing Potion from gel and gold.
        Recipe {
            output: stack(16, 1),
            ingredients: vec![stack(3, 2), stack(12, 1)],
            station: None,
        },
        // Healing Potion from gel and demonite.
        Recipe {
            output: stack(17, 1),
            ingredients: vec![stack(3, 2), stack(4, 2)],
            station: None,
        },
        // The Goblin Battle Standard starts an invasion.
        Recipe {
            output: stack(18, 1),
            ingredients: vec![stack(7, 10), stack(12, 5)],
            station: None,
        },
        // Boss summon items.
        Recipe {
            output: stack(19, 1),
            ingredients: vec![stack(3, 6), stack(12, 3)],
            station: None,
        },
        Recipe {
            output: stack(20, 1),
            ingredients: vec![stack(3, 5), stack(12, 2), stack(7, 5)],
            station: None,
        },
        Recipe {
            output: stack(21, 1),
            ingredients: vec![stack(10, 8), stack(12, 8), stack(3, 8)],
            station: None,
        },
        Recipe {
            output: stack(22, 1),
            ingredients: vec![stack(10, 10), stack(12, 10)],
            station: None,
        },
        // The Pumpkin Moon Medallion starts the Pumpkin Moon.
        Recipe {
            output: stack(23, 1),
            ingredients: vec![stack(7, 10), stack(12, 5), stack(3, 5)],
            station: None,
        },
        // The Naughty Present starts the Frost Moon.
        Recipe {
            output: stack(24, 1),
            ingredients: vec![stack(7, 10), stack(12, 5), stack(10, 5)],
            station: None,
        },
        // The Pirate Map starts a Pirate Invasion.
        Recipe {
            output: stack(25, 1),
            ingredients: vec![stack(7, 10), stack(12, 5), stack(3, 5)],
            station: None,
        },
        // Iron armor is forged at a work bench.
        Recipe {
            output: stack(26, 1),
            ingredients: vec![stack(10, 15)],
            station: Some(18),
        },
        Recipe {
            output: stack(27, 1),
            ingredients: vec![stack(10, 25)],
            station: Some(18),
        },
        Recipe {
            output: stack(28, 1),
            ingredients: vec![stack(10, 20)],
            station: Some(18),
        },
        // Copper and gold sets, forged the same way (ore 9/12).
        Recipe {
            output: stack(29, 1),
            ingredients: vec![stack(9, 15)],
            station: Some(18),
        },
        Recipe {
            output: stack(30, 1),
            ingredients: vec![stack(9, 25)],
            station: Some(18),
        },
        Recipe {
            output: stack(31, 1),
            ingredients: vec![stack(9, 20)],
            station: Some(18),
        },
        Recipe {
            output: stack(32, 1),
            ingredients: vec![stack(12, 15)],
            station: Some(18),
        },
        Recipe {
            output: stack(33, 1),
            ingredients: vec![stack(12, 25)],
            station: Some(18),
        },
        Recipe {
            output: stack(34, 1),
            ingredients: vec![stack(12, 20)],
            station: Some(18),
        },
        // Accessories.
        Recipe {
            output: stack(35, 1),
            ingredients: vec![stack(10, 5), stack(3, 3)],
            station: None,
        },
        Recipe {
            output: stack(36, 1),
            ingredients: vec![stack(12, 5), stack(3, 5)],
            station: Some(18),
        },
        Recipe {
            output: stack(37, 1),
            ingredients: vec![stack(7, 10), stack(12, 5)],
            station: Some(18),
        },
        // The wrench lays red wire.
        Recipe {
            output: stack(38, 1),
            ingredients: vec![stack(10, 5), stack(7, 3)],
            station: None,
        },
        // Mechanisms.
        Recipe {
            output: stack(39, 1),
            ingredients: vec![stack(10, 3), stack(7, 3)],
            station: None,
        },
        Recipe {
            output: stack(40, 1),
            ingredients: vec![stack(12, 5), stack(10, 5)],
            station: Some(18),
        },
        // Colored wrenches.
        Recipe {
            output: stack(41, 1),
            ingredients: vec![stack(10, 5), stack(7, 3)],
            station: None,
        },
        Recipe {
            output: stack(42, 1),
            ingredients: vec![stack(10, 5), stack(7, 3)],
            station: None,
        },
        Recipe {
            output: stack(43, 1),
            ingredients: vec![stack(10, 5), stack(7, 3)],
            station: None,
        },
        // The Martian Beacon starts Martian Madness.
        Recipe {
            output: stack(44, 1),
            ingredients: vec![stack(10, 8), stack(12, 8), stack(3, 5)],
            station: Some(18),
        },
    ])
}

// Independent input/UI flags, not states of one machine.
#[allow(clippy::struct_excessive_bools)]
struct App {
    world: terraria_world::world::World,
    install: TerrariaInstall,
    camera: Camera,
    player: Player,
    spawn_point: (f32, f32),
    respawn_timer: f32,
    tile_registry: TileRegistry,
    lighting: terraria_world::lighting::Lighting,
    map: map::MapState,
    /// Loaded block colors for the map.
    palette: map::Palette,
    /// Loaded wall colors for the map.
    wall_palette: map::Palette,
    /// Asset cache for palette textures.
    palette_cache: AssetCache,
    /// Whether the fullscreen map is open.
    map_open: bool,
    /// Fullscreen map scale in pixels per tile.
    map_zoom: f32,
    /// Fullscreen map pan from the player, in tiles.
    map_pan: (f32, f32),
    /// World name used in the `.map` save.
    world_name: String,
    /// Where to write the live map, if requested.
    map_out: Option<PathBuf>,
    npcs: Vec<Npc>,
    projectiles: Vec<Projectile>,
    drops: Vec<ItemDrop>,
    keys: HashSet<KeyCode>,
    mouse_left: bool,
    mouse_right: bool,
    cursor: (f32, f32),
    inventory: Inventory,
    item_registry: ItemRegistry,
    weapon_use: WeaponUse,
    /// Remaining item-use animation in seconds.
    item_animation: f32,
    /// Duration of the current item-use animation.
    item_animation_max: f32,
    /// Aim direction of the item use.
    item_aim: (f32, f32),
    /// Whether the current animation shoots instead of swinging.
    item_animation_shoot: bool,
    /// Whether the current animation is a potion drink.
    item_animation_drink: bool,
    mining: MiningProgress,
    mine_timer: f32,
    place_timer: f32,
    open_chest: Option<(usize, usize)>,
    open_shop: Option<u16>,
    remote_shop: Option<(u16, Vec<terraria_net::shop_sync::ShopRow>)>,
    open_quest: Option<u16>,
    quests_completed: u32,
    quest_state: Option<QuestState>,
    /// Server-owned bobber position and state while connected.
    remote_fishing: Option<(f32, f32)>,
    fishing: Option<FishingSession>,
    recipes: CraftingRegistry,
    open_crafting: bool,
    open_equipment: bool,
    multiplayer: Option<Multiplayer>,
    embedded: Option<EmbeddedServer>,
    remote_players: HashMap<u8, Interpolated>,
    remote_facing: HashMap<u8, f32>,
    remote_buffs: HashMap<u8, Vec<terraria_net::buff_sync::BuffEntry>>,
    remote_equips: HashMap<u8, terraria_net::remote_equip::RemoteEquip>,
    remote_health: HashMap<u8, (i32, i32)>,
    inventory_sync_timer: f32,
    last_sent_inventory: Option<Vec<Option<ItemStack>>>,
    world_time: f32,
    rain_intensity: f32,
    wind: f32,
    tree_styles: TreeStyles,
    event: Option<terraria_net::event_status::EventStatus>,
    world_sync_dirty: bool,
    last_update: Instant,
    accumulator: f32,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    audio: Option<AudioEngine>,
    sounds: HashMap<&'static str, Arc<Sound>>,
    max_frames: Option<u64>,
    frames: u64,
    screenshot: Option<PathBuf>,
    music_volume: f32,
    source: Option<PathBuf>,
    save_edits: Option<PathBuf>,
    ticks: Option<u64>,
    no_hud: bool,
    no_entities: bool,
}

impl App {
    // One cohesive constructor; splitting it would scatter the field wiring.
    #[allow(clippy::too_many_lines)]
    fn try_new(
        mut loaded: LoadedWorld,
        install: TerrariaInstall,
        options: ClientOptions,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let ClientOptions {
            max_frames,
            screenshot,
            zoom,
            music_volume,
            connect,
            host,
            save_edits,
            ticks,
            no_hud,
            no_entities,
            rain,
            item_animation,
            spawn_projectile,
            selected_slot,
            spawn_npc,
            map_in,
            map_out,
            map_open,
        } = options;
        let item_animation = item_animation.map(|phase| phase.clamp(0.0, 1.0));
        let mut camera = Camera::new(1280, 720);
        camera.center_tile(loaded.spawn_x, loaded.spawn_y);
        if let Some(zoom) = zoom {
            camera.set_zoom(zoom);
        }
        let spawn_x = loaded.spawn_x as f32 * TILE_SIZE;
        let spawn_y = loaded.spawn_y as f32 * TILE_SIZE;
        let spawn_point = (spawn_x - PLAYER_WIDTH / 2.0, spawn_y - PLAYER_HEIGHT);
        let player = Player::new(spawn_point.0, spawn_point.1);
        let projectiles: Vec<Projectile> = spawn_projectile
            .and_then(ProjectileType::from_id)
            .map(|kind| {
                vec![
                    Projectile::new(spawn_point.0 + 40.0, spawn_point.1, 200.0, 0.0, 10)
                        .with_kind(kind),
                ]
            })
            .unwrap_or_default();
        let mut npcs = vec![
            Npc::slime(2, spawn_x + 8.0 * TILE_SIZE, spawn_y - 40.0),
            Npc::demon_eye(3, spawn_x + 12.0 * TILE_SIZE, spawn_y - 8.0 * TILE_SIZE),
            Npc::eye_of_cthulhu(4, spawn_x + 20.0 * TILE_SIZE, spawn_y - 10.0 * TILE_SIZE),
        ];
        if let Some(kind) = spawn_npc.and_then(NpcType::from_id) {
            // Stand the NPC on the spawn surface, so rooted plants anchor to it.
            let probe = kind.spawn(0.0, 0.0);
            npcs.push(kind.spawn(
                spawn_x + 5.0 * TILE_SIZE,
                spawn_y - probe.height(),
            ));
        }
        let (connect, embedded) = Self::start_host(&loaded, connect, host)?;
        let multiplayer = match connect {
            Some(address) => {
                let connection = Multiplayer::connect(&address, multiplayer::RELEASE)?;
                println!("connected to {address} as slot {}", connection.slot());
                npcs.clear();
                Some(connection)
            }
            None => None,
        };
        let item_registry = ItemRegistry::prototype();
        let mut inventory = Inventory::try_new(10)?;
        inventory.add(1, 1, &item_registry);
        inventory.add(2, 50, &item_registry);
        inventory.add(13, 1, &item_registry);
        inventory.add(5, 50, &item_registry);
        inventory.add(45, 50, &item_registry);
        inventory.add(46, 1, &item_registry);
        // Fishing gear so the rod is playable from the start.
        inventory.add(130, 1, &item_registry);
        inventory.add(131, 20, &item_registry);
        if let Some(slot) = selected_slot {
            inventory.select(slot);
        }
        chest::seed_chest_loot(&mut loaded.world, &item_registry);
        let drops = starting_drops(spawn_x, spawn_y);
        let tree_styles = TreeStyles::new(
            loaded.tree_x,
            &loaded.tree_top_variations,
            loaded.world_surface,
            i32::try_from(loaded.world.width()).unwrap_or(i32::MAX),
        );
        let mut map = map::MapState::new(loaded.world.width(), loaded.world.height());
        let palette_cache = AssetCache::new(AssetCatalog::scan(&install)?);
        if let Some(path) = &map_in
            && let Ok(bytes) = std::fs::read(path)
            && let Ok(file) = terraria_saves::map::MapFile::parse(&bytes)
        {
            map.merge_map_file(&file);
        }
        Ok(Self {
            world: loaded.world,
            map_open,
            map_zoom: 8.0,
            map_pan: (0.0, 0.0),
            world_name: loaded.name,
            map_out,
            install,
            camera,
            player,
            spawn_point,
            respawn_timer: 0.0,
            tile_registry: loaded.tile_registry,
            lighting: loaded.lighting,
            map,
            palette: map::Palette::default(),
            wall_palette: map::Palette::default(),
            palette_cache,
            npcs,
            projectiles,
            drops,
            keys: HashSet::new(),
            mouse_left: false,
            mouse_right: false,
            cursor: (640.0, 360.0),
            inventory,
            item_registry,
            weapon_use: WeaponUse::new(),
            item_animation: item_animation.unwrap_or(0.0),
            item_animation_max: 1.0,
            item_aim: (1.0, 0.0),
            item_animation_shoot: true,
            item_animation_drink: false,
            mining: MiningProgress::default(),
            mine_timer: 0.0,
            place_timer: 0.0,
            open_chest: None,
            open_shop: None,
            remote_shop: None,
            open_quest: None,
            quests_completed: 0,
            quest_state: None,
            remote_fishing: None,
            fishing: None,
            recipes: default_recipes(),
            open_crafting: false,
            open_equipment: false,
            multiplayer,
            embedded,
            remote_players: HashMap::new(),
            remote_facing: HashMap::new(),
            remote_buffs: HashMap::new(),
            remote_equips: HashMap::new(),
            remote_health: HashMap::new(),
            inventory_sync_timer: 0.0,
            last_sent_inventory: None,
            world_time: loaded.time,
            rain_intensity: rain.unwrap_or(loaded.rain).clamp(0.0, 1.0),
            wind: loaded.wind,
            tree_styles,
            event: None,
            world_sync_dirty: false,
            last_update: Instant::now(),
            accumulator: 0.0,
            window: None,
            renderer: None,
            audio: None,
            sounds: HashMap::new(),
            max_frames,
            frames: 0,
            screenshot,
            music_volume: music_volume.clamp(0.0, 1.0),
            source: loaded.source,
            save_edits,
            ticks,
            no_hud,
            no_entities,
        })
    }

    /// Writes the edited world to the requested path, if configured.
    ///
    /// The original save is never modified, and nothing is written while a
    /// server owns the world.
    pub fn save_on_exit(&self) {
        let (Some(source), Some(target)) = (&self.source, &self.save_edits) else {
            return;
        };
        if self.multiplayer.is_some() {
            eprintln!("not saving: the server owns the world in multiplayer");
            return;
        }
        match crate::loader::save_edited_world(source, &self.world, target) {
            Ok(()) => println!("saved edited world to {}", target.display()),
            Err(err) => eprintln!("failed to save edited world: {err}"),
        }
    }

    /// Starts the embedded server when requested and resolves the address.
    fn start_host(
        loaded: &LoadedWorld,
        connect: Option<String>,
        host: bool,
    ) -> Result<(Option<String>, Option<EmbeddedServer>), Box<dyn std::error::Error>> {
        if !host {
            return Ok((connect, None));
        }
        let info = WorldInfo::new(
            0,
            0,
            0,
            i16::try_from(loaded.world.width()).unwrap_or(i16::MAX),
            i16::try_from(loaded.world.height()).unwrap_or(i16::MAX),
            (
                i16::try_from(loaded.spawn_x).unwrap_or(0),
                i16::try_from(loaded.spawn_y).unwrap_or(0),
            ),
            0,
            0,
            0,
            loaded.name.clone(),
            0,
        );
        let embedded = EmbeddedServer::start(
            &loaded.world,
            &loaded.tile_registry,
            &loaded.frame_important,
            &info,
            loaded.hard_mode,
        )?;
        let address = embedded.address().to_string();
        Ok((Some(address), Some(embedded)))
    }

    fn init_audio(&mut self) {
        if self.audio.is_some() {
            return;
        }
        match AudioEngine::new() {
            Ok(engine) => {
                for (key, file) in [("shoot", "Coin_0.xnb"), ("pickup", "Coin_1.xnb")] {
                    if let Some(sound) = load_sound(&self.install, file) {
                        self.sounds.insert(key, Arc::new(sound));
                    }
                }
                if let Some((sound, loop_start, loop_end, label, category_volume, rpc_gain)) =
                    load_music(&self.install, self.music_volume)
                {
                    engine.play_looping(
                        sound,
                        0.15 * category_volume * rpc_gain,
                        loop_start,
                        loop_end,
                    );
                    println!(
                        "music: {label} (category volume {category_volume:.3}, RPC gain {rpc_gain:.3})"
                    );
                }
                println!("audio: {} sounds loaded", self.sounds.len());
                self.audio = Some(engine);
            }
            Err(err) => eprintln!("audio unavailable: {err}"),
        }
    }

    fn play(&self, key: &str) {
        if let (Some(audio), Some(sound)) = (&self.audio, self.sounds.get(key)) {
            audio.play(Arc::clone(sound), 0.5);
        }
    }

    fn input(&self) -> Input {
        // The fullscreen map takes the movement keys for panning.
        if self.map_open {
            return Input::default();
        }
        Input {
            left: self.keys.contains(&KeyCode::KeyA) || self.keys.contains(&KeyCode::ArrowLeft),
            right: self.keys.contains(&KeyCode::KeyD) || self.keys.contains(&KeyCode::ArrowRight),
            jump: self.keys.contains(&KeyCode::Space)
                || self.keys.contains(&KeyCode::KeyW)
                || self.keys.contains(&KeyCode::ArrowUp),
            down: self.keys.contains(&KeyCode::KeyS) || self.keys.contains(&KeyCode::ArrowDown),
        }
    }

    fn update_game(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_update).as_secs_f32().min(0.25);
        self.last_update = now;
        self.accumulator += dt;
        let input = self.input();
        while self.accumulator >= FIXED_DT {
            self.step(input);
            self.accumulator -= FIXED_DT;
        }
        self.poll_multiplayer();
        for remote in self.remote_players.values_mut() {
            remote.update(dt.min(0.25), 12.0);
        }
        let (center_x, center_y) = self.player.center();
        self.camera.center_world(center_x, center_y);
    }

    /// One fixed simulation step.
    #[allow(clippy::too_many_lines)]
    fn step(&mut self, input: Input) {
        let simulated = if self.player.is_dead() {
            self.respawn_timer += FIXED_DT;
            if self.respawn_timer >= RESPAWN_DELAY {
                self.player.respawn(self.spawn_point.0, self.spawn_point.1);
                self.respawn_timer = 0.0;
            }
            false
        } else {
            self.player
                .update(FIXED_DT, input, &self.world, &self.tile_registry);
            self.apply_lava_burn();
            true
        };
        if simulated {
            self.send_player_state(input);
        }
        self.inventory_sync_timer = (self.inventory_sync_timer - FIXED_DT).max(0.0);
        if self.inventory_sync_timer <= 0.0 {
            self.sync_inventory();
        }
        let connected = self.multiplayer.is_some();
        let player_alive = !self.player.is_dead();
        let player_center = self.player.center();
        for npc in &mut self.npcs {
            if connected {
                continue;
            }
            npc.update_toward(
                FIXED_DT,
                &self.world,
                &self.tile_registry,
                Some(player_center),
            );
            if player_alive {
                npc.damage_player(&mut self.player);
            }
            // Medusa's gaze petrifies the player when it looks at her.
            if let Some(seconds) = npc.take_gaze() {
                let dx = npc.x() + npc.width() / 2.0 - self.player.center().0;
                if dx.abs() <= 0.5 || dx * self.player.facing() > 0.0 {
                    self.player.buffs_mut().apply(BuffKind::Stoned, seconds);
                }
            }
        }
        for projectile in &mut self.projectiles {
            if !multiplayer::is_server_owned(projectile) {
                projectile.update(FIXED_DT, &self.world, &self.tile_registry);
            }
            if !connected {
                for npc in &mut self.npcs {
                    projectile.hit_npc(npc);
                }
            }
        }
        if let Some(session) = &mut self.fishing {
            session.update();
            if matches!(session.state(), BobberState::Lost | BobberState::Caught) {
                self.fishing = None;
            }
        }
        if self.update_drops() {
            self.play("pickup");
        }
        self.drops.retain(ItemDrop::active);
        if !connected {
            let loot: Vec<(ItemStack, f32, f32)> = self
                .npcs
                .iter()
                .filter(|npc| !npc.active())
                .flat_map(|npc| {
                    npc.loot()
                        .iter()
                        .map(|item| (*item, npc.x(), npc.y()))
                        .collect::<Vec<_>>()
                })
                .collect();
            for (item, x, y) in loot {
                self.drops.push(ItemDrop::new(item, x, y));
            }
        }
        self.weapon_use.update(FIXED_DT);
        self.item_animation = (self.item_animation - FIXED_DT).max(0.0);
        self.reveal_map();
        self.load_palette();
        self.mine_timer = (self.mine_timer - FIXED_DT).max(0.0);
        self.place_timer = (self.place_timer - FIXED_DT).max(0.0);
        if self.mouse_left
            && self.player.can_use_items()
            && !self.try_summon()
            && !self.try_consume()
            && !self.try_equip()
        {
            self.shoot();
            if !self.try_hammer() {
                self.try_mine();
            }
        }
        if self.mouse_right
            && !self.try_wire()
            && !self.try_lever()
            && !self.try_toggle_door()
        {
            self.try_open_chest();
            self.try_open_shop();
            self.try_open_quest();
            if !self.try_fishing() && self.player.can_use_items() {
                self.try_place();
            }
        }
        if let Some((x, y)) = self.open_chest
            && self.world.chest(x, y).is_none()
        {
            self.open_chest = None;
        }
        if let Some(id) = self.open_shop {
            let (px, py) = self.player.center();
            let near = self.npcs.iter().any(|npc| {
                npc.net_id() == id
                    && npc.active()
                    && (npc.x() - px).abs() <= 30.0 * TILE_SIZE
                    && (npc.y() - py).abs() <= 30.0 * TILE_SIZE
            });
            if !near {
                self.close_shop();
            }
        }
        self.npcs.retain(Npc::active);
        self.projectiles.retain(Projectile::active);
    }

    /// Advances the simulation by exactly `ticks` fixed steps with no input.
    ///
    /// Natural spawning is off in the client world, so this is deterministic;
    /// it is used for checkpoint screenshots.
    fn advance_ticks(&mut self, ticks: u64) {
        let input = Input::default();
        for _ in 0..ticks {
            self.step(input);
        }
        let (center_x, center_y) = self.player.center();
        self.camera.center_world(center_x, center_y);
    }

    /// Sends the local player state to the server, if connected.
    fn send_player_state(&mut self, input: Input) {
        let Some(multiplayer) = self.multiplayer.as_mut() else {
            return;
        };
        let failed = multiplayer.send_player_input(input, &self.player).is_err();
        if failed {
            eprintln!("multiplayer: server connection lost");
            self.multiplayer = None;
        }
    }

    /// Sends the inventory to the server when it changed, throttled.
    fn sync_inventory(&mut self) {
        if self.last_sent_inventory.as_deref() == Some(self.inventory.slots()) {
            return;
        }
        let failed = match self.multiplayer.as_mut() {
            Some(multiplayer) => multiplayer.send_inventory(&self.inventory).is_err(),
            None => return,
        };
        if failed {
            eprintln!("multiplayer: server connection lost");
            self.multiplayer = None;
            return;
        }
        self.last_sent_inventory = Some(self.inventory.slots().to_vec());
        self.inventory_sync_timer = INVENTORY_SYNC_INTERVAL;
    }

    /// Replaces the local inventory with the server's copy for our slot.
    ///
    /// Older copies and copies that would discard unsent local changes are
    /// ignored.
    fn apply_server_inventory(&mut self, sync: &InventorySync) {
        let Some(multiplayer) = self.multiplayer.as_ref() else {
            return;
        };
        if !multiplayer.accepts_inventory(sync) {
            return;
        }
        if self.last_sent_inventory.as_deref() != Some(self.inventory.slots()) {
            return;
        }
        if multiplayer::apply_inventory_sync(&mut self.inventory, sync) {
            self.last_sent_inventory = Some(self.inventory.slots().to_vec());
            if let Some(multiplayer) = self.multiplayer.as_mut() {
                multiplayer.adopt_inventory_sequence(sync.sequence);
            }
        }
    }

    /// Routes a player snapshot: reconcile our own slot, smooth others.
    fn apply_player_sync(&mut self, sync: &PlayerSync) {
        if self
            .multiplayer
            .as_ref()
            .is_some_and(|multiplayer| multiplayer.slot() == sync.slot)
        {
            self.reconcile_player(sync);
        } else {
            self.remote_players
                .entry(sync.slot)
                .or_insert_with(|| Interpolated::new((sync.x, sync.y)))
                .set_target((sync.x, sync.y));
            self.remote_facing.insert(sync.slot, sync.direction());
        }
    }

    /// Applies an authoritative position and replays unacknowledged inputs.
    fn reconcile_player(&mut self, sync: &PlayerSync) {
        let Some(ack) = sequence(sync) else {
            return;
        };
        let Some(multiplayer) = self.multiplayer.as_mut() else {
            return;
        };
        if sync.slot != multiplayer.slot() {
            return;
        }
        let Some(pending) = multiplayer.acknowledge(ack) else {
            return;
        };
        self.player.set_position(sync.x, sync.y);
        match sync.velocity {
            Some((vx, vy)) => self.player.set_velocity(vx, vy),
            None => self.player.set_velocity(0.0, 0.0),
        }
        for input in pending {
            self.player
                .update(FIXED_DT, input, &self.world, &self.tile_registry);
        }
    }

    /// Merges pending authoritative server messages into local state.
    fn poll_multiplayer(&mut self) {
        let Some(multiplayer) = self.multiplayer.as_mut() else {
            return;
        };
        let slot = multiplayer.slot();
        let messages = multiplayer.poll();
        let mut received_sections = false;
        for message in messages {
            match message {
                ServerMessage::WorldInfo(info) => self.apply_world_info(&info),
                ServerMessage::TileSection(section) => {
                    apply_tile_section(&mut self.world, &section);
                    self.world_sync_dirty = true;
                    received_sections = true;
                }
                ServerMessage::Npc(sync) => apply_npc_sync(&mut self.npcs, &sync),
                ServerMessage::Item(sync) => apply_item_sync(&mut self.drops, &sync),
                ServerMessage::Chest(sync) => {
                    chest::apply_chest_sync(&mut self.world, &sync);
                }
                ServerMessage::Shop(sync) => {
                    if sync.kind == SHOP_CONTENTS
                        && let Ok(id) = u16::try_from(sync.npc_id)
                        && Some(id) == self.open_shop
                    {
                        self.remote_shop = Some((id, sync.rows));
                    }
                }
                ServerMessage::Fishing(sync) => match sync.kind {
                    FISHING_BITE => self.remote_fishing = Some((sync.x, sync.y)),
                    FISHING_CAUGHT | FISHING_LOST => self.remote_fishing = None,
                    _ => {}
                },
                ServerMessage::TileEdit(edit) => {
                    apply_tile_edit(&mut self.world, &edit);
                    self.world_sync_dirty = true;
                }
                ServerMessage::Projectile(spawn) => {
                    apply_projectile_sync(&mut self.projectiles, &spawn);
                }
                ServerMessage::ProjectileRemove(removal) => {
                    apply_projectile_remove(&mut self.projectiles, removal.id);
                }
                ServerMessage::PlayerHp(hp) => {
                    apply_player_hp(&mut self.player, slot, &hp);
                    if hp.slot != slot {
                        self.remote_health
                            .insert(hp.slot, (i32::from(hp.hp), i32::from(hp.max_hp)));
                    }
                }
                ServerMessage::Buffs(sync) => {
                    apply_buff_sync(&mut self.player, slot, &sync);
                    if sync.slot != slot {
                        if sync.buffs.is_empty() {
                            self.remote_buffs.remove(&sync.slot);
                        } else {
                            self.remote_buffs.insert(sync.slot, sync.buffs.clone());
                        }
                    }
                }
                ServerMessage::Inventory(sync) => self.apply_server_inventory(&sync),
                ServerMessage::Time(sync) => {
                    self.world_time = sync.time;
                    self.rain_intensity = sync.rain;
                    self.wind = sync.wind;
                }
                ServerMessage::Event(status) => {
                    self.event = (status.kind != 0).then_some(status);
                }
                ServerMessage::RemoteEquip(equip) => {
                    if equip.is_empty() {
                        self.remote_equips.remove(&equip.slot);
                    } else {
                        self.remote_equips.insert(equip.slot, equip);
                    }
                }
                ServerMessage::Player(sync) => self.apply_player_sync(&sync),
                ServerMessage::Other(_) => {}
            }
        }
        // Sections arrive in bursts; relight once the burst is over.
        if self.world_sync_dirty && !received_sections {
            self.relight_world();
            self.world_sync_dirty = false;
        }
    }

    /// Checks server world metadata against the locally loaded world.
    fn apply_world_info(&self, info: &WorldInfo) {
        let (Ok(width), Ok(height)) = (
            usize::try_from(info.max_tiles_x),
            usize::try_from(info.max_tiles_y),
        ) else {
            return;
        };
        if width != self.world.width() || height != self.world.height() {
            eprintln!(
                "multiplayer: server world is {width}x{height}, local world is {}x{}; tile sync is clipped",
                self.world.width(),
                self.world.height()
            );
        } else {
            println!("multiplayer: world '{}'", info.world_name);
        }
    }

    /// Recomputes lighting after a batch of received tile sections.
    fn relight_world(&mut self) {
        let time = self.world_time;
        let Self {
            world,
            lighting,
            tile_registry,
            ..
        } = self;
        *lighting = terraria_world::lighting::Lighting::compute_with_sky(
            world,
            crate::sky::sky_light(time),
            |tile| light_opaque(tile, tile_registry),
            light_emission,
        );
    }

    /// Uses a boss summon item. Returns whether the click was used.
    fn try_summon(&mut self) -> bool {
        let Some(stack) = self.inventory.selected() else {
            return false;
        };
        let Some(kind) = NpcType::from_summon_item(stack.item) else {
            return false;
        };
        if self.place_timer > 0.0 {
            return true;
        }
        let (x, y) = self.player.center();
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let summon = BossSummon {
                item: stack.item,
                x,
                y,
            };
            if multiplayer.send_summon(&summon).is_err() {
                eprintln!("multiplayer: server connection lost");
                self.multiplayer = None;
                return true;
            }
        } else {
            self.npcs.push(kind.spawn(x, y));
        }
        self.inventory.take_one(self.inventory.selected_index());
        self.place_timer = 1.0;
        true
    }

    /// Uses the selected consumable. Returns whether the click was used.
    fn try_consume(&mut self) -> bool {
        let Some(stack) = self.inventory.selected() else {
            return false;
        };
        let Some(effect) = consumable_effect(stack.item) else {
            return false;
        };
        if self.place_timer > 0.0 {
            return true;
        }
        effect.apply(&mut self.player);
        self.inventory.take_one(self.inventory.selected_index());
        self.place_timer = 1.0;
        // A potion raises the composite arm for its 17-tick animation.
        self.item_animation_max = 17.0 / 60.0;
        self.item_animation = self.item_animation_max;
        self.item_animation_shoot = false;
        self.item_animation_drink = true;
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let request = terraria_net::consumable_use::ConsumableUse { item: stack.item };
            if multiplayer.send_consumable(&request).is_err() {
                eprintln!("multiplayer: server connection lost");
                self.multiplayer = None;
            }
        } else if effect == terraria_entities::item::Consumable::GoblinBattleStandard {
            // Offline has no event simulation: release a goblin squad.
            let (player_x, player_y) = self.player.center();
            for index in 0..4u8 {
                let angle = f32::from(index) * std::f32::consts::FRAC_PI_2;
                self.npcs.push(NpcType::Goblin.spawn(
                    player_x + angle.cos() * 60.0,
                    player_y - 32.0 + angle.sin() * 60.0,
                ));
            }
        } else if effect == terraria_entities::item::Consumable::PumpkinMoonMedallion {
            // Offline stand-in for the Pumpkin Moon wave event.
            let (player_x, player_y) = self.player.center();
            for index in 0..3u8 {
                let angle = f32::from(index) * std::f32::consts::TAU / 3.0;
                self.npcs.push(NpcType::Scarecrow.spawn(
                    player_x + angle.cos() * 70.0,
                    player_y - 32.0 + angle.sin() * 70.0,
                ));
            }
            self.npcs
                .push(NpcType::Pumpking.spawn(player_x + 100.0, player_y - 120.0));
        } else if effect == terraria_entities::item::Consumable::NaughtyPresent {
            // Offline stand-in for the Frost Moon wave event.
            let (player_x, player_y) = self.player.center();
            for index in 0..3u8 {
                let angle = f32::from(index) * std::f32::consts::TAU / 3.0;
                self.npcs.push(NpcType::ZombieElf.spawn(
                    player_x + angle.cos() * 70.0,
                    player_y - 32.0 + angle.sin() * 70.0,
                ));
            }
            self.npcs
                .push(NpcType::IceQueen.spawn(player_x + 100.0, player_y - 120.0));
        } else if effect == terraria_entities::item::Consumable::PirateMap {
            // Offline stand-in for the Pirate Invasion wave event.
            let (player_x, player_y) = self.player.center();
            for index in 0..3u8 {
                let angle = f32::from(index) * std::f32::consts::TAU / 3.0;
                self.npcs.push(NpcType::PirateDeckhand.spawn(
                    player_x + angle.cos() * 70.0,
                    player_y - 32.0 + angle.sin() * 70.0,
                ));
            }
            self.npcs
                .push(NpcType::FlyingDutchman.spawn(player_x + 120.0, player_y - 120.0));
        } else if effect == terraria_entities::item::Consumable::MartianBeacon {
            // Offline stand-in for Martian Madness.
            let (player_x, player_y) = self.player.center();
            for index in 0..3u8 {
                let angle = f32::from(index) * std::f32::consts::TAU / 3.0;
                self.npcs.push(NpcType::MartianDrone.spawn(
                    player_x + angle.cos() * 70.0,
                    player_y - 32.0 + angle.sin() * 70.0,
                ));
            }
            self.npcs
                .push(NpcType::MartianSaucer.spawn(player_x + 120.0, player_y - 120.0));
        }
        true
    }

    /// Equips the selected armor piece. Returns whether the click was used.
    fn try_equip(&mut self) -> bool {
        let Some(stack) = self.inventory.selected() else {
            return false;
        };
        let armor = terraria_entities::armor::armor_stats(stack.item);
        let accessory = terraria_entities::accessory::accessory_stats(stack.item);
        if armor.is_none() && accessory.is_none() {
            return false;
        }
        if self.place_timer > 0.0 {
            return true;
        }
        self.inventory.take_one(self.inventory.selected_index());
        let piece = ItemStack {
            item: stack.item,
            stack: 1,
        };
        let equipped = if let Some(stats) = armor {
            self.player.equip(stats.slot, Some(piece))
        } else {
            let index = self
                .player
                .accessories()
                .iter()
                .position(Option::is_none)
                .unwrap_or(0);
            self.player.equip_accessory(index, Some(piece))
        };
        if let Some(previous) = equipped {
            let leftover = self
                .inventory
                .add(previous.item, previous.stack, &self.item_registry);
            if leftover > 0 {
                let (x, y) = self.player.center();
                self.drops.push(ItemDrop::new(
                    ItemStack {
                        item: previous.item,
                        stack: leftover,
                    },
                    x,
                    y,
                ));
            }
        }
        self.place_timer = 0.3;
        self.send_equipment();
        true
    }

    /// Sends equipped armor to the server, if connected.
    fn send_equipment(&mut self) {
        let Some(multiplayer) = self.multiplayer.as_mut() else {
            return;
        };
        let armor = self.player.armor();
        let accessories = self.player.accessories();
        let sync = terraria_net::equip_sync::EquipSync {
            head: armor[0].map_or(0, |item| item.item),
            chest: armor[1].map_or(0, |item| item.item),
            legs: armor[2].map_or(0, |item| item.item),
            accessory1: accessories[0].map_or(0, |item| item.item),
            accessory2: accessories[1].map_or(0, |item| item.item),
        };
        if multiplayer.send_equip(&sync).is_err() {
            eprintln!("multiplayer: server connection lost");
            self.multiplayer = None;
        }
    }

    fn shoot(&mut self) {
        let Some(stack) = self.inventory.selected() else {
            return;
        };
        let Some(definition) = self.item_registry.definition(stack.item) else {
            return;
        };
        let Some(weapon) = self.weapon_use.try_use(definition) else {
            return;
        };
        let (player_x, player_y) = self.player.center();
        let (target_x, target_y) = self.camera.screen_to_world(self.cursor.0, self.cursor.1);
        let dx = target_x - player_x;
        let dy = target_y - player_y;
        let length = (dx * dx + dy * dy).sqrt().max(1.0);
        let vx = dx / length * weapon.projectile_speed;
        let vy = dy / length * weapon.projectile_speed;
        self.item_aim = (dx / length, dy / length);
        self.item_animation_max = weapon.use_time.max(0.1);
        self.item_animation = self.item_animation_max;
        self.item_animation_shoot = true;
        self.item_animation_drink = false;
        self.projectiles.push(
            Projectile::new(player_x - 4.0, player_y - 4.0, vx, vy, weapon.damage)
                .with_kind(ProjectileType::Arrow),
        );
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let spawn = ProjectileSpawn {
                id: 0,
                owner: multiplayer.slot(),
                x: player_x - 4.0,
                y: player_y - 4.0,
                vx,
                vy,
                damage: weapon.damage,
                kind: ProjectileType::Arrow.id(),
            };
            let failed = multiplayer.send_projectile(&spawn).is_err();
            if failed {
                eprintln!("multiplayer: server connection lost");
                self.multiplayer = None;
            }
        }
        self.play("shoot");
    }

    /// Tile under the mouse cursor, if it is inside the world.
    fn cursor_tile(&self) -> Option<(usize, usize)> {
        let (world_x, world_y) = self.camera.screen_to_world(self.cursor.0, self.cursor.1);
        if world_x < 0.0 || world_y < 0.0 {
            return None;
        }
        let x = (world_x / TILE_SIZE) as usize;
        let y = (world_y / TILE_SIZE) as usize;
        self.world.tile(x, y).map(|_| (x, y))
    }

    /// One pickaxe hit on the cursor tile when a pickaxe is selected.
    fn try_mine(&mut self) {
        if self.mine_timer > 0.0 {
            return;
        }
        let Some(stack) = self.inventory.selected() else {
            self.mining.reset();
            return;
        };
        let Some(power) = interaction::pickaxe_power(stack.item) else {
            self.mining.reset();
            return;
        };
        let Some((x, y)) = self.cursor_tile() else {
            self.mining.reset();
            return;
        };
        let Some(tile) = self.world.tile(x, y).copied() else {
            return;
        };
        if !tile.is_active() {
            self.mining.reset();
            return;
        }
        let Some(hit_points) = interaction::block_hit_points(tile.block) else {
            return;
        };
        self.mine_timer = MINE_INTERVAL;
        // Pickaxes use the swing pose.
        self.item_animation_max = MINE_INTERVAL;
        self.item_animation = MINE_INTERVAL;
        self.item_animation_shoot = false;
        self.item_animation_drink = false;
        if !self.mining.hit(x, y, power, hit_points) {
            return;
        }
        let Some(removed) = edits::mine(&mut self.world, x, y) else {
            return;
        };
        let center_x = x as f32 * TILE_SIZE + TILE_SIZE / 2.0;
        let center_y = y as f32 * TILE_SIZE + TILE_SIZE / 2.0;
        if let Some(item) = interaction::door_drop(&removed.tile)
            .or_else(|| interaction::block_drop(removed.tile.block))
        {
            self.drops.push(ItemDrop::new(
                ItemStack { item, stack: 1 },
                center_x,
                center_y,
            ));
        }
        if let Some(chest) = removed.chest {
            for (index, item) in chest.items().iter().flatten().enumerate() {
                self.drops.push(ItemDrop::new(
                    ItemStack {
                        item: item.item,
                        stack: item.stack,
                    },
                    center_x + (index % 5) as f32 * 2.0,
                    center_y,
                ));
            }
            if self.open_chest == Some((x, y)) {
                self.open_chest = None;
            }
        }
        self.after_edit(x, y);
        self.send_tile_edit(x, y);
    }

    /// Toggles a red wire on the cursor tile when the wrench is selected.
    ///
    /// Returns whether the wrench handled the click.
    fn try_wire(&mut self) -> bool {
        let Some(stack) = self.inventory.selected() else {
            return false;
        };
        let Some(color) = interaction::wire_color(stack.item) else {
            return false;
        };
        if self.place_timer > 0.0 {
            return true;
        }
        let Some((x, y)) = self.cursor_tile() else {
            return true;
        };
        let Some(tile) = self.world.tile(x, y).copied() else {
            return true;
        };
        let mut edited = tile;
        edited.set_wire_bits(tile.wire_bits() ^ color);
        self.world.set_tile(x, y, edited);
        self.place_timer = PLACE_INTERVAL;
        self.send_tile_edit(x, y);
        true
    }

    /// Flips a lever under the cursor. Returns whether it handled the click.
    fn try_lever(&mut self) -> bool {
        let Some((x, y)) = self.cursor_tile() else {
            return false;
        };
        let Some(tile) = self.world.tile(x, y) else {
            return false;
        };
        if !tile.is_active() || tile.block != terraria_world::wiring::LEVER {
            return false;
        }
        if self.place_timer > 0.0 {
            return true;
        }
        let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
            return true;
        };
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let toggle = terraria_net::wire_toggle::WireToggle { x, y };
            if multiplayer.send_wire_toggle(&toggle).is_err() {
                eprintln!("multiplayer: server connection lost");
                self.multiplayer = None;
            }
        }
        self.place_timer = PLACE_INTERVAL;
        true
    }

    /// Hammers the solid tile under the cursor, cycling its block shape.
    fn try_hammer(&mut self) -> bool {
        if self.mine_timer > 0.0 {
            return false;
        }
        let Some(stack) = self.inventory.selected() else {
            return false;
        };
        if interaction::hammer_power(stack.item).is_none() {
            return false;
        }
        let Some((x, y)) = self.cursor_tile() else {
            return false;
        };
        let Some(tile) = self.world.tile(x, y).copied() else {
            return false;
        };
        if !tile.is_active() || !self.tile_registry.properties(tile.block).solid {
            return false;
        }
        let shape = interaction::hammer_shape(tile.block_shape());
        let mut hammered = tile;
        hammered.flags = (hammered.flags & !Tile::SHAPE_MASK) | (shape << 20);
        self.world.set_tile(x, y, hammered);
        self.mine_timer = MINE_INTERVAL;
        self.after_edit(x, y);
        self.send_tile_edit(x, y);
        true
    }

    /// Places the selected block or wall at the cursor when the tile is free.
    fn try_place(&mut self) {
        if self.place_timer > 0.0 {
            return;
        }
        let Some(stack) = self.inventory.selected() else {
            return;
        };
        let Some((x, y)) = self.cursor_tile() else {
            return;
        };
        if let Some(wall) = interaction::item_places_wall(stack.item) {
            if edits::place_wall(&mut self.world, x, y, wall) {
                self.inventory.take_one(self.inventory.selected_index());
                self.place_timer = PLACE_INTERVAL;
                self.after_edit(x, y);
                self.send_tile_edit(x, y);
            }
            return;
        }
        let Some(block) = interaction::item_places(stack.item) else {
            return;
        };
        let tile_bounds = Rect::new(
            x as f32 * TILE_SIZE,
            y as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
        );
        if self.player.bounds().intersects(&tile_bounds) {
            return;
        }
        if edits::place(&mut self.world, x, y, block) {
            self.inventory.take_one(self.inventory.selected_index());
            self.place_timer = PLACE_INTERVAL;
            self.after_edit(x, y);
            self.send_tile_edit(x, y);
        }
    }

    /// Publishes the tile's final state to the server, if connected.
    fn send_tile_edit(&mut self, x: usize, y: usize) {
        let Some(tile) = self.world.tile(x, y).copied() else {
            return;
        };
        let (Ok(x), Ok(y)) = (i16::try_from(x), i16::try_from(y)) else {
            return;
        };
        let edit = TileEdit {
            x,
            y,
            active: tile.is_active(),
            block: tile.block,
            wall: tile.wall,
            liquid: tile.liquid,
            liquid_kind: tile.liquid_kind,
            wire: tile.wire_bits(),
            frame_x: tile.frame_x,
            frame_y: tile.frame_y,
        };
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let _ = multiplayer.send_tile_edit(&edit);
        }
    }

    /// Opens or closes the door under the cursor, if any.
    fn try_toggle_door(&mut self) -> bool {
        let Some((x, y)) = self.cursor_tile() else {
            return false;
        };
        let Some(tile) = self.world.tile(x, y).copied() else {
            return false;
        };
        if !tile.is_active() {
            return false;
        }
        match tile.block {
            interaction::DOOR_CLOSED => self.open_door_at(x, y),
            interaction::DOOR_OPEN => self.close_door_at(x, y),
            _ => false,
        }
    }

    /// Swings the closed 1x3 door containing `(x, y)` open, away from the player.
    fn open_door_at(&mut self, x: usize, y: usize) -> bool {
        let Some((top, bottom)) = self.world.vertical_run(x, y) else {
            return false;
        };
        if bottom - top != 2 {
            return false;
        }
        let mut closed = [Tile::default(); 3];
        for (row, slot) in closed.iter_mut().enumerate() {
            let Some(tile) = self.world.tile(x, top + row).copied() else {
                return false;
            };
            if tile.block != interaction::DOOR_CLOSED {
                return false;
            }
            *slot = tile;
        }
        let (player_x, _) = self.player.center();
        let side = player_x < (x as f32 + 0.5) * TILE_SIZE;
        // The panel swings into the column beside the door.
        let target_x = if side {
            match x.checked_sub(1) {
                Some(target) => target,
                None => return false,
            }
        } else {
            x + 1
        };
        for row in 0..3 {
            if self
                .world
                .tile(target_x, top + row)
                .is_some_and(Tile::is_active)
            {
                return false;
            }
        }
        let Some(open) = interaction::open_door_tiles(&closed, side) else {
            return false;
        };
        let left = if side { target_x } else { x };
        for row in 0..3 {
            for col in 0..2 {
                self.world
                    .set_tile(left + col, top + row, open[col * 3 + row]);
            }
        }
        self.after_edit(left, top);
        self.after_edit(left + 1, top);
        for row in 0..3 {
            for col in 0..2 {
                self.send_tile_edit(left + col, top + row);
            }
        }
        true
    }

    /// Closes the open 2x3 door containing `(x, y)` when nothing stands in it.
    fn close_door_at(&mut self, x: usize, y: usize) -> bool {
        let Some((top, bottom)) = self.world.vertical_run(x, y) else {
            return false;
        };
        if bottom - top != 2 {
            return false;
        }
        let left = x
            .checked_sub(1)
            .into_iter()
            .chain(std::iter::once(x))
            .find(|&left| {
                (0..3).all(|row| {
                    [left, left + 1].into_iter().all(|col| {
                        self.world
                            .tile(col, top + row)
                            .is_some_and(|tile| tile.block == interaction::DOOR_OPEN)
                    })
                })
            });
        let Some(left) = left else {
            return false;
        };
        // Nothing may stand in the doorway.
        for row in 0..3 {
            let bounds = Rect::new(
                left as f32 * TILE_SIZE,
                (top + row) as f32 * TILE_SIZE,
                TILE_SIZE,
                TILE_SIZE,
            );
            if self.player.bounds().intersects(&bounds)
                || self.npcs.iter().any(|npc| npc.bounds().intersects(&bounds))
            {
                return false;
            }
        }
        let mut open = [Tile::default(); 6];
        for row in 0..3 {
            for col in 0..2 {
                if let Some(tile) = self.world.tile(left + col, top + row) {
                    open[col * 3 + row] = *tile;
                }
            }
        }
        // The original randomizes the hinge; a stable hash keeps runs equal.
        let hinge = i16::try_from((left * 31 + top * 17) % 3).unwrap_or(0) * 18;
        let Some(closed) = interaction::close_door_tiles(&open, hinge) else {
            return false;
        };
        for (row, tile) in closed.into_iter().enumerate() {
            self.world.set_tile(left, top + row, tile);
            // The second column of the open door disappears.
            if let Some(panel) = self.world.tile(left + 1, top + row).copied() {
                let mut cleared = panel;
                cleared.active = false;
                cleared.block = 0;
                self.world.set_tile(left + 1, top + row, cleared);
            }
        }
        self.after_edit(left, top);
        for row in 0..3 {
            self.send_tile_edit(left, top + row);
            self.send_tile_edit(left + 1, top + row);
        }
        true
    }

    /// Opens the chest under the cursor, if any.
    fn try_open_chest(&mut self) {
        let Some((x, y)) = self.cursor_tile() else {
            return;
        };
        if self.world.chest(x, y).is_some() {
            let newly_opened = self.open_chest != Some((x, y));
            self.open_chest = Some((x, y));
            self.close_shop();
            self.open_crafting = false;
            self.open_equipment = false;
            if newly_opened {
                self.request_chest_contents((x, y));
            }
        }
    }

    /// Opens the shop of the town NPC under the cursor, if any.
    fn try_open_shop(&mut self) {
        let Some((x, y)) = self.cursor_tile() else {
            return;
        };
        let cursor = Rect::new(
            x as f32 * TILE_SIZE,
            y as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
        );
        let id = {
            let Some(npc) = self.npcs.iter().find(|npc| {
                npc.is_town_npc()
                    && NpcType::from_id(npc.id())
                        .is_some_and(|kind| !town::shop_entries(kind).is_empty())
                    && npc.bounds().intersects(&cursor)
            }) else {
                return;
            };
            npc.net_id()
        };
        self.open_shop = Some(id);
        self.remote_shop = None;
        self.request_shop();
        self.open_chest = None;
        self.open_crafting = false;
        self.open_equipment = false;
    }

    /// Casts or reels a fishing pole. Returns whether it handled the click.
    fn try_fishing(&mut self) -> bool {
        if self.multiplayer.is_some() {
            return self.try_remote_fishing();
        }
        if let Some(session) = &mut self.fishing {
            if session.state() == BobberState::Biting
                && let Some(catch) = session.reel()
            {
                let _ = self.inventory.add(catch.item, 1, &self.item_registry);
                if catch.bait_consumed
                    && let Some(slot) = self
                        .inventory
                        .slots()
                        .iter()
                        .position(|slot| slot.is_some_and(|stack| bait_power(stack.item).is_some()))
                {
                    self.inventory.take_one(slot);
                }
            }
            // Reeling early or losing the fish ends the cast.
            self.fishing = None;
            return true;
        }
        let Some(stack) = self.inventory.selected() else {
            return false;
        };
        if pole_power(stack.item).is_none() {
            return false;
        }
        let Some((x, y)) = self.cursor_tile() else {
            return false;
        };
        let water_tiles = water_body_tiles(&self.world, x, y);
        if !FishingSession::can_cast_at(water_tiles) {
            return false;
        }
        let bait = self
            .inventory
            .slots()
            .iter()
            .flatten()
            .find(|slot| bait_power(slot.item).is_some())
            .map(|slot| slot.item);
        let position = (
            (x as f32 + 0.5) * TILE_SIZE,
            (y as f32 + 0.5) * TILE_SIZE,
        );
        self.fishing = Some(FishingSession::cast(
            stack.item,
            bait,
            position,
            water_tiles,
            self.world_time,
            0x5EED_1234,
        ));
        true
    }

    /// Casts or reels through the server while connected.
    fn try_remote_fishing(&mut self) -> bool {
        if self.remote_fishing.take().is_some() {
            if let Some(multiplayer) = self.multiplayer.as_mut() {
                let _ = multiplayer.send_fishing(&FishingSync::reel());
            }
            return true;
        }
        let Some(stack) = self.inventory.selected() else {
            return false;
        };
        if pole_power(stack.item).is_none() {
            return false;
        }
        let Some((x, y)) = self.cursor_tile() else {
            return false;
        };
        if !FishingSession::can_cast_at(water_body_tiles(&self.world, x, y)) {
            return false;
        }
        let bait = self
            .inventory
            .slots()
            .iter()
            .flatten()
            .find(|slot| bait_power(slot.item).is_some())
            .map_or(0, |slot| slot.item);
        let position = ((x as f32 + 0.5) * TILE_SIZE, (y as f32 + 0.5) * TILE_SIZE);
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let _ = multiplayer.send_fishing(&FishingSync::cast(stack.item, bait, position));
        }
        true
    }

    /// Asks the server for the open shop's rows, if connected.
    fn request_shop(&mut self) {
        let (Some(id), Some(multiplayer)) = (self.open_shop, self.multiplayer.as_mut()) else {
            return;
        };
        let Ok(npc_id) = i16::try_from(id) else {
            return;
        };
        let _ = multiplayer.send_shop(&ShopSync {
            npc_id,
            kind: SHOP_OPEN,
            row: 0,
            rows: Vec::new(),
        });
    }

    /// Closes the shop, telling the server when connected.
    fn close_shop(&mut self) {
        if let (Some(id), Some(multiplayer)) = (self.open_shop, self.multiplayer.as_mut())
            && let Ok(npc_id) = i16::try_from(id)
        {
            let _ = multiplayer.send_shop(&ShopSync {
                npc_id,
                kind: SHOP_CLOSE,
                row: 0,
                rows: Vec::new(),
            });
        }
        self.open_shop = None;
        self.remote_shop = None;
    }

    /// Asks the server to buy one row of the open shop.
    fn buy_remote(&mut self, index: usize) {
        let (Some(id), Some(multiplayer)) = (self.open_shop, self.multiplayer.as_mut()) else {
            return;
        };
        let (Ok(npc_id), Ok(row)) = (i16::try_from(id), u16::try_from(index)) else {
            return;
        };
        let _ = multiplayer.send_shop(&ShopSync {
            npc_id,
            kind: SHOP_BUY,
            row,
            rows: Vec::new(),
        });
    }

    /// Opens the Angler quest panel when the cursor is on the Angler.
    fn try_open_quest(&mut self) {
        let Some((x, y)) = self.cursor_tile() else {
            return;
        };
        let cursor = Rect::new(
            x as f32 * TILE_SIZE,
            y as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
        );
        let Some(npc) = self.npcs.iter().find(|npc| {
            NpcType::from_id(npc.id()) == Some(NpcType::Angler)
                && npc.active()
                && npc.bounds().intersects(&cursor)
        }) else {
            return;
        };
        self.open_quest = Some(npc.net_id());
        self.open_shop = None;
        self.remote_shop = None;
        self.open_chest = None;
        self.open_crafting = false;
        self.open_equipment = false;
        self.try_deliver_quest();
    }

    /// Whole days elapsed in the world cycle.
    fn world_day(&self) -> u32 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let day = (self.world_time.max(0.0) / DAY_LENGTH) as u32;
        day
    }

    /// Today's Angler quest.
    ///
    /// The world model has no evil biome, so the Corruption pool is assumed.
    fn todays_quest(&self) -> QuestFish {
        if let Some(state) = self.quest_state {
            return state.fish;
        }
        let day = self.world_day();
        let mut rng = SplitMix64::new(u64::from(day) ^ 0x5EED_1234);
        daily_quest(&mut rng, true)
    }

    /// Whether today's quest fish was delivered.
    fn quest_delivered(&self) -> bool {
        self.quest_state.is_some_and(|state| state.delivered)
    }

    /// Creates or advances today's quest state.
    fn sync_quest_state(&mut self) {
        let day = self.world_day();
        let mut rng = SplitMix64::new(u64::from(day) ^ 0x5EED_1234);
        if let Some(state) = &mut self.quest_state {
            state.advance(day, &mut rng, true);
        } else {
            self.quest_state = Some(QuestState::new(day, &mut rng, true));
        }
    }

    /// Delivers today's quest fish from the inventory and grants its reward.
    fn try_deliver_quest(&mut self) {
        self.sync_quest_state();
        let fish = quest_fish_item(self.todays_quest());
        let Some(slot) = self
            .inventory
            .slots()
            .iter()
            .position(|slot| slot.is_some_and(|stack| stack.item == fish))
        else {
            return;
        };
        let held: Vec<u16> = self
            .inventory
            .slots()
            .iter()
            .flatten()
            .map(|stack| stack.item)
            .collect();
        let Some(state) = &mut self.quest_state else {
            return;
        };
        if !state.deliver(&held) {
            return;
        }
        let day = state.day;
        self.inventory.take_one(slot);
        self.quests_completed += 1;
        self.grant_angler_reward(day);
    }

    /// Grants the Angler's reward for a delivered quest.
    fn grant_angler_reward(&mut self, day: u32) {
        let completed = self.quests_completed;
        let mut rng = SplitMix64::new(u64::from(day) ^ (u64::from(completed) << 32) ^ 0x5EED_5EED);
        let owned: Vec<u16> = self
            .inventory
            .slots()
            .iter()
            .flatten()
            .map(|stack| stack.item)
            .collect();
        for (item, count) in quest_reward_items(completed, day, &owned, &mut rng) {
            let _ = self.inventory.add(item, count, &self.item_registry);
        }
    }

    /// Panel and row rectangles of the Angler quest.
    fn quest_layout(&self) -> Option<(Rect, Vec<Rect>)> {
        self.open_quest?;
        let (viewport_width, viewport_height) = self.camera.viewport();
        let (bar, _) = self.hotbar_layout();
        let bottom_margin = viewport_height - bar.y + 4.0;
        Some(shop::shop_layout(
            (viewport_width, viewport_height),
            3,
            bottom_margin,
        ))
    }

    /// Angler quest as HUD text.
    fn quest_text(&self) -> Vec<TextOverlay> {
        let Some((_panel, rows)) = self.quest_layout() else {
            return Vec::new();
        };
        let quest = self.todays_quest();
        let delivered = self.quest_delivered();
        let lines = [
            "Angler Quest".to_string(),
            quest.name.to_string(),
            if delivered {
                "Delivered today - come back tomorrow".to_string()
            } else {
                format!("Catch it in: {:?}", quest.place)
            },
        ];
        let mut text = Vec::with_capacity(lines.len());
        for (index, line) in lines.into_iter().enumerate() {
            let color = if index == 0 {
                [1.0, 0.95, 0.7, 1.0]
            } else {
                [1.0, 1.0, 1.0, 1.0]
            };
            text.push(TextOverlay {
                text: line,
                x: rows[index].x + 6.0,
                y: rows[index].y + 5.0,
                scale: if index == 0 { 0.6 } else { 0.5 },
                color,
            });
        }
        text
    }

    /// Handles a left click on the Angler quest panel.
    fn click_quest_panel(&mut self) -> bool {
        let Some((panel, _)) = self.quest_layout() else {
            return false;
        };
        let cursor = Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0);
        if !panel.intersects(&cursor) {
            return false;
        }
        self.open_quest = None;
        true
    }

    /// Draws the quest panel background and rows.
    fn quest_hud(&self, hud: &mut Vec<Overlay>) {
        let Some((panel, rows)) = self.quest_layout() else {
            return;
        };
        hud.push(Overlay {
            bounds: panel,
            color: [0.05, 0.05, 0.08, 0.9],
        });
        for row in &rows {
            hud.push(Overlay {
                bounds: *row,
                color: [0.12, 0.12, 0.16, 1.0],
            });
        }
    }

    /// Asks the server for a chest's contents, if connected.
    fn request_chest_contents(&mut self, position: (usize, usize)) {
        let Some(request) = chest::chest_request(position) else {
            return;
        };
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let _ = multiplayer.send_chest(&request);
        }
    }

    /// Publishes local chest contents after an edit, if connected.
    fn send_chest_contents(&mut self, position: (usize, usize)) {
        let Some(chest) = self.world.chest(position.0, position.1) else {
            return;
        };
        let Some(contents) = chest::chest_contents(position, chest) else {
            return;
        };
        if let Some(multiplayer) = self.multiplayer.as_mut() {
            let _ = multiplayer.send_chest(&contents);
        }
    }

    /// Panel and slot rectangles of the open chest, if it still exists.
    fn chest_layout(&self) -> Option<(Rect, Vec<Rect>)> {
        let (x, y) = self.open_chest?;
        let chest = self.world.chest(x, y)?;
        let (viewport_width, viewport_height) = self.camera.viewport();
        let (bar, _) = self.hotbar_layout();
        let bottom_margin = viewport_height - bar.y + 4.0;
        Some(chest::chest_layout(
            (viewport_width, viewport_height),
            chest.slots(),
            bottom_margin,
        ))
    }

    /// Handles a left click on the chest panel. Returns whether it was consumed.
    fn click_chest_panel(&mut self) -> bool {
        let Some(position) = self.open_chest else {
            return false;
        };
        let Some((panel, slots)) = self.chest_layout() else {
            return false;
        };
        let cursor = Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0);
        if !panel.intersects(&cursor) {
            return false;
        }
        if let Some(index) = slots.iter().position(|slot| slot.intersects(&cursor)) {
            let Self {
                world,
                inventory,
                item_registry,
                ..
            } = self;
            let changed = chest::take_slot(world, position, index, inventory, item_registry);
            if changed {
                self.send_chest_contents(position);
            }
        }
        true
    }

    /// Kind of the town NPC whose shop is open.
    fn shop_kind(&self) -> Option<NpcType> {
        let id = self.open_shop?;
        self.npcs
            .iter()
            .find(|npc| npc.net_id() == id && npc.active())
            .and_then(|npc| NpcType::from_id(npc.id()))
    }

    /// Offers of the open shop.
    ///
    /// Boss kills are not tracked by the client yet, so only always-sold rows
    /// appear.
    fn shop_offers(&self) -> Vec<town::ShopOffer> {
        if let Some((id, rows)) = &self.remote_shop
            && Some(*id) == self.open_shop
        {
            return rows
                .iter()
                .map(|row| town::ShopOffer {
                    item: row.item,
                    price: row.price,
                })
                .collect();
        }
        self.shop_kind().map_or_else(Vec::new, |kind| {
            town::resolve_shop(kind, town::ShopProgress::default())
        })
    }

    /// Panel and row rectangles of the open shop.
    fn shop_layout(&self) -> Option<(Rect, Vec<Rect>)> {
        self.shop_kind()?;
        let offers = self.shop_offers();
        let (viewport_width, viewport_height) = self.camera.viewport();
        let (bar, _) = self.hotbar_layout();
        let bottom_margin = viewport_height - bar.y + 4.0;
        Some(shop::shop_layout(
            (viewport_width, viewport_height),
            offers.len(),
            bottom_margin,
        ))
    }

    /// Handles a left click on the shop panel. Returns whether it was consumed.
    fn click_shop_panel(&mut self) -> bool {
        let offers = self.shop_offers();
        let Some((panel, rows)) = self.shop_layout() else {
            return false;
        };
        let cursor = Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0);
        if !panel.intersects(&cursor) {
            return false;
        }
        if let Some(index) = rows.iter().position(|row| row.intersects(&cursor))
            && let Some(offer) = offers.get(index)
        {
            if self.multiplayer.is_some() {
                self.buy_remote(index);
            } else {
                shop::buy(&mut self.inventory, &self.item_registry, *offer);
            }
        }
        true
    }

    /// Shop rows as HUD text.
    fn shop_text(&self) -> Vec<TextOverlay> {
        let Some((panel, rows)) = self.shop_layout() else {
            return Vec::new();
        };
        let mut text = vec![TextOverlay {
            text: "Shop".to_string(),
            x: panel.x + 8.0,
            y: panel.y + 4.0,
            scale: 0.6,
            color: [1.0, 0.95, 0.7, 1.0],
        }];
        let offers = self.shop_offers();
        for (index, row) in rows.iter().enumerate() {
            let Some(offer) = offers.get(index) else {
                continue;
            };
            let name = self
                .item_registry
                .definition(offer.item)
                .map_or("?", |definition| definition.name);
            text.push(TextOverlay {
                text: format!("{} - {}", name, shop::format_price(offer.price)),
                x: row.x + 6.0,
                y: row.y + 5.0,
                scale: 0.5,
                color: [1.0, 1.0, 1.0, 1.0],
            });
        }
        text
    }

    /// Station tile ids within reach of the player.
    fn nearby_stations(&self) -> HashSet<u16> {
        let (center_x, center_y) = self.player.center();
        let tile = ((center_x / TILE_SIZE) as i32, (center_y / TILE_SIZE) as i32);
        crafting::nearby_stations(&self.world, tile, crafting::STATION_RADIUS)
    }

    /// Recipes craftable with the current inventory and nearby stations.
    fn available_recipes(&self) -> Vec<&Recipe> {
        self.recipes
            .available(&self.inventory, &self.nearby_stations())
    }

    /// Panel and row rectangles of the crafting UI.
    fn crafting_layout(&self) -> (Rect, Vec<Rect>) {
        let (viewport_width, viewport_height) = self.camera.viewport();
        let (bar, _) = self.hotbar_layout();
        let bottom_margin = viewport_height - bar.y + 4.0;
        crafting::crafting_layout(
            (viewport_width, viewport_height),
            self.available_recipes().len(),
            bottom_margin,
        )
    }

    /// Panel and row rectangles of the equipment UI.
    fn equipment_layout(&self) -> (Rect, Vec<Rect>) {
        let (viewport_width, viewport_height) = self.camera.viewport();
        equipment::equipment_layout((viewport_width, viewport_height), 5)
    }

    /// Handles a left click on the equipment panel. Returns whether it was consumed.
    fn click_equipment_panel(&mut self) -> bool {
        if !self.open_equipment {
            return false;
        }
        let (panel, rows) = self.equipment_layout();
        let cursor = Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0);
        if !panel.intersects(&cursor) {
            return false;
        }
        let Some(index) = rows.iter().position(|row| row.intersects(&cursor)) else {
            return true;
        };
        let previous = if let Some(slot) = terraria_entities::armor::ArmorSlot::from_index(index) {
            self.player.equip(slot, None)
        } else {
            self.player.equip_accessory(index.saturating_sub(3), None)
        };
        let Some(previous) = previous else {
            return true;
        };
        let leftover = self
            .inventory
            .add(previous.item, previous.stack, &self.item_registry);
        if leftover > 0 {
            let (x, y) = self.player.center();
            self.drops.push(ItemDrop::new(
                ItemStack {
                    item: previous.item,
                    stack: leftover,
                },
                x,
                y,
            ));
        }
        self.send_equipment();
        true
    }

    /// Handles a left click on the crafting panel. Returns whether it was consumed.
    fn click_crafting_panel(&mut self) -> bool {
        if !self.open_crafting {
            return false;
        }
        let (panel, rows) = self.crafting_layout();
        let cursor = Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0);
        if !panel.intersects(&cursor) {
            return false;
        }
        let Some(index) = rows.iter().position(|row| row.intersects(&cursor)) else {
            return true;
        };
        let Some(recipe) = self
            .available_recipes()
            .get(index)
            .map(|recipe| (*recipe).clone())
        else {
            return true;
        };
        let Self {
            inventory,
            item_registry,
            ..
        } = self;
        terraria_entities::crafting::craft(&recipe, inventory, item_registry);
        true
    }

    /// One-line description of a recipe for the crafting panel.
    fn recipe_label(&self, recipe: &Recipe) -> String {
        let name = |item: u16| {
            self.item_registry
                .definition(item)
                .map_or("?", |definition| definition.name)
        };
        let ingredients: Vec<String> = recipe
            .ingredients
            .iter()
            .map(|ingredient| format!("{} {}", name(ingredient.item), ingredient.stack))
            .collect();
        format!(
            "{} x{}  <- {}",
            name(recipe.output.item),
            recipe.output.stack,
            ingredients.join(", ")
        )
    }

    /// Advances drops and collects them into the inventory.
    ///
    /// Returns whether anything was picked up. Fully collected networked drops
    /// are reported to the server.
    fn update_drops(&mut self) -> bool {
        let player_bounds = self.player.bounds();
        let mut picked_up = false;
        let mut picked_net_ids = Vec::new();
        for drop in &mut self.drops {
            drop.update(FIXED_DT, &self.world, &self.tile_registry);
            if drop.try_pickup(player_bounds, &mut self.inventory, &self.item_registry) {
                picked_up = true;
                picked_net_ids.extend(drop.net_id());
            }
        }
        for net_id in picked_net_ids {
            if let Some(multiplayer) = self.multiplayer.as_mut() {
                let _ = multiplayer.send_pickup(&ItemPickup { item_id: net_id });
            }
        }
        picked_up
    }

    /// Burns the player when standing in lava.
    fn apply_lava_burn(&mut self) {
        let (center_x, center_y) = self.player.center();
        if center_x < 0.0 || center_y < 0.0 {
            return;
        }
        let (tx, ty) = (
            (center_x / TILE_SIZE) as usize,
            (center_y / TILE_SIZE) as usize,
        );
        if self
            .world
            .tile(tx, ty)
            .is_some_and(|tile| tile.liquid > 0 && tile.liquid_kind == LiquidKind::Lava)
        {
            self.player.buffs_mut().apply(BuffKind::OnFire, 5.0);
        }
    }

    /// Settles liquids and relights the columns affected by a tile edit.
    fn after_edit(&mut self, x: usize, y: usize) {
        // Unsupported sand above the edit drops first, then liquids settle.
        let fall_top = y.saturating_sub(32);
        let fall_bottom = (y + 8).min(self.world.height());
        if fall_bottom > fall_top {
            let region = TileRegion::new(x.saturating_sub(2), fall_top, 5, fall_bottom - fall_top);
            let Self {
                world,
                player,
                npcs,
                ..
            } = self;
            falling::settle_landing(world, region, &mut |tx, ty| {
                let bounds = Rect::new(
                    tx as f32 * TILE_SIZE,
                    ty as f32 * TILE_SIZE,
                    TILE_SIZE,
                    TILE_SIZE,
                );
                if player.bounds().intersects(&bounds) {
                    let _ = player.take_damage(falling::DAMAGE);
                }
                for npc in npcs.iter_mut() {
                    if npc.bounds().intersects(&bounds) {
                        let _ = npc.take_damage(falling::DAMAGE);
                    }
                }
            });
        }
        let top = y.saturating_sub(16);
        let bottom = (y + 128).min(self.world.height());
        if bottom > top {
            liquids::settle(
                &mut self.world,
                TileRegion::new(x.saturating_sub(16), top, 33, bottom - top),
                64,
            );
        }
        let Self {
            world,
            lighting,
            tile_registry,
            ..
        } = self;
        lighting.update_columns(
            world,
            x,
            x + 1,
            |tile| light_opaque(tile, tile_registry),
            light_emission,
        );
    }

    fn overlays(&self) -> Vec<Overlay> {
        let mut overlays = Vec::with_capacity(self.npcs.len() + self.projectiles.len());
        for (slot, remote) in &self.remote_players {
            let (x, y) = remote.position();
            let bar = Rect::new(x, y - 8.0, PLAYER_WIDTH, 4.0);
            overlays.push(Overlay {
                bounds: bar,
                color: [0.15, 0.02, 0.02, 0.9],
            });
            if let Some((hp, max_hp)) = self.remote_health.get(slot) {
                overlays.push(Overlay {
                    bounds: multiplayer::health_fill(bar, *hp, *max_hp),
                    color: [0.2, 0.9, 0.3, 1.0],
                });
            }
        }
        for npc in &self.npcs {
            // NPCs with a verified sheet are drawn as sprites instead.
            let sprited = NpcType::from_id(npc.id())
                .is_some_and(|kind| npc_sprites::sprite_info(kind).is_some());
            if sprited {
                continue;
            }
            overlays.push(Overlay {
                bounds: npc.bounds(),
                color: if npc.boss_phase().is_some() {
                    [0.8, 0.2, 0.9, 1.0]
                } else {
                    [0.9, 0.2, 0.3, 1.0]
                },
            });
        }
        for projectile in &self.projectiles {
            // Projectiles with a verified sheet are drawn as sprites.
            if projectile_sprites::sprite(projectile.kind()).is_some() {
                continue;
            }
            overlays.push(Overlay {
                bounds: projectile.bounds(),
                color: [1.0, 0.95, 0.4, 1.0],
            });
        }
        if let Some(session) = &self.fishing {
            let (x, y) = session.position();
            overlays.push(Overlay {
                bounds: Rect::new(x - 4.0, y - 4.0, 8.0, 8.0),
                color: if session.state() == BobberState::Biting {
                    [1.0, 0.2, 0.2, 1.0]
                } else {
                    [0.85, 0.9, 1.0, 1.0]
                },
            });
        }
        if let Some((x, y)) = self.remote_fishing {
            overlays.push(Overlay {
                bounds: Rect::new(x - 4.0, y - 4.0, 8.0, 8.0),
                color: [1.0, 0.2, 0.2, 1.0],
            });
        }
        overlays
    }

    /// Textured sprites for the player and for NPCs with a verified layout.
    // One ordered list of every entity layer; the helpers keep each family
    // separate.
    #[allow(clippy::too_many_lines)]
    fn entity_sprites(&self) -> Vec<EntitySprite> {
        let held = self
            .inventory
            .selected()
            .and_then(|stack| self.item_registry.definition(stack.item))
            .and_then(|definition| definition.icon);
        let animation = (self.item_animation > 0.0).then(|| player_sprites::ItemAnimation {
            phase: self.item_animation / self.item_animation_max.max(f32::EPSILON),
            aim: self.item_aim,
            shoot: self.item_animation_shoot,
            pose: if self.item_animation_drink { player_sprites::UsePose::Drink } else { player_sprites::UsePose::Standard },
        });
        let mut sprites = player_sprites::player_sprites(
            &self.player,
            held,
            animation,
            self.frames,
            &self.lighting,
        );
        // Remote pose is not synced yet, so they stand; facing comes from the
        // direction flag of the player snapshot.
        for (slot, remote) in &self.remote_players {
            let (x, y) = remote.position();
            let kinds: Vec<u8> = self
                .remote_buffs
                .get(slot)
                .map(|buffs| buffs.iter().map(|buff| buff.kind).collect())
                .unwrap_or_default();
            let tint = multiplayer::buff_tint(&kinds);
            let mut remote_sprites = player_sprites::sprites_for(
                Rect::new(x, y, PLAYER_WIDTH, PLAYER_HEIGHT),
                self.remote_facing.get(slot).copied().unwrap_or(1.0),
                true,
                0.0,
                x,
                &player_sprites::PlayerLook::default(),
                &self.lighting,
            );
            for sprite in &mut remote_sprites {
                for (channel, buff) in sprite.tint.iter_mut().zip(tint) {
                    *channel *= buff;
                }
            }
            sprites.extend(remote_sprites);
        }
        sprites.extend(self.npc_extra_sprites());
        sprites.extend(
            self.npcs
            .iter()
            .filter_map(|npc| {
                let kind = NpcType::from_id(npc.id())?;
                let base = npc_sprites::sprite_info(kind)?;
                // Climbing spiders use their wall sheet.
                let info = if npc.climbing() {
                    npc_sprites::wall_sprite(kind).unwrap_or(base)
                } else {
                    base
                };
                // Rooted plants animate regardless of their velocity.
                let moving = npc.vx().abs() > 1.0 || npc.anchor().is_some();
                // Charging bosses use their attack frames at 7 ticks per frame.
                let attack = npc
                    .attacking()
                    .then(|| npc_sprites::attack_frame(kind, (self.frames / 7) as u32))
                    .flatten();
                let frame = if let Some(frame) = npc.frame_override() {
                    frame
                } else if let Some(frame) = attack {
                    frame
                } else if let Some(anim) = npc_sprites::anim(kind) {
                    let phase = (self.frames / u64::from(anim.ticks)) as u32;
                    npc_sprites::anim_frame(info, anim, npc.on_ground(), moving, phase)
                } else {
                    let phase = if moving {
                        (npc.x().abs() / 8.0) as u32
                    } else if info.animate_when_idle {
                        (self.frames / 12) as u32
                    } else {
                        0
                    };
                    npc_sprites::frame(info, phase)
                };
                let source = npc_sprites::frame_rect(info, frame);
                let center = (npc.x() + npc.width() / 2.0, npc.y() + npc.height() / 2.0);
                // Light the sprite like the tile under its center.
                let tint = self.lighting.tint(
                    (center.0 / TILE_SIZE).max(0.0) as usize,
                    (center.1 / TILE_SIZE).max(0.0) as usize,
                );
                let shift = npc_sprites::sprite_offset(kind);
                Some(EntitySprite {
                    texture: SpriteKey::Npc(info.texture_id),
                    bounds: Rect::new(
                        center.0 - info.frame_width as f32 / 2.0 + shift.0,
                        center.1 - info.frame_height as f32 / 2.0 + shift.1,
                        info.frame_width as f32,
                        info.frame_height as f32,
                    ),
                    source: Some(source),
                    flip_x: npc.direction() < 0.0,
                    tint,
                    natural_size: false,
                    rotation: npc.rotation(),
                    pivot: (center.0, center.1 + 8.0),
                })
            })
            .collect::<Vec<EntitySprite>>(),
        );
        sprites.extend(self.projectile_sprites());
        sprites.extend(self.drop_sprites());
        sprites
    }

    /// Decorative NPC parts, drawn behind the main sprites.
    fn npc_extra_sprites(&self) -> Vec<EntitySprite> {
        let mut sprites = Vec::new();
        for npc in &self.npcs {
            let Some(kind) = NpcType::from_id(npc.id()) else {
                continue;
            };
            let center = (npc.x() + npc.width() / 2.0, npc.y() + npc.height() / 2.0);
            let tint = self.lighting.tint(
                (center.0 / TILE_SIZE).max(0.0) as usize,
                (center.1 / TILE_SIZE).max(0.0) as usize,
            );
            for part in npc_sprites::extra_parts(kind) {
                sprites.push(EntitySprite {
                    texture: SpriteKey::Misc(part.stem),
                    bounds: Rect::new(
                        center.0 + part.offset.0,
                        center.1 + part.offset.1,
                        0.0,
                        0.0,
                    ),
                    source: None,
                    flip_x: false,
                    tint,
                    natural_size: true,
                    rotation: part.rotation_factor * npc.rotation(),
                    pivot: (
                        center.0 + part.offset.0,
                        center.1 + part.offset.1,
                    ),
                });
            }
            // A rooted plant's stem is a chain of segments back to its anchor.
            if let Some(anchor) = npc.anchor() {
                // Each plant draws its own chain texture.
                let (stem, stem_width) = if kind == NpcType::AngryTrapper {
                    ("Chain14", 24.0)
                } else {
                    ("Chain4", 16.0)
                };
                let head = center;
                let (dx, dy) = (anchor.0 - head.0, anchor.1 - head.1);
                let total = (dx * dx + dy * dy).sqrt();
                if total > 1.0 {
                    let direction = (dx / total, dy / total);
                    let rotation = dy.atan2(dx) - std::f32::consts::FRAC_PI_2;
                    let mut covered = 0.0;
                    while covered + 12.0 < total {
                        let height = (total - 12.0 - covered).min(28.0);
                        let position = (
                            head.0 + direction.0 * (covered + height / 2.0),
                            head.1 + direction.1 * (covered + height / 2.0),
                        );
                        sprites.push(EntitySprite {
                            texture: SpriteKey::Misc(stem),
                            bounds: Rect::new(
                                position.0 - stem_width / 2.0,
                                position.1 - height / 2.0,
                                stem_width,
                                height,
                            ),
                            source: Some(Rect::new(0.0, 0.0, stem_width, 28.0)),
                            flip_x: false,
                            tint: self.lighting.tint(
                                (position.0 / TILE_SIZE).max(0.0) as usize,
                                (position.1 / TILE_SIZE).max(0.0) as usize,
                            ),
                            natural_size: false,
                            rotation,
                            pivot: position,
                        });
                        covered += height;
                    }
                }
            }
        }
        sprites
    }

    /// Projectiles with a verified sheet, rotated along their velocity.
    fn projectile_sprites(&self) -> Vec<EntitySprite> {
        let mut sprites = Vec::new();
        for projectile in &self.projectiles {
            let Some(sheet) = projectile_sprites::sprite(projectile.kind()) else {
                continue;
            };
            let bounds = projectile.bounds();
            let center = (
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            );
            let frame = (self.frames / 6) as u32;
            sprites.push(EntitySprite {
                texture: sheet.texture,
                bounds: Rect::new(center.0, center.1, 0.0, 0.0),
                source: Some(projectile_sprites::frame_rect(sheet, frame)),
                flip_x: false,
                tint: self.lighting.tint(
                    (center.0 / TILE_SIZE).max(0.0) as usize,
                    (center.1 / TILE_SIZE).max(0.0) as usize,
                ),
                natural_size: true,
                rotation: projectile_sprites::rotation(sheet, projectile.vx(), projectile.vy()),
                pivot: center,
            });
        }
        sprites
    }

    /// World items draw their real icon; unknown items keep the overlay.
    fn drop_sprites(&self) -> Vec<EntitySprite> {
        let mut sprites = Vec::new();
        for drop in &self.drops {
            let item = drop.item();
            let Some(icon) = self
                .item_registry
                .definition(item.item)
                .and_then(|definition| definition.icon)
            else {
                continue;
            };
            let bounds = drop.bounds();
            let center = (
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            );
            sprites.push(EntitySprite {
                texture: SpriteKey::Item(icon),
                bounds: Rect::new(center.0, center.1, 0.0, 0.0),
                source: None,
                flip_x: false,
                tint: self.lighting.tint(
                    (center.0 / TILE_SIZE).max(0.0) as usize,
                    (center.1 / TILE_SIZE).max(0.0) as usize,
                ),
                natural_size: true,
                rotation: 0.0,
                pivot: (0.0, 0.0),
            });
        }
        sprites
    }

    /// Clock and day/night label.
    fn clock_label(&self) -> TextOverlay {
        let fraction = terraria_core::time::day_fraction(self.world_time);
        let minutes = (fraction * 24.0 * 60.0) as u32;
        TextOverlay {
            text: format!(
                "{:02}:{:02} {}",
                (minutes / 60 + 4) % 24,
                minutes % 60,
                if terraria_core::time::is_night(self.world_time) {
                    "night"
                } else {
                    "day"
                }
            ),
            x: 12.0,
            y: 108.0,
            scale: 0.6,
            color: [0.7, 0.8, 1.0, 1.0],
        }
    }

    /// Event label drawn under the NPC counter.
    fn event_text(&self) -> Option<TextOverlay> {
        let event = self.event?;
        let label = match event.kind {
            terraria_net::event_status::EVENT_GOBLIN_INVASION
            | terraria_net::event_status::EVENT_PUMPKIN_MOON
            | terraria_net::event_status::EVENT_FROST_MOON
            | terraria_net::event_status::EVENT_PIRATE_INVASION
            | terraria_net::event_status::EVENT_MARTIAN_MADNESS => {
                let name = match event.kind {
                    terraria_net::event_status::EVENT_GOBLIN_INVASION => "Goblin Invasion",
                    terraria_net::event_status::EVENT_PUMPKIN_MOON => "Pumpkin Moon",
                    terraria_net::event_status::EVENT_PIRATE_INVASION => "Pirate Invasion",
                    terraria_net::event_status::EVENT_MARTIAN_MADNESS => "Martian Madness",
                    _ => "Frost Moon",
                };
                format!(
                    "{name} wave {}: {}/{}",
                    event.wave, event.kills, event.required
                )
            }
            terraria_net::event_status::EVENT_BLOOD_MOON => "Blood Moon".to_string(),
            terraria_net::event_status::EVENT_SOLAR_ECLIPSE => "Solar Eclipse".to_string(),
            _ => return None,
        };
        Some(TextOverlay {
            text: label,
            x: 12.0,
            y: 48.0,
            scale: 0.6,
            color: [1.0, 0.7, 0.5, 1.0],
        })
    }

    /// Equipment and buff labels above remote players.
    fn remote_text(&self) -> Vec<TextOverlay> {
        let mut text = Vec::new();
        for (slot, remote) in &self.remote_players {
            let mut parts: Vec<String> = Vec::new();
            if let Some((hp, max_hp)) = self.remote_health.get(slot) {
                parts.push(format!("HP {hp}/{max_hp}"));
            }
            if let Some(equip) = self.remote_equips.get(slot) {
                for index in 0..5 {
                    let item = equip.item(index);
                    if item == 0 {
                        continue;
                    }
                    parts.push(self.item_registry.definition(item).map_or_else(
                        || format!("Item {item}"),
                        |definition| definition.name.to_string(),
                    ));
                }
            }
            if let Some(buffs) = self.remote_buffs.get(slot) {
                let kinds: Vec<u8> = buffs.iter().map(|buff| buff.kind).collect();
                if let Some(label) = multiplayer::buff_label(&kinds) {
                    parts.push(label);
                }
            }
            if parts.is_empty() {
                continue;
            }
            let (x, y) = remote.position();
            let (screen_x, screen_y) = self.camera.world_to_screen(x, y - 18.0);
            text.push(TextOverlay {
                text: format!("P{slot}: {}", parts.join(", ")),
                x: screen_x,
                y: screen_y,
                scale: 0.45,
                color: [1.0, 1.0, 1.0, 1.0],
            });
        }
        text
    }

    /// World position of a carried torch's light, if one is selected.
    fn carried_light(&self) -> Option<(f32, f32)> {
        // Item 2 is the torch.
        (self.inventory.selected().map(|stack| stack.item) == Some(2)).then(|| self.player.center())
    }

    /// Boss health bar labels.
    fn boss_text(&self) -> Vec<TextOverlay> {
        let (viewport_width, viewport_height) = self.camera.viewport();
        boss_bar::boss_bars(&self.npcs, (viewport_width, viewport_height), 3)
            .into_iter()
            .map(|bar| TextOverlay {
                text: format!("{} {}/{}", bar.label, bar.life, bar.max_life),
                x: bar.bounds.x + 4.0,
                y: bar.bounds.y,
                scale: 0.5,
                color: [1.0, 1.0, 1.0, 1.0],
            })
            .collect()
    }

    /// Wire markers drawn while the wrench is selected.
    fn wire_overlays(&self) -> Vec<Overlay> {
        if self
            .inventory
            .selected()
            .and_then(|stack| interaction::wire_color(stack.item))
            .is_none()
        {
            return Vec::new();
        }
        let (viewport_width, viewport_height) = self.camera.viewport();
        let (start_x, start_y) = self.camera.screen_to_world(0.0, 0.0);
        let (end_x, end_y) = self.camera.screen_to_world(viewport_width, viewport_height);
        let min_x = (start_x / TILE_SIZE).floor().max(0.0) as usize;
        let min_y = (start_y / TILE_SIZE).floor().max(0.0) as usize;
        let max_x = (end_x / TILE_SIZE).ceil().max(0.0) as usize;
        let max_y = (end_y / TILE_SIZE).ceil().max(0.0) as usize;
        let mut overlays = Vec::new();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let Some(tile) = self.world.tile(x, y) else {
                    continue;
                };
                let wires = tile.wire_bits();
                if wires == 0 {
                    continue;
                }
                let (x0, y0) = self
                    .camera
                    .world_to_screen(x as f32 * TILE_SIZE, y as f32 * TILE_SIZE);
                let (x1, y1) = self
                    .camera
                    .world_to_screen((x as f32 + 1.0) * TILE_SIZE, (y as f32 + 1.0) * TILE_SIZE);
                let color = if wires & 1 != 0 {
                    [1.0, 0.2, 0.2, 0.8]
                } else if wires & 2 != 0 {
                    [0.2, 0.4, 1.0, 0.8]
                } else if wires & 4 != 0 {
                    [0.2, 1.0, 0.3, 0.8]
                } else {
                    [1.0, 1.0, 0.2, 0.8]
                };
                overlays.push(Overlay {
                    bounds: Rect::new(
                        x0 + 3.0,
                        y0 + 3.0,
                        (x1 - x0 - 6.0).max(1.0),
                        (y1 - y0 - 6.0).max(1.0),
                    ),
                    color,
                });
            }
        }
        overlays
    }

    /// Boss health bar backgrounds and fills.
    fn boss_overlays(&self) -> Vec<Overlay> {
        let (viewport_width, viewport_height) = self.camera.viewport();
        boss_bar::boss_bars(&self.npcs, (viewport_width, viewport_height), 3)
            .into_iter()
            .flat_map(|bar| {
                [
                    Overlay {
                        bounds: bar.bounds,
                        color: [0.05, 0.02, 0.02, 0.9],
                    },
                    Overlay {
                        bounds: bar.fill(),
                        color: [0.7, 0.1, 0.1, 1.0],
                    },
                ]
            })
            .collect()
    }

    /// Equipment panel labels.
    fn equipment_text(&self) -> Vec<TextOverlay> {
        if !self.open_equipment {
            return Vec::new();
        }
        let (panel, rows) = self.equipment_layout();
        let mut text = vec![TextOverlay {
            text: "Equipment (E)".to_string(),
            x: panel.x + 8.0,
            y: panel.y + 4.0,
            scale: 0.6,
            color: [1.0, 0.95, 0.7, 1.0],
        }];
        let names = ["Head", "Chest", "Legs", "Accessory 1", "Accessory 2"];
        let mut equipped: Vec<Option<ItemStack>> = self.player.armor().to_vec();
        equipped.extend(self.player.accessories());
        for (index, row) in rows.iter().enumerate() {
            let label = match equipped.get(index).copied().flatten() {
                Some(item) => self.item_registry.definition(item.item).map_or_else(
                    || format!("Item {}", item.item),
                    |definition| definition.name.to_string(),
                ),
                None => "empty".to_string(),
            };
            text.push(TextOverlay {
                text: format!(
                    "{}: {label} (click to remove)",
                    names.get(index).copied().unwrap_or("Slot")
                ),
                x: row.x + 4.0,
                y: row.y + 4.0,
                scale: 0.5,
                color: [1.0, 1.0, 1.0, 1.0],
            });
        }
        text.push(TextOverlay {
            text: format!("Defense {}", self.player.defense()),
            x: panel.x + 8.0,
            y: panel.y + panel.height - 20.0,
            scale: 0.55,
            color: [0.8, 0.9, 1.0, 1.0],
        });
        text
    }

    /// Buff labels drawn under the clock.
    fn buff_text(&self) -> Vec<TextOverlay> {
        self.player
            .buffs()
            .entries()
            .iter()
            .enumerate()
            .map(|(index, (kind, remaining))| TextOverlay {
                text: format!("{kind:?} {remaining:.0}s"),
                x: 12.0,
                y: 128.0 + index as f32 * 20.0,
                scale: 0.55,
                color: match kind {
                    BuffKind::Regeneration => [0.4, 1.0, 0.5, 1.0],
                    _ => [1.0, 0.5, 0.4, 1.0],
                },
            })
            .collect()
    }

    fn hud_text(&self) -> Vec<TextOverlay> {
        let mut text = vec![
            TextOverlay {
                text: format!(
                    "HP {}/{}  DEF {}",
                    self.player.life(),
                    self.player.max_life(),
                    self.player.defense()
                ),
                x: 12.0,
                y: 8.0,
                scale: 0.6,
                color: [1.0, 1.0, 1.0, 1.0],
            },
            TextOverlay {
                text: format!("NPC {}  Drops {}", self.npcs.len(), self.drops.len()),
                x: 12.0,
                y: 28.0,
                scale: 0.6,
                color: [1.0, 1.0, 1.0, 1.0],
            },
        ];
        text.push(self.clock_label());
        if let Some(event) = self.event_text() {
            text.push(event);
        }
        text.extend(self.buff_text());
        text.extend(self.equipment_text());
        text.extend(self.boss_text());
        text.extend(self.remote_text());
        if let Some((panel, _)) = self.chest_layout() {
            text.push(TextOverlay {
                text: "Chest".to_string(),
                x: panel.x + 8.0,
                y: panel.y + 4.0,
                scale: 0.6,
                color: [1.0, 0.95, 0.7, 1.0],
            });
        }
        text.extend(self.shop_text());
        text.extend(self.quest_text());
        if self.open_crafting {
            let (panel, rows) = self.crafting_layout();
            text.push(TextOverlay {
                text: "Crafting (C)".to_string(),
                x: panel.x + 8.0,
                y: panel.y + 4.0,
                scale: 0.6,
                color: [1.0, 0.95, 0.7, 1.0],
            });
            let available = self.available_recipes();
            for (index, row) in rows.iter().enumerate() {
                let Some(recipe) = available.get(index) else {
                    continue;
                };
                let label = self.recipe_label(recipe);
                text.push(TextOverlay {
                    text: label,
                    x: row.x + 30.0,
                    y: row.y + 4.0,
                    scale: 0.5,
                    color: [1.0, 1.0, 1.0, 1.0],
                });
            }
        }
        if let Some(host) = &self.embedded {
            text.push(TextOverlay {
                text: format!("Hosting {}", host.address()),
                x: 12.0,
                y: 88.0,
                scale: 0.6,
                color: [0.4, 0.9, 0.5, 1.0],
            });
        }
        if self.player.is_dead() {
            text.push(TextOverlay {
                text: format!(
                    "You were slain... respawn in {:.1}",
                    (RESPAWN_DELAY - self.respawn_timer).max(0.0)
                ),
                x: 12.0,
                y: 68.0,
                scale: 0.6,
                color: [1.0, 0.35, 0.3, 1.0],
            });
        }
        if let Some(stack) = self.inventory.selected()
            && let Some(definition) = self.item_registry.definition(stack.item)
        {
            text.push(TextOverlay {
                text: format!("{} x{}", definition.name, stack.stack),
                x: 12.0,
                y: 48.0,
                scale: 0.6,
                color: [1.0, 0.9, 0.5, 1.0],
            });
        }
        text
    }

    fn hotbar_layout(&self) -> (Rect, Vec<Rect>) {
        let (viewport_width, viewport_height) = self.camera.viewport();
        let slots = self.inventory.slots().len();
        let slot = 40.0;
        let gap = 4.0;
        let bar_width = slots as f32 * slot + (slots as f32 + 1.0) * gap;
        let bar_height = slot + 2.0 * gap;
        let x0 = (viewport_width - bar_width) / 2.0;
        let y0 = viewport_height - bar_height - 8.0;
        let slot_rects = (0..slots)
            .map(|index| Rect::new(x0 + gap + (slot + gap) * index as f32, y0 + gap, slot, slot))
            .collect();
        (Rect::new(x0, y0, bar_width, bar_height), slot_rects)
    }

    fn hud(&self) -> Vec<Overlay> {
        let (bar, slots) = self.hotbar_layout();
        let mut hud = vec![Overlay {
            bounds: bar,
            color: [0.03, 0.03, 0.05, 0.8],
        }];
        for (index, slot) in slots.iter().enumerate() {
            if index == self.inventory.selected_index() {
                hud.push(Overlay {
                    bounds: Rect::new(
                        slot.x - 2.0,
                        slot.y - 2.0,
                        slot.width + 4.0,
                        slot.height + 4.0,
                    ),
                    color: [0.95, 0.85, 0.3, 1.0],
                });
            }
            hud.push(Overlay {
                bounds: *slot,
                color: [0.12, 0.12, 0.16, 1.0],
            });
            if let Some(stack) = self.inventory.slots().get(index).copied().flatten() {
                let inner = slot.width * 0.55;
                hud.push(Overlay {
                    bounds: Rect::new(
                        slot.x + (slot.width - inner) / 2.0,
                        slot.y + (slot.height - inner) / 2.0,
                        inner,
                        inner,
                    ),
                    color: item_color(stack.item),
                });
            }
        }
        if let Some((panel, rows)) = self.shop_layout() {
            hud.push(Overlay {
                bounds: panel,
                color: [0.05, 0.05, 0.08, 0.9],
            });
            for row in &rows {
                let hovered =
                    Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0).intersects(row);
                hud.push(Overlay {
                    bounds: *row,
                    color: if hovered {
                        [0.26, 0.26, 0.34, 1.0]
                    } else {
                        [0.12, 0.12, 0.16, 1.0]
                    },
                });
            }
        }
        self.quest_hud(&mut hud);
        if let Some((panel, slots)) = self.chest_layout() {
            hud.push(Overlay {
                bounds: panel,
                color: [0.05, 0.05, 0.08, 0.9],
            });
            let chest = self.open_chest.and_then(|(x, y)| self.world.chest(x, y));
            for (index, slot) in slots.iter().enumerate() {
                let hovered = Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0).intersects(slot);
                hud.push(Overlay {
                    bounds: *slot,
                    color: if hovered {
                        [0.26, 0.26, 0.34, 1.0]
                    } else {
                        [0.12, 0.12, 0.16, 1.0]
                    },
                });
                if let Some(item) = chest.and_then(|chest| chest.item(index)) {
                    let inner = slot.width * 0.55;
                    hud.push(Overlay {
                        bounds: Rect::new(
                            slot.x + (slot.width - inner) / 2.0,
                            slot.y + (slot.height - inner) / 2.0,
                            inner,
                            inner,
                        ),
                        color: item_color(item.item),
                    });
                }
            }
        }
        if self.open_crafting {
            let (panel, rows) = self.crafting_layout();
            hud.extend(self.panel_overlays(panel, rows));
        }
        if self.open_equipment {
            let (panel, rows) = self.equipment_layout();
            hud.extend(self.panel_overlays(panel, rows));
        }
        hud.extend(self.boss_overlays());
        hud.extend(self.wire_overlays());
        hud.extend(self.minimap());
        hud.extend(self.full_map());
        hud
    }

    /// Fullscreen map: explored tiles centered on the player plus pan.
    fn full_map(&self) -> Vec<Overlay> {
        if !self.map_open {
            return Vec::new();
        }
        let (width, height) = self.camera.viewport();
        let scale = self.map_zoom;
        let half = (width / 2.0, height / 2.0);
        let player = (self.player.x() / TILE_SIZE, self.player.y() / TILE_SIZE);
        let center = (player.0 + self.map_pan.0, player.1 + self.map_pan.1);
        let mut overlays = vec![Overlay {
            bounds: Rect::new(0.0, 0.0, width, height),
            color: [0.02, 0.02, 0.04, 0.95],
        }];
        let tiles_x = (width / scale) as usize + 2;
        let tiles_y = (height / scale) as usize + 2;
        let start_x = (center.0 - tiles_x as f32 / 2.0).max(0.0) as usize;
        let start_y = (center.1 - tiles_y as f32 / 2.0).max(0.0) as usize;
        for ty in start_y..(start_y + tiles_y).min(self.map.height()) {
            for tx in start_x..(start_x + tiles_x).min(self.map.width()) {
                let Some(cell) = self.map.cell(tx, ty) else {
                    continue;
                };
                overlays.push(Overlay {
                    bounds: Rect::new(
                        half.0 + (tx as f32 - center.0) * scale,
                        half.1 + (ty as f32 - center.1) * scale,
                        scale,
                        scale,
                    ),
                    color: self.cell_color(cell, ty),
                });
            }
        }
        // The player sits at the view center.
        overlays.push(Overlay {
            bounds: Rect::new(half.0 - 2.0, half.1 - 2.0, 4.0, 4.0),
            color: [1.0, 0.95, 0.2, 1.0],
        });
        overlays
    }

    /// Writes the live map to `map_out`, if requested.
    fn save_map(&self) {
        let Some(path) = &self.map_out else {
            return;
        };
        match self.map.to_map_file(&self.world_name).write() {
            Ok(bytes) => {
                if let Err(err) = std::fs::write(path, bytes) {
                    eprintln!("failed to write {}: {err}", path.display());
                }
            }
            Err(err) => eprintln!("failed to encode map: {err}"),
        }
    }

    /// Records visible tiles on the map, within the per-tick budget.
    fn reveal_map(&mut self) {
        let range = self
            .camera
            .visible_tiles(self.world.width(), self.world.height());
        self.map.reveal(
            &self.world,
            &self.lighting,
            (range.min_x, range.min_y, range.max_x, range.max_y),
            1000,
        );
    }

    /// Loads a few block colors for the visible map window each tick.
    fn load_palette(&mut self) {
        const BUDGET: usize = 4;
        let range = self
            .camera
            .visible_tiles(self.world.width(), self.world.height());
        let mut loaded = 0;
        for y in range.min_y..=range.max_y {
            for x in range.min_x..=range.max_x {
                if loaded >= BUDGET {
                    return;
                }
                let Some(cell) = self.map.cell(x, y) else {
                    continue;
                };
                if cell.tile_type == 0 {
                    continue;
                }
                let wall = cell.is_wall();
                let known = if wall {
                    self.wall_palette.contains(cell.tile_type)
                } else {
                    self.palette.contains(cell.tile_type)
                };
                if known {
                    continue;
                }
                let prefix = if wall { "Wall" } else { "Tiles" };
                let path = format!("Images/{prefix}_{}.xnb", cell.tile_type);
                let color = match self.palette_cache.load(std::path::Path::new(&path)) {
                    Ok(asset) => match &*asset {
                        Asset::Texture(texture) => map::average_color(&texture.to_rgba8()),
                        _ => None,
                    },
                    Err(_) => None,
                };
                if wall {
                    self.wall_palette.insert(cell.tile_type, color);
                } else {
                    self.palette.insert(cell.tile_type, color);
                }
                loaded += 1;
            }
        }
    }

    /// Screen color of one map cell, using the texture palette when loaded.
    fn cell_color(&self, cell: map::MapCell, y: usize) -> [f32; 4] {
        let color = if cell.is_wall() {
            self.wall_palette.get(cell.tile_type)
        } else {
            self.palette.get(cell.tile_type)
        };
        let rgba = match color {
            Some(color) => {
                let light = u32::from(cell.light);
                let shaded = color
                    .map(|channel| u8::try_from(u32::from(channel) * light / 255).unwrap_or(0));
                [shaded[0], shaded[1], shaded[2], 255]
            }
            None => minimap::cell_rgba(cell.classification, cell.light, y, self.map.height()),
        };
        [
            f32::from(rgba[0]) / 255.0,
            f32::from(rgba[1]) / 255.0,
            f32::from(rgba[2]) / 255.0,
            1.0,
        ]
    }

    /// Screen-space textures for the HUD, such as the minimap frame.
    fn ui_sprites(&self) -> Vec<EntitySprite> {
        let (viewport_width, _) = self.camera.viewport();
        vec![EntitySprite {
            texture: SpriteKey::Misc("UI/Minimap/Default/MinimapFrame"),
            // Half scale: the 256x264 frame becomes 128x132 with its inner
            // area over the cell window at (viewport - 128, 20).
            bounds: Rect::new(viewport_width - 136.0, 8.0, 128.0, 132.0),
            source: None,
            flip_x: false,
            tint: [1.0; 4],
            natural_size: false,
            rotation: 0.0,
            pivot: (0.0, 0.0),
        }]
    }

    /// Minimap panel: explored tiles around the player, top right.
    fn minimap(&self) -> Vec<Overlay> {
        const SCALE: f32 = 2.0;
        const TILES_X: usize = 56;
        const TILES_Y: usize = 54;
        let (viewport_width, _) = self.camera.viewport();
        // Half-scale MinimapFrame: its inner area is the cell window.
        let origin_x = viewport_width - 128.0;
        let origin_y = 20.0;
        let mut overlays = vec![Overlay {
            bounds: Rect::new(
                origin_x,
                origin_y,
                TILES_X as f32 * SCALE,
                TILES_Y as f32 * SCALE,
            ),
            color: [0.0, 0.0, 0.0, 0.5],
        }];
        let start_x =
            ((self.player.x() / TILE_SIZE) as isize - TILES_X as isize / 2).max(0) as usize;
        let start_y =
            ((self.player.y() / TILE_SIZE) as isize - TILES_Y as isize / 2).max(0) as usize;
        for ty in 0..TILES_Y {
            for tx in 0..TILES_X {
                let Some(cell) = self.map.cell(start_x + tx, start_y + ty) else {
                    continue;
                };
                overlays.push(Overlay {
                    bounds: Rect::new(
                        origin_x + tx as f32 * SCALE,
                        origin_y + ty as f32 * SCALE,
                        SCALE,
                        SCALE,
                    ),
                    color: self.cell_color(cell, start_y + ty),
                });
            }
        }
        // Player and NPC markers sit on top of the explored cells.
        let window = (start_x, start_y);
        let origin = (origin_x, origin_y);
        let player_tile = (
            (self.player.x() / TILE_SIZE).max(0.0) as usize,
            (self.player.y() / TILE_SIZE).max(0.0) as usize,
        );
        if let Some(bounds) = map::window_rect(window, player_tile, origin, SCALE, SCALE * 1.5) {
            overlays.push(Overlay {
                bounds,
                color: [1.0, 0.95, 0.2, 1.0],
            });
        }
        for npc in &self.npcs {
            let tile = (
                (npc.x() / TILE_SIZE).max(0.0) as usize,
                (npc.y() / TILE_SIZE).max(0.0) as usize,
            );
            let color = if npc.boss_phase().is_some() {
                [0.8, 0.2, 0.9, 1.0]
            } else {
                [0.9, 0.25, 0.25, 1.0]
            };
            if let Some(bounds) = map::window_rect(window, tile, origin, SCALE, SCALE) {
                overlays.push(Overlay { bounds, color });
            }
        }
        overlays
    }

    /// Background and row overlays for an open list panel.
    fn panel_overlays(&self, panel: Rect, rows: Vec<Rect>) -> Vec<Overlay> {
        let mut overlays = vec![Overlay {
            bounds: panel,
            color: [0.05, 0.05, 0.08, 0.9],
        }];
        for row in rows {
            let hovered = Rect::new(self.cursor.0, self.cursor.1, 1.0, 1.0).intersects(&row);
            overlays.push(Overlay {
                bounds: row,
                color: if hovered {
                    [0.26, 0.26, 0.34, 1.0]
                } else {
                    [0.12, 0.12, 0.16, 1.0]
                },
            });
        }
        overlays
    }

    fn hud_icons(&self) -> Vec<ItemIcon> {
        let (_, slots) = self.hotbar_layout();
        let mut icons = Vec::new();
        for (index, slot) in slots.iter().enumerate() {
            let Some(stack) = self.inventory.slots().get(index).copied().flatten() else {
                continue;
            };
            let Some(definition) = self.item_registry.definition(stack.item) else {
                continue;
            };
            if let Some(texture_id) = definition.icon {
                icons.push(ItemIcon {
                    texture_id,
                    bounds: *slot,
                });
            }
        }
        if let Some((_, slots)) = self.chest_layout() {
            let chest = self.open_chest.and_then(|(x, y)| self.world.chest(x, y));
            for (index, slot) in slots.iter().enumerate() {
                let Some(item) = chest.and_then(|chest| chest.item(index)) else {
                    continue;
                };
                let Some(definition) = self.item_registry.definition(item.item) else {
                    continue;
                };
                if let Some(texture_id) = definition.icon {
                    icons.push(ItemIcon {
                        texture_id,
                        bounds: *slot,
                    });
                }
            }
        }
        if self.open_crafting {
            let (_, rows) = self.crafting_layout();
            let available = self.available_recipes();
            for (index, row) in rows.iter().enumerate() {
                let Some(recipe) = available.get(index) else {
                    continue;
                };
                let Some(definition) = self.item_registry.definition(recipe.output.item) else {
                    continue;
                };
                if let Some(texture_id) = definition.icon {
                    icons.push(ItemIcon {
                        texture_id,
                        bounds: Rect::new(
                            row.x + 2.0,
                            row.y + 2.0,
                            row.height - 4.0,
                            row.height - 4.0,
                        ),
                    });
                }
            }
        }
        icons
    }
}

fn load_sound(install: &TerrariaInstall, file: &str) -> Option<Sound> {
    let path = install.content_dir().join("Sounds").join(file);
    let xnb = Xnb::from_path(path).ok()?;
    let effect = xnb.sound_effect().ok()?;
    Sound::from_effect(&effect).ok()
}

fn load_music(
    install: &TerrariaInstall,
    music_volume: f32,
) -> Option<(Arc<Sound>, usize, usize, String, f32, f32)> {
    let name = "Music_1";
    let cues = CueMap::open(&install.content_dir().join("Sound Bank.xsb")).ok()?;
    let wave = cues.wave_for(name)?;
    let mut bank = WaveBank::open(&install.content_dir().join("Wave Bank.xwb")).ok()?;
    let entry = *bank.entry(wave)?;
    let sound = bank.decode(wave).ok()?;
    let loop_start = entry.loop_start as usize;
    let loop_end = loop_start + entry.loop_length as usize;
    let settings = XgsSettings::open(&install.content_dir().join("TerrariaMusic.xgs")).ok();
    let category_volume = settings
        .as_ref()
        .and_then(|settings| settings.volume("Music"))
        .unwrap_or(1.0);
    let rpc_gain = settings
        .as_ref()
        .and_then(|settings| settings.volume_rpc_gain(music_volume))
        .unwrap_or(1.0);
    Some((
        Arc::new(sound),
        loop_start,
        loop_end,
        format!("{name} (wave {wave})"),
        category_volume,
        rpc_gain,
    ))
}

fn item_color(id: u16) -> [f32; 4] {
    match id {
        1 => [0.85, 0.65, 0.2, 1.0],
        2 => [0.95, 0.6, 0.15, 1.0],
        3 => [0.4, 0.9, 0.4, 1.0],
        4 => [0.5, 0.4, 0.9, 1.0],
        _ => [0.6, 0.6, 0.6, 1.0],
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("Terraria-RS")
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_visible(self.screenshot.is_none());
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(err) => {
                eprintln!("failed to create window: {err}");
                event_loop.exit();
                return;
            }
        };
        let size = window.inner_size();
        self.camera.set_viewport(size.width, size.height);
        let catalog = match AssetCatalog::scan(&self.install) {
            Ok(catalog) => catalog,
            Err(err) => {
                eprintln!("failed to scan assets: {err}");
                event_loop.exit();
                return;
            }
        };
        match Renderer::new(window.clone(), AssetCache::new(catalog)) {
            Ok(mut renderer) => {
                renderer.set_tree_styles(self.tree_styles.clone());
                self.renderer = Some(renderer);
            }
            Err(err) => {
                eprintln!("failed to create renderer: {err}");
                event_loop.exit();
                return;
            }
        }
        self.window = Some(window);
        self.init_audio();

        if let Some(path) = self.screenshot.take() {
            if let Some(ticks) = self.ticks.take() {
                self.advance_ticks(ticks);
            }
            self.save_map();
            let overlays = if self.no_hud || self.no_entities {
                Vec::new()
            } else {
                self.overlays()
            };
            let sprites = if self.no_entities {
                Vec::new()
            } else {
                self.entity_sprites()
            };
            let (ui, icons, text) = if self.no_hud {
                (Vec::new(), Vec::new(), Vec::new())
            } else {
                (self.hud(), self.hud_icons(), self.hud_text())
            };
            let carried_light = self.carried_light();
            let ui_sprites = if self.no_hud { Vec::new() } else { self.ui_sprites() };
            let Some(renderer) = &mut self.renderer else {
                event_loop.exit();
                return;
            };
            renderer.set_sky_color(sky::sky_color(self.world_time));
            renderer.set_sky_gradient(sky::sky_gradient(self.world_time));
            renderer.set_background_tint(sky::background_tint(self.world_time));
            renderer.set_star_alpha(sky::star_alpha(self.world_time));
            renderer.set_cloud_tint(sky::cloud_tint(self.world_time));
            renderer.set_rain(self.rain_intensity, self.world_time, self.wind);
            match renderer.screenshot(
                &self.world,
                &self.camera,
                &overlays,
                &sprites,
                &ui_sprites,
                &ui,
                &icons,
                &text,
                &self.lighting,
                carried_light,
                &path,
            ) {
                Ok(()) => println!(
                    "screenshot: {} ({} draw calls)",
                    path.display(),
                    renderer.last_draw_calls()
                ),
                Err(err) => eprintln!("screenshot failed: {err}"),
            }
            event_loop.exit();
        }
    }

    // One exhaustive event dispatch; splitting it per event would scatter the
    // window state machine.
    #[allow(clippy::too_many_lines)]
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self
            .window
            .as_ref()
            .is_some_and(|window| window.id() != window_id)
        {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.save_map();
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                self.camera.set_viewport(size.width, size.height);
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                let overlays = self.overlays();
                let sprites = self.entity_sprites();
                let ui_sprites = self.ui_sprites();
                let ui = self.hud();
                let icons = self.hud_icons();
                let text = self.hud_text();
                let carried_light = self.carried_light();
                let Some(renderer) = &mut self.renderer else {
                    return;
                };
                renderer.set_sky_color(sky::sky_color(self.world_time));
                renderer.set_sky_gradient(sky::sky_gradient(self.world_time));
                renderer.set_background_tint(sky::background_tint(self.world_time));
                renderer.set_star_alpha(sky::star_alpha(self.world_time));
                renderer.set_cloud_tint(sky::cloud_tint(self.world_time));
                renderer.set_rain(self.rain_intensity, self.world_time, self.wind);
                if let Err(err) = renderer.render(
                    &self.world,
                    &self.camera,
                    &overlays,
                    &sprites,
                    &ui_sprites,
                    &ui,
                    &icons,
                    &text,
                    &self.lighting,
                    carried_light,
                ) {
                    eprintln!("render error: {err}");
                    event_loop.exit();
                    return;
                }
                self.frames += 1;
                if self.max_frames.is_some_and(|max| self.frames >= max) {
                    let (world_textures, world_missing) = renderer.texture_stats();
                    let (item_icons, item_missing) = renderer.item_texture_stats();
                    println!(
                        "rendered {} frames ({} world textures, {} item icons, {} missing, {} draw calls)",
                        self.frames,
                        world_textures,
                        item_icons,
                        world_missing + item_missing,
                        renderer.last_draw_calls()
                    );
                    event_loop.exit();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if event.state == ElementState::Pressed && code == KeyCode::Escape {
                    if std::mem::take(&mut self.map_open) {
                        return;
                    }
                    if self.open_shop.is_some() {
                        self.close_shop();
                        return;
                    }
                    if self.open_quest.take().is_some() {
                        return;
                    }
                    if self.open_chest.take().is_none()
                        && !std::mem::take(&mut self.open_crafting)
                        && !std::mem::take(&mut self.open_equipment)
                    {
                        event_loop.exit();
                    }
                    return;
                }
                if event.state == ElementState::Pressed && code == KeyCode::KeyM {
                    self.map_open = !self.map_open;
                }
                if event.state == ElementState::Pressed && self.map_open {
                    match code {
                        KeyCode::Equal | KeyCode::NumpadAdd => {
                            self.map_zoom = (self.map_zoom * 1.25).min(24.0);
                        }
                        KeyCode::Minus | KeyCode::NumpadSubtract => {
                            self.map_zoom = (self.map_zoom / 1.25).max(2.0);
                        }
                        KeyCode::ArrowLeft => self.map_pan.0 = (self.map_pan.0 - 4.0).max(-200.0),
                        KeyCode::ArrowRight => self.map_pan.0 = (self.map_pan.0 + 4.0).min(200.0),
                        KeyCode::ArrowUp => self.map_pan.1 = (self.map_pan.1 - 4.0).max(-200.0),
                        KeyCode::ArrowDown => self.map_pan.1 = (self.map_pan.1 + 4.0).min(200.0),
                        _ => {}
                    }
                }
                if event.state == ElementState::Pressed && code == KeyCode::KeyC {
                    self.open_crafting = !self.open_crafting;
                    if self.open_crafting {
                        self.open_chest = None;
                        self.open_equipment = false;
                    }
                }
                if event.state == ElementState::Pressed && code == KeyCode::KeyE {
                    self.open_equipment = !self.open_equipment;
                    if self.open_equipment {
                        self.open_chest = None;
                        self.open_crafting = false;
                    }
                }
                if event.state == ElementState::Pressed {
                    let slot = match code {
                        KeyCode::Digit1 => Some(0),
                        KeyCode::Digit2 => Some(1),
                        KeyCode::Digit3 => Some(2),
                        KeyCode::Digit4 => Some(3),
                        KeyCode::Digit5 => Some(4),
                        KeyCode::Digit6 => Some(5),
                        KeyCode::Digit7 => Some(6),
                        KeyCode::Digit8 => Some(7),
                        KeyCode::Digit9 => Some(8),
                        KeyCode::Digit0 => Some(9),
                        _ => None,
                    };
                    if let Some(slot) = slot {
                        self.inventory.select(slot);
                    }
                    self.keys.insert(code);
                } else {
                    self.keys.remove(&code);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => {
                        if pressed
                            && (self.click_chest_panel()
                                || self.click_shop_panel()
                                || self.click_quest_panel()
                                || self.click_crafting_panel()
                                || self.click_equipment_panel())
                        {
                            self.mouse_left = false;
                        } else {
                            self.mouse_left = pressed;
                        }
                    }
                    MouseButton::Right => self.mouse_right = pressed,
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as f32, position.y as f32);
            }
            WindowEvent::Focused(false) => {
                self.keys.clear();
                self.mouse_left = false;
                self.mouse_right = false;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let factor = match delta {
                    MouseScrollDelta::LineDelta(_, y) => 1.1f32.powf(y),
                    MouseScrollDelta::PixelDelta(position) => 1.0 + position.y as f32 * 0.002,
                };
                self.camera.zoom_by(factor);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        self.update_game();
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
