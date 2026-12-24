//! Town NPC state: housing detection and passive behavior.

use terraria_core::Rect;
use terraria_world::door::{DOOR_CLOSED, DOOR_OPEN};
use terraria_world::world::World;

use crate::collision::{CollisionKind, TileRegistry, collision_kind};
use crate::inventory::Inventory;
use crate::item::ItemRegistry;

use super::NpcType;

/// Tile id of Mushroom Grass.
pub const MUSHROOM_GRASS: u16 = 70;
/// Mushroom grass tiles a Truffle house needs around it.
pub const MUSHROOM_BIOME_TILES: usize = 100;
/// Smallest interior area of a house, in tiles.
pub const MIN_HOUSE_AREA: usize = 60;
/// Largest interior area of a house, in tiles.
pub const MAX_HOUSE_AREA: usize = 750;
/// Smallest share of interior tiles backed by a wall.
pub const MIN_WALL_COVERAGE: f32 = 0.5;

/// State of a friendly town NPC.
#[derive(Debug, Clone, Copy)]
pub struct TownState {
    /// Interior bounds of the house, when assigned.
    pub home: Option<Rect>,
    /// Seconds until the next direction change.
    pub wander: f32,
    /// Seconds until the next defensive attack.
    pub attack: f32,
}

impl TownState {
    /// Whether the NPC fits inside its house bounds.
    #[must_use]
    pub fn inside(&self, x: f32, width: f32) -> bool {
        self.home
            .is_none_or(|home| x >= home.x && x + width <= home.x + home.width)
    }
}

/// A room that can house a town NPC, in tile coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct House {
    /// Left interior tile.
    pub left: usize,
    /// Top interior tile.
    pub top: usize,
    /// Right interior tile, exclusive.
    pub right: usize,
    /// Bottom interior tile, exclusive.
    pub bottom: usize,
}

impl House {
    /// Interior width in tiles.
    #[must_use]
    pub fn width(&self) -> usize {
        self.right - self.left
    }

    /// Interior height in tiles.
    #[must_use]
    pub fn height(&self) -> usize {
        self.bottom - self.top
    }

    /// Interior area in tiles.
    #[must_use]
    pub fn area(&self) -> usize {
        self.width() * self.height()
    }

    /// Interior bounds in world pixels.
    #[must_use]
    pub fn rect(&self) -> Rect {
        let tile = super::TILE;
        Rect::new(
            self.left as f32 * tile,
            self.top as f32 * tile,
            self.width() as f32 * tile,
            self.height() as f32 * tile,
        )
    }

    /// Whether two houses share any tile.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }
}

/// Finds an enclosed room inside `scan` (tiles: left, top, width, height).
///
/// A room is a bounded flood fill of non-solid tiles; it is a house when it is
/// 60-750 tiles, has a wall behind at least half of it, has a door or platform
/// entrance, is rectangular, and does not overlap an occupied house.
#[must_use]
pub fn find_house(
    world: &World,
    registry: &TileRegistry,
    scan: (usize, usize, usize, usize),
    occupied: &[House],
) -> Option<House> {
    let (sx, sy, sw, sh) = scan;
    if sw == 0 || sh == 0 {
        return None;
    }
    let mut seen = vec![false; sw * sh];
    for y in 0..sh {
        for x in 0..sw {
            if seen[y * sw + x] {
                continue;
            }
            let (wx, wy) = (sx + x, sy + y);
            if is_boundary(world, registry, wx, wy) {
                continue;
            }
            seen[y * sw + x] = true;
            let mut queue = vec![(wx, wy)];
            let mut inside = Vec::new();
            let mut walls = 0usize;
            let mut entrance = false;
            let mut leaked = false;
            while let Some((cx, cy)) = queue.pop() {
                inside.push((cx, cy));
                if world.tile(cx, cy).is_some_and(|tile| tile.wall != 0) {
                    walls += 1;
                }
                for (dx, dy) in [(0i32, -1), (0, 1), (-1, 0), (1, 0)] {
                    let (Ok(nx), Ok(ny)) = (
                        usize::try_from(cx as i32 + dx),
                        usize::try_from(cy as i32 + dy),
                    ) else {
                        continue;
                    };
                    if nx < sx || ny < sy || nx >= sx + sw || ny >= sy + sh {
                        leaked = true;
                        continue;
                    }
                    let index = (ny - sy) * sw + (nx - sx);
                    if seen[index] {
                        continue;
                    }
                    if is_boundary(world, registry, nx, ny) {
                        // Boundary tiles are shared with other rooms, so they
                        // are never marked seen: each room checks its own.
                        if is_entrance(world, registry, nx, ny) {
                            entrance = true;
                        }
                    } else {
                        seen[index] = true;
                        queue.push((nx, ny));
                    }
                }
            }
            if leaked || !entrance {
                continue;
            }
            if inside.len() < MIN_HOUSE_AREA || inside.len() > MAX_HOUSE_AREA {
                continue;
            }
            if (walls as f32 / inside.len() as f32) < MIN_WALL_COVERAGE {
                continue;
            }
            let left = inside.iter().map(|tile| tile.0).min().unwrap_or(0);
            let top = inside.iter().map(|tile| tile.1).min().unwrap_or(0);
            let right = inside.iter().map(|tile| tile.0).max().unwrap_or(0) + 1;
            let bottom = inside.iter().map(|tile| tile.1).max().unwrap_or(0) + 1;
            let house = House {
                left,
                top,
                right,
                bottom,
            };
            // Reject L-shaped caves: the room must fill its bounding box.
            if house.area() != inside.len() {
                continue;
            }
            if occupied.iter().any(|other| other.overlaps(&house)) {
                continue;
            }
            return Some(house);
        }
    }
    None
}

