//! Authoritative simulation tests.

#![allow(clippy::too_many_lines)]

use terraria_core::{LiquidKind, Tile};
use terraria_entities::buffs::BuffKind;
use terraria_entities::collision::TileRegistry;
use terraria_entities::drop::ItemDrop;
use terraria_entities::item::{ItemDefinition, ItemRegistry, ItemStack};
use terraria_entities::npc::{Npc, NpcType};
use terraria_entities::player::Player;
use terraria_entities::projectile::{Projectile, ProjectileType};
use terraria_net::npc_sync::NpcSync;
use terraria_server::GameState;
use terraria_server::game::{Biome, Weather};
use terraria_world::world::World;

const DT: f32 = 1.0 / 60.0;
const TILE: f32 = 16.0;

fn world_with_floor() -> World {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            5,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    world
}

fn state() -> GameState {
    GameState::new(world_with_floor(), TileRegistry::new(true))
}

/// Returns the `index`-th worm segment (0 = closest to the head).
#[test]
fn killing_the_wall_of_flesh_enters_hardmode() {
    let mut game = state();
    let mut boss = Npc::wall_of_flesh(50, 100.0, 100.0);
    boss.take_damage(i32::MAX);
    assert!(!boss.active());
    game.add_npc(boss);
    assert!(!game.hardmode());
    game.tick(DT);
    assert!(game.hardmode());
}

#[test]
fn hardmode_gates_hardmode_enemies() {
    let mut game = state();
    assert!(!game.hardmode());
    let table = [NpcType::Slime, NpcType::Wraith, NpcType::DarkCaster];
    assert_eq!(
        game.allowed_spawns(&table),
        vec![NpcType::Slime, NpcType::DarkCaster]
    );
    game.set_hardmode(true);
    assert!(game.hardmode());
    assert_eq!(
        game.allowed_spawns(&table),
        vec![NpcType::Slime, NpcType::Wraith, NpcType::DarkCaster]
    );
    assert!(terraria_server::game::requires_hardmode(NpcType::Wraith));
    assert!(!terraria_server::game::requires_hardmode(
        NpcType::DarkCaster
    ));
}

#[test]
fn weather_cycles_deterministically() {
    let mut weather = Weather::new(7);
    assert!(!weather.is_raining());
    assert_eq!(weather.intensity(), 0.0);
    let mut saw_rain = false;
    let mut max_intensity = 0.0f32;
    for _ in 0..3600 {
        weather.tick(1.0);
        saw_rain |= weather.is_raining();
        max_intensity = max_intensity.max(weather.intensity());
    }
    assert!(saw_rain);
    assert!(max_intensity > 0.0);
    assert!((0.0..=1.0).contains(&max_intensity));
    // The same seed replays the same sequence.
    let mut other = Weather::new(7);
    for _ in 0..3600 {
        other.tick(1.0);
    }
    assert_eq!(other.intensity(), weather.intensity());
}

#[test]
fn the_game_advances_its_weather() {
    let mut game = state();
    for _ in 0..800 {
        game.tick(0.25);
    }
    assert!(game.weather().intensity() > 0.0);
}

fn segment_at(index: usize, head_type: u16, game: &GameState) -> Option<(f32, f32)> {
    let head = game.npcs().iter().find(|npc| npc.id() == head_type)?;
    let (head_x, head_y) = (head.x(), head.y());
    let mut segments: Vec<(f32, f32)> = game
        .npcs()
        .iter()
        .filter(|npc| npc.id() == 10)
        .map(|npc| (npc.x(), npc.y()))
        .collect();
    segments.sort_by(|a, b| {
        let da = (a.0 - head_x).powi(2) + (a.1 - head_y).powi(2);
        let db = (b.0 - head_x).powi(2) + (b.1 - head_y).powi(2);
        da.total_cmp(&db)
    });
    segments.get(index).copied()
}

#[test]
fn spawning_is_off_by_default() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    for _ in 0..(60 * 10) {
        game.tick(DT);
    }
    assert!(game.npcs().is_empty());
}

#[test]
fn spawning_adds_enemies_near_the_player() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(!game.npcs().is_empty());
    for npc in game.npcs() {
        assert!(npc.x() >= 0.0);
        assert!(npc.y() >= 0.0);
    }
}

#[test]
fn spawning_respects_the_npc_cap() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    for _ in 0..100 {
        game.add_npc(Npc::slime(2, 10.0, 10.0));
    }
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert_eq!(game.npcs().len(), 100);
}

#[test]
fn no_ground_means_no_spawn() {
    let world = World::new(30, 15).unwrap();
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 100.0));
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(game.npcs().is_empty());
}

#[test]
fn spawned_enemies_are_not_inside_blocks() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(!game.npcs().is_empty());
    for npc in game.npcs() {
        let top = usize::try_from((npc.y() / TILE) as i32).unwrap();
        let bottom = usize::try_from(((npc.y() + npc.height() - 1.0) / TILE) as i32).unwrap();
        let left = usize::try_from((npc.x() / TILE) as i32).unwrap();
        let right = usize::try_from(((npc.x() + npc.width() - 1.0) / TILE) as i32).unwrap();
        for ty in top..=bottom {
            for tx in left..=right {
                assert!(
                    !game.world().tile(tx, ty).unwrap().is_active(),
                    "spawned inside a block at ({tx}, {ty})"
                );
            }
        }
    }
}

#[test]
fn underground_spawns_use_the_underground_table() {
    let mut world = World::new(30, 30).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            20,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 20.0 * TILE - 42.0));
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(!game.npcs().is_empty());
    // The underground roster, including Giant Worm segments.
    for npc in game.npcs() {
        assert!(
            matches!(
                npc.id(),
                2 | 7
                    | 43
                    | 94
                    | 95
                    | 96
                    | 98
                    | 99
                    | 100
                    | 101
                    | 103
                    | 104
                    | 105
                    | 106
                    | 107
                    | 108
                    | 109
                    | 110
                    | 111
                    | 112
                    | 113
                    | 114
                    | 116
                    | 117
                    | 118
                    | 119
                    | 120
                    | 121
                    | 122
                    | 123
                    | 124
                    | 125
                    | 126
                    | 127
                    | 128
                    | 129
                    | 130
                    | 132
                    | 133
                    | 134
                    | 135
                    | 136
                    | 140
                    | 141
                    | 142
                    | 143
                    | 145
                    | 146
                    | 147
                    | 148
                    | 149
                    | 150
                    | 151
                    | 152
                    | 153
                    | 154
                    | 155
                    | 156
                    | 157
                    | 158
                    | 159
                    | 160
                    | 161
                    | 162
                    | 163
                    | 164
                    | 165
                    | 166
                    | 167
                    | 168
                    | 169
                    | 170
                    | 171
                    | 172
                    | 173
                    | 174
                    | 175
                    | 176
                    | 177
                    | 178
                    | 179
                    | 180
                    | 181
                    | 182
                    | 183
                    | 184
                    | 185
                    | 186
                    | 187
                    | 188
                    | 189
                    | 190
                    | 191
                    | 192
                    | 193
                    | 194
                    | 195
                    | 196
                    | 197
                    | 198
                    | 199
                    | 200
                    | 201
                    | 202
                    | 203
                    | 204
                    | 205
                    | 206
                    | 207
                    | 208
                    | 209
                    | 210
                    | 211
                    | 212
                    | 213
                    | 214
                    | 215
                    | 216
                    | 217
                    | 218
                    | 219
                    | 220
                    | 222
                    | 223
                    | 225
                    | 226
                    | 229
                    | 240
                    | 241
                    | 242
                    | 243
                    | 245
                    | 246
                    | 247
                    | 248
                    | 249
                    | 250
                    | 251
                    | 252
                    | 254
                    | 255
                    | 256
                    | 257
                    | 259
                    | 260
                    | 261
                    | 262
                    | 265
                    | 266
                    | 267
                    | 268
                    | 276
                    | 279
                    | 280
                    | 282
                    | 285
                    | 286
                    | 287
                    | 301
                    | 302
                    | 326
                    | 328
            ),
            "unexpected type {}",
            npc.id()
        );
        if let Some(kind) = NpcType::from_id(npc.id()) {
            assert!(
                !terraria_server::game::requires_hardmode(kind),
                "hardmode enemy {} spawned before Hardmode",
                kind.name()
            );
        }
    }
}

