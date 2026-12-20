//! Boss health bars.

// Layout math converts bar counts to f32 pixel coordinates.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_entities::npc::{Npc, NpcType};

/// Height of one boss bar.
const BAR_HEIGHT: f32 = 16.0;
/// Vertical gap between bars.
const GAP: f32 = 6.0;
/// Maximum bar width.
const MAX_WIDTH: f32 = 420.0;
/// Margin from the viewport edges.
const MARGIN: f32 = 8.0;

/// One boss entry shown at the top of the screen.
#[derive(Debug, Clone, PartialEq)]
pub struct BossBar {
    /// Boss name.
    pub label: String,
    /// Current life.
    pub life: i32,
    /// Maximum life.
    pub max_life: i32,
    /// Full bar rectangle.
    pub bounds: Rect,
}

impl BossBar {
    /// Life fraction in `0..=1`.
    #[must_use]
    pub fn fraction(&self) -> f32 {
        if self.max_life <= 0 {
            0.0
        } else {
            (self.life as f32 / self.max_life as f32).clamp(0.0, 1.0)
        }
    }

    /// Filled part of the bar.
    #[must_use]
    pub fn fill(&self) -> Rect {
        Rect::new(
            self.bounds.x,
            self.bounds.y,
            self.bounds.width * self.fraction(),
            self.bounds.height,
        )
    }
}

/// Boss bars for living phase-driven NPCs, stacked from the top center.
#[must_use]
pub fn boss_bars(npcs: &[Npc], viewport: (f32, f32), max: usize) -> Vec<BossBar> {
    let width = MAX_WIDTH.min((viewport.0 - 2.0 * MARGIN).max(0.0));
    npcs.iter()
        .filter(|npc| npc.active() && npc.boss_phase().is_some())
        .take(max)
        .enumerate()
        .map(|(index, npc)| BossBar {
            label: NpcType::from_id(npc.id())
                .map_or_else(|| "Boss".to_string(), |kind| kind.name().to_string()),
            life: npc.life(),
            max_life: npc.max_life(),
            bounds: Rect::new(
                (viewport.0 - width) / 2.0,
                MARGIN + index as f32 * (BAR_HEIGHT + GAP),
                width,
                BAR_HEIGHT,
            ),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_phase_bosses_get_a_bar() {
        let npcs = vec![Npc::slime(2, 0.0, 0.0), Npc::eye_of_cthulhu(4, 0.0, 0.0)];
        let bars = boss_bars(&npcs, (1280.0, 720.0), 3);
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].label, "Eye of Cthulhu");
        assert_eq!(bars[0].max_life, 280);
    }

    #[test]
    fn bars_stack_and_center() {
        let npcs = vec![
            Npc::eye_of_cthulhu(4, 0.0, 0.0),
            Npc::king_slime(5, 0.0, 0.0),
        ];
        let bars = boss_bars(&npcs, (1280.0, 720.0), 3);
        assert_eq!(bars.len(), 2);
        assert!(bars[0].bounds.y < bars[1].bounds.y);
        let width = bars[0].bounds.width;
        assert!(((bars[0].bounds.x * 2.0 + width) - 1280.0).abs() < 0.01);
    }

    #[test]
    fn life_fraction_and_fill_clamp() {
        let bar = BossBar {
            label: "X".into(),
            life: 50,
            max_life: 100,
            bounds: Rect::new(0.0, 0.0, 200.0, 10.0),
        };
        assert!((bar.fraction() - 0.5).abs() < 0.001);
        assert!((bar.fill().width - 100.0).abs() < 0.001);
        let dead = BossBar {
            life: -5,
            ..bar.clone()
        };
        assert_eq!(dead.fraction(), 0.0);
        let over = BossBar { life: 500, ..bar };
        assert_eq!(over.fraction(), 1.0);
    }

    #[test]
    fn max_limits_the_bars() {
        let npcs = vec![
            Npc::eye_of_cthulhu(4, 0.0, 0.0),
            Npc::king_slime(5, 0.0, 0.0),
            Npc::queen_bee(6, 0.0, 0.0),
        ];
        assert_eq!(boss_bars(&npcs, (800.0, 600.0), 2).len(), 2);
    }
}
