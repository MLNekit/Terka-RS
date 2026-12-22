//! `terraria-client`: renders a saved Terraria world in a window.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use terraria_assets::TerrariaInstall;
use terraria_client::app;
use terraria_client::loader;
use terraria_world::generation::WorldGenConfig;

// Independent mode and capture switches; grouping them would hide intent.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Parser)]
#[command(name = "terraria-client", version, about = "Terraria-RS client")]
struct Cli {
    /// World file to load.
    #[arg(long, conflicts_with = "generate")]
    world: Option<PathBuf>,
    /// Generate a world from this seed instead of loading a save.
    #[arg(long, conflicts_with = "world")]
    generate: Option<u64>,
    /// Terraria installation (defaults to `TERRARIA_DIR`).
    #[arg(long)]
    install: Option<PathBuf>,
    /// Exit after this many rendered frames (useful for smoke tests).
    #[arg(long)]
    frames: Option<u64>,
    /// Render one offscreen frame to this PNG instead of showing a window.
    #[arg(long)]
    screenshot: Option<PathBuf>,
    /// Run this many fixed simulation ticks before the screenshot.
    #[arg(long)]
    ticks: Option<u64>,
    /// Hide the HUD, overlays, icons and text (for parity captures).
    #[arg(long)]
    no_hud: bool,
    /// Hide entities (player, NPCs, items, projectiles) for parity captures.
    #[arg(long)]
    no_entities: bool,
    /// Initial camera zoom (1.0 = one world pixel per screen pixel).
    #[arg(long)]
    zoom: Option<f32>,
    /// Override the time of day as a fraction of the cycle (0.75 = midnight).
    #[arg(long)]
    time: Option<f32>,
    /// Override the rain intensity (0..1) for testing.
    #[arg(long)]
    rain: Option<f32>,
    /// Override the item-use animation phase (0..1, 1 = just used) for testing.
    #[arg(long)]
    item_animation: Option<f32>,
    /// Spawn one projectile of this kind id near the player for captures.
    #[arg(long)]
    spawn_projectile: Option<u16>,
    /// Inventory slot to select at start.
    #[arg(long)]
    selected_slot: Option<usize>,
    /// Spawn one NPC of this kind id near the player for captures.
    #[arg(long)]
    spawn_npc: Option<u16>,
    /// Load explored map cells from this .map file.
    #[arg(long)]
    map_in: Option<PathBuf>,
    /// Write the live map to this .map file.
    #[arg(long)]
    map_out: Option<PathBuf>,
    /// Open the fullscreen map at start.
    #[arg(long)]
    map_open: bool,
    /// Music volume input (0..1) fed through the XGS Volume RPC.
    #[arg(long, default_value_t = 1.0)]
    music_volume: f32,
    /// Connect to a Terraria-RS server (host:port) and mirror its state.
    #[arg(long, conflicts_with = "host")]
    connect: Option<String>,
    /// Host an embedded authoritative server and connect to it.
    #[arg(long, conflicts_with = "connect")]
    host: bool,
    /// Write the edited world (tiles and chests) to this `.wld` path on exit.
    #[arg(long)]
    save_edits: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let loaded = match (cli.world.as_deref(), cli.generate) {
        (Some(path), None) => match loader::load_with_time(path, cli.time) {
            Ok(loaded) => loaded,
            Err(err) => {
                eprintln!("failed to load {}: {err}", path.display());
                return ExitCode::FAILURE;
            }
        },
        (None, Some(seed)) => match loader::generate_world(WorldGenConfig {
            seed,
            ..WorldGenConfig::default()
        }) {
            Ok(loaded) => loaded,
            Err(err) => {
                eprintln!("failed to generate seed {seed}: {err}");
                return ExitCode::FAILURE;
            }
        },
        _ => {
            eprintln!("specify exactly one of --world <path> or --generate <seed>");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "loaded {} ({}x{}), spawn ({}, {})",
        loaded.name,
        loaded.world.width(),
        loaded.world.height(),
        loaded.spawn_x,
        loaded.spawn_y
    );
    let install = match TerrariaInstall::discover(cli.install) {
        Ok(install) => install,
        Err(err) => {
            eprintln!("failed to locate Terraria installation: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = app::run(
        loaded,
        install,
        app::ClientOptions {
            max_frames: cli.frames,
            screenshot: cli.screenshot,
            zoom: cli.zoom,
            music_volume: cli.music_volume,
            connect: cli.connect,
            host: cli.host,
            save_edits: cli.save_edits,
            ticks: cli.ticks,
            no_hud: cli.no_hud,
            no_entities: cli.no_entities,
            rain: cli.rain,
            item_animation: cli.item_animation,
            spawn_projectile: cli.spawn_projectile,
            selected_slot: cli.selected_slot,
            spawn_npc: cli.spawn_npc,
            map_in: cli.map_in,
            map_out: cli.map_out,
            map_open: cli.map_open,
        },
    ) {
        eprintln!("client error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
