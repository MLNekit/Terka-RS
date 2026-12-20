//! Player inventory slots.

use crate::item::{ItemRegistry, ItemStack};

/// Errors when creating an inventory.
#[derive(Debug, thiserror::Error)]
pub enum InventoryError {
    /// An inventory needs at least one slot.
    #[error("inventory needs at least one slot")]
    NoSlots,
}

/// Fixed-size set of item stacks with one selected hotbar slot.
#[derive(Debug, Clone)]
pub struct Inventory {
    slots: Vec<Option<ItemStack>>,
    selected: usize,
}

impl Inventory {
    /// Creates an inventory with `slot_count` empty slots.
    pub fn try_new(slot_count: usize) -> Result<Self, InventoryError> {
        if slot_count == 0 {
            return Err(InventoryError::NoSlots);
        }
        Ok(Self {
            slots: vec![None; slot_count],
            selected: 0,
        })
    }

    /// All slots.
    #[must_use]
    pub fn slots(&self) -> &[Option<ItemStack>] {
        &self.slots
    }

    /// Selected slot index.
    #[must_use]
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// Stack in the selected slot.
    #[must_use]
    pub fn selected(&self) -> Option<ItemStack> {
        self.slots.get(self.selected).copied().flatten()
    }

    /// Selects a slot. Returns `false` outside the inventory.
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.slots.len() {
            return false;
        }
        self.selected = index;
        true
    }

    /// Replaces every slot and the selection.
    ///
    /// Returns `false` for an empty slot list; the selection is clamped to
    /// the new slot count.
    pub fn replace(&mut self, slots: Vec<Option<ItemStack>>, selected: usize) -> bool {
        if slots.is_empty() {
            return false;
        }
        self.slots = slots;
        self.selected = selected.min(self.slots.len() - 1);
        true
    }

    /// Adds items, filling existing stacks first. Returns the leftover count.
    pub fn add(&mut self, item: u16, count: u16, registry: &ItemRegistry) -> u16 {
        let Some(max_stack) = registry.max_stack(item).filter(|max| *max > 0) else {
            return count;
        };
        let mut left = count;
        for slot in &mut self.slots {
            if left == 0 {
                break;
            }
            if let Some(stack) = slot
                && stack.item == item
                && stack.stack < max_stack
            {
                let moved = left.min(max_stack - stack.stack);
                stack.stack += moved;
                left -= moved;
            }
        }
        for slot in &mut self.slots {
            if left == 0 {
                break;
            }
            if slot.is_none() {
                let moved = left.min(max_stack);
                *slot = Some(ItemStack { item, stack: moved });
                left -= moved;
            }
        }
        left
    }

    /// Removes one item from a slot and returns the stack before removal.
    pub fn take_one(&mut self, index: usize) -> Option<ItemStack> {
        let slot = self.slots.get_mut(index)?;
        let stack = slot.as_mut()?;
        let taken = *stack;
        stack.stack -= 1;
        if stack.stack == 0 {
            *slot = None;
        }
        Some(taken)
    }

    /// Total number of `item` across all slots.
    #[must_use]
    pub fn count(&self, item: u16) -> u32 {
        self.slots
            .iter()
            .flatten()
            .filter(|stack| stack.item == item)
            .map(|stack| u32::from(stack.stack))
            .sum()
    }

    /// Removes up to `count` of `item`. Returns how many were removed.
    pub fn remove(&mut self, item: u16, count: u16) -> u16 {
        let mut left = count;
        let mut removed = 0;
        for slot in &mut self.slots {
            if left == 0 {
                break;
            }
            let Some(stack) = slot else {
                continue;
            };
            if stack.item != item {
                continue;
            }
            let taken = left.min(stack.stack);
            stack.stack -= taken;
            left -= taken;
            removed += taken;
            if stack.stack == 0 {
                *slot = None;
            }
        }
        removed
    }

    /// How many more of `item` could be stored, given each type's max stack.
    #[must_use]
    pub fn capacity_for(&self, item: u16, registry: &ItemRegistry) -> u32 {
        let Some(max_stack) = registry.max_stack(item).filter(|max| *max > 0) else {
            return 0;
        };
        self.slots
            .iter()
            .map(|slot| match slot {
                Some(stack) if stack.item == item => u32::from(max_stack - stack.stack),
                Some(_) => 0,
                None => u32::from(max_stack),
            })
            .sum()
    }
}
