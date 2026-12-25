use super::{
    enums::{ArticleType, Error, Imprint, SlotShape, TypeFamily},
    file::FileData,
    inventory::{
        get_info_armor, get_info_item, get_info_weapon, weapon_is_upgradable, weapon_variant_exists,
    },
    slots::Slot,
};
use serde::{Deserialize, Serialize};
use serde_json::{self, json, Value};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ItemInfo {
    pub item_name: String,
    pub item_desc: String,
    pub item_img: String,
    pub extra_info: Option<Value>,
}

//Describes the imprint and the upgrade level of a weapon
pub struct WeaponMods {
    pub upgrade_level: u8,
    pub imprint: Option<Imprint>,
}

impl TryFrom<u32> for WeaponMods {
    type Error = Error;
    fn try_from(second_part: u32) -> Result<Self, Self::Error> {
        let substract = second_part % 10000;
        let upgrade_level = (substract / 100) as u8;
        let imprint = match (second_part % 100000) - substract {
            0 | 80000 => None,
            10000 => Some(Imprint::Uncanny),
            20000 => Some(Imprint::Lost),
            _ => return Err(Error::CustomError("ERROR: Invalid second_part")),
        };
        Ok(WeaponMods {
            upgrade_level,
            imprint,
        })
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Article {
    pub number: u8, //First byte of the inventory slot
    pub id: u32,
    pub first_part: u32,
    pub second_part: u32,
    pub amount: u32,
    pub info: ItemInfo,
    pub article_type: ArticleType,
    pub type_family: TypeFamily,
    pub slots: Option<Vec<Slot>>,
    pub index: usize, //Index of the article inside the vector
}

impl Article {
    pub fn transform(
        &mut self,
        file_data: &mut FileData,
        new_id: u32,
        is_storage: bool,
    ) -> Result<(), Error> {
        let mut new_id = new_id.to_le_bytes().to_vec();
        match self.type_family {
            TypeFamily::Item => {
                new_id.pop();
                self.transform_item(file_data, new_id, is_storage)
            }
            TypeFamily::Armor | TypeFamily::Weapon => {
                self.transform_armor_or_weapon(file_data, new_id, is_storage)
            }
        }
    }
    fn transform_item(
        &mut self,
        file_data: &mut FileData,
        new_id: Vec<u8>,
        is_storage: bool,
    ) -> Result<(), Error> {
        if new_id.len() != 3 {
            return Err(Error::CustomError(
                "ERROR: 'new_id' argument must be 3B long.",
            ));
        }

        //ID
        let id = u32::from_le_bytes([new_id[0], new_id[1], new_id[2], 0]);

        let info;
        let article_type;
        let type_family;
        //INFO & ARTICLE_TYPE
        if let Ok((new_info, new_article_type)) = get_info_item(id, &file_data.resources_path) {
            info = new_info;
            article_type = new_article_type;
            type_family = article_type.into();
        } else {
            return Err(Error::CustomError(
                "ERROR: Failed to find info for the item.",
            ));
        }

        let i;
        match file_data.find_article_offset(self.number, self.id, self.type_family, is_storage) {
            Some(offset) => i = offset,
            None => {
                return Err(Error::CustomError(
                    "ERROR: The Article was not found in the inventory.",
                ))
            }
        }

        //Only update data if the item is valid
        //FIRST PART
        for j in i + 4..=i + 6 {
            file_data.bytes[j] = new_id[j - i - 4];
        }
        let first_part = u32::from_le_bytes([new_id[0], new_id[1], new_id[2], 0xB0]);

        //SECOND PART
        for j in i + 8..=i + 10 {
            file_data.bytes[j] = new_id[j - i - 8];
        }
        let second_part = u32::from_le_bytes([new_id[0], new_id[1], new_id[2], 0x40]);

        //Set amount to 1 if the item is a key or a chalice
        if (article_type == ArticleType::Key) || (article_type == ArticleType::Chalice) {
            let amount = [0x01, 0x00, 0x00, 0x00];
            for j in i + 12..=i + 15 {
                file_data.bytes[j] = amount[j - i - 12];
            }
            self.amount = 1;
        }

        self.first_part = first_part;
        self.second_part = second_part;
        self.info = info;
        self.article_type = article_type;
        self.type_family = type_family;
        self.id = id;
        Ok(())
    }

    fn transform_armor_or_weapon(
        &mut self,
        file_data: &mut FileData,
        new_id: Vec<u8>,
        is_storage: bool,
    ) -> Result<(), Error> {
        if new_id.len() != 4 {
            return Err(Error::CustomError(
                "ERROR: 'new_id' argument must be 4B long.",
            ));
        }

        let i;
        match file_data.find_article_offset(self.number, self.id, self.type_family, is_storage) {
            Some(offset) => i = offset,
            None => {
                return Err(Error::CustomError(
                    "ERROR: The Article was not found in the inventory.",
                ))
            }
        }
        //Take the first and second part to search later
        let mut query = Vec::with_capacity(8);
        let mut byte_count = 4;

        for j in 4..=11 {
            query.push(file_data.bytes[i + j]);
        }

        //ID
        let id = u32::from_le_bytes([new_id[0], new_id[1], new_id[2], new_id[3]]);
        let result;
        let second_part;
        let info;
        let article_type;
        let type_family;

        if self.article_type == ArticleType::Armor {
            second_part = u32::from_le_bytes([new_id[0], new_id[1], new_id[2], 0x10]);
            byte_count = 3;
            result = get_info_armor(id, &file_data.resources_path);
        } else {
            second_part = u32::from_le_bytes([new_id[0], new_id[1], new_id[2], new_id[3]]);
            result = get_info_weapon(id, &file_data.resources_path);
        }

        //INFO & ARTICLE_TYPE
        if let Ok((new_info, new_article_type)) = result {
            info = new_info;
            article_type = new_article_type;
            type_family = article_type.into();
        } else {
            return Err(Error::CustomError(
                "ERROR: Failed to find info for the article.",
            ));
        }
        //Update data only if the article is valid

        //SECOND PART
        for j in i + 8..i + 8 + byte_count {
            file_data.bytes[j] = new_id[j - i - 8];
        }

        //Search for the query above the inventory (where the article appears with its gems)
        let mut found = false;
        let mut index = 0;
        for j in (0..(file_data.offsets.inventory.0 - 8)).rev() {
            if query == file_data.bytes[j..=(j + 7)] {
                found = true;
                index = j;
                break;
            }
        }

        if !found {
            return Err(Error::CustomError(
                "ERROR: The Article was not found above the inventory.",
            ));
        } else {
            //Update the article id
            for j in index + 4..index + 4 + byte_count {
                file_data.bytes[j] = new_id[j - index - 4];
            }
        }

        self.id = id;
        self.info = info;
        self.second_part = second_part;
        self.article_type = article_type;
        self.type_family = type_family;
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_armor(&self) -> bool {
        self.type_family == TypeFamily::Armor
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_item(&self) -> bool {
        self.type_family == TypeFamily::Item
    }

    pub fn is_weapon(&self) -> bool {
        self.type_family == TypeFamily::Weapon
    }

    #[cfg(test)]
    pub fn set_imprint_and_upgrade(
        &mut self,
        file_data: &mut FileData,
        imprint: Option<Option<Imprint>>,
        upgrade_level: Option<u8>,
    ) -> Result<Article, Error> {
        self.set_imprint_and_upgrade_in(file_data, imprint, upgrade_level, false)
    }

    /// Changes the imprint and/or reinforcement of a weapon in the Inventory or
    /// the Storage. The variant digit is kept, and the resulting weapon must exist.
    pub fn set_imprint_and_upgrade_in(
        &mut self,
        file_data: &mut FileData,
        imprint: Option<Option<Imprint>>,
        upgrade_level: Option<u8>,
        is_storage: bool,
    ) -> Result<Article, Error> {
        if !self.is_weapon() {
            return Err(Error::CustomError("ERROR: The article must be a weapon."));
        }
        let mut weapon_mods = match WeaponMods::try_from(self.second_part) {
            Ok(wm) => wm,
            Err(_) => return Err(Error::CustomError("ERROR: Invalid second_part")),
        };
        let current_level = weapon_mods.upgrade_level;
        let changes_level = upgrade_level.is_some_and(|level| level != current_level);
        if (imprint.is_some() || changes_level) && !weapon_is_upgradable(self.second_part) {
            return Err(Error::CustomError(
                "ERROR: This weapon has no reinforced or imprinted versions.",
            ));
        }

        // Family (x100000) + variant digit (Uncanny/Lost/Bloody); the old
        // 100,000-step rounding dropped the variant (12080000 -> 12001000).
        let family = (self.second_part / 100000) * 100000;
        let variant = (self.second_part % 100000) - (self.second_part % 10000);
        let target_variant = match imprint {
            None => variant,
            Some(None) => 0,
            Some(Some(Imprint::Uncanny)) => 10000,
            Some(Some(Imprint::Lost)) => 20000,
        };
        // Every check happens before the article is touched, so an error leaves it intact.
        if upgrade_level.is_some_and(|level| level > 10) {
            return Err(Error::CustomError(
                "ERROR: Upgrade level cannot be bigger than 10.",
            ));
        }
        if !weapon_variant_exists(family + target_variant) {
            return Err(Error::CustomError(
                "ERROR: This weapon has no version with that imprint.",
            ));
        }
        let inventory_offset = file_data
            .find_equipment_offset(self.number, self.first_part, self.second_part, is_storage)
            .ok_or(Error::CustomError(
                "ERROR: The Article was not found in the inventory.",
            ))?;
        // Equipment record above the inventory: match the whole reference
        // (handle + id). Matching the id alone hit the wrong copy when several
        // identical weapons exist.
        let first_part_array = self.first_part.to_le_bytes();
        let second_part_array = self.second_part.to_le_bytes();
        let ga_offset = (0..(file_data.offsets.inventory.0 - 8))
            .rev()
            .find(|&i| {
                file_data.bytes[i + 8..=i + 11] == second_part_array
                    && file_data.bytes[i + 4..=i + 7] == first_part_array
            })
            .ok_or(Error::CustomError(
                "ERROR: The weapon was not found above the inventory.",
            ))?;
        let mut new_second_part = family;
        if let Some(extra_info) = &mut self.info.extra_info {
            if let Some(imp) = imprint {
                extra_info["imprint"] = json!(imp);
                weapon_mods.imprint = imp;
            }
            if let Some(upg) = upgrade_level {
                if upg > 10 {
                    return Err(Error::CustomError(
                        "ERROR: Upgrade level cannot be bigger than 10.",
                    ));
                }
                extra_info["upgrade_level"] = json!(upg);
                weapon_mods.upgrade_level = upg;
            }
            scale_weapon_info(extra_info);
        } else {
            return Err(Error::CustomError("ERROR: The weapon has no extrainfo."));
        }
        new_second_part += target_variant;
        new_second_part += 100 * (weapon_mods.upgrade_level as u32);
        let new_second_part_array = new_second_part.to_le_bytes();
        // Inventory/Storage slot, then the equipment record (both located above).
        file_data.bytes[inventory_offset + 8..=inventory_offset + 11]
            .copy_from_slice(&new_second_part_array);
        file_data.bytes[ga_offset + 8..=ga_offset + 11].copy_from_slice(&new_second_part_array);

        self.id = new_second_part;
        self.second_part = new_second_part;
        Ok(self.clone())
    }

    pub fn change_slot_shape(
        &mut self,
        file_data: &mut FileData,
        slot_index: usize,
        new_shape: SlotShape,
    ) -> Result<(), Error> {
        if let Some(slots) = &mut self.slots {
            if let Some(slot) = slots.get_mut(slot_index) {
                let first_part = self.first_part.to_le_bytes();
                let second_part = self.second_part.to_le_bytes();
                let mut found = false;
                for i in file_data.offsets.equipped_gems.0..file_data.offsets.equipped_gems.1 {
                    if (file_data.bytes[i..i + 4] == first_part)
                        && (file_data.bytes[i + 4..i + 8] == second_part)
                    {
                        found = true;
                        let new_shape_bytes: [u8; 4] = new_shape.into();
                        //20 is the index for the shape of the first slot
                        let slot_index = i + 20 + 8 * slot_index;
                        for (j, offset) in (slot_index..slot_index + 4).enumerate() {
                            file_data.bytes[offset] = new_shape_bytes[j];
                        }
                        break;
                    }
                }

                if !found {
                    Err(Error::CustomError(
                        "ERROR: Failed to find the article in the file data.",
                    ))
                } else {
                    slot.shape = new_shape;
                    Ok(())
                }
            } else {
                Err(Error::CustomError("ERROR: Invalid slot_index."))
            }
        } else {
            Err(Error::CustomError("ERROR: Article does not have slots."))
        }
    }
}

pub fn scale_weapon_info(extra_info: &mut Value) {
    //Scales the stats of a weapon based on its upgrade level
    let upgrade_level: u32 = serde_json::from_value(extra_info["upgrade_level"].clone()).unwrap();
    let base_damages = extra_info["_base_damage"].clone();

    for (k, v) in extra_info["damage"].as_object_mut().unwrap() {
        //Get the damage for the current type
        let damage: String = serde_json::from_value(v.clone()).unwrap();
        let base_damage: String = serde_json::from_value(base_damages[k].clone()).unwrap();

        if damage.parse::<u32>().is_err() {
            continue; // If the damage is "-" (n/a), skip
        }

        let base_damage: u32 = match base_damage.parse::<u32>() {
            Ok(num) => num,
            Err(_) => continue, //If the damage is "-" (n/a), skip
        };

        let scaled_damage = if upgrade_level == 10 {
            base_damage * 2
        } else {
            base_damage + (base_damage / 10) * upgrade_level
        };
        *v = json!(scaled_damage.to_string());
    }
}

