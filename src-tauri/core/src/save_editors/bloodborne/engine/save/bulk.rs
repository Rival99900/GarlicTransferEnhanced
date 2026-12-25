//! Bulk actions: Gem slots, consumables, infinite consumables, +10.

use super::*;

impl SaveData {
    /// Raises every reinforceable weapon of Inventory or Storage below `level` to
    /// `level` (F8). Weapons without reinforced versions are skipped. Callers
    /// run this on a copy of the save. Returns (upgraded, skipped).
    /// Opens every closed Gem slot of the weapons of one container with
    /// `shape`. Returns (weapons changed, slots opened).
    /// Opens the closed Gem slots among the first `count` slots (1 to 5) of
    /// every weapon. Slots after `count` stay as they are.
    pub fn open_all_weapon_slots(
        &mut self,
        is_storage: bool,
        shape: SlotShape,
        count: usize,
    ) -> Result<(usize, usize), Error> {
        let count = count.clamp(1, MAX_WEAPON_GEM_SLOTS);
        if shape == SlotShape::Closed {
            return Err(Error::CustomError(
                "ERROR: Choose a shape to open the slots.",
            ));
        }
        let (file, container) = if is_storage {
            (&mut self.file, &mut self.storage)
        } else {
            (&mut self.file, &mut self.inventory)
        };
        let (mut weapons, mut slots) = (0, 0);
        for weapon_type in [ArticleType::RightHand, ArticleType::LeftHand] {
            let Some(articles) = container.articles.get_mut(&weapon_type) else {
                continue;
            };
            for article in articles.iter_mut() {
                let closed: Vec<usize> = article
                    .slots
                    .as_ref()
                    .map(|list| {
                        list.iter()
                            .enumerate()
                            .take(count)
                            .filter(|(_, slot)| slot.shape == SlotShape::Closed)
                            .map(|(index, _)| index)
                            .collect()
                    })
                    .unwrap_or_default();
                for &index in &closed {
                    article.change_slot_shape(file, index, shape)?;
                }
                if !closed.is_empty() {
                    weapons += 1;
                    slots += closed.len();
                }
            }
        }
        Ok((weapons, slots))
    }

    /// Sets Blood Vials and Quicksilver Bullets to the game limits: 20 each
    /// carried, 600 each in Storage. Items the container lacks are added.
    /// Returns the number of stacks changed.
    pub fn refill_vials_and_bullets(&mut self, is_storage: bool) -> Result<usize, Error> {
        const BLOOD_VIAL: u32 = 1000;
        const QUICKSILVER_BULLETS: u32 = 900;
        let limit = if is_storage { 600 } else { 20 };
        let (file, container) = if is_storage {
            (&mut self.file, &mut self.storage)
        } else {
            (&mut self.file, &mut self.inventory)
        };
        let mut changed = 0;
        for id in [BLOOD_VIAL, QUICKSILVER_BULLETS] {
            let existing = container
                .articles
                .get(&ArticleType::Consumable)
                .and_then(|items| items.iter().find(|item| item.id == id))
                .map(|item| (item.number, item.amount));
            match existing {
                Some((_, amount)) if amount == limit => {}
                Some((number, _)) => {
                    container.edit_item(file, number, id, limit, is_storage)?;
                    changed += 1;
                }
                None => {
                    container.add_item(file, id, limit, is_storage)?;
                    changed += 1;
                }
            }
        }
        Ok(changed)
    }

    /// Infinite Blood Vials and Quicksilver Bullets, as found in a player's
    /// save: the carried stacks get the bare item code 0xB0000000 instead of
    /// 0xB0000000 | id, and the game no longer counts their use. `enable`
    /// false writes the normal code back. Inventory only; returns the stacks
    /// changed. Missing stacks are added (20) first.
    pub fn set_infinite_consumables(&mut self, enable: bool) -> Result<usize, Error> {
        const BARE_CODE: u32 = 0xB000_0000;
        let (file, container) = (&mut self.file, &mut self.inventory);
        let mut changed = 0;
        for id in INFINITE_CONSUMABLES {
            let present = container
                .articles
                .get(&ArticleType::Consumable)
                .is_some_and(|items| items.iter().any(|item| item.id == id));
            if !present {
                if !enable {
                    continue;
                }
                container.add_item(file, id, 20, false)?;
            }
            let item = container
                .articles
                .get_mut(&ArticleType::Consumable)
                .and_then(|items| items.iter_mut().find(|item| item.id == id))
                .ok_or(Error::CustomError(
                    "ERROR: The consumable could not be found.",
                ))?;
            let code = if enable { BARE_CODE } else { BARE_CODE | id };
            if item.first_part == code {
                continue;
            }
            let offset = file
                .find_article_offset(item.number, id, TypeFamily::Item, false)
                .ok_or(Error::CustomError(
                    "ERROR: The consumable could not be found.",
                ))?;
            file.bytes[offset + 4..offset + 8].copy_from_slice(&code.to_le_bytes());
            item.first_part = code;
            changed += 1;
        }
        Ok(changed)
    }

    /// True when the carried Blood Vials and Quicksilver Bullets are infinite.
    #[cfg(test)]
    pub fn infinite_consumables(&self) -> bool {
        INFINITE_CONSUMABLES.iter().all(|id| {
            self.inventory
                .articles
                .get(&ArticleType::Consumable)
                .and_then(|items| items.iter().find(|item| item.id == *id))
                .is_some_and(|item| item.first_part == 0xB000_0000)
        })
    }

    pub fn upgrade_all_weapons(
        &mut self,
        is_storage: bool,
        level: u8,
    ) -> Result<(usize, usize), Error> {
        let container = if is_storage {
            &mut self.storage
        } else {
            &mut self.inventory
        };
        let (mut upgraded, mut skipped) = (0, 0);
        for article_type in [
            crate::save_editors::bloodborne::engine::enums::ArticleType::RightHand,
            crate::save_editors::bloodborne::engine::enums::ArticleType::LeftHand,
        ] {
            let count = container.articles.get(&article_type).map_or(0, Vec::len);
            for index in 0..count {
                let second_part = container.articles[&article_type][index].second_part;
                if !crate::save_editors::bloodborne::engine::inventory::weapon_is_upgradable(second_part) {
                    skipped += 1;
                    continue;
                }
                if ((second_part % 10_000) / 100) as u8 >= level {
                    continue;
                }
                container.change_weapon_level(
                    &mut self.file,
                    article_type,
                    index,
                    0,
                    is_storage,
                    level,
                )?;
                upgraded += 1;
            }
        }
        Ok((upgraded, skipped))
    }
}
