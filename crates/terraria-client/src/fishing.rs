//! Local fishing session: one cast bobber with its rod, bait and RNG.

// Rolls are bounded small integers converted to f32 for chances.
#![allow(clippy::cast_precision_loss)]

use terraria_core::SplitMix64;
use terraria_core::LiquidKind;
use terraria_entities::fishing::{
    Bobber, BobberEvent, BobberState, FishingContext, FishingGear, MoonPhase, bait_loss_chance,
    bait_power, can_fish, catch_item, catch_kind, fishing_power, pole_power, size_factor,
};

/// A landed catch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Catch {
    /// Item id given to the player.
    pub item: u16,
    /// Whether one bait item is consumed.
    pub bait_consumed: bool,
}

/// One cast bobber with its rod, bait and RNG.
#[derive(Debug, Clone)]
pub struct FishingSession {
    bobber: Bobber,
    power: u32,
    position: (f32, f32),
    water_tiles: usize,
    bait: Option<u16>,
    rng: SplitMix64,
}

impl FishingSession {
    /// Casts at `position` into a water body of `water_tiles`.
    ///
    /// Weather, moon and Blood Moon are neutral for now; the client has not
    /// wired them into the power yet.
    #[must_use]
    pub fn cast(
        rod: u16,
        bait: Option<u16>,
        position: (f32, f32),
        water_tiles: usize,
        time: f32,
        seed: u64,
    ) -> Self {
        let gear = FishingGear {
            rod: pole_power(rod).unwrap_or(0),
            bait: bait.and_then(bait_power).unwrap_or(0),
            ..FishingGear::default()
        };
        let context = FishingContext {
            time,
            raining: false,
            cloudy: false,
            moon: MoonPhase::Full,
            blood_moon: false,
            water_tiles,
            liquid: LiquidKind::Water,
        };
        let mut bobber = Bobber::new(fishing_power(gear, context), false, seed);
        bobber.cast();
        Self {
            bobber,
            power: fishing_power(gear, context),
            position,
            water_tiles,
            bait,
            rng: SplitMix64::new(seed ^ 0x9E37_79B9_7F4A_7C15),
        }
    }

    /// Whether a water body this size can be fished at all.
    #[must_use]
    pub fn can_cast_at(water_tiles: usize) -> bool {
        can_fish(water_tiles, LiquidKind::Water)
    }

    /// Bobber position in world pixels.
    #[must_use]
    pub fn position(&self) -> (f32, f32) {
        self.position
    }

    /// Bobber state.
    #[must_use]
    pub fn state(&self) -> BobberState {
        self.bobber.state()
    }

    /// Shakes left in the bite animation.
    #[must_use]
    pub fn shakes(&self) -> u8 {
        self.bobber.shakes()
    }

    /// Fishing power of this cast.
    #[must_use]
    pub fn power(&self) -> u32 {
        self.power
    }

    /// Advances the bobber one tick.
    pub fn update(&mut self) {
        let _ = self.bobber.update();
    }

    /// Reels in; returns the catch when a biting fish is landed.
    pub fn reel(&mut self) -> Option<Catch> {
        if self.bobber.reel() != BobberEvent::Caught {
            return None;
        }
        let penalty = size_factor(self.water_tiles, LiquidKind::Water) < 1.0;
        let kind = catch_kind(&mut self.rng, self.power, penalty, false);
        let bait_consumed = self.bait.is_some_and(|bait| {
            let chance = bait_loss_chance(bait_power(bait).unwrap_or(0), false);
            (self.rng.next_u64() % 1000) as f32 / 1000.0 < chance
        });
        Some(Catch {
            item: catch_item(kind),
            bait_consumed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_entities::fishing::items;

    #[test]
    fn a_cast_in_water_builds_power() {
        let session = FishingSession::cast(
            items::WOOD_FISHING_POLE,
            Some(items::WORM),
            (100.0, 200.0),
            300,
            0.0,
            7,
        );
        assert!(session.power() > 0, "no fishing power");
        assert_eq!(session.state(), BobberState::Waiting);
        assert_eq!(session.position(), (100.0, 200.0));
    }

    #[test]
    fn small_water_cannot_be_fished() {
        assert!(!FishingSession::can_cast_at(10));
        assert!(FishingSession::can_cast_at(300));
    }

    #[test]
    fn a_bite_can_be_reeled_into_a_catch() {
        let mut session = FishingSession::cast(
            items::WOOD_FISHING_POLE,
            Some(items::WORM),
            (100.0, 200.0),
            300,
            30.0,
            7,
        );
        for _ in 0..10_000 {
            session.update();
            if session.state() == BobberState::Biting {
                break;
            }
        }
        assert_eq!(session.state(), BobberState::Biting, "no bite in 10000 ticks");
        let catch = session.reel().expect("no catch while biting");
        assert_ne!(catch.item, 0);
    }
}