#[test]
fn night_spawns_night_enemies() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_time(90.0);
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(!game.npcs().is_empty());
    for npc in game.npcs() {
        assert!(
            matches!(npc.id(), 3 | 41 | 97 | 277),
            "unexpected type {}",
            npc.id()
        );
    }
}

#[test]
fn day_spawns_day_enemies() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(!game.npcs().is_empty());
    assert_eq!(game.biome(), Biome::Forest);
    for npc in game.npcs() {
        assert!(
            matches!(npc.id(), 2 | 137 | 284 | 362 | 363),
            "unexpected type {}",
            npc.id()
        );
    }
}

#[test]
fn desert_biome_is_detected_from_sand() {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            5,
            Tile {
                active: true,
                block: 53,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    assert_eq!(game.biome(), Biome::Desert);
}

#[test]
fn desert_spawns_desert_enemies() {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            5,
            Tile {
                active: true,
                block: 53,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(!game.npcs().is_empty());
    for npc in game.npcs() {
        assert!(
            matches!(npc.id(), 2 | 42 | 102),
            "unexpected type {}",
            npc.id()
        );
    }
}

#[test]
fn snow_biome_is_detected_from_snow() {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            5,
            Tile {
                active: true,
                block: 147,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    assert_eq!(game.biome(), Biome::Snow);
}

#[test]
fn jungle_biome_is_detected_from_jungle_grass() {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            5,
            Tile {
                active: true,
                block: 60,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    assert_eq!(game.biome(), Biome::Jungle);
}

#[test]
fn snow_spawns_snow_enemies() {
    let mut world = World::new(30, 15).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            5,
            Tile {
                active: true,
                block: 147,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_spawning(true);
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(!game.npcs().is_empty());
    for npc in game.npcs() {
        assert!(matches!(npc.id(), 2 | 91), "unexpected type {}", npc.id());
    }
}

#[test]
fn depth_overrides_the_desert_biome() {
    let mut world = World::new(30, 30).unwrap();
    for x in 0..30 {
        world.set_tile(
            x,
            20,
            Tile {
                active: true,
                block: 53,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 20.0 * TILE - 42.0));
    assert_eq!(game.biome(), Biome::Underground);
}

#[test]
fn slime_moves_toward_the_player() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    let slime = game.add_npc(Npc::slime(2, 50.0, 5.0 * TILE - 18.0));
    let start = game.npcs()[slime].x();
    for _ in 0..120 {
        game.tick(DT);
    }
    assert!(game.npcs()[slime].x() > start + 20.0);
}

#[test]
fn contact_damages_the_player() {
    let mut game = state();
    game.add_player(0, Player::new(100.0, 100.0));
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    game.tick(DT);
    assert!(game.player(0).unwrap().life() < 100);
}

#[test]
fn projectile_kills_an_npc() {
    let mut game = state();
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 50));
    game.tick(DT);
    assert!(game.npcs().is_empty());
}

#[test]
fn player_settles_on_the_floor() {
    let mut game = state();
    game.add_player(0, Player::new(100.0, 0.0));
    for _ in 0..180 {
        game.tick(DT);
    }
    let player = game.player(0).unwrap();
    assert!(player.on_ground());
    assert!(player.y() + player.height() <= 5.0 * TILE + 0.01);
}

#[test]
fn npc_snapshot_roundtrips() {
    let mut game = state();
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    let snapshots = game.npc_snapshots();
    assert_eq!(snapshots.len(), 1);
    let parsed = NpcSync::parse(&snapshots[0].to_frame()).unwrap();
    assert_eq!(parsed.npc_id, 1);
    assert_eq!(parsed.net_id, 2);
    assert_eq!(parsed.x, 100.0);
}

#[test]
fn npc_snapshots_use_unique_network_ids() {
    let mut game = state();
    game.add_npc(Npc::slime(2, 0.0, 0.0));
    game.add_npc(Npc::slime(2, 40.0, 0.0));
    let snapshots = game.npc_snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_ne!(snapshots[0].npc_id, snapshots[1].npc_id);
    assert_eq!(snapshots[0].net_id, 2);
    assert_eq!(snapshots[1].net_id, 2);
}

#[test]
fn npc_death_spawns_loot() {
    let mut game = state();
    game.add_npc(Npc::slime(2, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 50));
    game.tick(DT);
    assert!(game.npcs().is_empty());
    assert_eq!(game.drops().len(), 1);
    assert_eq!(game.drops()[0].item().item, 3);
    let snapshots = game.item_snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].net_id, 3);
}

#[test]
fn a_sand_ball_arcs_down_and_leaves_sand() {
    let mut world = World::new(60, 30).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            20,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    // A platform holds the player high above the antlion, inside its
    // shooting cone.
    // The platform stays to the right of the player so it does not block the
    // antlion's line of sight (tile coordinates, the world is 60 tiles wide).
    for x in 27..30 {
        world.set_tile(
            x,
            5,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::Antlion.spawn(300.0, 20.0 * TILE - 24.0));
    for _ in 0..(60 * 8) {
        game.tick(DT);
    }
    let sand = (0..game.world().height()).any(|y| {
        (0..game.world().width()).any(|x| {
            game.world()
                .tile(x, y)
                .is_some_and(|tile| tile.is_active() && tile.block == 53)
        })
    });
    assert!(sand, "no sand was placed");
}

#[test]
fn a_skeleton_archer_shoots_an_arrow() {
    let mut game = state();
    game.add_player(0, Player::new(600.0, 80.0));
    game.add_npc(NpcType::SkeletonArcher.spawn(100.0, 80.0));
    for _ in 0..45 {
        game.tick(DT);
    }
    let arrow = game
        .hazards()
        .iter()
        .find(|hazard| hazard.damage == 70)
        .expect("no arrow hazard");
    assert!(arrow.vx > 0.0, "arrow flies away from the archer");
}

#[test]
fn a_goblin_archer_shoots_a_wooden_arrow() {
    let mut game = state();
    game.add_player(0, Player::new(600.0, 80.0));
    game.add_npc(NpcType::GoblinArcher.spawn(100.0, 80.0));
    for _ in 0..45 {
        game.tick(DT);
    }
    let arrow = game
        .hazards()
        .iter()
        .find(|hazard| hazard.damage == 22)
        .expect("no wooden arrow hazard");
    assert!(arrow.vx > 0.0, "arrow flies away from the archer");
}

#[test]
fn a_snow_balla_throws_a_snowball() {
    let mut world = World::new(60, 30).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            25,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(600.0, 20.0 * TILE - 42.0));
    game.add_npc(NpcType::SnowBalla.spawn(100.0, 20.0 * TILE - 40.0));
    let mut snowball = None;
    for _ in 0..120 {
        game.tick(DT);
        // The snowball arcs down, so it can hit the ground before the end.
        if let Some(hazard) = game.hazards().iter().find(|hazard| hazard.damage == 70) {
            snowball = Some(hazard.vx);
            break;
        }
    }
    let vx = snowball.expect("no snowball hazard");
    assert!(vx > 0.0, "snowball flies away from the snowman");
}

#[test]
fn a_snowman_gangsta_shoots_horizontally() {
    let mut game = state();
    game.add_player(0, Player::new(600.0, 80.0));
    game.add_npc(NpcType::SnowmanGangsta.spawn(100.0, 80.0));
    for _ in 0..45 {
        game.tick(DT);
    }
    let bullet = game
        .hazards()
        .iter()
        .find(|hazard| hazard.damage == 50)
        .expect("no snowman bullet hazard");
    assert!(bullet.vx > 0.0, "bullet flies away from the snowman");
    assert_eq!(bullet.vy, 0.0, "bullet is fired horizontally");
}

#[test]
fn a_scutlix_spawns_with_its_gunner_and_stays_mounted() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    let index = game.add_npc(NpcType::Scutlix.spawn(100.0, 5.0 * TILE - 40.0));
    assert_eq!(game.npcs().len(), 2);
    let mount_net = game.npcs()[index].net_id();
    let rider_net = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == NpcType::ScutlixGunner.id())
        .unwrap()
        .net_id();
    for _ in 0..30 {
        game.tick(DT);
    }
    let mount = game
        .npcs()
        .iter()
        .find(|npc| npc.net_id() == mount_net)
        .unwrap();
    let rider = game
        .npcs()
        .iter()
        .find(|npc| npc.net_id() == rider_net)
        .unwrap();
    let expected = mount.x() + (mount.width() - rider.width()) / 2.0;
    assert!((rider.x() - expected).abs() < 0.01);
    assert!((rider.y() - (mount.y() - rider.height())).abs() < 0.01);
}

