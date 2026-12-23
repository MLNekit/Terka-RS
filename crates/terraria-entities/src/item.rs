//! Item definitions and registry.

use crate::buffs::BuffKind;
use crate::player::Player;

/// Combat values of a usable weapon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponStats {
    /// Damage per hit.
    pub damage: i32,
    /// Seconds between uses.
    pub use_time: f32,
    /// Projectile speed in pixels per second.
    pub projectile_speed: f32,
}

/// Static definition of an item type.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemDefinition {
    /// Stable item type id.
    pub id: u16,
    /// Display name.
    pub name: &'static str,
    /// Maximum stack size.
    pub max_stack: u16,
    /// Terraria item texture id (`Images/Item_<id>.xnb`), when known.
    pub icon: Option<u16>,
    /// Weapon values, or `None` for non-weapons.
    pub weapon: Option<WeaponStats>,
}

/// One-use item effect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Consumable {
    /// Restores life and grants a buff.
    Potion {
        /// Life restored.
        heal: i32,
        /// Buff granted.
        buff: BuffKind,
        /// Buff duration in seconds.
        seconds: f32,
    },
    /// Starts a goblin invasion; owned by the world simulation, not a player.
    GoblinBattleStandard,
    /// Starts a Pumpkin Moon; owned by the world simulation, not a player.
    PumpkinMoonMedallion,
    /// Starts a Frost Moon; owned by the world simulation, not a player.
    NaughtyPresent,
    /// Starts a Pirate Invasion; owned by the world simulation, not a player.
    PirateMap,
    /// Starts Martian Madness; owned by the world simulation, not a player.
    MartianBeacon,
}

impl Consumable {
    /// Applies the player-facing part of the effect.
    ///
    /// World effects such as an invasion are handled by the server.
    pub fn apply(self, player: &mut Player) {
        match self {
            Self::Potion {
                heal,
                buff,
                seconds,
            } => {
                player.heal(heal);
                player.buffs_mut().apply(buff, seconds);
            }
            Self::GoblinBattleStandard
            | Self::PumpkinMoonMedallion
            | Self::NaughtyPresent
            | Self::PirateMap
            | Self::MartianBeacon => {}
        }
    }
}

/// Effect of a built-in consumable item, by item id.
///
/// The client and the server share this table, so the server can validate a
/// use request without trusting effect data from the client.
#[must_use]
pub fn consumable_effect(item: u16) -> Option<Consumable> {
    match item {
        16 => Some(Consumable::Potion {
            heal: 50,
            buff: BuffKind::Regeneration,
            seconds: 5.0,
        }),
        17 => Some(Consumable::Potion {
            heal: 100,
            buff: BuffKind::Regeneration,
            seconds: 8.0,
        }),
        18 => Some(Consumable::GoblinBattleStandard),
        23 => Some(Consumable::PumpkinMoonMedallion),
        24 => Some(Consumable::NaughtyPresent),
        25 => Some(Consumable::PirateMap),
        44 => Some(Consumable::MartianBeacon),
        _ => None,
    }
}

/// A stack of one item type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemStack {
    /// Item type id.
    pub item: u16,
    /// Number of items in the stack.
    pub stack: u16,
}

/// Lookup table of item definitions by id.
#[derive(Debug, Clone, Default)]
pub struct ItemRegistry {
    definitions: Vec<ItemDefinition>,
}

impl ItemRegistry {
    /// Builds a registry from definitions. The first definition of an id wins.
    #[must_use]
    pub fn from_definitions(definitions: Vec<ItemDefinition>) -> Self {
        Self { definitions }
    }

    /// Finds a definition by id.
    #[must_use]
    pub fn definition(&self, id: u16) -> Option<&ItemDefinition> {
        self.definitions.iter().find(|item| item.id == id)
    }

    /// Maximum stack size of an item type.
    #[must_use]
    pub fn max_stack(&self, id: u16) -> Option<u16> {
        self.definition(id).map(|item| item.max_stack)
    }

