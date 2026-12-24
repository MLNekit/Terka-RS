//! Chest inventories stored alongside world tiles.
//!
//! Item ids here are raw world-level ids. The client translates them through
//! its item registry. Real `.wld` chests store Terraria item ids, so a future
//! mapping layer can load them without changing this storage.

/// One item stack in a chest slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChestItem {
    /// Item type id.
    pub item: u16,
    /// Number of items in the stack.
    pub stack: u16,
}

impl ChestItem {
    /// Creates a stack.
    #[must_use]
    pub fn new(item: u16, stack: u16) -> Self {
        Self { item, stack }
    }
}

/// A named, fixed-size chest inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chest {
    name: String,
    items: Vec<Option<ChestItem>>,
}

impl Chest {
    /// Slots in a chest created with [`Chest::new`].
    pub const DEFAULT_SLOTS: usize = 20;

    /// Creates an empty, unnamed chest with [`Chest::DEFAULT_SLOTS`] slots.
    #[must_use]
    pub fn new() -> Self {
        Self::with_slots(Self::DEFAULT_SLOTS)
    }

    /// Creates an empty chest with `slots` slots.
    #[must_use]
    pub fn with_slots(slots: usize) -> Self {
        Self {
            name: String::new(),
            items: vec![None; slots],
        }
    }

    /// Builds a chest from exact slot contents; `None` is an empty slot.
    #[must_use]
    pub fn from_items(items: Vec<Option<ChestItem>>) -> Self {
        Self {
            name: String::new(),
            items,
        }
    }

    /// Player-given name, empty when unnamed.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Renames the chest.
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Number of slots.
    #[must_use]
    pub fn slots(&self) -> usize {
        self.items.len()
    }

    /// All slots; `None` is an empty slot.
    #[must_use]
    pub fn items(&self) -> &[Option<ChestItem>] {
        &self.items
    }

    /// Stack at `index`, if any.
    #[must_use]
    pub fn item(&self, index: usize) -> Option<ChestItem> {
        self.items.get(index).copied().flatten()
    }

    /// Whether every slot is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.iter().all(Option::is_none)
    }

    /// Stores a stack in the first empty slot.
    ///
    /// Returns the stack back when the chest is full.
    pub fn add(&mut self, item: ChestItem) -> Option<ChestItem> {
        for slot in &mut self.items {
            if slot.is_none() {
                *slot = Some(item);
                return None;
            }
        }
        Some(item)
    }

    /// Removes and returns the stack at `index`.
    pub fn take(&mut self, index: usize) -> Option<ChestItem> {
        self.items.get_mut(index)?.take()
    }

    /// Empties the chest and returns every stored stack.
    pub fn drain(&mut self) -> Vec<ChestItem> {
        self.items.drain(..).flatten().collect()
    }
}

impl Default for Chest {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_chest_is_empty_and_unnamed() {
        let chest = Chest::new();
        assert_eq!(chest.slots(), Chest::DEFAULT_SLOTS);
        assert!(chest.is_empty());
        assert_eq!(chest.name(), "");
    }

    #[test]
    fn stacks_fill_slots_in_order() {
        let mut chest = Chest::with_slots(2);
        assert_eq!(chest.add(ChestItem::new(2, 5)), None);
        assert_eq!(chest.add(ChestItem::new(9, 1)), None);
        assert_eq!(
            chest.add(ChestItem::new(5, 50)),
            Some(ChestItem::new(5, 50))
        );
        assert_eq!(
            chest.items(),
            &[Some(ChestItem::new(2, 5)), Some(ChestItem::new(9, 1))]
        );
        assert!(!chest.is_empty());
    }

    #[test]
    fn take_empties_one_slot() {
        let mut chest = Chest::new();
        chest.add(ChestItem::new(2, 5));
        assert_eq!(chest.item(0), Some(ChestItem::new(2, 5)));
        assert_eq!(chest.take(0), Some(ChestItem::new(2, 5)));
        assert_eq!(chest.take(0), None);
        assert!(chest.is_empty());
    }

    #[test]
    fn drain_returns_all_stacks() {
        let mut chest = Chest::new();
        chest.add(ChestItem::new(2, 5));
        chest.add(ChestItem::new(9, 1));
        let drained = chest.drain();
        assert_eq!(drained, [ChestItem::new(2, 5), ChestItem::new(9, 1)]);
        assert!(chest.is_empty());
    }

    #[test]
    fn name_is_kept() {
        let mut chest = Chest::new();
        chest.set_name("Loot");
        assert_eq!(chest.name(), "Loot");
    }
}