/// Counts Mushroom Grass tiles in a margin around the house.
#[must_use]
pub fn mushroom_tiles(world: &World, house: &House, margin: usize) -> usize {
    let left = house.left.saturating_sub(margin);
    let top = house.top.saturating_sub(margin);
    let right = house.right + margin;
    let bottom = house.bottom + margin;
    let mut count = 0;
    for y in top..bottom {
        for x in left..right {
            if world
                .tile(x, y)
                .is_some_and(|tile| tile.is_active() && tile.block == MUSHROOM_GRASS)
            {
                count += 1;
            }
        }
    }
    count
}

fn is_boundary(world: &World, registry: &TileRegistry, x: usize, y: usize) -> bool {
    let Some(tile) = world.tile(x, y) else {
        return true;
    };
    if tile.is_active() && matches!(tile.block, DOOR_CLOSED | DOOR_OPEN) {
        return true;
    }
    matches!(
        collision_kind(tile, registry),
        CollisionKind::Solid | CollisionKind::Slope(_) | CollisionKind::HalfBlock
    )
}

fn is_entrance(world: &World, registry: &TileRegistry, x: usize, y: usize) -> bool {
    let Some(tile) = world.tile(x, y) else {
        return false;
    };
    if tile.is_active() && matches!(tile.block, DOOR_CLOSED | DOOR_OPEN) {
        return true;
    }
    matches!(collision_kind(tile, registry), CollisionKind::Platform)
}

/// Item ids used by the shops.
pub mod items {
    /// Copper Coin.
    pub const COPPER_COIN: u16 = 119;
    /// Silver Coin.
    pub const SILVER_COIN: u16 = 120;
    /// Gold Coin.
    pub const GOLD_COIN: u16 = 121;
    /// Platinum Coin.
    pub const PLATINUM_COIN: u16 = 122;
    /// Mushroom Cap.
    pub const MUSHROOM_CAP: u16 = 123;
    /// Strange Glowing Mushroom.
    pub const STRANGE_GLOWING_MUSHROOM: u16 = 124;
    /// My Son painting.
    pub const MY_SON: u16 = 125;
    /// Dark Blue Solution.
    pub const DARK_BLUE_SOLUTION: u16 = 126;
    /// Mushroom Spear.
    pub const MUSHROOM_SPEAR: u16 = 127;
    /// Hammush.
    pub const HAMMUSH: u16 = 128;
    /// Autohammer.
    pub const AUTOHAMMER: u16 = 129;
}

/// Copper coin value in copper.
pub const COPPER: u32 = 1;
/// Silver coin value in copper.
pub const SILVER: u32 = 100;
/// Gold coin value in copper.
pub const GOLD: u32 = 10_000;
/// Platinum coin value in copper.
pub const PLATINUM: u32 = 1_000_000;

/// When a shop row is available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopCondition {
    /// Always sold.
    Always,
    /// Sold after any mechanical boss.
    AnyMechBoss,
    /// Sold after Plantera.
    Plantera,
}

/// One row of a town NPC shop.
#[derive(Debug, Clone, Copy)]
pub struct ShopEntry {
    /// Item sold.
    pub item: u16,
    /// Price in copper.
    pub price: u32,
    /// When the row appears.
    pub condition: ShopCondition,
}

/// World progress that unlocks shop rows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShopProgress {
    /// Any mechanical boss was defeated.
    pub any_mech_boss: bool,
    /// Plantera was defeated.
    pub plantera: bool,
}

/// A shop row the player can buy now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopOffer {
    /// Item sold.
    pub item: u16,
    /// Price in copper.
    pub price: u32,
}

