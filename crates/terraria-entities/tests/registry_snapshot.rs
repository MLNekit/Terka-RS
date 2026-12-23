//! Golden snapshot of the NPC registry (Phase 0 of the data-driven registry).
//!
//! The snapshot pins every observable property of every registered NPC so the
//! registry migration can be proven behavior-preserving. Regenerate with
//! `UPDATE_GOLDEN=1 cargo test -p terraria-entities npc_registry`.

use terraria_entities::buffs::BuffKind;
use terraria_entities::npc::NpcType;
use terraria_entities::player::Player;

/// Every known type, by internal id.
fn all_types() -> Vec<NpcType> {
    (0..=1000).filter_map(NpcType::from_id).collect()
}

fn registry_snapshot() -> String {
    let mut lines = Vec::new();
    for kind in all_types() {
        let npc = kind.spawn(0.0, 0.0);
        let loot: Vec<String> = npc
            .loot()
            .iter()
            .map(|stack| format!("{}x{}", stack.item, stack.stack))
            .collect();
        lines.push(format!(
            "{}|{}|{}x{}|{}|{}|{}|{}|loot:{}",
            kind.id(),
            kind.name(),
            npc.width(),
            npc.height(),
            npc.max_life(),
            npc.contact_damage(),
            npc.defense(),
            npc.no_collision(),
            loot.join(","),
        ));
    }
    lines.join("\n")
}

fn contact_snapshot() -> String {
    let mut lines = Vec::new();
    for kind in all_types() {
        let npc = kind.spawn(100.0, 100.0);
        let mut player = Player::new(100.0, 100.0);
        npc.damage_player(&mut player);
        let applied: Vec<String> = (0..=255u8)
            .filter_map(BuffKind::from_id)
            .filter(|buff| player.buffs().is_active(*buff))
            .map(|buff| buff.id().to_string())
            .collect();
        if !applied.is_empty() {
            lines.push(format!("{}|{}", kind.id(), applied.join(",")));
        }
    }
    lines.join("\n")
}

fn snapshot() -> String {
    format!(
        "[registry]\n{}\n[contact]\n{}\n",
        registry_snapshot(),
        contact_snapshot()
    )
}

#[test]
fn npc_registry_matches_the_golden_snapshot() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/npc_registry.txt");
    let current = snapshot();
    if std::env::var("UPDATE_GOLDEN").is_ok() {
        std::fs::create_dir_all(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/golden"
        ))
        .unwrap();
        std::fs::write(path, &current).unwrap();
        return;
    }
    let golden = std::fs::read_to_string(path)
        .expect("missing golden snapshot; run with UPDATE_GOLDEN=1 once");
    assert_eq!(
        current, golden,
        "npc registry changed; review the diff and rerun with UPDATE_GOLDEN=1"
    );
}
