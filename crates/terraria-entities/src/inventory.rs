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
}
