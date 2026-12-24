//! Timed buffs and debuffs.

/// A timed status effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuffKind {
    /// Burning: damage over time.
    OnFire,
    /// Poisoned: slower damage over time.
    Poisoned,
    /// Regenerating health.
    Regeneration,
    /// Petrified: movement and item use are blocked.
    Stoned,
    /// Slowed: movement speed is halved.
    Slow,
    /// Cursed: item use is disabled (effect not wired yet).
    Cursed,
    /// Frostburn: burning damage over time from ice attacks.
    Frostburn,
    /// Cursed Inferno: green fire damage over time.
    CursedInferno,
    /// Ichor: defense reduction (effect not wired yet).
    Ichor,
    /// Confused: horizontal controls are reversed.
    Confused,
    /// Silenced: magic use is disabled (effect not wired yet).
    Silenced,
    /// Darkness: light radius is reduced (effect not wired yet).
    Darkness,
    /// Chilled: movement is slowed.
    Chilled,
    /// Frozen: movement and item use are blocked (like Stoned).
    Frozen,
    /// Acid Venom: heavy damage over time.
    AcidVenom,
    /// Blackout: light vision is reduced (effect not wired yet).
    Blackout,
    /// Bleeding: natural health regeneration is disabled.
    Bleeding,
    /// Broken Armor: defense is halved.
    BrokenArmor,
    /// Weak: melee damage is reduced (effect not wired yet).
    Weak,
    /// Electrified: moving hurts (effect not wired yet).
    Electrified,
    /// Obstructed: the screen darkens and regeneration stops.
    Obstructed,
}

impl BuffKind {
    /// Life change per second while active (negative is damage).
    #[must_use]
    pub fn life_per_second(self) -> f32 {
        match self {
            Self::OnFire | Self::Frostburn | Self::CursedInferno => -3.0,
            Self::Poisoned => -2.0,
            Self::Regeneration => 2.0,
            Self::Stoned
            | Self::Slow
            | Self::Cursed
            | Self::Ichor
            | Self::Confused
            | Self::Silenced
            | Self::Darkness
            | Self::Chilled
            | Self::Frozen
            | Self::Blackout
            | Self::Bleeding
            | Self::BrokenArmor
            | Self::Weak
            | Self::Electrified
            | Self::Obstructed => 0.0,
            Self::AcidVenom => -4.0,
        }
    }

    /// Whether the effect blocks movement and item use.
    #[must_use]
    pub fn blocks_input(self) -> bool {
        matches!(self, Self::Stoned)
    }

    /// Stable id used on the network.
    #[must_use]
    pub fn id(self) -> u8 {
        match self {
            Self::OnFire => 1,
            Self::Poisoned => 2,
            Self::Regeneration => 3,
            Self::Stoned => 4,
            Self::Slow => 5,
            Self::Cursed => 6,
            Self::Frostburn => 7,
            Self::CursedInferno => 8,
            Self::Ichor => 9,
            Self::Confused => 10,
            Self::Silenced => 11,
            Self::Darkness => 12,
            Self::Chilled => 13,
            Self::Frozen => 14,
            Self::AcidVenom => 15,
            Self::Blackout => 16,
            Self::Bleeding => 17,
            Self::BrokenArmor => 18,
            Self::Weak => 19,
            Self::Electrified => 20,
            Self::Obstructed => 21,
        }
    }

    /// Buff for a network id, if it is known.
    #[must_use]
    pub fn from_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(Self::OnFire),
            2 => Some(Self::Poisoned),
            3 => Some(Self::Regeneration),
            4 => Some(Self::Stoned),
            5 => Some(Self::Slow),
            6 => Some(Self::Cursed),
            7 => Some(Self::Frostburn),
            8 => Some(Self::CursedInferno),
            9 => Some(Self::Ichor),
            10 => Some(Self::Confused),
            11 => Some(Self::Silenced),
            12 => Some(Self::Darkness),
            13 => Some(Self::Chilled),
            14 => Some(Self::Frozen),
            15 => Some(Self::AcidVenom),
            16 => Some(Self::Blackout),
            17 => Some(Self::Bleeding),
            18 => Some(Self::BrokenArmor),
            19 => Some(Self::Weak),
            20 => Some(Self::Electrified),
            21 => Some(Self::Obstructed),
            _ => None,
        }
    }
}

/// Longest single application, in seconds.
pub const MAX_BUFF_SECONDS: f32 = 60.0;

/// Active buffs with remaining times.
///
/// A buff applied again keeps the longer of the two durations. Life change is
/// accumulated, so short ticks still deal whole points of damage.
#[derive(Debug, Clone, Default)]
pub struct Buffs {
    active: Vec<(BuffKind, f32)>,
    accumulator: f32,
}