#[test]
fn killing_a_mount_frees_its_gunner() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    let index = game.add_npc(NpcType::Scutlix.spawn(100.0, 5.0 * TILE - 40.0));
    let mount_net = game.npcs()[index].net_id();
    for _ in 0..10 {
        game.tick(DT);
    }
    let mount = game
        .npcs()
        .iter()
        .find(|npc| npc.net_id() == mount_net)
        .unwrap();
    let (hit_x, hit_y) = (
        mount.x() + mount.width() / 2.0,
        mount.y() + mount.height() / 2.0,
    );
    game.add_projectile(Projectile::new(hit_x, hit_y, 0.0, 0.0, 100_000));
    game.tick(DT);
    assert!(
        !game.npcs().iter().any(|npc| npc.net_id() == mount_net),
        "mount survived"
    );
    let rider = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == NpcType::ScutlixGunner.id())
        .expect("gunner died with its mount")
        .net_id();
    let start = game
        .npcs()
        .iter()
        .find(|npc| npc.net_id() == rider)
        .unwrap()
        .x();
    for _ in 0..30 {
        game.tick(DT);
    }
    let moved = game
        .npcs()
        .iter()
        .find(|npc| npc.net_id() == rider)
        .map(Npc::x)
        .expect("gunner vanished");
    assert!(
        (moved - start).abs() > 1.0,
        "gunner did not move on its own"
    );
}

#[test]
fn a_martian_engineer_builds_a_tesla_turret() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::MartianEngineer.spawn(100.0, 5.0 * TILE - 40.0));
    let mut built = false;
    for _ in 0..600 {
        game.tick(DT);
        if game
            .npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::TeslaTurret.id())
        {
            built = true;
            break;
        }
    }
    assert!(built, "engineer built no turret");
}

#[test]
fn a_martian_probe_escape_starts_martian_madness() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::MartianProbe.spawn(300.0, 20.0));
    for _ in 0..(60 * 5) {
        game.tick(DT);
    }
    assert!(
        game.invasion().is_some(),
        "no invasion after the probe escaped"
    );
    assert!(
        !game
            .npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::MartianProbe.id()),
        "probe did not disappear"
    );
}

#[test]
fn a_dead_pirate_captain_leaves_a_curse() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    let captain = NpcType::PirateCaptain.spawn(300.0, 5.0 * TILE - 40.0);
    let (x, y) = (
        captain.x() + captain.width() / 2.0,
        captain.y() + captain.height() / 2.0,
    );
    game.add_npc(captain);
    game.add_projectile(Projectile::new(x, y, 0.0, 0.0, 100_000));
    game.tick(DT);
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::PiratesCurse.id()),
        "no pirate's curse spawned"
    );
}

#[test]
fn a_star_cell_splits_into_minis() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    let cell = NpcType::StarCell.spawn(300.0, 5.0 * TILE - 40.0);
    let (x, y) = (
        cell.x() + cell.width() / 2.0,
        cell.y() + cell.height() / 2.0,
    );
    game.add_npc(cell);
    game.add_projectile(Projectile::new(x, y, 0.0, 0.0, 100_000));
    game.tick(DT);
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::MiniStarCell.id()),
        "no mini star cell"
    );
}

#[test]
fn a_dark_caster_casts_a_water_sphere() {
    let mut game = state();
    game.add_player(0, Player::new(400.0, 60.0));
    game.add_npc(NpcType::DarkCaster.spawn(100.0, 60.0));
    for _ in 0..90 {
        game.tick(DT);
    }
    let sphere = game
        .hazards()
        .iter()
        .find(|hazard| hazard.damage == 20)
        .expect("no water sphere hazard");
    assert!(sphere.vx > 0.0, "sphere flies away from the caster");
}

#[test]
fn a_necromancer_casts_a_shadow_beam() {
    let mut game = state();
    game.add_player(0, Player::new(400.0, 60.0));
    game.add_npc(NpcType::Necromancer.spawn(100.0, 60.0));
    let mut beam = None;
    for _ in 0..200 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::ShadowBeam)
        {
            beam = Some(*hazard);
            break;
        }
    }
    let beam = beam.expect("no shadow beam hazard");
    assert_eq!(beam.damage, 60);
    assert_eq!(beam.debuff.map(|(kind, _)| kind), Some(BuffKind::Slow));
}

#[test]
fn a_hoplite_throws_a_javelin() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::Hoplite.spawn(100.0, 5.0 * TILE - 40.0));
    let mut javelin = None;
    for _ in 0..300 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::Javelin)
        {
            javelin = Some(*hazard);
            break;
        }
    }
    let javelin = javelin.expect("no javelin hazard");
    assert_eq!(javelin.damage, 18);
}

#[test]
fn a_giant_cursed_skull_casts_shadowflames() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 60.0));
    game.add_npc(NpcType::GiantCursedSkull.spawn(100.0, 60.0));
    let mut flame = None;
    for _ in 0..200 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::Shadowflame)
        {
            flame = Some(*hazard);
            break;
        }
    }
    let flame = flame.expect("no shadowflame hazard");
    assert_eq!(flame.damage, 50);
    assert_eq!(flame.debuff.map(|(kind, _)| kind), Some(BuffKind::Cursed));
}

#[test]
fn a_tactical_skeleton_fires_a_fan() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::TacticalSkeleton.spawn(100.0, 5.0 * TILE - 40.0));
    let mut most = 0;
    for _ in 0..300 {
        game.tick(DT);
        let bullets = game
            .hazards()
            .iter()
            .filter(|hazard| hazard.kind == ProjectileType::DeadeyeBullet)
            .count();
        most = most.max(bullets);
        if most >= 4 {
            break;
        }
    }
    assert!(most >= 4, "only {most} bullets");
}

#[test]
fn a_rune_wizard_casts_a_rune_blast() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 60.0));
    game.add_npc(NpcType::RuneWizard.spawn(100.0, 60.0));
    let mut blast = None;
    for _ in 0..400 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::RuneBlast)
        {
            blast = Some(*hazard);
            break;
        }
    }
    let blast = blast.expect("no rune blast hazard");
    assert_eq!(blast.damage, 80);
}

#[test]
fn a_skeleton_sniper_fires_a_bullet() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::SkeletonSniper.spawn(100.0, 5.0 * TILE - 40.0));
    let mut bullet = None;
    for _ in 0..300 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::SniperBullet)
        {
            bullet = Some(*hazard);
            break;
        }
    }
    let bullet = bullet.expect("no sniper bullet hazard");
    assert_eq!(bullet.damage, 200);
}

#[test]
fn a_skeleton_commando_fires_a_rocket() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::SkeletonCommando.spawn(100.0, 5.0 * TILE - 40.0));
    let mut rocket = None;
    for _ in 0..300 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::Rocket)
        {
            rocket = Some(*hazard);
            break;
        }
    }
    let rocket = rocket.expect("no rocket hazard");
    assert_eq!(rocket.damage, 120);
}

