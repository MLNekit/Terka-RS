//! Item definitions and registry.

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
}
