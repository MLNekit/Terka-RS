//! Dropped-item physics and pickup tests.

use terraria_core::{Rect, Tile};
use terraria_entities::collision::TileRegistry;
use terraria_entities::drop::ItemDrop;
use terraria_entities::inventory::Inventory;
use terraria_entities::item::{ItemDefinition, ItemRegistry, ItemStack};
use terraria_world::world::World;

const DT: f32 = 1.0 / 60.0;
const TILE: f32 = 16.0;

fn registry() -> ItemRegistry {
    ItemRegistry::from_definitions(vec![ItemDefinition {
        id: 2,
        name: "Test Bundle",
        max_stack: 5,
        icon: None,
        weapon: None,
    }])
}

fn floor(world: &mut World, y: usize) {
    for x in 0..world.width() {
        world.set_tile(
            x,
            y,
            Tile {
                block: 1,
                ..Tile::default()
            },
        );
    }
}

#[test]
fn drop_falls_and_lands() {
    let mut world = World::new(10, 10).unwrap();
    floor(&mut world, 5);
    let mut drop = ItemDrop::new(ItemStack { item: 2, stack: 5 }, TILE * 2.0, 0.0);
    for _ in 0..180 {
        drop.update(DT, &world, &TileRegistry::new(true));
    }
    assert!(drop.y() + drop.height() <= 5.0 * TILE + 0.01);
}

#[test]
fn pickup_waits_for_the_delay() {
    let world = World::new(10, 10).unwrap();
    let collision = TileRegistry::new(true);
    let items = registry();
    let mut inventory = Inventory::try_new(4).unwrap();
    let mut drop = ItemDrop::new(ItemStack { item: 2, stack: 5 }, 16.0, 16.0);
    let player = Rect::new(16.0, 16.0, 20.0, 42.0);
    assert!(!drop.try_pickup(player, &mut inventory, &items));
    for _ in 0..31 {
        drop.update(DT, &world, &collision);
    }
    let player = Rect::new(drop.x(), drop.y(), 20.0, 42.0);
    assert!(drop.try_pickup(player, &mut inventory, &items));
    assert!(!drop.active());
}

#[test]
fn pickup_requires_overlap() {
    let world = World::new(10, 10).unwrap();
    let collision = TileRegistry::new(true);
    let items = registry();
    let mut inventory = Inventory::try_new(4).unwrap();
    let mut drop = ItemDrop::new(ItemStack { item: 2, stack: 1 }, 16.0, 16.0);
    for _ in 0..31 {
        drop.update(DT, &world, &collision);
    }
    let far = Rect::new(200.0, 200.0, 20.0, 42.0);
    assert!(!drop.try_pickup(far, &mut inventory, &items));
}

#[test]
fn a_drop_expires_after_its_lifetime() {
    let world = World::new(10, 10).unwrap();
    let mut drop = ItemDrop::new(ItemStack { item: 2, stack: 1 }, 0.0, 0.0).with_lifetime(0.1);
    drop.update(0.2, &world, &TileRegistry::new(true));
    assert!(!drop.active());
}

#[test]
fn partial_pickup_keeps_the_leftover() {
    let world = World::new(10, 10).unwrap();
    let collision = TileRegistry::new(true);
    let items = registry();
    let mut inventory = Inventory::try_new(1).unwrap();
    inventory.add(2, 3, &items);
    let mut drop = ItemDrop::new(ItemStack { item: 2, stack: 5 }, 16.0, 16.0);
    for _ in 0..31 {
        drop.update(DT, &world, &collision);
    }
    let player = Rect::new(drop.x(), drop.y(), 20.0, 42.0);
    assert!(!drop.try_pickup(player, &mut inventory, &items));
    assert_eq!(drop.item().stack, 3);
    assert!(drop.active());
}