#[test]
fn a_ragged_caster_casts_lost_souls() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::RaggedCaster.spawn(100.0, 5.0 * TILE - 40.0));
    let mut soul = None;
    for _ in 0..400 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::LostSoul)
        {
            soul = Some(*hazard);
            break;
        }
    }
    let soul = soul.expect("no lost soul hazard");
    assert_eq!(soul.damage, 80);
    assert_eq!(soul.debuff.map(|(kind, _)| kind), Some(BuffKind::Blackout));
}

#[test]
fn a_sand_elemental_summons_ancient_storms() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::SandElemental.spawn(100.0, 0.0));
    let mut most = 0;
    for _ in 0..300 {
        game.tick(DT);
        let storms = game
            .hazards()
            .iter()
            .filter(|hazard| hazard.kind == ProjectileType::AncientStorm)
            .count();
        most = most.max(storms);
        if most >= 3 {
            break;
        }
    }
    assert!(most >= 3, "only {most} storms");
}

#[test]
fn an_ice_golem_fires_a_frost_beam() {
    let mut world = World::new(60, 30).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            20,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(300.0, 20.0 * TILE - 42.0));
    game.add_npc(NpcType::IceGolem.spawn(100.0, 20.0 * TILE - 126.0));
    let mut beam = None;
    for _ in 0..300 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::FrostBeam)
        {
            beam = Some(*hazard);
            break;
        }
    }
    let beam = beam.expect("no frost beam hazard");
    assert_eq!(beam.damage, 64);
    assert_eq!(beam.debuff.map(|(kind, _)| kind), Some(BuffKind::Chilled));
}

#[test]
fn a_desert_spirit_casts_a_curse() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::DesertSpirit.spawn(100.0, 5.0 * TILE - 40.0));
    let mut curse = None;
    for _ in 0..400 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::DesertCurse)
        {
            curse = Some(*hazard);
            break;
        }
    }
    let curse = curse.expect("no desert curse hazard");
    assert_eq!(curse.damage, 60);
}

#[test]
fn a_diabolist_casts_an_inferno_bolt() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::DiabolistRed.spawn(100.0, 5.0 * TILE - 40.0));
    let mut bolt = None;
    for _ in 0..300 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::InfernoBolt)
        {
            bolt = Some(*hazard);
            break;
        }
    }
    let bolt = bolt.expect("no inferno bolt hazard");
    assert_eq!(bolt.damage, 80);
    assert_eq!(bolt.debuff.map(|(kind, _)| kind), Some(BuffKind::OnFire));
}

#[test]
fn a_paladin_throws_its_hammer() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::Paladin.spawn(100.0, 5.0 * TILE - 62.0));
    let mut hammer = None;
    for _ in 0..300 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::PaladinsHammer)
        {
            hammer = Some(*hazard);
            break;
        }
    }
    let hammer = hammer.expect("no hammer hazard");
    assert_eq!(hammer.damage, 120);
}

#[test]
fn an_ice_elemental_casts_a_frost_blast() {
    let mut game = state();
    game.add_player(0, Player::new(300.0, 5.0 * TILE - 42.0));
    game.add_npc(NpcType::IceElemental.spawn(100.0, 5.0 * TILE - 54.0));
    let mut blast = None;
    for _ in 0..300 {
        game.tick(DT);
        if let Some(hazard) = game
            .hazards()
            .iter()
            .find(|hazard| hazard.kind == ProjectileType::FrostBlast)
        {
            blast = Some(*hazard);
            break;
        }
    }
    let blast = blast.expect("no frost blast hazard");
    assert_eq!(blast.damage, 90);
}

#[test]
fn a_shadow_beam_ricochets_off_walls() {
    let mut world = World::new(60, 30).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            20,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    for y in 0..20 {
        world.set_tile(
            20,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(400.0, 20.0 * TILE - 42.0));
    game.add_npc(NpcType::Necromancer.spawn(100.0, 20.0 * TILE - 40.0));
    let mut reflected = false;
    for _ in 0..400 {
        game.tick(DT);
        if game
            .hazards()
            .iter()
            .any(|hazard| hazard.kind == ProjectileType::ShadowBeam && hazard.vx < 0.0)
        {
            reflected = true;
            break;
        }
    }
    assert!(reflected, "the beam did not reflect");
}

#[test]
fn a_skeleton_opens_a_closed_door() {
    let mut world = World::new(60, 12).unwrap();
    for x in 0..world.width() {
        world.set_tile(
            x,
            10,
            Tile {
                active: true,
                block: 1,
                ..Tile::default()
            },
        );
    }
    for (row, frame_y) in [(7, 0), (8, 18), (9, 36)] {
        world.set_tile(
            20,
            row,
            Tile {
                active: true,
                block: 10,
                frame_y,
                ..Tile::default()
            },
        );
    }
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(500.0, 10.0 * TILE - 42.0));
    game.add_npc(Npc::skeleton(1, 100.0, 10.0 * TILE - 40.0));
    for _ in 0..900 {
        game.tick(DT);
    }
    let tile = game.world().tile(20, 8).unwrap();
    assert!(tile.is_active());
    assert_eq!(tile.block, 11, "door was not opened");
    // Both columns of the open panel are published to clients.
    assert_eq!(game.take_tile_edits().len(), 6);
}

#[test]
fn far_enemies_despawn_but_bosses_stay() {
    let mut game = state();
    game.add_player(0, Player::new(100.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::slime(2, 200.0, 100.0));
    game.add_npc(Npc::slime(2, 5000.0, 100.0));
    game.add_npc(Npc::eye_of_cthulhu(4, 5000.0, 100.0));
    game.tick(DT);
    assert!(game.npcs().iter().any(|npc| npc.x() < 1000.0));
    assert!(
        !game
            .npcs()
            .iter()
            .any(|npc| npc.x() > 4000.0 && npc.boss_phase().is_none())
    );
    assert!(game.npcs().iter().any(|npc| npc.boss_phase().is_some()));
}

#[test]
fn boss_reaches_phase_two_after_damage() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 150));
    game.tick(DT);
    game.tick(DT);
    assert!(game.npcs().iter().any(|npc| npc.boss_phase() == Some(2)));
}

#[test]
fn player_input_moves_the_server_player() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_player_input(
        0,
        terraria_entities::player::Input {
            right: true,
            ..terraria_entities::player::Input::default()
        },
    );
    let start = game.player(0).unwrap().x();
    for _ in 0..30 {
        game.tick(DT);
    }
    assert!(game.player(0).unwrap().x() > start + 10.0);
}

#[test]
fn items_are_picked_up_by_players() {
    let mut game = state();
    game.set_item_registry(ItemRegistry::from_definitions(vec![ItemDefinition {
        id: 3,
        name: "Gel",
        max_stack: 99,
        icon: None,
        weapon: None,
    }]));
    game.add_player(0, Player::new(100.0, 5.0 * TILE - 42.0));
    game.add_drop(ItemDrop::new(
        ItemStack { item: 3, stack: 5 },
        100.0,
        5.0 * TILE - 16.0,
    ));
    for _ in 0..40 {
        game.tick(DT);
    }
    assert!(game.drops().is_empty());
    let total: i32 = game
        .inventory(0)
        .unwrap()
        .slots()
        .iter()
        .flatten()
        .map(|stack| i32::from(stack.stack))
        .sum();
    assert_eq!(total, 5);
}

#[test]
fn drops_expire() {
    let mut game = state();
    game.add_drop(ItemDrop::new(ItemStack { item: 3, stack: 1 }, 100.0, 100.0).with_lifetime(0.1));
    game.tick(0.2);
    assert!(game.drops().is_empty());
}

#[test]
fn boss_drops_multiple_items() {
    let mut game = state();
    game.add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 500));
    game.tick(DT);
    assert!(game.npcs().is_empty());
    assert_eq!(game.drops().len(), 2);
    let ids: Vec<u16> = game.drops().iter().map(|drop| drop.item().item).collect();
    assert!(ids.contains(&3));
    assert!(ids.contains(&4));
}

