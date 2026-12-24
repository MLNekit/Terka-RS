//! Crafting recipes and atomic crafting.
//!
//! A recipe lists ingredient stacks, one output stack and an optional station
//! (a tile id that must be within reach). Crafting is all-or-nothing: it only
//! consumes ingredients when the output fully fits in the inventory.

use std::collections::HashSet;
use std::hash::BuildHasher;

use crate::inventory::Inventory;
use crate::item::{ItemRegistry, ItemStack};

/// One crafting recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    /// Item produced.
    pub output: ItemStack,
    /// Items consumed, one entry per ingredient type.
    pub ingredients: Vec<ItemStack>,
    /// Required station tile id, or `None` for a hand recipe.
    pub station: Option<u16>,
}

/// All known recipes.
#[derive(Debug, Clone, Default)]
pub struct CraftingRegistry {
    recipes: Vec<Recipe>,
}

impl CraftingRegistry {
    /// Builds a registry from recipes.
    #[must_use]
    pub fn new(recipes: Vec<Recipe>) -> Self {
        Self { recipes }
    }

    /// Every recipe, craftable or not.
    #[must_use]
    pub fn recipes(&self) -> &[Recipe] {
        &self.recipes
    }

    /// Recipes whose ingredients and station are currently available.
    ///
    /// The result keeps registry order, so a UI index is stable within a frame.
    #[must_use]
    pub fn available<'a, S: BuildHasher>(
        &'a self,
        inventory: &Inventory,
        stations: &HashSet<u16, S>,
    ) -> Vec<&'a Recipe> {
        self.recipes
            .iter()
            .filter(|recipe| can_craft(recipe, inventory, stations))
            .collect()
    }
}

/// Whether a recipe has its station and all ingredients.
#[must_use]
pub fn can_craft<S: BuildHasher>(
    recipe: &Recipe,
    inventory: &Inventory,
    stations: &HashSet<u16, S>,
) -> bool {
    recipe
        .station
        .is_none_or(|station| stations.contains(&station))
        && recipe
            .ingredients
            .iter()
            .all(|ingredient| inventory.count(ingredient.item) >= u32::from(ingredient.stack))
}

/// Crafts one output, consuming ingredients. Returns `false` when the
/// ingredients are missing or the output does not fully fit.
///
/// Station requirements are checked by the caller (for example through
/// [`CraftingRegistry::available`]).
pub fn craft(recipe: &Recipe, inventory: &mut Inventory, registry: &ItemRegistry) -> bool {
    if recipe
        .ingredients
        .iter()
        .any(|ingredient| inventory.count(ingredient.item) < u32::from(ingredient.stack))
    {
        return false;
    }
    if inventory.capacity_for(recipe.output.item, registry) < u32::from(recipe.output.stack) {
        return false;
    }
    for ingredient in &recipe.ingredients {
        inventory.remove(ingredient.item, ingredient.stack);
    }
    inventory.add(recipe.output.item, recipe.output.stack, registry);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::ItemDefinition;

    fn registry() -> ItemRegistry {
        let item = |id, name, max_stack| ItemDefinition {
            id,
            name,
            max_stack,
            icon: None,
            weapon: None,
        };
        ItemRegistry::from_definitions(vec![
            item(2, "Torch", 99),
            item(3, "Gel", 99),
            item(7, "Wood", 999),
            item(1, "Wooden Bow", 1),
        ])
    }

    fn inventory() -> Inventory {
        let mut inventory = Inventory::try_new(3).unwrap();
        inventory.add(7, 20, &registry());
        inventory.add(3, 5, &registry());
        inventory
    }

    fn torch_recipe() -> Recipe {
        Recipe {
            output: ItemStack { item: 2, stack: 3 },
            ingredients: vec![
                ItemStack { item: 7, stack: 1 },
                ItemStack { item: 3, stack: 1 },
            ],
            station: None,
        }
    }

    fn bow_recipe() -> Recipe {
        Recipe {
            output: ItemStack { item: 1, stack: 1 },
            ingredients: vec![ItemStack { item: 7, stack: 10 }],
            station: Some(18),
        }
    }

    #[test]
    fn hand_recipe_is_available_with_ingredients() {
        let inventory = inventory();
        assert!(can_craft(&torch_recipe(), &inventory, &HashSet::new()));
    }

    #[test]
    fn missing_ingredient_blocks_the_recipe() {
        let mut inventory = inventory();
        inventory.remove(3, 5);
        assert!(!can_craft(&torch_recipe(), &inventory, &HashSet::new()));
    }

    #[test]
    fn station_recipe_needs_the_station() {
        let inventory = inventory();
        assert!(!can_craft(&bow_recipe(), &inventory, &HashSet::new()));
        let stations = HashSet::from([18]);
        assert!(can_craft(&bow_recipe(), &inventory, &stations));
    }

    #[test]
    fn available_keeps_registry_order_and_filters() {
        let registry = CraftingRegistry::new(vec![bow_recipe(), torch_recipe()]);
        let inventory = inventory();
        assert_eq!(registry.available(&inventory, &HashSet::new()).len(), 1);
        assert_eq!(
            registry.available(&inventory, &HashSet::from([18]))[0]
                .output
                .item,
            1
        );
    }

    #[test]
    fn crafting_consumes_ingredients_and_adds_the_output() {
        let mut inventory = inventory();
        assert!(craft(&torch_recipe(), &mut inventory, &registry()));
        assert_eq!(inventory.count(7), 19);
        assert_eq!(inventory.count(3), 4);
        assert_eq!(inventory.count(2), 3);
    }

    #[test]
    fn crafting_fails_atomically_when_the_output_does_not_fit() {
        let full_registry = ItemRegistry::from_definitions(vec![
            ItemDefinition {
                id: 2,
                name: "Torch",
                max_stack: 1,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 7,
                name: "Wood",
                max_stack: 999,
                icon: None,
                weapon: None,
            },
            ItemDefinition {
                id: 3,
                name: "Gel",
                max_stack: 999,
                icon: None,
                weapon: None,
            },
        ]);
        // Both slots are occupied and no slot can hold the torch output.
        let mut inventory = Inventory::try_new(2).unwrap();
        inventory.add(7, 10, &full_registry);
        inventory.add(3, 10, &full_registry);
        assert!(!craft(&torch_recipe(), &mut inventory, &full_registry));
        assert_eq!(inventory.count(7), 10);
        assert_eq!(inventory.count(3), 10);
        assert_eq!(inventory.count(2), 0);
    }
}
