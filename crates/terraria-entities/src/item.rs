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