#[test]
fn phase_two_boss_summons_servants() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 150));
    game.tick(DT);
    game.tick(DT);
    let before = game.npcs().len();
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert!(game.npcs().len() > before);
}

#[test]
fn king_slime_summons_slimes() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::king_slime(5, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 1001));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert!(game.npcs().iter().any(|npc| npc.id() == 2));
}

#[test]
fn boss_hazard_damages_the_player() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 150));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    let hazard = *game.hazards().first().unwrap();
    game.player_mut(0).unwrap().set_position(hazard.x, hazard.y);
    let before = game.player(0).unwrap().life();
    game.tick(DT);
    assert!(game.player(0).unwrap().life() < before);
}

#[test]
fn eye_of_cthulhu_fires_a_three_shot_spread() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::eye_of_cthulhu(4, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 150));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 3);
}

#[test]
fn king_slime_fires_a_radial_burst() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::king_slime(5, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 1001));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 8);
}

#[test]
fn skeletron_prime_fires_a_ring_and_arm_lasers() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::skeletron_prime(67, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 3000));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    // 8 rays from the head plus one aimed laser from each of the 4 arms.
    assert_eq!(game.hazards().len(), 12);
}

#[test]
fn retinazer_fires_a_paired_laser() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::retinazer(68, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 5000));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 2);
}

#[test]
fn spazmatism_fires_a_five_flame_fan() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::spazmatism(69, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 5000));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 5);
}

#[test]
fn lunatic_cultist_fires_a_bolt_spread() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::lunatic_cultist(70, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 2000));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 4);
}

#[test]
fn deerclops_fires_an_ice_ring() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::deerclops(71, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 3000));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 6);
}

#[test]
fn martian_saucer_drops_three_bombs() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::martian_saucer(72, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 3500));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 3);
}

#[test]
fn blood_moon_ends_at_dawn() {
    let mut game = state();
    game.set_time(90.0); // night
    game.start_blood_moon();
    game.tick(DT);
    assert!(game.blood_moon());
    game.set_time(10.0); // day
    game.tick(DT);
    assert!(!game.blood_moon());
}

#[test]
fn blood_moon_spawns_more_enemies() {
    let mut calm = state();
    calm.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    calm.set_time(90.0);
    calm.set_spawning(true);
    let mut haunted = state();
    haunted.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    haunted.set_time(90.0);
    haunted.set_spawning(true);
    haunted.start_blood_moon();
    for _ in 0..(9 * 60) {
        calm.tick(DT);
        haunted.tick(DT);
    }
    assert!(
        haunted.npcs().len() > calm.npcs().len(),
        "calm {} vs haunted {}",
        calm.npcs().len(),
        haunted.npcs().len()
    );
}

#[test]
fn blood_moon_spawns_its_own_enemies() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_time(90.0);
    game.set_spawning(true);
    game.start_blood_moon();
    for _ in 0..(12 * 60) {
        game.tick(DT);
    }
    let allowed = [
        NpcType::BloodZombie.id(),
        NpcType::Drippler.id(),
        NpcType::DemonEye.id(),
        NpcType::Clown.id(),
        NpcType::ZombieMerman.id(),
        NpcType::WanderingEyeFish.id(),
    ];
    let ids: Vec<u16> = game.npcs().iter().map(Npc::id).collect();
    assert_ne!(ids.len(), 0);
    assert!(ids.iter().all(|id| allowed.contains(id)), "{ids:?}");
    assert!(
        ids.contains(&NpcType::BloodZombie.id()) || ids.contains(&NpcType::Drippler.id()),
        "{ids:?}"
    );
}

#[test]
fn solar_eclipse_ends_at_dusk() {
    let mut game = state();
    game.set_time(10.0); // day
    game.start_solar_eclipse();
    game.tick(DT);
    assert!(game.solar_eclipse());
    game.set_time(90.0); // night
    game.tick(DT);
    assert!(!game.solar_eclipse());
}

#[test]
fn solar_eclipse_spawns_its_own_enemies() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.set_time(10.0);
    game.set_spawning(true);
    game.start_solar_eclipse();
    for _ in 0..(12 * 60) {
        game.tick(DT);
    }
    let allowed = [
        NpcType::Mothron.id(),
        NpcType::Vampire.id(),
        NpcType::Frankenstein.id(),
        NpcType::SwampThing.id(),
    ];
    let ids: Vec<u16> = game.npcs().iter().map(Npc::id).collect();
    assert_ne!(ids.len(), 0);
    assert!(ids.iter().all(|id| allowed.contains(id)), "{ids:?}");
}

#[test]
fn pumpking_spirals_between_volleys() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::pumpking(79, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 1500));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 10);
    let first = game.hazards()[0];
    let first_angle = first.vy.atan2(first.vx);
    for _ in 0..181 {
        game.tick(DT);
    }
    // The newest ten hazards are the second volley.
    let hazards = game.hazards();
    let second = hazards[hazards.len() - 10];
    let second_angle = second.vy.atan2(second.vx);
    assert!(
        (second_angle - first_angle).abs() > 0.1,
        "{first_angle} vs {second_angle}"
    );
}

#[test]
fn pumpkin_moon_spawns_pumpking_from_wave_three() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.start_pumpkin_moon();
    let mut guard = 0;
    while game.invasion().map_or(0, |invasion| invasion.wave) < 3 {
        guard += 1;
        assert!(guard < 20, "Pumpkin Moon did not advance");
        let invasion = game.invasion().unwrap();
        let remaining = invasion.required - invasion.kills;
        for index in 0..remaining {
            let x = 100.0 + f32::from(index) * 40.0;
            game.add_npc(Npc::scarecrow(NpcType::Scarecrow.id(), x, 20.0));
            game.add_projectile(Projectile::new(x, 20.0, 0.0, 0.0, 100_000));
        }
        game.tick(DT);
    }
    for _ in 0..120 {
        game.tick(DT);
    }
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::Pumpking.id())
    );
}

#[test]
fn pumpkin_moon_spawns_its_enemy_set() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.start_pumpkin_moon();
    for _ in 0..(12 * 60) {
        game.tick(DT);
    }
    let allowed = [
        NpcType::Scarecrow.id(),
        NpcType::Hellhound.id(),
        NpcType::Poltergeist.id(),
        NpcType::Pumpking.id(),
    ];
    let ids: Vec<u16> = game.npcs().iter().map(Npc::id).collect();
    assert_ne!(ids.len(), 0);
    assert!(ids.iter().all(|id| allowed.contains(id)), "{ids:?}");
}

#[test]
fn frost_moon_spawns_ice_queen_from_wave_three() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.start_frost_moon();
    let mut guard = 0;
    while game.invasion().map_or(0, |invasion| invasion.wave) < 3 {
        guard += 1;
        assert!(guard < 20, "Frost Moon did not advance");
        let invasion = game.invasion().unwrap();
        let remaining = invasion.required - invasion.kills;
        for index in 0..remaining {
            let x = 100.0 + f32::from(index) * 40.0;
            game.add_npc(Npc::gingerbread_man(NpcType::GingerbreadMan.id(), x, 20.0));
            game.add_projectile(Projectile::new(x, 20.0, 0.0, 0.0, 100_000));
        }
        game.tick(DT);
    }
    for _ in 0..120 {
        game.tick(DT);
    }
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::IceQueen.id())
    );
}

#[test]
fn pirate_invasion_spawns_flying_dutchman_from_wave_three() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.start_pirate_invasion();
    let mut guard = 0;
    while game.invasion().map_or(0, |invasion| invasion.wave) < 3 {
        guard += 1;
        assert!(guard < 20, "Pirate Invasion did not advance");
        let invasion = game.invasion().unwrap();
        let remaining = invasion.required - invasion.kills;
        for index in 0..remaining {
            let x = 100.0 + f32::from(index) * 40.0;
            game.add_npc(Npc::pirate_deckhand(NpcType::PirateDeckhand.id(), x, 20.0));
            game.add_projectile(Projectile::new(x, 20.0, 0.0, 0.0, 100_000));
        }
        game.tick(DT);
    }
    for _ in 0..120 {
        game.tick(DT);
    }
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::FlyingDutchman.id())
    );
}