impl Buffs {
    /// Applies a buff for `seconds`, refreshing an existing one.
    pub fn apply(&mut self, kind: BuffKind, seconds: f32) {
        let seconds = seconds.clamp(0.0, MAX_BUFF_SECONDS);
        if seconds <= 0.0 {
            return;
        }
        if let Some(entry) = self.active.iter_mut().find(|(active, _)| *active == kind) {
            entry.1 = entry.1.max(seconds);
        } else {
            self.active.push((kind, seconds));
        }
    }

    /// Drops every active buff.
    pub fn clear(&mut self) {
        self.active.clear();
        self.accumulator = 0.0;
    }

    /// Remaining seconds, zero when inactive.
    #[must_use]
    pub fn remaining(&self, kind: BuffKind) -> f32 {
        self.active
            .iter()
            .find(|(active, _)| *active == kind)
            .map_or(0.0, |(_, seconds)| *seconds)
    }

    /// Whether the buff is active.
    #[must_use]
    pub fn is_active(&self, kind: BuffKind) -> bool {
        self.remaining(kind) > 0.0
    }

    /// Active buffs with their remaining time.
    #[must_use]
    pub fn entries(&self) -> &[(BuffKind, f32)] {
        &self.active
    }

    /// Advances timers by `dt` and returns the whole life change for that span.
    pub fn tick(&mut self, dt: f32) -> i32 {
        let dt = dt.clamp(0.0, 0.25);
        let mut life = self.accumulator;
        for (kind, remaining) in &mut self.active {
            let used = remaining.min(dt);
            life += kind.life_per_second() * used;
            *remaining -= dt;
        }
        self.active.retain(|(_, remaining)| *remaining > 0.0);
        let whole = life.trunc();
        self.accumulator = life - whole;
        if self.active.is_empty() {
            self.accumulator = 0.0;
        }
        whole as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reapplying_keeps_the_longer_duration() {
        let mut buffs = Buffs::default();
        buffs.apply(BuffKind::Poisoned, 3.0);
        buffs.apply(BuffKind::Poisoned, 5.0);
        buffs.apply(BuffKind::Poisoned, 1.0);
        assert!((buffs.remaining(BuffKind::Poisoned) - 5.0).abs() < 0.001);
        assert_eq!(buffs.entries().len(), 1);
    }

    #[test]
    fn buffs_expire() {
        let mut buffs = Buffs::default();
        buffs.apply(BuffKind::Regeneration, 0.4);
        buffs.tick(0.25);
        assert!(buffs.is_active(BuffKind::Regeneration));
        buffs.tick(0.25);
        assert!(!buffs.is_active(BuffKind::Regeneration));
        assert_eq!(buffs.entries().len(), 0);
    }

    #[test]
    fn damage_accumulates_across_short_ticks() {
        let mut buffs = Buffs::default();
        buffs.apply(BuffKind::Poisoned, 2.0);
        let mut total = 0;
        for _ in 0..(2 * 60) {
            total += buffs.tick(1.0 / 60.0);
        }
        assert_eq!(total, -4, "2 dmg/s for 2 s");
    }

    #[test]
    fn regeneration_heals() {
        let mut buffs = Buffs::default();
        buffs.apply(BuffKind::Regeneration, 2.0);
        let mut total = 0;
        for _ in 0..(2 * 60) {
            total += buffs.tick(1.0 / 60.0);
        }
        assert_eq!(total, 4);
    }

    #[test]
    fn wire_ids_roundtrip() {
        for kind in [BuffKind::OnFire, BuffKind::Poisoned, BuffKind::Regeneration] {
            assert_eq!(BuffKind::from_id(kind.id()), Some(kind));
        }
        assert_eq!(BuffKind::from_id(0), None);
        assert_eq!(BuffKind::from_id(200), None);
    }

    #[test]
    fn clear_drops_everything() {
        let mut buffs = Buffs::default();
        buffs.apply(BuffKind::OnFire, 5.0);
        buffs.apply(BuffKind::Regeneration, 3.0);
        buffs.clear();
        assert_eq!(buffs.entries().len(), 0);
        assert_eq!(buffs.tick(1.0), 0);
    }

    #[test]
    fn durations_are_clamped() {
        let mut buffs = Buffs::default();
        buffs.apply(BuffKind::OnFire, 1000.0);
        assert!((buffs.remaining(BuffKind::OnFire) - MAX_BUFF_SECONDS).abs() < 0.001);
        buffs.apply(BuffKind::OnFire, -1.0);
        assert!(buffs.is_active(BuffKind::OnFire));
    }
}
