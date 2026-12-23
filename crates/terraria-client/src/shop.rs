//! Town NPC shop panel.

// Pixel layout: small counts fit f32 exactly.
#![allow(clippy::cast_precision_loss)]

use terraria_core::Rect;
use terraria_entities::inventory::Inventory;
use terraria_entities::item::ItemRegistry;
use terraria_entities::npc::town::{ShopOffer, pay_coins};

/// Width of the shop panel.
const WIDTH: f32 = 260.0;
/// Height of the title bar.
const TITLE: f32 = 24.0;
/// Height of one shop row.
const ROW: f32 = 26.0;
/// Padding inside the panel.
const PAD: f32 = 4.0;

/// Panel and row rectangles of the shop.
#[must_use]
pub fn shop_layout(viewport: (f32, f32), rows: usize, bottom_margin: f32) -> (Rect, Vec<Rect>) {
    let height = TITLE + ROW * rows as f32 + PAD;
    let panel = Rect::new(
        (viewport.0 - WIDTH) / 2.0,
        (viewport.1 - bottom_margin - height).max(0.0),
        WIDTH,
        height,
    );
    let rows = (0..rows)
        .map(|index| {
            Rect::new(
                panel.x + PAD,
                panel.y + TITLE + index as f32 * ROW,
                WIDTH - 2.0 * PAD,
                ROW - 2.0,
            )
        })
        .collect();
    (panel, rows)
}

/// Buys one offer: pays its price and adds the item atomically.
///
/// Returns false without touching the inventory when it cannot afford the
/// offer or has no room for the item.
pub fn buy(inventory: &mut Inventory, registry: &ItemRegistry, offer: ShopOffer) -> bool {
    let mut trial = inventory.clone();
    if !pay_coins(&mut trial, registry, offer.price) {
        return false;
    }
    if trial.add(offer.item, 1, registry) != 0 {
        return false;
    }
    *inventory = trial;
    true
}

/// Price in the usual coin words, e.g. `2 Gold 50 Silver`.
#[must_use]
pub fn format_price(copper: u32) -> String {
    let mut left = copper;
    let mut parts = Vec::new();
    for (value, name) in [
        (1_000_000, "Platinum"),
        (10_000, "Gold"),
        (100, "Silver"),
        (1, "Copper"),
    ] {
        let count = left / value;
        if count > 0 {
            parts.push(format!("{count} {name}"));
        }
        left %= value;
    }
    if parts.is_empty() {
        "0 Copper".to_string()
    } else {
        parts.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use terraria_entities::npc::town::{GOLD, items};

    #[test]
    fn prices_are_formatted_in_coins() {
        assert_eq!(format_price(0), "0 Copper");
        assert_eq!(format_price(150), "1 Silver 50 Copper");
        assert_eq!(format_price(20_000), "2 Gold");
        assert_eq!(format_price(1_000_000), "1 Platinum");
    }

    #[test]
    fn the_panel_sits_above_the_hotbar() {
        let (panel, rows) = shop_layout((800.0, 600.0), 4, 100.0);
        assert_eq!(rows.len(), 4);
        assert!(panel.y + panel.height <= 500.0 + 0.001);
        assert!(rows.iter().all(|row| panel.intersects(row)));
    }

    #[test]
    fn buying_pays_and_delivers() {
        let registry = ItemRegistry::prototype();
        let mut inventory = Inventory::try_new(10).unwrap();
        inventory.add(items::GOLD_COIN, 2, &registry);
        let offer = ShopOffer {
            item: items::MUSHROOM_CAP,
            price: 2 * GOLD,
        };
        assert!(buy(&mut inventory, &registry, offer));
        assert_eq!(inventory.count(items::MUSHROOM_CAP), 1);
        assert_eq!(inventory.count(items::GOLD_COIN), 0);
    }

    #[test]
    fn buying_without_coins_changes_nothing() {
        let registry = ItemRegistry::prototype();
        let mut inventory = Inventory::try_new(10).unwrap();
        let offer = ShopOffer {
            item: items::MUSHROOM_CAP,
            price: 2 * GOLD,
        };
        assert!(!buy(&mut inventory, &registry, offer));
        assert_eq!(inventory.count(items::MUSHROOM_CAP), 0);
    }
}
