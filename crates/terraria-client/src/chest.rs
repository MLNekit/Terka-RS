//! Chest interaction: starter loot, taking stacks and panel layout.

// Layout math converts slot counts to f32 pixel coordinates.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_entities::inventory::Inventory;
use terraria_entities::item::ItemRegistry;
use terraria_net::chest_sync::{CHEST_CONTENTS, CHEST_REMOVE, CHEST_REQUEST, ChestSlot, ChestSync};
use terraria_world::chest::{Chest, ChestItem};
use terraria_world::world::World;

/// Torch item id in the client registry.
pub const TORCH: u16 = 2;
/// Dirt Block item id in the client registry.
pub const DIRT: u16 = 5;
/// Stone Block item id in the client registry.
pub const STONE: u16 = 6;
/// Copper Ore item id in the client registry.
pub const COPPER_ORE: u16 = 9;

/// Slots per row in the chest panel.
pub const CHEST_COLUMNS: usize = 5;
const SLOT: f32 = 36.0;
const GAP: f32 = 4.0;
const TITLE_HEIGHT: f32 = 24.0;

/// Fills every empty chest with deterministic starter loot.
///
/// The roll depends only on the chest position, so the same world always gets
/// the same loot. Item ids missing from `registry` are skipped.
pub fn seed_chest_loot(world: &mut World, registry: &ItemRegistry) {
    let positions: Vec<(usize, usize)> = world.chests().map(|(position, _)| position).collect();
    for (x, y) in positions {
        let Some(chest) = world.chest_mut(x, y) else {
            continue;
        };
        if !chest.is_empty() {
            continue;
        }
        let roll = u16::try_from((x.wrapping_mul(31) + y.wrapping_mul(17)) % 97).unwrap_or(0);
        let terrain = if roll % 2 == 0 { DIRT } else { STONE };
        for (item, stack) in [
            (TORCH, 5 + roll % 10),
            (terrain, 20 + roll % 30),
            (COPPER_ORE, 3 + roll % 12),
        ] {
            if registry.definition(item).is_some() {
                chest.add(ChestItem::new(item, stack));
            }
        }
    }
}

/// Moves the stack at `index` from the chest at `position` into `inventory`.
///
/// Returns `true` when at least one item moved. A stack that only partly fits
/// keeps its remainder in the chest.
pub fn take_slot(
    world: &mut World,
    position: (usize, usize),
    index: usize,
    inventory: &mut Inventory,
    registry: &ItemRegistry,
) -> bool {
    let Some(chest) = world.chest_mut(position.0, position.1) else {
        return false;
    };
    let Some(taken) = chest.take(index) else {
        return false;
    };
    let leftover = inventory.add(taken.item, taken.stack, registry);
    if leftover > 0 {
        chest.add(ChestItem::new(taken.item, leftover));
    }
    leftover < taken.stack
}

/// Builds a request for the chest at `position`.
///
/// Returns `None` when the position does not fit the protocol's `i16`.
#[must_use]
pub fn chest_request(position: (usize, usize)) -> Option<ChestSync> {
    Some(ChestSync {
        x: i16::try_from(position.0).ok()?,
        y: i16::try_from(position.1).ok()?,
        kind: CHEST_REQUEST,
        slots: Vec::new(),
    })
}

/// Builds a full-contents message for the chest at `position`.
#[must_use]
pub fn chest_contents(position: (usize, usize), chest: &Chest) -> Option<ChestSync> {
    Some(ChestSync {
        x: i16::try_from(position.0).ok()?,
        y: i16::try_from(position.1).ok()?,
        kind: CHEST_CONTENTS,
        slots: chest
            .items()
            .iter()
            .map(|slot| match slot {
                Some(item) => ChestSlot {
                    item: item.item,
                    stack: item.stack,
                },
                None => ChestSlot::EMPTY,
            })
            .collect(),
    })
}