    /// The prototype item table shared by the client and the server.
    #[allow(clippy::too_many_lines)]
    #[must_use]
    pub fn prototype() -> Self {
        Self::from_definitions(vec![
            ItemDefinition {
                id: 1,
                name: "Wooden Bow",
                max_stack: 1,
                icon: Some(39),
                weapon: Some(WeaponStats {
                    damage: 25,
                    use_time: 0.2,
                    projectile_speed: 500.0,
                }),
            },
            ItemDefinition {
                id: 2,
                name: "Torch",
                max_stack: 99,
                icon: Some(8),
                weapon: None,
            },
            ItemDefinition {
                id: 3,
                name: "Gel",
                max_stack: 99,
                icon: Some(23),
                weapon: None,
            },
            ItemDefinition {
                id: 4,
                name: "Demonite Ore",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 5,
                name: "Dirt Block",
                max_stack: 999,
                icon: Some(2),
                weapon: None,
            },
            ItemDefinition {
                id: 6,
                name: "Stone Block",
                max_stack: 999,
                icon: Some(3),
                weapon: None,
            },
            ItemDefinition {
                id: 7,
                name: "Wood",
                max_stack: 999,
                icon: Some(9),
                weapon: None,
            },
            ItemDefinition {
                id: 8,
                name: "Sand Block",
                max_stack: 999,
                icon: Some(42),
                weapon: None,
            },
            ItemDefinition {
                id: 9,
                name: "Copper Ore",
                max_stack: 999,
                icon: Some(12),
                weapon: None,
            },
            ItemDefinition {
                id: 10,
                name: "Iron Ore",
                max_stack: 999,
                icon: Some(13),
                weapon: None,
            },
            ItemDefinition {
                id: 11,
                name: "Silver Ore",
                max_stack: 999,
                icon: Some(14),
                weapon: None,
            },
            ItemDefinition {
                id: 12,
                name: "Gold Ore",
                max_stack: 999,
                icon: Some(15),
                weapon: None,
            },
            ItemDefinition {
                id: 13,
                name: "Copper Pickaxe",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 14,
                name: "Work Bench",
                max_stack: 99,
                icon: Some(36),
                weapon: None,
            },
            ItemDefinition {
                id: 15,
                name: "Slime Crown",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 16,
                name: "Lesser Healing Potion",
                max_stack: 30,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 17,
                name: "Healing Potion",
                max_stack: 30,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 18,
                name: "Goblin Battle Standard",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 19,
                name: "Suspicious Looking Eye",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 20,
                name: "Abeemination",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 21,
                name: "Mechanical Skull",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 22,
                name: "Lihzahrd Power Cell",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 23,
                name: "Pumpkin Moon Medallion",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 24,
                name: "Naughty Present",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 25,
                name: "Pirate Map",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 26,
                name: "Iron Helmet",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 27,
                name: "Iron Chainmail",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 28,
                name: "Iron Greaves",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 29,
                name: "Copper Helmet",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 30,
                name: "Copper Chainmail",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 31,
                name: "Copper Greaves",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 32,
                name: "Gold Helmet",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 33,
                name: "Gold Chainmail",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 34,
                name: "Gold Greaves",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 35,
                name: "Shackle",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 36,
                name: "Band of Regeneration",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 37,
                name: "Hermes Boots",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 38,
                name: "Red Wrench",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 39,
                name: "Lever",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 40,
                name: "1 Second Timer",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 41,
                name: "Blue Wrench",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 42,
                name: "Green Wrench",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 43,
                name: "Yellow Wrench",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 44,
                name: "Martian Beacon",
                max_stack: 20,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 45,
                name: "Wood Wall",
                max_stack: 999,
                icon: Some(30),
                weapon: None,
            },
            ItemDefinition {
                id: 46,
                name: "Copper Hammer",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            // A real Terraria id, shared with the Skeleton's rare drop.
            ItemDefinition {
                id: 118,
                name: "Hook",
                max_stack: 1,
                icon: Some(118),
                weapon: None,
            },
            ItemDefinition {
                id: 119,
                name: "Copper Coin",
                max_stack: 100,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 120,
                name: "Silver Coin",
                max_stack: 100,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 121,
                name: "Gold Coin",
                max_stack: 100,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 122,
                name: "Platinum Coin",
                max_stack: 100,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 123,
                name: "Mushroom Cap",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 124,
                name: "Strange Glowing Mushroom",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 125,
                name: "My Son",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 126,
                name: "Dark Blue Solution",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 127,
                name: "Mushroom Spear",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 128,
                name: "Hammush",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 129,
                name: "Autohammer",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 130,
                name: "Wood Fishing Pole",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 131,
                name: "Worm",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 132,
                name: "Bass",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 133,
                name: "Trout",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 134,
                name: "Salmon",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 135,
                name: "Neon Tetra",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 136,
                name: "Ebonkoi",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 137,
                name: "Princess Fish",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 138,
                name: "Wooden Crate",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 139,
                name: "Old Shoe",
                max_stack: 99,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 140,
                name: "Golden Fishing Rod",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 141,
                name: "Hotline Fishing Hook",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 142,
                name: "Fin Wings",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 143,
                name: "Bottomless Water Bucket",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 144,
                name: "Super Absorbant Sponge",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 145,
                name: "Golden Bug Net",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 146,
                name: "Fish Hook",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 147,
                name: "Minecarp",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 148,
                name: "Mermaid Head",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 149,
                name: "Mermaid Top",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 150,
                name: "Mermaid Tail",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 151,
                name: "Fish Costume Mask",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 152,
                name: "Fish Costume Shirt",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 153,
                name: "Fish Costume Pants",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 154,
                name: "High Test Fishing Line",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 155,
                name: "Angler Earring",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 156,
                name: "Tackle Box",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 157,
                name: "Fisherman's Pocket Guide",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 158,
                name: "Weather Radio",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 159,
                name: "Sextant",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 160,
                name: "Fishing Bobber",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 161,
                name: "Fishing Potion",
                max_stack: 30,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 162,
                name: "Sonar Potion",
                max_stack: 30,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 163,
                name: "Crate Potion",
                max_stack: 30,
                icon: None,
                weapon: None,
            },
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_healing_potion_heals_and_buffs() {
        let mut player = Player::new(0.0, 0.0);
        assert!(player.take_damage(60));
        consumable_effect(16).unwrap().apply(&mut player);
        assert_eq!(player.life(), 90);
        assert!(player.buffs().is_active(BuffKind::Regeneration));
    }

    #[test]
    fn the_prototype_registry_covers_the_builtin_items() {
        let registry = ItemRegistry::prototype();
        assert_eq!(registry.max_stack(3), Some(99)); // Gel
        assert_eq!(registry.max_stack(1), Some(1)); // Wooden Bow
        // The Skeleton's rare drop is a real, pickupable item.
        assert_eq!(registry.max_stack(118), Some(1)); // Hook
        assert!(
            registry
                .definition(1)
                .is_some_and(|item| item.weapon.is_some())
        );
        // Every built-in consumable has a registry entry.
        for id in [16, 18, 23, 24, 25, 44] {
            assert!(consumable_effect(id).is_some());
            assert!(registry.definition(id).is_some(), "missing item {id}");
        }
        // The fishing items are real, stackable entries.
        for id in 130..=163 {
            assert!(
                registry.definition(id).is_some(),
                "missing fishing item {id}"
            );
        }
    }

    #[test]
    fn unknown_items_have_no_effect() {
        assert_eq!(consumable_effect(0), None);
        assert_eq!(consumable_effect(15), None);
    }

    #[test]
    fn event_items_have_no_player_effect() {
        let mut player = Player::new(0.0, 0.0);
        let before = player.life();
        consumable_effect(18).unwrap().apply(&mut player);
        consumable_effect(23).unwrap().apply(&mut player);
        consumable_effect(24).unwrap().apply(&mut player);
        consumable_effect(25).unwrap().apply(&mut player);
        consumable_effect(44).unwrap().apply(&mut player);
        assert_eq!(player.life(), before);
        assert_eq!(player.buffs().entries().len(), 0);
    }
}
