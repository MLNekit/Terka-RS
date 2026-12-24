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

    /// Slot for an armor array index.
    #[must_use]
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Head),
            1 => Some(Self::Chest),
            2 => Some(Self::Legs),
            _ => None,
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
    /// Armor set it belongs to; a full matching set grants a bonus.
    pub set: u8,
}

/// Extra defense for wearing a full matching set.
pub const SET_BONUS_DEFENSE: i32 = 2;

/// Armor values by item id.
///
/// 26-28 are the iron, 29-31 the copper and 32-34 the gold pieces from the
/// client item registry.
#[must_use]
pub fn armor_stats(item: u16) -> Option<ArmorStats> {
    Some(match item {
        26 => ArmorStats {
            slot: ArmorSlot::Head,
            defense: 2,
            set: 1,
        },
        27 => ArmorStats {
            slot: ArmorSlot::Chest,
            defense: 3,
            set: 1,
        },
        28 => ArmorStats {
            slot: ArmorSlot::Legs,
            defense: 2,
            set: 1,
        },
        29 => ArmorStats {
            slot: ArmorSlot::Head,
            defense: 1,
            set: 2,
        },
        30 => ArmorStats {
            slot: ArmorSlot::Chest,
            defense: 2,
            set: 2,
        },
        31 => ArmorStats {
            slot: ArmorSlot::Legs,
            defense: 1,
            set: 2,
        },
        32 => ArmorStats {
            slot: ArmorSlot::Head,
            defense: 3,
            set: 3,
        },
        33 => ArmorStats {
            slot: ArmorSlot::Chest,
            defense: 4,
            set: 3,
        },
        34 => ArmorStats {
            slot: ArmorSlot::Legs,
            defense: 3,
            set: 3,
        },
        _ => return None,
    })
}

/// Total defense of the pieces in the three armor slots.
///
/// A full set of pieces from the same armor set adds
/// [`SET_BONUS_DEFENSE`].
#[must_use]
pub fn set_defense(armor: &[Option<ItemStack>; 3]) -> i32 {
    let stats: Vec<ArmorStats> = armor
        .iter()
        .flatten()
        .filter_map(|stack| armor_stats(stack.item))
        .collect();
    let base: i32 = stats.iter().map(|stats| stats.defense).sum();
    let full_set = stats.len() == 3 && stats.iter().all(|piece| piece.set == stats[0].set);
    base + if full_set { SET_BONUS_DEFENSE } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_iron_set_has_seven_defense_plus_the_bonus() {
        let armor = [
            Some(ItemStack { item: 26, stack: 1 }),
            Some(ItemStack { item: 27, stack: 1 }),
            Some(ItemStack { item: 28, stack: 1 }),
        ];
        assert_eq!(set_defense(&armor), 7 + SET_BONUS_DEFENSE);
    }

    #[test]
    fn a_full_copper_set_is_weaker_than_iron() {
        let copper = [
            Some(ItemStack { item: 29, stack: 1 }),
            Some(ItemStack { item: 30, stack: 1 }),
            Some(ItemStack { item: 31, stack: 1 }),
        ];
        let iron = [
            Some(ItemStack { item: 26, stack: 1 }),
            Some(ItemStack { item: 27, stack: 1 }),
            Some(ItemStack { item: 28, stack: 1 }),
        ];
        assert!(set_defense(&copper) < set_defense(&iron));
    }

    #[test]
    fn mixed_sets_get_no_bonus() {
        let armor = [
            Some(ItemStack { item: 26, stack: 1 }),
            Some(ItemStack { item: 30, stack: 1 }),
            Some(ItemStack { item: 34, stack: 1 }),
        ];
        assert_eq!(set_defense(&armor), 2 + 2 + 3);
    }

    #[test]
    fn unknown_items_add_no_defense() {
        let armor = [Some(ItemStack { item: 3, stack: 1 }), None, None];
        assert_eq!(set_defense(&armor), 0);
        assert_eq!(armor_stats(3), None);
    }
}
