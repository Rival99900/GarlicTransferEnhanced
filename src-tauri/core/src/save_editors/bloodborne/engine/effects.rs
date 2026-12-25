//! Names for Gem and Rune effect numbers outside the regular catalogue.
//!
//! Order of lookup: regular catalogue (upgrades.json), a Gem rank beyond the
//! catalogue (family and tier known, rank above 20), then the cut effects
//! found by Argagaes in the 1.09 game parameters (cut_effects.json). Numbers
//! that match nothing keep the "Unknown effect (0x…)" label.

use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashMap, sync::OnceLock};

use super::{catalogs, upgrades::UpgradeInfo};

/// Ranks of the regular catalogue (1 to 20).
const CATALOGUE_MAX_RANK: u32 = 20;

#[derive(Deserialize)]
struct CutFamily {
    label: String,
    kind: String,
    #[serde(default)]
    evidence: Option<String>,
    ids: Vec<CutId>,
}

#[derive(Deserialize)]
struct CutId {
    id: u32,
    #[serde(default)]
    tier: Option<u32>,
    #[serde(default)]
    rank: Option<u32>,
    #[serde(default)]
    level: Option<u32>,
}

#[derive(Deserialize)]
struct CutCatalogue {
    families: Vec<CutFamily>,
}

/// Cut effects by number, with the label written in the save's effect list.
fn cut_effects() -> &'static HashMap<u32, UpgradeInfo> {
    static CELL: OnceLock<HashMap<u32, UpgradeInfo>> = OnceLock::new();
    CELL.get_or_init(|| {
        let catalogue: CutCatalogue =
            serde_json::from_str(include_str!("../../../../data/save-editors/bloodborne/cut_effects.json"))
                .expect("cut_effects.json is valid");
        let regular = catalogs::upgrades();
        let mut map = HashMap::new();
        for family in catalogue.families {
            let note = family.evidence.clone().unwrap_or_else(|| {
                "Present in the 1.09 game parameters, never given to the player. Untested."
                    .to_string()
            });
            for entry in family.ids {
                // The regular catalogue wins (156620 is in both).
                let key = entry.id.to_string();
                if regular["gemEffects"].get(&key).is_some()
                    || regular["runeEffects"].get(&key).is_some()
                {
                    continue;
                }
                let detail = match (entry.tier, entry.rank, entry.level) {
                    (Some(tier), Some(rank), _) => format!("tier {tier} rank {rank}"),
                    (_, _, Some(level)) => format!("level {level}"),
                    _ => String::from("untested"),
                };
                map.insert(
                    entry.id,
                    UpgradeInfo {
                        name: String::from("Cut effect"),
                        effect: format!("{} (cut effect, {detail})", family.label),
                        rating: entry.rank.unwrap_or(0) as u8,
                        level: entry.tier.unwrap_or(0) as u8,
                        note: format!("{note} ({} research by Argagaes)", family.kind),
                    },
                );
            }
        }
        map
    })
}

/// "Physical ATK UP +28.1%" -> "Physical ATK UP": the text before the value.
pub fn strip_value(effect: &str) -> &str {
    let bytes = effect.as_bytes();
    for index in (1..bytes.len()).rev() {
        let sign = bytes[index - 1];
        if (sign == b'+' || sign == b'-')
            && bytes[index].is_ascii_digit()
            && (index < 2 || bytes[index - 2] == b' ')
        {
            return effect[..index - 1].trim_end();
        }
    }
    effect
}

/// A Gem number whose family and tier exist but whose rank is above 20,
/// such as 165624 (Physical ATK UP, rank 24) found in a player's save.
fn beyond_catalogue(id: u32) -> Option<UpgradeInfo> {
    if !(10_000..1_000_000).contains(&id) {
        return None;
    }
    let rank = id % 100;
    if rank <= CATALOGUE_MAX_RANK {
        return None;
    }
    let gems = &catalogs::upgrades()["gemEffects"];
    let base = id - rank;
    let reference: UpgradeInfo = (1..=CATALOGUE_MAX_RANK).rev().find_map(|rank| {
        let value: &Value = &gems[(base + rank).to_string()];
        serde_json::from_value(value.clone()).ok()
    })?;
    Some(UpgradeInfo {
        name: reference.name,
        effect: format!(
            "{} (rank {rank}, beyond the catalogue)",
            strip_value(&reference.effect)
        ),
        rating: CATALOGUE_MAX_RANK as u8,
        level: reference.level,
        note: String::from("Not in the catalogue: the game may give it another value, or none."),
    })
}

/// Name of a number that is not in the regular catalogue, when we know it.
pub fn describe_unlisted(id: u32) -> Option<UpgradeInfo> {
    beyond_catalogue(id).or_else(|| cut_effects().get(&id).cloned())
}

/// Every cut effect, for the interface lists (number -> info).
pub fn cut_effect_list() -> Vec<(u32, UpgradeInfo)> {
    let mut list: Vec<(u32, UpgradeInfo)> = cut_effects()
        .iter()
        .map(|(id, info)| (*id, info.clone()))
        .collect();
    list.sort_by_key(|(id, _)| *id);
    list
}

/// Label kept for numbers nobody knows.
pub fn unknown_info(id: u32) -> UpgradeInfo {
    UpgradeInfo {
        name: String::from("Unknown upgrade"),
        effect: format!("Unknown effect ({id:#010X})"),
        rating: 0,
        level: 0,
        note: String::from(
            "This effect is not present in the bundled catalogue and was preserved unchanged.",
        ),
    }
}

