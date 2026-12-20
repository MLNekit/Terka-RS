//! Weapon cooldown and stats tests.

use terraria_entities::item::{ItemDefinition, ItemRegistry, WeaponStats};
use terraria_entities::weapon::WeaponUse;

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
            name: "Test Torch",
            max_stack: 99,
            icon: None,
            weapon: None,
        },
    ])
}

#[test]
fn cooldown_blocks_repeated_use() {
    let registry = registry();
    let bow = registry.definition(1).unwrap();
    let mut weapon = WeaponUse::new();
    let shot = weapon.try_use(bow).unwrap();
    assert_eq!(shot.damage, 25);
    assert_eq!(shot.projectile_speed, 500.0);
    assert!(weapon.try_use(bow).is_none());
    weapon.update(0.2);
    assert!(weapon.try_use(bow).is_some());
}

#[test]
fn non_weapon_items_do_not_fire() {
    let registry = registry();
    let torch = registry.definition(2).unwrap();
    let mut weapon = WeaponUse::new();
    assert!(weapon.try_use(torch).is_none());
}

#[test]
fn cooldown_never_goes_negative() {
    let mut weapon = WeaponUse::new();
    weapon.update(10.0);
    assert_eq!(weapon.cooldown(), 0.0);
}