#[test]
fn a_wired_plate_fires_a_dart_trap() {
    let mut game = state();
    let wire = Tile {
        flags: 1 << 17,
        ..Tile::default()
    };
    game.world_mut().set_tile(
        3,
        4,
        Tile {
            active: true,
            block: 135,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    for x in 4..8 {
        game.world_mut().set_tile(x, 4, wire);
    }
    game.world_mut().set_tile(
        8,
        4,
        Tile {
            active: true,
            block: 137,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    game.add_player(0, Player::new(3.0 * TILE, 5.0 * TILE - 42.0));
    game.tick(DT);
    assert_eq!(game.hazards().len(), 1);
    let dart = game.hazards()[0];
    assert!(dart.vx < 0.0, "dart flies toward the player: {}", dart.vx);
    // The plate has a cooldown.
    game.tick(DT);
    assert_eq!(game.hazards().len(), 1);
}

#[test]
fn a_wired_timer_fires_the_trap_every_second() {
    let mut world = world_with_floor();
    let wire = Tile {
        flags: 1 << 17,
        ..Tile::default()
    };
    // 1 second timer wired to a dart trap.
    world.set_tile(
        5,
        4,
        Tile {
            active: true,
            block: 144,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    for x in 6..8 {
        world.set_tile(x, 4, wire);
    }
    world.set_tile(
        8,
        4,
        Tile {
            active: true,
            block: 137,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    let mut game = GameState::new(world, TileRegistry::new(true));
    for _ in 0..61 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 1);
    for _ in 0..60 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 2);
}

#[test]
fn a_lever_fires_a_wired_trap() {
    let mut game = state();
    let wire = Tile {
        flags: 1 << 17,
        ..Tile::default()
    };
    game.world_mut().set_tile(
        3,
        4,
        Tile {
            active: true,
            block: 132,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    for x in 4..8 {
        game.world_mut().set_tile(x, 4, wire);
    }
    game.world_mut().set_tile(
        8,
        4,
        Tile {
            active: true,
            block: 137,
            flags: 1 << 17,
            ..Tile::default()
        },
    );
    assert!(game.toggle_wire(3, 4));
    assert_eq!(game.hazards().len(), 1);
    assert!(!game.toggle_wire(9, 9), "no lever there");
}

#[test]
fn an_unwired_plate_does_nothing() {
    let mut game = state();
    game.world_mut().set_tile(
        3,
        4,
        Tile {
            active: true,
            block: 135,
            ..Tile::default()
        },
    );
    game.add_player(0, Player::new(3.0 * TILE, 5.0 * TILE - 42.0));
    game.tick(DT);
    assert_eq!(game.hazards().len(), 0);
}

#[test]
fn martian_madness_spawns_the_saucer_from_wave_three() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.start_martian_madness();
    let mut guard = 0;
    while game.invasion().map_or(0, |invasion| invasion.wave) < 3 {
        guard += 1;
        assert!(guard < 20, "Martian Madness did not advance");
        let invasion = game.invasion().unwrap();
        let remaining = invasion.required - invasion.kills;
        for index in 0..remaining {
            let x = 100.0 + f32::from(index) * 40.0;
            game.add_npc(Npc::martian_drone(NpcType::MartianDrone.id(), x, 20.0));
            game.add_projectile(Projectile::new(x, 20.0, 0.0, 0.0, 100_000));
        }
        game.tick(DT);
    }
    for _ in 0..120 {
        game.tick(DT);
    }
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::MartianSaucer.id())
    );
}

#[test]
fn everscream_alternates_ring_and_spread() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::everscream(90, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 1500));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    // First volley: an eight-ray ornament ring.
    assert_eq!(game.hazards().len(), 8);
    for _ in 0..181 {
        game.tick(DT);
    }
    // Second volley: a three-shot needle spread (no player, so aimed right).
    assert_eq!(game.hazards().len(), 11);
}

#[test]
fn invasion_spawns_goblins() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.start_invasion();
    for _ in 0..120 {
        game.tick(DT);
    }
    assert!(
        game.npcs().iter().any(|npc| matches!(
            NpcType::from_id(npc.id()),
            Some(
                NpcType::Goblin
                    | NpcType::GoblinSorcerer
                    | NpcType::GoblinWarlock
                    | NpcType::GoblinArcher
            )
        )),
        "no goblin invasion enemy spawned"
    );
}

#[test]
fn invasion_waves_advance_with_kills() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.start_invasion();
    let mut guard = 0;
    while game.invasion().is_some() {
        guard += 1;
        assert!(guard < 20, "invasion never finished");
        let invasion = game.invasion().unwrap();
        let remaining = invasion.required - invasion.kills;
        for index in 0..remaining {
            let x = 100.0 + f32::from(index) * 40.0;
            game.add_npc(Npc::goblin(NpcType::Goblin.id(), x, 20.0));
            game.add_projectile(Projectile::new(x, 20.0, 0.0, 0.0, 100_000));
        }
        game.tick(DT);
    }
    // Finishing the invasion drops its reward near the player.
    assert!(game.drops().iter().any(|drop| drop.item().item == 12));
}

#[test]
fn skeletron_prime_spawns_four_orbiting_arms() {
    let mut game = state();
    game.add_npc(Npc::skeletron_prime(67, 100.0, 100.0));
    let arms = |game: &GameState| -> Vec<(f32, f32)> {
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::PrimeArm.id())
            .map(|npc| (npc.x(), npc.y()))
            .collect()
    };
    assert_eq!(arms(&game).len(), 4);
    let before = arms(&game);
    game.tick(DT);
    let after = arms(&game);
    assert_eq!(after.len(), 4);
    assert!(before != after, "arms orbit the head");
}

#[test]
fn prime_arms_die_with_the_head() {
    let mut game = state();
    game.add_npc(Npc::skeletron_prime(67, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 100_000));
    game.tick(DT);
    game.tick(DT);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::PrimeArm.id())
            .count(),
        0
    );
}

#[test]
fn queen_bee_fires_a_five_shot_fan() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::queen_bee(6, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 601));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 5);
}

#[test]
fn queen_bee_summons_bats() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::queen_bee(6, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 601));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert!(game.npcs().iter().any(|npc| npc.id() == 7));
}

#[test]
fn skeletron_fires_a_skull_spread() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::skeletron(8, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 2201));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 3);
}

#[test]
fn skeletron_does_not_summon_servants() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::skeletron(8, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 2201));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert_eq!(game.npcs().len(), 1);
}

#[test]
fn worm_segments_trail_behind_the_head() {
    let mut game = state();
    game.add_eater_of_worlds(100.0, 100.0, 3);
    for _ in 0..10 {
        game.tick(DT);
    }
    let head = game.npcs().iter().find(|npc| npc.id() == 9).unwrap();
    let (head_x, head_y) = (head.x(), head.y());
    let mut distances: Vec<f32> = game
        .npcs()
        .iter()
        .filter(|npc| npc.id() == 10)
        .map(|npc| {
            let dx = npc.x() - head_x;
            let dy = npc.y() - head_y;
            (dx * dx + dy * dy).sqrt()
        })
        .collect();
    assert_eq!(distances.len(), 3);
    distances.sort_by(f32::total_cmp);
    for (index, distance) in distances.iter().enumerate() {
        let expected = f32::from(u8::try_from(index + 1).unwrap()) * 20.0;
        assert!(
            (distance - expected).abs() < 0.1,
            "{distance} != {expected}"
        );
    }
}

#[test]
fn eater_of_worlds_fires_a_radial_burst() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::eater_of_worlds(9, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 751));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 6);
}

#[test]
fn worm_segments_die_with_the_head() {
    let mut game = state();
    game.add_eater_of_worlds(100.0, 100.0, 3);
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 5000));
    game.tick(DT);
    game.tick(DT);
    assert!(!game.npcs().iter().any(|npc| npc.id() == 10));
}