/// Truffle shop rows (the pylon is deferred: it needs the pylon system).
const TRUFFLE_SHOP: [ShopEntry; 7] = [
    ShopEntry {
        item: items::MUSHROOM_CAP,
        price: 2 * GOLD,
        condition: ShopCondition::Always,
    },
    ShopEntry {
        item: items::STRANGE_GLOWING_MUSHROOM,
        price: 45 * GOLD,
        condition: ShopCondition::Always,
    },
    ShopEntry {
        item: items::MY_SON,
        price: GOLD,
        condition: ShopCondition::Always,
    },
    ShopEntry {
        item: items::DARK_BLUE_SOLUTION,
        price: 15 * SILVER,
        condition: ShopCondition::Always,
    },
    ShopEntry {
        item: items::MUSHROOM_SPEAR,
        price: 70 * GOLD,
        condition: ShopCondition::AnyMechBoss,
    },
    ShopEntry {
        item: items::HAMMUSH,
        price: 40 * GOLD,
        condition: ShopCondition::AnyMechBoss,
    },
    ShopEntry {
        item: items::AUTOHAMMER,
        price: PLATINUM,
        condition: ShopCondition::Plantera,
    },
];

/// Goods the Merchant always sells, restricted to items the project models.
const MERCHANT_SHOP: [ShopEntry; 3] = [
    // Torch.
    ShopEntry {
        item: 2,
        price: 50 * COPPER,
        condition: ShopCondition::Always,
    },
    // Lesser Healing Potion.
    ShopEntry {
        item: 16,
        price: 3 * SILVER,
        condition: ShopCondition::Always,
    },
    // Copper Pickaxe.
    ShopEntry {
        item: 13,
        price: 5 * SILVER,
        condition: ShopCondition::Always,
    },
];

/// Wiring goods the Mechanic sells, restricted to items the project models.
const MECHANIC_SHOP: [ShopEntry; 6] = [
    // Red Wrench.
    ShopEntry {
        item: 38,
        price: 2 * GOLD,
        condition: ShopCondition::Always,
    },
    // Blue Wrench.
    ShopEntry {
        item: 41,
        price: 2 * GOLD,
        condition: ShopCondition::Always,
    },
    // Green Wrench.
    ShopEntry {
        item: 42,
        price: 2 * GOLD,
        condition: ShopCondition::Always,
    },
    // Yellow Wrench.
    ShopEntry {
        item: 43,
        price: 2 * GOLD,
        condition: ShopCondition::Always,
    },
    // Lever.
    ShopEntry {
        item: 39,
        price: 30 * SILVER,
        condition: ShopCondition::Always,
    },
    // 1 Second Timer.
    ShopEntry {
        item: 40,
        price: GOLD,
        condition: ShopCondition::Always,
    },
];

/// Shop rows of a town NPC kind.
#[must_use]
pub fn shop_entries(kind: NpcType) -> &'static [ShopEntry] {
    match kind {
        NpcType::Truffle => &TRUFFLE_SHOP,
        NpcType::Merchant => &MERCHANT_SHOP,
        NpcType::Mechanic => &MECHANIC_SHOP,
        _ => &[],
    }
}

/// Rows visible with the current world progress.
#[must_use]
pub fn resolve_shop(kind: NpcType, progress: ShopProgress) -> Vec<ShopOffer> {
    shop_entries(kind)
        .iter()
        .filter(|entry| match entry.condition {
            ShopCondition::Always => true,
            ShopCondition::AnyMechBoss => progress.any_mech_boss,
            ShopCondition::Plantera => progress.plantera,
        })
        .map(|entry| ShopOffer {
            item: entry.item,
            price: entry.price,
        })
        .collect()
}

/// Pays `price` copper from `inventory`, handing back change.
///
/// Returns false without touching the inventory when it cannot afford it.
pub fn pay_coins(inventory: &mut Inventory, registry: &ItemRegistry, price: u32) -> bool {
    let coins = [
        (items::PLATINUM_COIN, PLATINUM),
        (items::GOLD_COIN, GOLD),
        (items::SILVER_COIN, SILVER),
        (items::COPPER_COIN, COPPER),
    ];
    let total: u64 = coins
        .iter()
        .map(|(item, value)| u64::from(inventory.count(*item)) * u64::from(*value))
        .sum();
    if total < u64::from(price) {
        return false;
    }
    let mut remaining = i64::from(price);
    for (item, value) in coins {
        if remaining <= 0 {
            break;
        }
        let have = i64::from(inventory.count(item));
        let value = i64::from(value);
        let take = ((remaining + value - 1) / value).min(have);
        inventory.remove(item, u16::try_from(take).unwrap_or(u16::MAX));
        remaining -= take * value;
    }
    // Overpaid: hand the change back in the natural coins.
    let mut change = u32::try_from(-remaining.min(0)).unwrap_or(0);
    for (item, value) in coins {
        let count = change / value;
        if count > 0 {
            let _ = inventory.add(item, u16::try_from(count).unwrap_or(u16::MAX), registry);
        }
        change %= value;
    }
    true
}

