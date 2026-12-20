//! Inventory stacking and selection tests.

use terraria_entities::inventory::Inventory;
use terraria_entities::item::{ItemDefinition, ItemRegistry, WeaponStats};

fn registry() -> ItemRegistry {
    ItemRegistry::from_definitions(vec![
        ItemDefinition {
            id: 1,
            name: "Test Bow",
            max_stack: 1,
            icon: None,
            weapon: Some(WeaponStats {
                damage: 25,
                use_time: 0.2,
                projectile_speed: 500.0,
            }),
        },
        ItemDefinition {
            id: 2,
            name: "Test Bundle",
            max_stack: 5,
            icon: None,
            weapon: None,
        },
    ])
}

#[test]
fn stacks_into_existing_and_empty_slots() {
    let registry = registry();
    let mut inventory = Inventory::try_new(2).unwrap();
    assert_eq!(inventory.add(2, 12, &registry), 2);
    let slots = inventory.slots();
    assert_eq!(slots[0].unwrap().stack, 5);
    assert_eq!(slots[1].unwrap().stack, 5);
}

#[test]
fn unknown_items_are_returned_unchanged() {
    let registry = registry();
    let mut inventory = Inventory::try_new(2).unwrap();
    assert_eq!(inventory.add(999, 4, &registry), 4);
    assert!(inventory.slots().iter().all(Option::is_none));
}

#[test]
fn selection_is_bounded() {
    let mut inventory = Inventory::try_new(3).unwrap();
    assert_eq!(inventory.selected_index(), 0);
    assert!(inventory.select(2));
    assert_eq!(inventory.selected_index(), 2);
    assert!(!inventory.select(3));
    assert_eq!(inventory.selected_index(), 2);
}

#[test]
fn take_one_decrements_then_clears_the_slot() {
    let registry = registry();
    let mut inventory = Inventory::try_new(1).unwrap();
    inventory.add(2, 2, &registry);
    assert_eq!(inventory.take_one(0).unwrap().stack, 2);
    assert_eq!(inventory.slots()[0].unwrap().stack, 1);
    assert_eq!(inventory.take_one(0).unwrap().stack, 1);
    assert!(inventory.slots()[0].is_none());
    assert!(inventory.take_one(0).is_none());
}

#[test]
fn zero_slots_are_rejected() {
    assert!(Inventory::try_new(0).is_err());
}

#[test]
fn replace_swaps_all_slots_and_clamps_the_selection() {
    use terraria_entities::item::ItemStack;

    let mut inventory = Inventory::try_new(3).unwrap();
    let slots = vec![
        Some(ItemStack { item: 2, stack: 5 }),
        None,
        Some(ItemStack { item: 1, stack: 1 }),
    ];
    assert!(inventory.replace(slots.clone(), 9));
    assert_eq!(inventory.slots(), slots.as_slice());
    assert_eq!(inventory.selected_index(), 2);
    assert!(!inventory.replace(Vec::new(), 0));
    assert_eq!(inventory.slots(), slots.as_slice());
}