#[test]
fn segment_damage_comes_from_the_shared_pool() {
    let mut game = state();
    game.add_eater_of_worlds(100.0, 100.0, 3);
    game.tick(DT);
    let head_before = game.npcs().iter().find(|npc| npc.id() == 9).unwrap().life();
    let (x, y) = segment_at(1, 9, &game).unwrap();
    game.add_projectile(Projectile::new(x, y, 0.0, 0.0, 500));
    game.tick(DT);
    let head_after = game.npcs().iter().find(|npc| npc.id() == 9).unwrap().life();
    assert!(head_after < head_before, "{head_after} !< {head_before}");
}

#[test]
fn worm_splits_when_a_segment_dies() {
    let mut game = state();
    game.add_eater_of_worlds(100.0, 100.0, 3);
    game.tick(DT);
    let (x, y) = segment_at(1, 9, &game).unwrap();
    game.add_projectile(Projectile::new(x, y, 0.0, 0.0, 500));
    game.tick(DT);
    assert_eq!(game.worm_count(), 2);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.boss_phase().is_some())
            .count(),
        2
    );
}

#[test]
fn worm_dies_when_the_shared_pool_is_empty() {
    let mut game = state();
    game.add_eater_of_worlds(100.0, 100.0, 3);
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 5000));
    game.tick(DT);
    assert_eq!(game.worm_count(), 0);
    assert!(
        !game
            .npcs()
            .iter()
            .any(|npc| npc.id() == 9 || npc.id() == 10)
    );
}

#[test]
fn a_mother_slime_sheds_baby_slimes_on_death() {
    let mut game = state();
    game.add_npc(NpcType::MotherSlime.spawn(100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 5000));
    game.tick(DT);
    let babies = game
        .npcs()
        .iter()
        .filter(|npc| npc.id() == NpcType::BabySlime.id())
        .count();
    assert!((1..=3).contains(&babies), "{babies} babies");
    assert!(
        !game
            .npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::MotherSlime.id())
    );
}

#[test]
fn a_corrupt_slime_sheds_slimelings_on_death() {
    let mut game = state();
    game.add_npc(NpcType::CorruptSlime.spawn(100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 5000));
    game.tick(DT);
    let children = game
        .npcs()
        .iter()
        .filter(|npc| npc.id() == NpcType::Slimeling.id())
        .count();
    assert!((2..=3).contains(&children), "{children} slimelings");
    assert!(
        !game
            .npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::CorruptSlime.id())
    );
}

#[test]
fn hardmode_enemies_match_the_golden_list() {
    let current: Vec<String> = (0..=1000u16)
        .filter_map(NpcType::from_id)
        .filter(|kind| terraria_server::game::requires_hardmode(*kind))
        .map(|kind| format!("{}|{}", kind.id(), kind.name()))
        .collect();
    let current = current.join("\n");
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/hardmode_npcs.txt"
    );
    if std::env::var("UPDATE_GOLDEN").is_ok() {
        std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden")).unwrap();
        std::fs::write(path, &current).unwrap();
        return;
    }
    let golden =
        std::fs::read_to_string(path).expect("missing golden list; run with UPDATE_GOLDEN=1 once");
    assert_eq!(
        current, golden,
        "hardmode roster changed; review the diff and rerun with UPDATE_GOLDEN=1"
    );
}

#[test]
fn the_truffle_defends_itself_with_spores() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 20.0 * TILE - 42.0));
    game.add_npc(NpcType::Truffle.spawn(200.0, 300.0));
    game.add_npc(NpcType::Slime.spawn(400.0, 300.0));
    for _ in 0..(5 * 60) {
        game.tick(DT);
    }
    let slime = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == NpcType::Slime.id());
    assert!(
        slime.is_none_or(|slime| slime.life() < slime.max_life()),
        "slime unhurt"
    );
}

#[test]
fn a_truffle_moves_into_a_mushroom_house() {
    use terraria_world::door::DOOR_CLOSED;
    let mut world = World::new(40, 30).unwrap();
    // Mushroom grass around the future house.
    for y in 20..25 {
        for x in 0..20 {
            world.set_tile(
                x,
                y,
                Tile {
                    active: true,
                    block: 70,
                    ..Tile::default()
                },
            );
        }
    }
    // A walled room with a door and a wall behind every interior tile.
    let (left, top, w, h) = (8usize, 6usize, 12usize, 8usize);
    for y in top..=top + h + 1 {
        for x in left..=left + w + 1 {
            let edge = x == left || y == top || x == left + w + 1 || y == top + h + 1;
            let tile = if edge {
                Tile {
                    active: true,
                    block: 1,
                    ..Tile::default()
                }
            } else {
                Tile {
                    wall: 1,
                    ..Tile::default()
                }
            };
            world.set_tile(x, y, tile);
        }
    }
    world.set_tile(
        left + w + 1,
        top + h,
        Tile {
            active: true,
            block: DOOR_CLOSED,
            ..Tile::default()
        },
    );
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 20.0 * TILE - 42.0));
    game.set_hardmode(true);
    for _ in 0..(6 * 60) {
        game.tick(DT);
    }
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::Truffle.id() && npc.is_town_npc()),
        "no truffle moved in"
    );
}

#[test]
fn a_blood_eel_spawns_as_a_chain_with_a_tail() {
    let mut game = state();
    game.add_blood_eel(300.0, 100.0);
    assert_eq!(game.worm_count(), 1);
    // Head + 15 bodies + tail.
    assert_eq!(game.npcs().len(), 17);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::BloodEelTail.id())
            .count(),
        1
    );
}

#[test]
fn a_bone_serpent_spawns_as_a_chain_with_a_tail() {
    let mut game = state();
    game.add_bone_serpent(300.0, 100.0);
    assert_eq!(game.worm_count(), 1);
    // Head + 15 bodies + tail.
    assert_eq!(game.npcs().len(), 17);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::BoneSerpentTail.id())
            .count(),
        1
    );
}

#[test]
fn a_wyvern_spawns_as_a_chain_with_a_tail() {
    let mut game = state();
    game.add_wyvern(300.0, 100.0);
    assert_eq!(game.worm_count(), 1);
    // Head + 13 bodies + tail.
    assert_eq!(game.npcs().len(), 15);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::WyvernTail.id())
            .count(),
        1
    );
}

#[test]
fn a_world_feeder_spawns_as_a_long_chain() {
    let mut game = state();
    game.add_world_feeder(300.0, 100.0);
    assert_eq!(game.worm_count(), 1);
    // Head + 23 bodies + tail.
    assert_eq!(game.npcs().len(), 25);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::WorldFeederTail.id())
            .count(),
        1
    );
}

#[test]
fn a_devourer_spawns_as_a_chain_with_a_tail() {
    let mut game = state();
    game.add_devourer(300.0, 100.0);
    assert_eq!(game.worm_count(), 1);
    // Head + nine bodies + tail.
    assert_eq!(game.npcs().len(), 11);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::DevourerTail.id())
            .count(),
        1
    );
}

#[test]
fn a_giant_worm_spawns_with_a_tail_and_one_pool() {
    let mut game = state();
    // Far enough from the world edge for the whole chain.
    game.add_giant_worm(300.0, 100.0);
    assert_eq!(game.worm_count(), 1);
    // Head + five bodies + tail.
    assert_eq!(game.npcs().len(), 7);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::GiantWormTail.id())
            .count(),
        1
    );
    game.tick(DT);
    let head_life = |game: &GameState| {
        game.npcs()
            .iter()
            .find(|npc| npc.id() == NpcType::GiantWormHead.id())
            .unwrap()
            .life()
    };
    let before = head_life(&game);
    let tail = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == NpcType::GiantWormTail.id())
        .unwrap();
    let (x, y) = (tail.x(), tail.y());
    game.add_projectile(Projectile::new(x, y, 0.0, 0.0, 10));
    game.tick(DT);
    // The head's life is synced from the pool at the start of the next tick.
    game.tick(DT);
    assert!(head_life(&game) < before, "shared pool did not shrink");
}