/// Applies chest contents or removal from the server.
///
/// Returns `false` for requests, other kinds or positions outside the world.
pub fn apply_chest_sync(world: &mut World, sync: &ChestSync) -> bool {
    let (Ok(x), Ok(y)) = (usize::try_from(sync.x), usize::try_from(sync.y)) else {
        return false;
    };
    match sync.kind {
        CHEST_CONTENTS => {
            let chest = Chest::from_items(
                sync.slots
                    .iter()
                    .map(|slot| (!slot.is_empty()).then_some(ChestItem::new(slot.item, slot.stack)))
                    .collect(),
            );
            world.set_chest(x, y, chest)
        }
        CHEST_REMOVE => world.remove_chest(x, y).is_some(),
        _ => false,
    }
}

/// Panel and slot rectangles for the chest UI.
///
/// The panel is centered horizontally and sits `bottom_margin` pixels above
/// the bottom of the viewport, so it clears the hotbar. Positions clamp to the
/// viewport instead of going negative.
pub fn chest_layout(viewport: (f32, f32), slots: usize, bottom_margin: f32) -> (Rect, Vec<Rect>) {
    let slots = slots.max(1);
    let columns = CHEST_COLUMNS.min(slots);
    let rows = slots.div_ceil(columns);
    let panel_width = columns as f32 * SLOT + (columns as f32 + 1.0) * GAP;
    let panel_height = TITLE_HEIGHT + rows as f32 * SLOT + (rows as f32 + 1.0) * GAP;
    let x = ((viewport.0 - panel_width) / 2.0).max(0.0);
    let y = (viewport.1 - bottom_margin - panel_height).max(0.0);
    let slot_rects = (0..slots)
        .map(|index| {
            let row = index / columns;
            let column = index % columns;
            Rect::new(
                x + GAP + column as f32 * (SLOT + GAP),
                y + TITLE_HEIGHT + GAP + row as f32 * (SLOT + GAP),
                SLOT,
                SLOT,
            )
        })
        .collect();
    (Rect::new(x, y, panel_width, panel_height), slot_rects)
}

#[cfg(test)]
mod tests {
    use terraria_core::Tile;
    use terraria_entities::item::{ItemDefinition, ItemStack};
    use terraria_world::chest::Chest;

    use super::*;

    fn registry() -> ItemRegistry {
        let item = |id, name, max_stack| ItemDefinition {
            id,
            name,
            max_stack,
            icon: None,
            weapon: None,
        };
        ItemRegistry::from_definitions(vec![
            item(TORCH, "Torch", 99),
            item(DIRT, "Dirt Block", 999),
            item(STONE, "Stone Block", 999),
            item(COPPER_ORE, "Copper Ore", 999),
        ])
    }

    fn world_with_chest() -> World {
        let mut world = World::new(8, 8).unwrap();
        world.set_tile(
            2,
            2,
            Tile {
                active: true,
                block: 21,
                ..Tile::default()
            },
        );
        world.set_chest(2, 2, Chest::new());
        world
    }

    #[test]
    fn seeding_fills_empty_chests_deterministically() {
        let mut a = world_with_chest();
        let mut b = world_with_chest();
        seed_chest_loot(&mut a, &registry());
        seed_chest_loot(&mut b, &registry());
        let chest = a.chest(2, 2).unwrap();
        assert!(!chest.is_empty());
        assert_eq!(chest.items(), b.chest(2, 2).unwrap().items());
    }

    #[test]
    fn seeding_keeps_existing_loot() {
        let mut world = world_with_chest();
        world.chest_mut(2, 2).unwrap().add(ChestItem::new(TORCH, 1));
        seed_chest_loot(&mut world, &registry());
        assert_eq!(
            world.chest(2, 2).unwrap().items()[0],
            Some(ChestItem::new(TORCH, 1))
        );
        assert_eq!(world.chest(2, 2).unwrap().items()[1], None);
    }

    #[test]
    fn seeding_skips_unknown_item_ids() {
        let mut world = world_with_chest();
        seed_chest_loot(&mut world, &ItemRegistry::default());
        assert!(world.chest(2, 2).unwrap().is_empty());
    }

