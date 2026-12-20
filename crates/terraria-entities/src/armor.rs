//! Armor pieces and their defense values.

use crate::item::ItemStack;

/// Equipment slot for an armor piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmorSlot {
    /// Helmet.
    Head,
    /// Chest piece.
    Chest,
    /// Legs.
    Legs,
}

impl ArmorSlot {
    /// Index into the player's armor array.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Head => 0,
            Self::Chest => 1,
            Self::Legs => 2,
        }
    }
}

/// Slot and defense of one armor item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmorStats {
    /// Slot the piece fits.
    pub slot: ArmorSlot,
    /// Defense it adds.
    pub defense: i32,
}

/// Armor values by item id.
///
/// 26-28 are the iron helmet, chainmail and greaves from the client item
/// registry.
#[must_use]
pub fn armor_stats(item: u16) -> Option<ArmorStats> {
    Some(match item {
        26 => ArmorStats {
            slot: ArmorSlot::Head,
            defense: 2,
        },
        27 => ArmorStats {
            slot: ArmorSlot::Chest,
            defense: 3,
        },
        28 => ArmorStats {
            slot: ArmorSlot::Legs,
            defense: 2,
        },
        _ => return None,
    })
}

/// Total defense of the pieces in the three armor slots.
#[must_use]
pub fn set_defense(armor: &[Option<ItemStack>; 3]) -> i32 {
    armor
        .iter()
        .flatten()
        .filter_map(|stack| armor_stats(stack.item))
        .map(|stats| stats.defense)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_iron_set_has_seven_defense() {
        let armor = [
            Some(ItemStack { item: 26, stack: 1 }),
            Some(ItemStack { item: 27, stack: 1 }),
            Some(ItemStack { item: 28, stack: 1 }),
        ];
        assert_eq!(set_defense(&armor), 7);
    }

    #[test]
    fn unknown_items_add_no_defense() {
        let armor = [Some(ItemStack { item: 3, stack: 1 }), None, None];
        assert_eq!(set_defense(&armor), 0);
        assert_eq!(armor_stats(3), None);
    }
}
