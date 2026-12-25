use super::{
    article::{scale_weapon_info, Article, ItemInfo, WeaponMods},
    constants::*,
    enums::{ArticleType, Error, Location, TypeFamily, UpgradeType},
    file::FileData,
    slots::Slot,
    upgrades::Upgrade,
};
use serde::{Deserialize, Serialize};
use serde_json::{self, json, Value};
use std::{collections::HashMap, path::PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Inventory {
    pub articles: HashMap<ArticleType, Vec<Article>>,
    pub upgrades: HashMap<UpgradeType, Vec<Upgrade>>,
    //If the first slot of the inventory contains an article store its type
    pub first_article: Option<ArticleType>,
    //If it contains an upgrade store its type
    pub first_upgrade: Option<UpgradeType>,
}

impl Inventory {
    pub fn build(
        file_data: &FileData,
        inv: (usize, usize),
        key: (usize, usize),
        all_upgrades: &mut HashMap<u32, (Upgrade, UpgradeType)>,
        all_slots: &mut HashMap<u64, Vec<Slot>>,
    ) -> Inventory {
        let mut has_slots = false;
        let mut articles = HashMap::new();
        let mut upgrades = HashMap::new();
        let mut first_upgrade = None;
        let mut first_article = None;
        let mut first = true;

        let mut parse = |start: usize, end: usize| {
            for (index, i) in (start..end).step_by(16).enumerate() {
                let number = file_data.bytes[i];
                let mut id = u32::from_le_bytes([
                    file_data.bytes[i + 8],
                    file_data.bytes[i + 9],
                    file_data.bytes[i + 10],
                    0,
                ]);
                let first_part = u32::from_le_bytes([
                    file_data.bytes[i + 4],
                    file_data.bytes[i + 5],
                    file_data.bytes[i + 6],
                    file_data.bytes[i + 7],
                ]);
                let second_part = u32::from_le_bytes([
                    file_data.bytes[i + 8],
                    file_data.bytes[i + 9],
                    file_data.bytes[i + 10],
                    file_data.bytes[i + 11],
                ]);
                let amount = u32::from_le_bytes([
                    file_data.bytes[i + 12],
                    file_data.bytes[i + 13],
                    file_data.bytes[i + 14],
                    file_data.bytes[i + 15],
                ]);

                let result = match (file_data.bytes[i + 7], file_data.bytes[i + 11]) {
                    (0xB0, 0x40) => {
                        has_slots = false;
                        get_info_item(id, &file_data.resources_path)
                    }
                    (_, 0x10) => {
                        has_slots = true;
                        get_info_armor(id, &file_data.resources_path)
                    }
                    _ => {
                        id = second_part;
                        has_slots = true;
                        get_info_weapon(id, &file_data.resources_path)
                    }
                };

                if let Ok((info, article_type)) = result {
                    let mut slots = None;
                    if has_slots {
                        let key = u64::from_le_bytes([
                            file_data.bytes[i + 4],
                            file_data.bytes[i + 5],
                            file_data.bytes[i + 6],
                            file_data.bytes[i + 7],
                            file_data.bytes[i + 8],
                            file_data.bytes[i + 9],
                            file_data.bytes[i + 10],
                            file_data.bytes[i + 11],
                        ]);
                        slots = all_slots.remove(&key);
                        if slots.is_none() {
                            continue;
                        }
                    }

                    let mut article = Article {
                        number,
                        id,
                        first_part,
                        second_part,
                        amount,
                        info,
                        article_type,
                        type_family: article_type.into(),
                        slots,
                        index,
                    };
                    if first {
                        first_article = Some(article_type);
                        first = false;
                    }
                    let category = articles.entry(article_type).or_insert(Vec::new());
                    article.index = category.len();
                    category.push(article);
                } else if let Some(mut upgrade) = all_upgrades.remove(&first_part) {
                    if first {
                        first_upgrade = Some(upgrade.1);
                        first = false;
                    }
                    let category = upgrades.entry(upgrade.1).or_insert(Vec::new());
                    upgrade.0.index = category.len();
                    upgrade.0.number = number;
                    category.push(upgrade.0);
                };
            }
        };
        parse(inv.0, inv.1); //parse the inventory
        parse(key.0, key.1); //parse the key inventory
        Inventory {
            articles,
            upgrades,
            first_article,
            first_upgrade,
        }
    }
    ///Modifies the amount of an article
    pub fn edit_item(
        &mut self,
        file_data: &mut FileData,
        number: u8,
        id: u32,
        value: u32,
        is_storage: bool,
    ) -> Result<(), Error> {
        let value_endian = u32::to_le_bytes(value);
        let offset = file_data
            .find_article_offset(number, id, TypeFamily::Item, is_storage)
            .ok_or(Error::CustomError(
                "ERROR: The Article was not found in the inventory.",
            ))?;

        let mut found = false;
        for (k, v) in self.articles.iter_mut() {
            let family: TypeFamily = k.to_owned().into();
            if family == TypeFamily::Item {
                if let Some(item) = v
                    .iter_mut()
                    .find(|item| item.id == id && item.number == number)
                {
                    if k == &ArticleType::Key {
                        return Err(Error::CustomError("ERROR: Key items cannot be edited."));
                    }
                    item.amount = value;
                    found = true;
                    break;
                }
            }
        }

        if !found {
            return Err(Error::CustomError(
                "ERROR: The Article was not found in the inventory.",
            ));
        }

        file_data.bytes[offset + 12..offset + 16].copy_from_slice(&value_endian);

        Ok(())
    }

    pub fn add_item(
        &mut self,
        file_data: &mut FileData,
        id: u32,
        quantity: u32,
        is_storage: bool,
    ) -> Result<&mut Inventory, Error> {
        let result = get_info_item(id, &file_data.resources_path);
        if result.is_err() {
            return Err(Error::CustomError(
                "ERROR: failed to find info for the item.",
            ));
        }

        let empty_slot_index = file_data
            .find_inv_empty_slot(Location::from(is_storage))
            .ok_or(Error::CustomError(
                "ERROR: The destination inventory has no safe reusable slot.",
            ))?;

        let uname = file_data.offsets.username;
        let (first_counter_index, second_counter_index) = {
            if !is_storage {
                (
                    uname + USERNAME_TO_FIRST_INVENTORY_COUNTER,
                    uname + USERNAME_TO_SECOND_INVENTORY_COUNTER,
                )
            } else {
                (
                    uname + USERNAME_TO_FIRST_STORAGE_COUNTER,
                    uname + USERNAME_TO_SECOND_STORAGE_COUNTER,
                )
            }
        };

        let endian_id = u32::to_le_bytes(id);
        let endian_quantity = u32::to_le_bytes(quantity);

        for i in 0..12 {
            if i < 8 {
                file_data.bytes[empty_slot_index + i] = endian_id[i % 4];
            } else {
                file_data.bytes[empty_slot_index + i] = endian_quantity[i % 4];
            }
        }
        file_data.bytes[empty_slot_index + 3] = 0xB0;
        file_data.bytes[empty_slot_index + 7] = 0x40;

        let id = u32::from_le_bytes(endian_id);

        // Create the first_part array
        let mut first_part = [0u8; 4];
        first_part[..endian_id.len()].copy_from_slice(&endian_id);
        first_part[first_part.len() - 1] = 0xB0;

        // Create the second_part array
        let mut second_part = [0u8; 4];
        second_part[..endian_id.len()].copy_from_slice(&endian_id);
        second_part[second_part.len() - 1] = 0x40;

        let new_counter_value = u32::from_le_bytes([
            file_data.bytes[first_counter_index],
            file_data.bytes[first_counter_index + 1],
            file_data.bytes[first_counter_index + 2],
            file_data.bytes[first_counter_index + 3],
        ]) + 1;
        let new_counter_value_bytes: [u8; 4] = new_counter_value.to_le_bytes();
        file_data.bytes[first_counter_index..first_counter_index + 4]
            .copy_from_slice(&new_counter_value_bytes);

        let new_counter_value = u32::from_le_bytes([
            file_data.bytes[second_counter_index],
            file_data.bytes[second_counter_index + 1],
            file_data.bytes[second_counter_index + 2],
            file_data.bytes[second_counter_index + 3],
        ]) + 1;
        let new_counter_value_bytes: [u8; 4] = new_counter_value.to_le_bytes();
        file_data.bytes[second_counter_index..second_counter_index + 4]
            .copy_from_slice(&new_counter_value_bytes);

        let (info, article_type) = result.expect("Err variant checked at the beginning");

        let mut new_item = Article {
            number: file_data.bytes[empty_slot_index - 4],
            id,
            first_part: u32::from_le_bytes(first_part),
            second_part: u32::from_le_bytes(second_part),
            info,
            amount: quantity,
            article_type,
            type_family: article_type.into(),
            slots: None,
            index: 0,
        };

        //Find the first item of the storage to increase it's index
        let mut found = false;
        if is_storage {
            if let Some(article_type) = self.first_article {
                if let Some(ref mut articles_of_type) = self.articles.get_mut(&article_type) {
                    if let Some(first) = articles_of_type.first_mut() {
                        first.number += 1;
                        found = true;
                    }
                }
            } else if let Some(upgrade_type) = self.first_upgrade {
                if let Some(ref mut upgrades_of_type) = self.upgrades.get_mut(&upgrade_type) {
                    if let Some(first) = upgrades_of_type.first_mut() {
                        first.number += 1;
                        found = true;
                    }
                }
            }
            if !found {
                new_item.number = file_data.bytes[first_counter_index];
            }
        }

        let vec = self.articles.entry(article_type).or_default();
        new_item.index = vec.len();
        vec.push(new_item);

        Ok(self)
    }

    //This method asumes that upgrade exists in file_data and it's not in the inventory
    pub fn add_upgrade(
        &mut self,
        file_data: &mut FileData,
        mut upgrade: Upgrade,
        is_storage: bool,
    ) -> Result<(), Error> {
        let empty_slot_index = file_data
            .find_inv_empty_slot(Location::from(is_storage))
            .ok_or(Error::CustomError(
                "ERROR: The destination inventory has no safe reusable slot.",
            ))?;
        let uname = file_data.offsets.username;
        let (first_counter_index, second_counter_index) = {
            if !is_storage {
                (
                    uname + USERNAME_TO_FIRST_INVENTORY_COUNTER,
                    uname + USERNAME_TO_SECOND_INVENTORY_COUNTER,
                )
            } else {
                (
                    uname + USERNAME_TO_FIRST_STORAGE_COUNTER,
                    uname + USERNAME_TO_SECOND_STORAGE_COUNTER,
                )
            }
        };

        let endian_id = u32::to_le_bytes(upgrade.id);
        let endian_source = u32::to_le_bytes(upgrade.source);
        let endian_quantity = [0x01, 0x00, 0x00, 0x00];

        file_data.bytes[empty_slot_index..empty_slot_index + 4].copy_from_slice(&endian_id);
        for i in 4..8 {
            file_data.bytes[empty_slot_index + i] = endian_source[i % 4];
        }
        for i in 8..12 {
            file_data.bytes[empty_slot_index + i] = endian_quantity[i % 4];
        }

        let new_counter_value = u32::from_le_bytes([
            file_data.bytes[first_counter_index],
            file_data.bytes[first_counter_index + 1],
            file_data.bytes[first_counter_index + 2],
            file_data.bytes[first_counter_index + 3],
        ]) + 1;
        let new_counter_value_bytes: [u8; 4] = new_counter_value.to_le_bytes();
        file_data.bytes[first_counter_index..first_counter_index + 4]
            .copy_from_slice(&new_counter_value_bytes);

        let new_counter_value = u32::from_le_bytes([
            file_data.bytes[second_counter_index],
            file_data.bytes[second_counter_index + 1],
            file_data.bytes[second_counter_index + 2],
            file_data.bytes[second_counter_index + 3],
        ]) + 1;
        let new_counter_value_bytes: [u8; 4] = new_counter_value.to_le_bytes();
        file_data.bytes[second_counter_index..second_counter_index + 4]
            .copy_from_slice(&new_counter_value_bytes);

        //Find the first item of the storage to increase it's index
        let mut found = false;
        if is_storage {
            if let Some(article_type) = self.first_article {
                if let Some(ref mut articles_of_type) = self.articles.get_mut(&article_type) {
                    if let Some(first) = articles_of_type.first_mut() {
                        first.number += 1;
                        found = true;
                    }
                }
            } else if let Some(upgrade_type) = self.first_upgrade {
                if let Some(ref mut upgrades_of_type) = self.upgrades.get_mut(&upgrade_type) {
                    if let Some(first) = upgrades_of_type.first_mut() {
                        first.number += 1;
                        found = true;
                    }
                }
            }
            if !found {
                upgrade.number = file_data.bytes[first_counter_index];
            }
        }

        let vec = self.upgrades.entry(upgrade.upgrade_type).or_default();
        upgrade.index = vec.len();
        vec.push(upgrade);
        Ok(())
    }

    //This method asumes that the upgrade it's not in the inventory already
    pub fn unequip_gem(
        &mut self,
        file_data: &mut FileData,
        article_type: ArticleType,
        article_index: usize,
        slot_index: usize,
        is_storage: bool,
    ) -> Result<(), Error> {
        if let Some(articles_of_type) = self.articles.get_mut(&article_type) {
            if let Some(article) = articles_of_type.get_mut(article_index) {
                if let Some(ref mut slots) = &mut article.slots {
                    if let Some(slot) = slots.get_mut(slot_index) {
                        if let Some(ref mut gem) = &mut slot.gem {
                            if file_data
                                .find_inv_empty_slot(Location::from(is_storage))
                                .is_none()
                            {
                                return Err(Error::CustomError(
                                    "ERROR: The destination inventory has no safe reusable slot.",
                                ));
                            }
                            //Remove the gem in file_data
                            let first_part = article.first_part.to_le_bytes();
                            let second_part = article.second_part.to_le_bytes();
                            let mut found = false;
                            for i in
                                file_data.offsets.equipped_gems.0..file_data.offsets.equipped_gems.1
                            {
                                if (file_data.bytes[i..i + 4] == first_part)
                                    && (file_data.bytes[i + 4..i + 8] == second_part)
                                {
                                    found = true;
                                    //24 is the index for the first gem id
                                    let slot_index = i + 24 + 8 * slot_index;
                                    file_data.bytes[slot_index..slot_index + 4].fill(0);
                                    break;
                                }
                            }
                            if !found {
                                return Err(Error::CustomError(
                                    "ERROR: Failed to find the article in the file data.",
                                ));
                            }

                            //Remove the gem
                            let gem = gem.to_owned();
                            slot.gem = None;

                            self.add_upgrade(file_data, gem, is_storage)
                        } else {
                            Err(Error::CustomError(
                                "ERROR: The specified slot does not have a gem.",
                            ))
                        }
                    } else {
                        Err(Error::CustomError("ERROR: slot_index is invalid."))
                    }
                } else {
                    Err(Error::CustomError("ERROR: The article has no slots."))
                }
            } else {
                Err(Error::CustomError("ERROR: article_index is invalid."))
            }
        } else {
            Err(Error::CustomError(
                "ERROR: There are no articles of the specified type.",
            ))
        }
    }

    pub fn remove_upgrade(
        &mut self,
        file_data: &mut FileData,
        upgrade_type: UpgradeType,
        upgrade_index: usize,
        is_storage: bool,
    ) -> Result<Upgrade, Error> {
        if let Some(upgrades_of_type) = self.upgrades.get_mut(&upgrade_type) {
            if upgrade_index < upgrades_of_type.len() {
                //Remove the upgrade from the inventory
                let first_part = upgrades_of_type[upgrade_index].id.to_le_bytes();
                let second_part = upgrades_of_type[upgrade_index].source.to_le_bytes();
                let mut found = false;
                let (start, end) = match is_storage {
                    true => file_data.offsets.storage,
                    false => file_data.offsets.inventory,
                };
                //Leave the first 4 bytes
                let empty_slot = [0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 0];
                for i in (start..end).step_by(16) {
                    if (file_data.bytes[i + 4..i + 8] == first_part)
                        && (file_data.bytes[i + 8..i + 12] == second_part)
                    {
                        found = true;
                        for j in i + 4..i + 16 {
                            file_data.bytes[j] = empty_slot[j - i - 4];
                        }
                        break;
                    }
                }
                if !found {
                    return Err(Error::CustomError(
                        "ERROR: Failed to find the upgrade in the inventory.",
                    ));
                }
                //Update the index of the upgrades after the one to be removed
                for upgrade in upgrades_of_type.iter_mut().skip(upgrade_index + 1) {
                    upgrade.index -= 1;
                }
                Ok(upgrades_of_type.remove(upgrade_index))
            } else {
                Err(Error::CustomError("ERROR: upgrade_index is invalid."))
            }
        } else {
            Err(Error::CustomError(
                "ERROR: There are no upgrades of the specified type.",
            ))
        }
    }

    pub fn equip_gem(
        &mut self,
        file_data: &mut FileData,
        upgrade_index: usize,
        article_type: ArticleType,
        article_index: usize,
        slot_index: usize,
        is_storage: bool,
    ) -> Result<(), Error> {
        if let Some(articles_of_type) = self.articles.get_mut(&article_type) {
            if let Some(article) = articles_of_type.get_mut(article_index) {
                if let Some(ref mut slots) = &mut article.slots {
                    if let Some(slot) = slots.get_mut(slot_index) {
                        if slot.gem.is_some() {
                            return Err(Error::CustomError(
                                "ERROR: The specified slot already has a gem.",
                            ));
                        }
                        let slot_raw_pointer = slot as *mut Slot;

                        //Remove the gem in file_data
                        let first_part = article.first_part.to_le_bytes();
                        let second_part = article.second_part.to_le_bytes();
                        let mut found = false;
                        for i in
                            file_data.offsets.equipped_gems.0..file_data.offsets.equipped_gems.1
                        {
                            if (file_data.bytes[i..i + 4] == first_part)
                                && (file_data.bytes[i + 4..i + 8] == second_part)
                            {
                                let id_bytes;
                                //Try to get the gem to be equipped
                                let result = self.remove_upgrade(
                                    file_data,
                                    UpgradeType::Gem,
                                    upgrade_index,
                                    is_storage,
                                );

                                {
                                    let gem = result?;
                                    id_bytes = gem.id.to_le_bytes();
                                    unsafe {
                                        (*slot_raw_pointer).gem = Some(gem);
                                    }
                                };

                                //Equip the gem in the slot
                                found = true;
                                //24 is the index for the first gem id
                                let slot_index = i + 24 + 8 * slot_index;
                                file_data.bytes[slot_index..slot_index + 4]
                                    .copy_from_slice(&id_bytes);
                                break;
                            }
                        }
                        if !found {
                            return Err(Error::CustomError(
                                "ERROR: Failed to find the article in the file data.",
                            ));
                        }

                        Ok(())
                    } else {
                        Err(Error::CustomError("ERROR: slot_index is invalid."))
                    }
                } else {
                    Err(Error::CustomError("ERROR: The article has no slots."))
                }
            } else {
                Err(Error::CustomError("ERROR: article_index is invalid."))
            }
        } else {
            Err(Error::CustomError(
                "ERROR: There are no articles of the specified type.",
            ))
        }
    }

    pub fn change_weapon_level(
        &mut self,
        file_data: &mut FileData,
        article_type: ArticleType,
        article_index: usize,
        _slot_index: usize,
        is_storage: bool,
        level: u8,
    ) -> Result<Article, Error> {
        if let Some(articles_of_type) = self.articles.get_mut(&article_type) {
            if let Some(article) = articles_of_type.get_mut(article_index) {
                article.set_imprint_and_upgrade_in(file_data, None, Some(level), is_storage)
            } else {
                Err(Error::CustomError(
                    "ERROR: There are no articles of the specified type.",
                ))
            }
        } else {
            Err(Error::CustomError(
                "ERROR: There are no articles of the specified type.",
            ))
        }
    }
}

pub fn get_info_item(id: u32, _resources_path: &PathBuf) -> Result<(ItemInfo, ArticleType), Error> {
    let items: &Value = super::catalogs::items();
    let items = items.as_object().unwrap();

    for (category, category_items) in items {
        if let Some(found) = category_items
            .as_object()
            .unwrap()
            .keys()
            .find(|x| x.parse::<u32>().unwrap() == id)
        {
            let mut info: ItemInfo = serde_json::from_value(category_items[found].clone()).unwrap();
            if category == "chalice" {
                info.extra_info = Some(json!({
                    "depth": &category_items[found]["depth"],
                    "area": &category_items[found]["area"],
                }));
            }
            return Ok((info, ArticleType::from(category.as_str())));
        }
    }
    super::research::item_info(id).ok_or(Error::CustomError(
        "ERROR: Failed to find info for the item.",
    ))
}

pub fn get_info_armor(
    id: u32,
    _resources_path: &PathBuf,
) -> Result<(ItemInfo, ArticleType), Error> {
    let armors: &Value = super::catalogs::armors();
    let armors = armors.as_object().unwrap();

    if let Some(found) = armors.keys().find(|x| x.parse::<u32>().unwrap() == id) {
        let mut info: ItemInfo = serde_json::from_value(armors[found].clone()).unwrap();
        info.extra_info = Some(json!({
            "physicalDefense": &armors[found]["physicalDefense"],
            "elementalDefense": &armors[found]["elementalDefense"],
            "resistance": &armors[found]["resistance"],
            "beasthood": &armors[found]["beasthood"]
        }));
        return Ok((info, ArticleType::Armor));
    }
    super::research::armor_info(id).ok_or(Error::CustomError(
        "ERROR: Failed to find info for the armor.",
    ))
}

/// Whether a weapon can be reinforced or re-imprinted (v0.7.0). NPC-only
/// "Bloody" variants (x80000) and catalogue entries without a durability, such
/// as Adella's End-Quest Dagger, have no +1 to +10 or Uncanny/Lost versions.
/// Weapon family (id / 100000) of the Loch Shield.
pub const LOCH_SHIELD_FAMILY: u32 = 191;

pub fn weapon_is_upgradable(second_part: u32) -> bool {
    let variant = (second_part % 100_000) - (second_part % 10_000);
    if variant == 80_000 {
        return false;
    }
    // Loch Shield: a reinforced Loch Shield disappears in game.
    if second_part / 100_000 == LOCH_SHIELD_FAMILY {
        return false;
    }
    let base = second_part - (second_part % 10_000);
    let weapons: &Value = super::catalogs::weapons();
    weapons
        .as_object()
        .unwrap()
        .values()
        .filter_map(|hand| hand.get(base.to_string()))
        .any(|entry| {
            entry
                .get("durability")
                .is_some_and(|durability| !durability.is_null())
        })
}

/// Catalogue id (+0) of a weapon variant, if it exists.
pub fn weapon_variant_exists(base_id: u32) -> bool {
    let weapons: &Value = super::catalogs::weapons();
    weapons
        .as_object()
        .unwrap()
        .values()
        .any(|hand| hand.get(base_id.to_string()).is_some())
}

pub fn get_info_weapon(
    id: u32,
    _resources_path: &PathBuf,
) -> Result<(ItemInfo, ArticleType), Error> {
    let weapons: &Value = super::catalogs::weapons();
    let weapons = weapons.as_object().unwrap();

    // Roaming research records use the 90000 variant, unknown to WeaponMods.
    if let Some(found) = super::research::weapon_info(id) {
        return Ok(found);
    }
    let weapon_mods = WeaponMods::try_from(id)?;
    // Keep an exact catalogue variant whenever it exists. For an upgraded
    // Uncanny/Lost weapon, remove only the two upgrade digits while retaining
    // the imprint variant. The previous 100,000-step normalization collapsed
    // every variant into its base weapon (for example Lost Chikage -> Chikage).
    let fallback_id = if id == 12_080_000 || id == 6_180_000 {
        id
    } else {
        (id / 100_000) * 100_000 + ((id % 100_000) / 10_000) * 10_000
    };
    let exact_id = id.to_string();
    let fallback_id = fallback_id.to_string();

    for (category, category_weapons) in weapons {
        let category_weapons = category_weapons.as_object().unwrap();
        if let Some(entry) = category_weapons
            .get(&exact_id)
            .or_else(|| category_weapons.get(&fallback_id))
        {
            let mut info: ItemInfo = serde_json::from_value(entry.clone()).unwrap();
            let mut extra_info = json!({
                "_base_damage": &entry["damage"],
                "damage": &entry["damage"],
                "upgrade_level": weapon_mods.upgrade_level,
                "imprint": weapon_mods.imprint,
            });
            if weapon_mods.upgrade_level > 0 {
                scale_weapon_info(&mut extra_info);
            }
            info.extra_info = Some(extra_info);
            return Ok((info, ArticleType::from(category.as_str())));
        }
    }
    super::research::weapon_info(id).ok_or(Error::CustomError(
        "ERROR: Failed to find info for the weapon.",
    ))
}

