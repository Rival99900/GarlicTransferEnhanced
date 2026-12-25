use serde::{Deserialize, Serialize};

use super::enums::ArticleType;

use crate::save_editors::bloodborne::engine::position::Pos;
use serde_json::Value;
use std::{
    collections::HashSet,
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
};

use super::{
    article::Article,
    bosses::{self, Boss},
    enums::{Error, Location, SlotShape, TypeFamily, UpgradeType},
    file::FileData,
    inventory::Inventory,
    slots::{parse_equipped_gems, Slot},
    stats::{self, Stat},
    upgrades::{parse_upgrades, Upgrade, UpgradeInfo},
    username::Username,
};

#[derive(Serialize, Deserialize, Clone)]
pub struct SaveData {
    #[serde(skip_serializing)]
    pub file: FileData,
    pub stats: Vec<Stat>,
    pub inventory: Inventory,
    pub storage: Inventory,
    pub username: Username,
    pub bosses: Vec<Boss>,
    pub playtime: u32,
    pub position: Pos,
    pub compatibility_repair_applied: bool,
}

/// Gem slots opened by default on a weapon (the usual in-game count).
pub const WEAPON_GEM_SLOTS: usize = 3;
/// The game reads at most five Gem slots on a weapon.
pub const MAX_WEAPON_GEM_SLOTS: usize = 5;
/// Blood Vials and Quicksilver Bullets.
const INFINITE_CONSUMABLES: [u32; 2] = [1000, 900];

mod bulk;
mod equipment;
mod upgrades;

impl SaveData {
    /// Parses a save without writing anything next to it (no backup copy).
    pub fn inspect(save_path: &str, resources_path: PathBuf) -> Result<SaveData, Error> {
        panic::catch_unwind(AssertUnwindSafe(|| {
            Self::parse_file(FileData::build(save_path, resources_path)?)
        }))
        .map_err(|_| Error::CustomError("Save has an invalid or unsupported internal structure."))?
    }

    // Rebuild all derived views after structural edits, without filesystem I/O.
    pub fn parse_file(mut file: FileData) -> Result<SaveData, Error> {
        let stats = stats::new(&file).map_err(|_| {
            Error::CustomError("Failed to parse character statistics from this save.")
        })?;
        let bosses = bosses::new(&file)
            .map_err(|_| Error::CustomError("Failed to parse boss flags from this save."))?;
        let mut upgrades = parse_upgrades(&file);
        let mut slots = parse_equipped_gems(&mut file, &mut upgrades);
        let inventory = Inventory::build(
            &file,
            file.offsets.inventory,
            file.offsets.key_inventory,
            &mut upgrades,
            &mut slots,
        );
        let storage = Inventory::build(
            &file,
            file.offsets.storage,
            (0, 0),
            &mut upgrades,
            &mut slots,
        ); // Its not possible to store key items
        let username = Username::try_build(&file)?;
        let playtime = file.get_playtime()?;
        let position = Pos::new(&file)?;

        let compatibility_repair_applied = file.compatibility_repair_applied;
        Ok(SaveData {
            file,
            stats,
            inventory,
            storage,
            username,
            bosses,
            playtime,
            position,
            compatibility_repair_applied,
        })
    }

    /// Validate a patched copy and rebuild all editor views without disk writes.
    pub fn with_patched_bytes(&self, bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.len() != self.file.bytes.len() {
            return Err("patchErrors.size".into());
        }
        // Consumables have two copies of their item ID. Some upstream Pebble
        // codes update only one; reject that partial conversion instead of
        // silently leaving a dangling/mismatched item reference.
        for (start, end) in [self.file.offsets.inventory, self.file.offsets.storage] {
            for record in (start..end).step_by(16) {
                if bytes.get(record + 4..record + 12)
                    != self.file.bytes.get(record + 4..record + 12)
                    && bytes.get(record + 7) == Some(&0xb0)
                    && bytes.get(record + 11) == Some(&0x40)
                    && bytes.get(record + 4..record + 7) != bytes.get(record + 8..record + 11)
                {
                    return Err("patchErrors.structure".into());
                }
            }
        }
        let expected = bytes.clone();
        let mut file = self.file.clone();
        file.bytes = bytes;
        file.offsets =
            super::offsets::Offsets::build(&file.bytes).map_err(|_| "patchErrors.structure")?;
        let candidate = panic::catch_unwind(AssertUnwindSafe(|| Self::parse_file(file)))
            .map_err(|_| "patchErrors.structure")?
            .map_err(|_| "patchErrors.structure")?;
        if candidate.file.bytes != expected {
            return Err("patchErrors.structure".into());
        }
        candidate
            .validate_game_load_safety()
            .map_err(|_| "patchErrors.structure")?;
        let count = |inv: &Inventory| {
            inv.articles.values().map(Vec::len).sum::<usize>()
                + inv.upgrades.values().map(Vec::len).sum::<usize>()
        };
        if count(&candidate.inventory) != count(&self.inventory)
            || count(&candidate.storage) != count(&self.storage)
        {
            return Err("patchErrors.structure".into());
        }
        // Preserve coherence between a changed rune source in the upgrade pool
        // and every inventory/storage reference to its stable native handle.
        for (start, end) in [
            candidate.file.offsets.inventory,
            candidate.file.offsets.storage,
        ] {
            for record in (start..end).step_by(16) {
                let handle = &candidate.file.bytes[record + 4..record + 8];
                if handle[3] != 0xc0 {
                    continue;
                }
                let pool = (candidate.file.offsets.upgrades.0..candidate.file.offsets.upgrades.1)
                    .step_by(40)
                    .find(|&at| &candidate.file.bytes[at..at + 4] == handle);
                if let Some(at) = pool {
                    let source = &candidate.file.bytes[at + 4..at + 8];
                    let source_changed = self.file.bytes.get(at + 4..at + 8) != Some(source);
                    let record_changed = candidate.file.bytes[record + 4..record + 12]
                        != self.file.bytes[record + 4..record + 12];
                    if (source_changed || record_changed)
                        && &candidate.file.bytes[record + 8..record + 12] != source
                    {
                        return Err("patchErrors.structure".into());
                    }
                }
            }
        }
        Ok(candidate)
    }