#[test]
fn brain_of_cthulhu_fires_a_four_way_cross() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::brain_of_cthulhu(30, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 501));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 4);
}

#[test]
fn brain_of_cthulhu_summons_creepers() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::brain_of_cthulhu(30, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 501));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert!(game.npcs().iter().any(|npc| npc.id() == 31));
}

#[test]
fn wall_of_flesh_fires_a_spread() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::wall_of_flesh(50, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 4001));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 3);
}

#[test]
fn duke_fishron_fires_a_bubble_fan() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::duke_fishron(60, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 1501));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 5);
}

#[test]
fn harpy_fires_a_feather() {
    let mut game = state();
    // Far enough that the feather is still in flight after two seconds.
    game.add_player(0, Player::new(450.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::harpy(40, 100.0, 100.0));
    for _ in 0..(60 * 2) {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 1);
}

#[test]
fn creeper_damage_hits_the_brain() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::brain_of_cthulhu(30, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 501));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    let creeper = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == 31)
        .map(|npc| (npc.x() + 6.0, npc.y() + 6.0))
        .expect("creeper");
    let brain_before = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == 30)
        .unwrap()
        .life();
    game.add_projectile(Projectile::new(creeper.0, creeper.1, 0.0, 0.0, 20));
    game.tick(DT);
    let brain_after = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == 30)
        .unwrap()
        .life();
    assert!(
        brain_after < brain_before,
        "{brain_after} !< {brain_before}"
    );
}

#[test]
fn creepers_die_with_the_brain() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::brain_of_cthulhu(30, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 501));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert!(game.npcs().iter().any(|npc| npc.id() == 31));
    let (x, y) = game
        .npcs()
        .iter()
        .find(|npc| npc.id() == 30)
        .map(|npc| (npc.x(), npc.y()))
        .unwrap();
    game.add_projectile(Projectile::new(x, y, 0.0, 0.0, 5000));
    game.tick(DT);
    let remaining: Vec<(u16, i32, bool)> = game
        .npcs()
        .iter()
        .filter(|npc| npc.id() == 31)
        .map(|npc| (npc.net_id(), npc.life(), npc.active()))
        .collect();
    assert!(remaining.is_empty(), "{remaining:?}");
}

#[test]
fn players_can_leave() {
    let mut game = state();
    game.add_player(3, Player::new(10.0, 10.0));
    assert_eq!(game.player_count(), 1);
    assert!(game.remove_player(3).is_some());
    assert_eq!(game.player_count(), 0);
}

#[test]
fn a_dead_player_respawns_at_the_spawn_point() {
    let mut game = state();
    game.set_spawn_point(64.0, 64.0);
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.player_mut(0).unwrap().take_damage(1000);
    let mut ticks = 0;
    while game.player(0).unwrap().life() == 0 {
        game.tick(DT);
        ticks += 1;
        assert!(ticks < 60 * 5, "player did not respawn");
    }
    let player = game.player(0).unwrap();
    assert_eq!(player.life(), player.max_life());
    assert_eq!((player.x(), player.y()), (64.0, 64.0));
}

#[test]
fn a_dead_player_does_not_move() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.player_mut(0).unwrap().take_damage(1000);
    game.set_player_input(
        0,
        terraria_entities::player::Input {
            right: true,
            ..terraria_entities::player::Input::default()
        },
    );
    let x = game.player(0).unwrap().x();
    game.tick(DT);
    assert_eq!(game.player(0).unwrap().x(), x);
}

#[test]
fn queen_slime_fires_a_five_way_burst() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::queen_slime(61, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 751));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 5);
}

#[test]
fn queen_slime_summons_slimes() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::queen_slime(61, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 751));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert!(game.npcs().iter().any(|npc| npc.id() == 2));
}

#[test]
fn the_destroyer_splits_into_another_destroyer_head() {
    let mut game = state();
    game.add_worm(NpcType::TheDestroyer, 100.0, 100.0, 3);
    game.tick(DT);
    let (x, y) = segment_at(1, NpcType::TheDestroyer.id(), &game).unwrap();
    game.add_projectile(Projectile::new(x, y, 0.0, 0.0, 500));
    game.tick(DT);
    assert_eq!(
        game.npcs()
            .iter()
            .filter(|npc| npc.id() == NpcType::TheDestroyer.id())
            .count(),
        2
    );
}

#[test]
fn the_destroyer_fires_a_laser_ring() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::the_destroyer(62, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 1501));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 8);
}

#[test]
fn plantera_fires_a_thorn_ring() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::plantera(63, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 1501));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 10);
}

#[test]
fn golem_fires_a_two_shot_spread() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::golem(64, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 2001));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 2);
}

#[test]
fn moon_lord_fires_a_twelve_way_ring() {
    let mut game = state();
    game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::moon_lord(65, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 10001));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..181 {
        game.tick(DT);
    }
    assert_eq!(game.hazards().len(), 12);
}

#[test]
fn moon_lord_summons_true_eyes() {
    let mut game = state();
    game.add_player(0, Player::new(200.0, 5.0 * TILE - 42.0));
    game.add_npc(Npc::moon_lord(65, 100.0, 100.0));
    game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 10001));
    game.tick(DT);
    game.tick(DT);
    for _ in 0..(60 * 4) {
        game.tick(DT);
    }
    assert!(game.npcs().iter().any(|npc| npc.id() == 3));
}

#[test]
fn empress_of_light_rays_depend_on_time() {
    let run = |time: Option<f32>| {
        let mut game = state();
        if let Some(time) = time {
            game.set_time(time);
        }
        game.add_player(0, Player::new(432.0, 5.0 * TILE - 42.0));
        game.add_npc(Npc::empress_of_light(66, 100.0, 100.0));
        game.add_projectile(Projectile::new(100.0, 100.0, 0.0, 0.0, 2501));
        game.tick(DT);
        game.tick(DT);
        for _ in 0..181 {
            game.tick(DT);
        }
        game.hazards().len()
    };
    assert_eq!(run(Some(90.0)), 6, "night rays");
    assert_eq!(run(None), 12, "daytime enrage");
}

#[test]
fn lava_applies_on_fire() {
    let mut world = world_with_floor();
    world.set_tile(
        3,
        2,
        Tile {
            liquid: 255,
            liquid_kind: LiquidKind::Lava,
            ..Tile::default()
        },
    );
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(48.0, 20.0));
    game.tick(DT);
    assert!(
        game.player(0)
            .unwrap()
            .buffs()
            .is_active(terraria_entities::buffs::BuffKind::OnFire)
    );
}

#[test]
fn an_angler_moves_into_a_house() {
    use terraria_world::door::DOOR_CLOSED;
    let mut world = World::new(40, 30).unwrap();
    // A walled room with a door and a wall behind every interior tile.
    let (left, top, w, h) = (8usize, 6usize, 12usize, 8usize);
    for y in top..=top + h + 1 {
        for x in left..=left + w + 1 {
            let edge = x == left || y == top || x == left + w + 1 || y == top + h + 1;
            let tile = if edge {
                Tile {
                    active: true,
                    block: 1,
                    ..Tile::default()
                }
            } else {
                Tile {
                    wall: 1,
                    ..Tile::default()
                }
            };
            world.set_tile(x, y, tile);
        }
    }
    world.set_tile(
        left + w + 1,
        top + h,
        Tile {
            active: true,
            block: DOOR_CLOSED,
            ..Tile::default()
        },
    );
    let mut game = GameState::new(world, TileRegistry::new(true));
    game.add_player(0, Player::new(200.0, 20.0 * TILE - 42.0));
    for _ in 0..(6 * 60) {
        game.tick(DT);
    }
    assert!(
        game.npcs()
            .iter()
            .any(|npc| npc.id() == NpcType::Angler.id() && npc.is_town_npc()),
        "no angler moved in"
    );
}
