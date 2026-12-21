//! Probabilistic NPC loot.
//!
//! A table has a fallback chain (the first successful roll wins, like the
//! original's rare drops) and independent extras (each rolled on its own).

use terraria_core::rng::SplitMix64;

use crate::item::ItemStack;

/// One possible drop with its probability.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LootEntry {
    /// Item id.
    pub item: u16,
    /// Stack size.
    pub stack: u16,
    /// Probability in `0..=1`.
    pub chance: f32,
}

/// A fallback chain plus independent extra drops.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootTable {
    chain: Vec<LootEntry>,
    extras: Vec<LootEntry>,
}

impl LootTable {
    /// Creates a table from a fallback chain and independent extras.
    #[must_use]
    pub fn new(chain: Vec<LootEntry>, extras: Vec<LootEntry>) -> Self {
        Self { chain, extras }
    }

    /// Rolls the table with `rng`.
    ///
    /// At most one chain entry drops (the first success), and every extra
    /// that succeeds drops.
    #[must_use]
    pub fn roll(&self, rng: &mut SplitMix64) -> Vec<ItemStack> {
        let mut out = Vec::new();
        for entry in &self.chain {
            if rng.next_f32() < entry.chance {
                out.push(ItemStack {
                    item: entry.item,
                    stack: entry.stack,
                });
                break;
            }
        }
        for entry in &self.extras {
            if rng.next_f32() < entry.chance {
                out.push(ItemStack {
                    item: entry.item,
                    stack: entry.stack,
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(item: u16, chance: f32) -> LootEntry {
        LootEntry {
            item,
            stack: 1,
            chance,
        }
    }

    #[test]
    fn certain_entries_always_drop() {
        let table = LootTable::new(vec![], vec![entry(10, 1.0)]);
        let mut rng = SplitMix64::new(1);
        for _ in 0..10 {
            assert_eq!(table.roll(&mut rng).len(), 1);
        }
    }

    #[test]
    fn impossible_entries_never_drop() {
        let table = LootTable::new(vec![entry(10, 0.0)], vec![entry(11, 0.0)]);
        let mut rng = SplitMix64::new(1);
        for _ in 0..10 {
            assert_eq!(table.roll(&mut rng).len(), 0);
        }
    }

    #[test]
    fn the_chain_drops_at_most_one_item() {
        let table = LootTable::new(
            vec![entry(1, 1.0), entry(2, 1.0), entry(3, 1.0)],
            vec![],
        );
        let mut rng = SplitMix64::new(7);
        for _ in 0..10 {
            let drops = table.roll(&mut rng);
            assert_eq!(drops.len(), 1);
            assert_eq!(drops[0].item, 1);
        }
    }

    #[test]
    fn rolls_are_deterministic_for_a_seed() {
        let table = LootTable::new(
            vec![entry(1, 0.5), entry(2, 0.5)],
            vec![entry(3, 0.25), entry(4, 0.01)],
        );
        let mut first = SplitMix64::new(42);
        let mut second = SplitMix64::new(42);
        for _ in 0..20 {
            assert_eq!(table.roll(&mut first), table.roll(&mut second));
        }
    }
}