    /// Rejects incoherent slot references before a save is written. This is a
    /// pre-save validation and never mutates a loaded legacy save while the user
    /// is inspecting or repairing it.
    pub fn validate_game_load_safety(&self) -> Result<(), Error> {
        const EQUIPMENT_BLOCK_SIZE: usize = 60;
        let slot_limit = self.file.offsets.username.saturating_sub(147);
        let has_matching_equipment_block = |first_part: u32, second_part: u32| {
            (self.file.offsets.equipped_gems.0..=slot_limit.saturating_sub(EQUIPMENT_BLOCK_SIZE))
                .any(|offset| {
                    self.file.bytes[offset..offset + 4] == first_part.to_le_bytes()
                        && self.file.bytes[offset + 4..offset + 8] == second_part.to_le_bytes()
                        && self.file.bytes[offset + 16..offset + 20] == [1, 0, 0, 0]
                })
        };
        for (inventory, is_storage) in [(&self.inventory, false), (&self.storage, true)] {
            for articles in inventory.articles.values() {
                for article in articles {
                    if matches!(article.type_family, TypeFamily::Weapon | TypeFamily::Armor) {
                        let record_offset = self
                            .file
                            .find_equipment_offset(article.number, article.first_part, article.second_part, is_storage)
                            // Exact match first (two copies can share a slot number); otherwise
                            // the record is checked below and reported as a reference mismatch.
                            .or_else(|| self.file.find_article_offset(article.number, article.id, article.type_family, is_storage))
                            .ok_or(Error::CustomError(
                                "ERROR: Equipment is missing its destination inventory record. Undo the addition or reopen an unmodified save before saving.",
                            ))?;
                        if self.file.bytes[record_offset + 4..record_offset + 8]
                            != article.first_part.to_le_bytes()
                            || self.file.bytes[record_offset + 8..record_offset + 12]
                                != article.second_part.to_le_bytes()
                            || !has_matching_equipment_block(
                                article.first_part,
                                article.second_part,
                            )
                        {
                            return Err(Error::CustomError(
                                "ERROR: Equipment reference validation failed. The save was not written; undo the addition or reopen an unmodified save.",
                            ));
                        }
                    }
                    let Some(slots) = &article.slots else {
                        continue;
                    };
                    for slot in slots {
                        // An open slot without a Gem is a normal game state: real saves
                        // store it as the shape followed by a zero Gem reference (126 such
                        // slots in a completed save). Only a closed slot that still points
                        // to an upgrade is incoherent.
                        if article.type_family == TypeFamily::Weapon
                            && slot.shape == SlotShape::Closed
                            && slot.gem.is_some()
                        {
                            return Err(Error::CustomError(
                                "ERROR: A closed weapon gem slot still references an upgrade. Re-open it or unequip the upgrade before saving.",
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn get_slot_mut(
        &mut self,
        location: Location,
        article_type: ArticleType,
        article_index: usize,
        slot_index: usize,
    ) -> Option<&mut Slot> {
        let articles = match location {
            Location::Inventory => &mut self.inventory.articles,
            Location::Storage => &mut self.storage.articles,
        };

        if let Some(articles_of_type) = articles.get_mut(&article_type) {
            if let Some(article) = articles_of_type.get_mut(article_index) {
                if let Some(ref mut slots) = &mut article.slots {
                    return slots.get_mut(slot_index);
                }
            }
        }
        None
    }

    #[cfg(test)]
    pub fn get_article_mut(
        &mut self,
        location: Location,
        article_type: ArticleType,
        article_index: usize,
    ) -> Option<&mut Article> {
        let articles = match location {
            Location::Inventory => &mut self.inventory.articles,
            Location::Storage => &mut self.storage.articles,
        };

        if let Some(articles_of_type) = articles.get_mut(&article_type) {
            return articles_of_type.get_mut(article_index);
        }
        None
    }

    #[cfg(test)]
    pub fn get_equipped_upgrade_mut(
        &mut self,
        location: Location,
        article_type: ArticleType,
        article_index: usize,
        slot_index: usize,
    ) -> Option<&mut Upgrade> {
        if let Some(slot) = self.get_slot_mut(location, article_type, article_index, slot_index) {
            if let Some(ref mut gem) = &mut slot.gem {
                return Some(gem);
            }
        }
        None
    }

    #[cfg(test)]
    pub fn get_upgrade_mut(
        &mut self,
        location: Location,
        upgrade_type: UpgradeType,
        upgrade_index: usize,
    ) -> Option<&mut Upgrade> {
        let upgrades = match location {
            Location::Inventory => &mut self.inventory.upgrades,
            Location::Storage => &mut self.storage.upgrades,
        };

        if let Some(upgrades_of_type) = upgrades.get_mut(&upgrade_type) {
            return upgrades_of_type.get_mut(upgrade_index);
        }
        None
    }
}