/// Buys one offer: pays its price and adds the item atomically.
///
/// Returns false without touching the inventory when it cannot afford the
/// offer or has no room for the item.
pub fn buy(inventory: &mut Inventory, registry: &ItemRegistry, offer: ShopOffer) -> bool {
    let mut trial = inventory.clone();
    if !pay_coins(&mut trial, registry, offer.price) {
        return false;
    }
    if trial.add(offer.item, 1, registry) != 0 {
        return false;
    }
    *inventory = trial;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_core::Tile;

    fn room(world: &mut World, left: usize, top: usize, w: usize, h: usize, door: bool) {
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
        if door {
            world.set_tile(
                left + w + 1,
                top + h,
                Tile {
                    active: true,
                    block: DOOR_CLOSED,
                    ..Tile::default()
                },
            );
        }
    }

    #[test]
    fn a_walled_room_with_a_door_is_a_house() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 12, 8, true);
        let registry = TileRegistry::new(true);
        let house = find_house(&world, &registry, (0, 0, 40, 30), &[]);
        assert!(house.is_some(), "no house found");
        let house = house.unwrap();
        assert_eq!((house.width(), house.height()), (12, 8));
    }

    #[test]
    fn a_room_without_an_entrance_is_rejected() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 12, 8, false);
        let registry = TileRegistry::new(true);
        assert!(find_house(&world, &registry, (0, 0, 40, 30), &[]).is_none());
    }

    #[test]
    fn a_tiny_room_is_rejected() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 4, 4, true);
        let registry = TileRegistry::new(true);
        assert!(find_house(&world, &registry, (0, 0, 40, 30), &[]).is_none());
    }

    #[test]
    fn an_occupied_house_is_skipped() {
        let mut world = World::new(40, 30).unwrap();
        room(&mut world, 10, 10, 12, 8, true);
        let registry = TileRegistry::new(true);
        let occupied = [House {
            left: 11,
            top: 11,
            right: 23,
            bottom: 19,
        }];
        assert!(find_house(&world, &registry, (0, 0, 40, 30), &occupied).is_none());
    }

    #[test]
    fn mushroom_tiles_are_counted_around_the_house() {
        let mut world = World::new(40, 30).unwrap();
        let house = House {
            left: 10,
            top: 10,
            right: 22,
            bottom: 18,
        };
        for x in 8..24 {
            world.set_tile(
                x,
                20,
                Tile {
                    active: true,
                    block: MUSHROOM_GRASS,
                    ..Tile::default()
                },
            );
        }
        assert_eq!(mushroom_tiles(&world, &house, 12), 16);
    }

    #[test]
    fn the_truffle_shop_unlocks_with_progress() {
        assert_eq!(
            resolve_shop(NpcType::Truffle, ShopProgress::default()).len(),
            4
        );
        let late = ShopProgress {
            any_mech_boss: true,
            plantera: true,
        };
        assert_eq!(resolve_shop(NpcType::Truffle, late).len(), 7);
        assert_eq!(resolve_shop(NpcType::Slime, late).len(), 0);
    }

    #[test]
    fn the_merchant_sells_basic_goods() {
        let offers = resolve_shop(NpcType::Merchant, ShopProgress::default());
        assert_eq!(offers.len(), 3);
        assert!(offers.iter().any(|offer| offer.item == 2)); // Torch
        let wiring = resolve_shop(NpcType::Mechanic, ShopProgress::default());
        assert_eq!(wiring.len(), 6);
        assert!(wiring.iter().any(|offer| offer.item == 38)); // Red Wrench
    }

    #[test]
    fn paying_coins_returns_change() {
        let registry = ItemRegistry::prototype();
        let mut inventory = Inventory::try_new(10).unwrap();
        inventory.add(items::SILVER_COIN, 2, &registry);
        assert!(pay_coins(&mut inventory, &registry, 150));
        assert_eq!(inventory.count(items::SILVER_COIN), 0);
        assert_eq!(inventory.count(items::COPPER_COIN), 50);
    }

    #[test]
    fn paying_coins_fails_without_enough() {
        let registry = ItemRegistry::prototype();
        let mut inventory = Inventory::try_new(10).unwrap();
        inventory.add(items::SILVER_COIN, 1, &registry);
        assert!(!pay_coins(&mut inventory, &registry, 150));
        assert_eq!(inventory.count(items::SILVER_COIN), 1);
    }
}