    #[test]
    fn taking_a_slot_moves_the_stack_into_the_inventory() {
        let mut world = world_with_chest();
        world.chest_mut(2, 2).unwrap().add(ChestItem::new(TORCH, 5));
        let mut inventory = Inventory::try_new(10).unwrap();
        assert!(take_slot(
            &mut world,
            (2, 2),
            0,
            &mut inventory,
            &registry()
        ));
        assert_eq!(
            inventory.slots()[0],
            Some(ItemStack {
                item: TORCH,
                stack: 5
            })
        );
        assert!(world.chest(2, 2).unwrap().is_empty());
    }

    #[test]
    fn taking_an_empty_slot_does_nothing() {
        let mut world = world_with_chest();
        let mut inventory = Inventory::try_new(10).unwrap();
        assert!(!take_slot(
            &mut world,
            (2, 2),
            3,
            &mut inventory,
            &registry()
        ));
        assert!(inventory.slots().iter().all(Option::is_none));
    }

    #[test]
    fn chest_slots_fit_inside_the_panel() {
        let (panel, slots) = chest_layout((1280.0, 720.0), 20, 64.0);
        assert_eq!(slots.len(), 20);
        for slot in &slots {
            assert!(panel.x <= slot.x && slot.right() <= panel.right());
            assert!(panel.y <= slot.y && slot.bottom() <= panel.bottom());
        }
        assert!(panel.bottom() <= 720.0 - 64.0 + 0.01);
    }

    #[test]
    fn layout_clamps_to_a_small_viewport() {
        let (panel, slots) = chest_layout((100.0, 60.0), 5, 64.0);
        assert_eq!((panel.x, panel.y), (0.0, 0.0));
        assert_eq!(slots.len(), 5);
    }

    #[test]
    fn chest_contents_roundtrip_through_the_wire() {
        let mut source = World::new(8, 8).unwrap();
        let mut chest = Chest::new();
        chest.add(ChestItem::new(TORCH, 5));
        chest.add(ChestItem::new(COPPER_ORE, 12));
        source.set_chest(2, 3, chest);

        let sync = chest_contents((2, 3), source.chest(2, 3).unwrap()).unwrap();
        let parsed = ChestSync::parse(&sync.to_frame().unwrap()).unwrap();
        let mut target = World::new(8, 8).unwrap();
        assert!(apply_chest_sync(&mut target, &parsed));
        assert_eq!(
            target.chest(2, 3).unwrap().items(),
            source.chest(2, 3).unwrap().items()
        );
    }

    #[test]
    fn requests_do_not_change_the_world() {
        let request = chest_request((1, 1)).unwrap();
        assert_eq!(request.kind, CHEST_REQUEST);
        assert_eq!(request.slots.len(), 0);
        let mut world = World::new(4, 4).unwrap();
        assert!(!apply_chest_sync(&mut world, &request));
        assert_eq!(world.chest_count(), 0);
    }

    #[test]
    fn removal_deletes_the_local_chest() {
        let mut world = World::new(4, 4).unwrap();
        world.set_chest(1, 2, Chest::new());
        assert!(world.chest(1, 2).is_some());
        let removal = ChestSync {
            x: 1,
            y: 2,
            kind: CHEST_REMOVE,
            slots: Vec::new(),
        };
        assert!(apply_chest_sync(&mut world, &removal));
        assert!(world.chest(1, 2).is_none());
        assert!(!apply_chest_sync(&mut world, &removal));
    }

    #[test]
    fn out_of_range_positions_are_rejected() {
        assert!(chest_request((usize::MAX, 0)).is_none());
        let sync = ChestSync {
            x: -1,
            y: 0,
            kind: CHEST_CONTENTS,
            slots: Vec::new(),
        };
        let mut world = World::new(4, 4).unwrap();
        assert!(!apply_chest_sync(&mut world, &sync));
    }
}
