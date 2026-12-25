use super::{
    enums::{Error, UpgradeType},
    file::FileData,
};
use serde::{Deserialize, Serialize};
use serde_json::{self, Value};
use std::collections::HashMap;
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct UpgradeInfo {
    pub name: String,
    pub effect: String,
    pub rating: u8,
    pub level: u8,
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Upgrade {
    pub number: u8,
    pub id: u32,
    pub source: u32,
    pub upgrade_type: UpgradeType,
    pub shape: String,
    pub effects: Vec<(u32, String)>,
    pub info: UpgradeInfo,
    pub index: usize, //Index of the upgrade inside the vector
}

const SOURCE_FLAG: u32 = 0x8000_0000;

/// Item id ("source") of the Caryll Rune whose first effect is `effect`. The game
/// takes a rune's name and validity from this id, so a rune must never keep the
/// id of a Gem (it shows as "?GemName?"). Values are the ones found in real
/// saves: tier `n` of a rune is `base + n + 1`; Oath runes have a single id.
pub fn rune_source_for_effect(effect: u32) -> Option<u32> {
    let (kind, tier) = (effect / 1000, effect % 1000);
    let base = match kind {
        1100 => 100_000,
        1102 => 100_200,
        1103 => 100_300,
        1105 => 100_400,
        1107 => 100_500,
        1108 => 100_600,
        1110 => 100_700,
        1112 => 100_800,
        1118 => 101_300,
        1119 => 101_400,
        1121 => 101_600,
        1122 => 101_700,
        1123 => 101_800,
        1125 => 102_000,
        1126 => 102_100,
        1127 => 102_200,
        1128 => 102_300,
        1129 => 102_400,
        1134 => 102_900,
        1136 => 103_100,
        // Guidance is numbered from its first tier.
        1141 if tier <= 2 => return Some(SOURCE_FLAG | (104_000 + tier)),
        2107 => return Some(SOURCE_FLAG | 200_000),
        2108 => return Some(SOURCE_FLAG | 200_010),
        2110 => return Some(SOURCE_FLAG | 200_020),
        2127 => return Some(SOURCE_FLAG | 200_030),
        2128 => return Some(SOURCE_FLAG | 200_040),
        2129 => return Some(SOURCE_FLAG | 200_050),
        _ => return None,
    };
    (tier < 9).then_some(SOURCE_FLAG | (base + tier + 1))
}

/// True when `source` is a Caryll Rune item id rather than a Gem one.
pub fn is_rune_source(source: u32) -> bool {
    let id = source & !SOURCE_FLAG;
    (100_000..=104_999).contains(&id)
        || (200_000..=200_099).contains(&id)
        || (1_100_000..=1_104_999).contains(&id)
}

/// Gem item ids the game names "?GemName?" (150000 to 150002 in real saves):
/// never copied to a new Gem.
pub fn is_unnamed_gem_source(source: u32) -> bool {
    (150_000..=150_099).contains(&(source & !SOURCE_FLAG))
}

/// A Gem item id seen in real saves for each shape byte, used when the save
/// itself has no Gem of that shape to copy the id from.
pub fn default_gem_source(shape: u8) -> u32 {
    SOURCE_FLAG
        | match shape {
            0x02 => 53_705,
            0x04 => 50_100,
            0x08 => 90_110,
            0x3F => 126_001,
            _ => 52_620,
        }
}

impl Upgrade {
    /// Writes a new item id in the upgrade record and in every Inventory and
    /// Storage entry that points to it.
    pub fn set_source(&mut self, file_data: &mut FileData, source: u32) -> Result<(), Error> {
        let offset = file_data
            .find_upgrade_offset(self.id)
            .ok_or(Error::CustomError(
                "Failed to find the upgrade in the file data.",
            ))?;
        file_data.bytes[offset + 4..offset + 8].copy_from_slice(&source.to_le_bytes());
        let id = self.id.to_le_bytes();
        for (start, end) in [file_data.offsets.inventory, file_data.offsets.storage] {
            for entry in (start..end).step_by(16) {
                if file_data.bytes.get(entry + 4..entry + 8) == Some(id.as_slice()) {
                    file_data.bytes[entry + 8..entry + 12].copy_from_slice(&source.to_le_bytes());
                }
            }
        }
        self.source = source;
        Ok(())
    }

    pub fn change_shape(
        &mut self,
        file_data: &mut FileData,
        new_shape: String,
    ) -> Result<(), Error> {
        let new_shape_number: u8 = match self.upgrade_type {
            UpgradeType::Gem => match new_shape.as_str() {
                "Radial" => 0x01,
                "Triangle" => 0x02,
                "Waning" => 0x04,
                "Circle" => 0x08,
                "Droplet" => 0x3F,
                _ => return Err(Error::CustomError("Invalid shape.")),
            },
            UpgradeType::Rune => match new_shape.as_str() {
                "-" => 0x01,
                "Oath" => 0x02,
                _ => return Err(Error::CustomError("Invalid shape.")),
            },
        };

        let upgrade_offset = match file_data.find_upgrade_offset(self.id) {
            Some(offset) => offset,
            None => {
                return Err(Error::CustomError(
                    "Failed to find the upgrade in the file data.",
                ))
            }
        };

        //Update the shape
        self.shape = new_shape;
        file_data.bytes[upgrade_offset + 12] = new_shape_number;
        Ok(())
    }

    //value_index must be 0..=5
    pub fn change_effect(
        &mut self,
        file_data: &mut FileData,
        new_value: u32,
        value_index: usize,
    ) -> Result<(), Error> {
        let upgrades_json: &Value = super::catalogs::upgrades();

        let upgrade_offset = match file_data.find_upgrade_offset(self.id) {
            Some(offset) => offset,
            None => {
                return Err(Error::CustomError(
                    "Failed to find the upgrade in the file data.",
                ))
            }
        };

        let fallback: &Value;
        let json_effects: &Value = match self.upgrade_type {
            UpgradeType::Gem => {
                fallback = &upgrades_json["runeEffects"];
                &upgrades_json["gemEffects"]
            }
            UpgradeType::Rune => {
                fallback = &upgrades_json["gemEffects"];
                &upgrades_json["runeEffects"]
            }
        };

        let mut json_effect = &json_effects[new_value.to_string()];
        if json_effect.is_null() {
            json_effect = &fallback[new_value.to_string()];
        }

        // Numbers outside the catalogue are only reached when the command
        // allowed them (cut or custom effects chosen by the user).
        let effect_info: UpgradeInfo = match serde_json::from_value(json_effect.clone()) {
            Ok(info) => info,
            // 0 is never an effect: keep refusing it.
            Err(_) if new_value == 0 => {
                return Err(Error::CustomError(
                    "Failed to find information of the new effect.",
                ))
            }
            Err(_) => super::effects::describe_unlisted(new_value)
                .unwrap_or_else(|| super::effects::unknown_info(new_value)),
        };
        match self.effects.get_mut(value_index) {
            Some(e) => {
                e.0 = new_value;
                e.1 = effect_info.effect.clone();
            }
            None => return Err(Error::CustomError("Invalid index.")),
        };

        if value_index == 0 {
            self.info = effect_info;
        }

        let effect_offset = upgrade_offset + 16 + (value_index * 4);
        let bytes = new_value.to_le_bytes();

        file_data.bytes[effect_offset..effect_offset + 4].copy_from_slice(&bytes);

        // A rune's item id follows its first effect when that effect is a rune one.
        if value_index == 0 && self.upgrade_type == UpgradeType::Rune {
            if let Some(source) = rune_source_for_effect(new_value) {
                if source != self.source {
                    self.set_source(file_data, source)?;
                }
            }
        }
        Ok(())
    }

    pub fn transform(&mut self, file_data: &mut FileData) -> Result<(), Error> {
        let new_upgrade_bytes: [u8; 32] = match self.upgrade_type {
            UpgradeType::Gem => {
                self.upgrade_type = UpgradeType::Rune;
                self.shape = String::from("-");
                self.effects = vec![
                    (1100000, String::from("More echoes from slain enemies 1")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                ];
                self.info.name = String::from("Moon");
                self.info.effect = String::from("More echoes from slain enemies 1");
                self.info.rating = 0;
                self.info.level = 0;
                self.info.note = String::from("\"Moon\" rune. Acquire more Blood Echoes");
                [
                    0x02, 0x00, 0x00, 0x00, //Type
                    0x01, 0x00, 0x00, 0x00, //Shape
                    0xE0, 0xC8, 0x10, 0x00, //Effect 1
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 2
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 3
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 4
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 5
                    0xFF, 0xFF, 0xFF, 0xFF,
                ] //Effect 6
            }
            UpgradeType::Rune => {
                self.upgrade_type = UpgradeType::Gem;
                self.shape = String::from("Radial");
                self.effects = vec![
                    (13101, String::from("Add blood ATK +0.5")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                    (0xFFFFFFFF, String::from("No Effect")),
                ];
                self.info.name = String::from("Bloodtinge Blood Gemstone (1)");
                self.info.effect = String::from("Add blood ATK +0.5");
                self.info.rating = 1;
                self.info.level = 1;
                self.info.note = String::from("");
                [
                    0x01, 0x00, 0x00, 0x00, //Type
                    0x01, 0x00, 0x00, 0x00, //Shape
                    0x2D, 0x33, 0x00, 0x00, //Effect 1
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 2
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 3
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 4
                    0xFF, 0xFF, 0xFF, 0xFF, //Effect 5
                    0xFF, 0xFF, 0xFF, 0xFF,
                ] //Effect 6
            }
        };
        let upgrade_offset = match file_data.find_upgrade_offset(self.id) {
            Some(offset) => offset,
            None => {
                return Err(Error::CustomError(
                    "Failed to find the upgrade in the file data.",
                ))
            }
        };

        //Update everything except id, then give the record an item id of its new kind
        for i in upgrade_offset + 8..upgrade_offset + 40 {
            file_data.bytes[i] = new_upgrade_bytes[i - 8 - upgrade_offset];
        }
        let source = match self.upgrade_type {
            UpgradeType::Rune => {
                rune_source_for_effect(self.effects[0].0).unwrap_or(SOURCE_FLAG | 100_001)
            }
            UpgradeType::Gem => default_gem_source(0x01),
        };
        self.set_source(file_data, source)
    }
}

pub fn parse_upgrades(file_data: &FileData) -> HashMap<u32, (Upgrade, UpgradeType)> {
    let mut upgrades = HashMap::new();
    let upgrades_json: &Value = super::catalogs::upgrades();

    let (start, end) = file_data.offsets.upgrades;

    for i in (start..end).step_by(40) {
        let id = u32::from_le_bytes([
            file_data.bytes[i],
            file_data.bytes[i + 1],
            file_data.bytes[i + 2],
            file_data.bytes[i + 3],
        ]);

        let source = u32::from_le_bytes([
            file_data.bytes[i + 4],
            file_data.bytes[i + 5],
            file_data.bytes[i + 6],
            file_data.bytes[i + 7],
        ]);

        let upgrade_type = UpgradeType::try_from(file_data.bytes[i + 8]).unwrap();

        let mut effects: Vec<(u32, String)> = Vec::with_capacity(6);
        let mut effects_ids = [0; 6];
        effects_ids[0] = u32::from_le_bytes([
            file_data.bytes[i + 16],
            file_data.bytes[i + 17],
            file_data.bytes[i + 18],
            file_data.bytes[i + 19],
        ]);

        effects_ids[1] = u32::from_le_bytes([
            file_data.bytes[i + 20],
            file_data.bytes[i + 21],
            file_data.bytes[i + 22],
            file_data.bytes[i + 23],
        ]);

        effects_ids[2] = u32::from_le_bytes([
            file_data.bytes[i + 24],
            file_data.bytes[i + 25],
            file_data.bytes[i + 26],
            file_data.bytes[i + 27],
        ]);

        effects_ids[3] = u32::from_le_bytes([
            file_data.bytes[i + 28],
            file_data.bytes[i + 29],
            file_data.bytes[i + 30],
            file_data.bytes[i + 31],
        ]);

        effects_ids[4] = u32::from_le_bytes([
            file_data.bytes[i + 32],
            file_data.bytes[i + 33],
            file_data.bytes[i + 34],
            file_data.bytes[i + 35],
        ]);

        effects_ids[5] = u32::from_le_bytes([
            file_data.bytes[i + 36],
            file_data.bytes[i + 37],
            file_data.bytes[i + 38],
            file_data.bytes[i + 39],
        ]);

        let fallback: &Value;
        let json_effects: &Value = match upgrade_type {
            UpgradeType::Gem => {
                fallback = &upgrades_json["runeEffects"];
                &upgrades_json["gemEffects"]
            }
            UpgradeType::Rune => {
                fallback = &upgrades_json["gemEffects"];
                &upgrades_json["runeEffects"]
            }
        };

        let mut info = UpgradeInfo {
            name: String::from(""),
            effect: String::from("No Effect"),
            rating: 95,
            level: 0,
            note: String::from(""),
        };

        for e in 0..6 {
            let mut json_effect = &json_effects[&effects_ids[e].to_string()];
            //If the effect wasn't found, search in the other upgrade type's effects
            if json_effect.is_null() {
                json_effect = &fallback[&effects_ids[e].to_string()];
            }

            let effect_info: UpgradeInfo = match serde_json::from_value(json_effect.clone()) {
                Ok(inf) => inf,
                Err(_) => {
                    // Not in the catalogue: a known rank beyond 20, a cut
                    // effect, or an unknown number kept unchanged.
                    let described = super::effects::describe_unlisted(effects_ids[e])
                        .unwrap_or_else(|| super::effects::unknown_info(effects_ids[e]));
                    effects.push((effects_ids[e], described.effect.clone()));
                    if e == 0 {
                        info = described;
                    }
                    continue;
                }
            };
            effects.push((effects_ids[e], effect_info.effect.clone()));
            if e == 0 {
                info = effect_info;
            }
        }

        let shape = match get_shape(file_data.bytes[i + 12], upgrade_type) {
            Ok(sha) => sha,
            Err(_) => continue,
        };

        let upgrade = Upgrade {
            number: 0, //It will be set correctly in Inventory::build()

            id,
            source,
            upgrade_type,
            shape,
            effects,
            info,
            index: 0, //It will be set correctly in Inventory::build()
        };
        upgrades.insert(id, (upgrade, upgrade_type));
    }
    upgrades
}

pub fn get_shape(shape: u8, upgrade_type: UpgradeType) -> Result<String, Error> {
    if upgrade_type == UpgradeType::Gem {
        let res = match shape {
            0x01 => "Radial",
            0x02 => "Triangle",
            0x04 => "Waning",
            0x08 => "Circle",
            0x3F => "Droplet",
            _ => return Err(Error::CustomError("Invalid shape number.")),
        };
        Ok(res.to_string())
    } else {
        let res = match shape {
            0x01 => "-",
            0x02 => "Oath",
            _ => return Err(Error::CustomError("Invalid shape number.")),
        };
        Ok(res.to_string())
    }
}

