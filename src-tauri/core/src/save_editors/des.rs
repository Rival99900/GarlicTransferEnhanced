//! Demon's Souls (PS5, 2020): the USR-DATA file of a character.
//!
//! The format, the item tables, the event flags and the tendency come from
//! sekhnat's Demon's Souls Save Editor (https://github.com/sekhnat/des-save-editor,
//! MIT), who checked them in the game. The learned spells and the quantity of
//! the storage box come from alfizari's editor
//! (https://github.com/alfizari/Demons-Souls-Remake-Save-Editor-PS5, Apache-2.0).
//! Written again in Rust.
//!
//! USR-DATA: version 7, FNV-1a of what follows the header, its size, 1, then a
//! list of records: key (FNV-1a of a name in capitals), type, value. A record
//! that this editor does not know is written back as it was.
//!
//! - Inventory: EQUIPMENT_INVENTORY##_*, sorted by reference (INDEX). The worn
//!   items and the quick items are named by this reference.
//! - Storage box of Stockpile Thomas: EQUIPMENT_STORAGEBOX##_*, before its count.
//! - Event flags: one bit each. A flag of a map is kept in the slot of its map,
//!   and once more in the main list for the map where the character is.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const VERSION: u32 = 7;
const LIST: u8 = 6;
const INT: u8 = 8;
const RAW: u8 = 4;
const BYTE: u8 = 2;
const FLOAT: u8 = 10;
const TEXT: u8 = 13;
const BLOB: u8 = 14;

const STATS: [(&str, &str); 8] = [("Vitality", "VITALITY"), ("Intelligence", "INTELLIGENCE"), ("Endurance", "ENDURANCE"), ("Strength", "STRENGTH"),
    ("Dexterity", "DEXTERITY"), ("Magic", "MAGIC"), ("Faith", "FAITH"), ("Luck", "LUCK")];
const GAUGES: [(&str, &str, &str); 3] = [("HP", "HP", "Maximum HP in body form"), ("MP", "MP", "Maximum MP"), ("Stamina", "SP", "Maximum stamina")];
const LEVEL_BASE: i64 = 80; // soul level = sum of the eight attributes - 80
const BODY_TYPES: [&str; 2] = ["Type B", "Type A"];

const WEAPON: u32 = 0;
const ARMOR: u32 = 0x1000_0000;
const RING: u32 = 0x2000_0000;
const GOOD: u32 = 0x4000_0000;
/// Arrows and bolts; the other items have their own limit in the parameters of
/// the game (sekhnat's table): 99, 50 or 25 for the grass, 10 for the strongest.
/// A character with more than that loses the whole stack at the first use.
const BAG_MOST: i64 = 999;
const GOODS_MOST: i64 = 99;
const BOX_MOST: i64 = 1023; // ten bits
const SLOTS: usize = 2048;
const BAG_PARTS: [(&str, u8); 8] = [("INDEX", INT), ("TYPE", INT), ("EQUIPID", INT), ("QUANTITY", RAW), ("VARIATIONID", INT), ("DISPLAYID", INT),
    ("DURABILITY_CURRENT", INT), ("DURABILITY_ACCUMULATEDHITS", INT)];
const BOX_PARTS: [(&str, u8); 6] = [("EQUIPTYPEID", INT), ("DISPLAYID", INT), ("LOWQUANTITY", BYTE), ("HIGHQUANTITY", BYTE), ("DURABILITY", INT),
    ("DURABILITY_ACCUMULATEDHITS", INT)];
const STORAGE: &str = "storage box";
/// Bare hands, head, body, arms and legs: kept in the save, not shown.
const NOTHING: [(u32, u32); 5] = [(WEAPON, 100_300), (ARMOR, 101_700), (ARMOR, 201_700), (ARMOR, 301_500), (ARMOR, 401_500)];
const WEAPON_GROUPS: [&str; 4] = ["Weapons", "Shields", "Bows", "Catalysts"];
const AMMO: &str = "Arrows and bolts";

const FLAGS: u32 = 0x522A_D995;
/// The two ranges of flags that each map has: first flag, how many, their list.
const MAP_FLAGS: [(usize, usize, u32); 2] = [(0, 3200, 0x0AF4_946A), (8192, 4096, 0x78A5_C2D7)];
/// The flag that keeps the previous state of a person, for the forgiveness.
const PREVIOUS: usize = 1000;
const SPELL_SELECTED: u32 = 0xC37E_AA59;
const LEARNED: i64 = 2;
const TENDENCY_MOST: i64 = 200;

const fn hash(bytes: &[u8]) -> u32 {
    let (mut hash, mut index) = (0x811C_9DC5u32, 0);
    while index < bytes.len() {
        hash = (hash ^ bytes[index] as u32).wrapping_mul(0x0100_0193);
        index += 1;
    }
    hash
}

fn key(name: &str) -> u32 {
    hash(name.as_bytes())
}

// ---- The records ----

#[derive(Clone)]
enum Data { Bytes(Vec<u8>), List(Vec<Field>) }

#[derive(Clone)]
struct Field { key: u32, kind: u8, data: Data }

impl Field {
    fn new(name: &str, kind: u8, value: i64) -> Self {
        let bytes = if kind == BYTE { vec![value as u8] } else { (value as i32).to_le_bytes().to_vec() };
        Self { key: key(name), kind, data: Data::Bytes(bytes) }
    }

    fn number(&self) -> i64 {
        let Data::Bytes(bytes) = &self.data else { return 0 };
        match (self.kind, bytes.len()) {
            (FLOAT, 4) => f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).round() as i64,
            (_, 4) => i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).into(),
            (_, 2) => u16::from_le_bytes([bytes[0], bytes[1]]).into(),
            (_, 1) => bytes[0].into(),
            _ => 0,
        }
    }

    fn put(&mut self, value: i64) {
        let Data::Bytes(bytes) = &mut self.data else { return };
        match (self.kind, bytes.len()) {
            (FLOAT, 4) => *bytes = (value as f32).to_le_bytes().to_vec(),
            (_, 4) => *bytes = (value as i32).to_le_bytes().to_vec(),
            (_, 2) => *bytes = (value as u16).to_le_bytes().to_vec(),
            (_, 1) => *bytes = vec![value as u8],
            _ => {}
        }
    }
}

fn unknown<T>() -> Result<T> {
    bail!("This USR-DATA has an unknown layout: nothing was changed.")
}

fn length(data: &[u8], at: &mut usize) -> Result<usize> {
    let mut value = 0;
    for part in 0..5 {
        let byte = data.byte(*at)?;
        *at += 1;
        value |= ((byte & 0x7F) as usize) << (7 * part);
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    unknown()
}

fn read_fields(data: &[u8], at: &mut usize, count: Option<usize>, depth: usize) -> Result<Vec<Field>> {
    if depth > 32 {
        return unknown();
    }
    let mut fields = Vec::new();
    while count.map_or(*at < data.len(), |count| fields.len() < count) {
        let (key, kind) = (data.u32(*at)?, data.byte(*at + 4)?);
        *at += 5;
        if kind == LIST {
            let count = length(data, at)?;
            fields.push(Field { key, kind, data: Data::List(read_fields(data, at, Some(count), depth + 1)?) });
            continue;
        }
        let size = match kind {
            2 | 12 => 1,
            3 => 2,
            4 | 8 | 10 => 4,
            TEXT | BLOB => length(data, at)?,
            _ => return unknown(),
        };
        let bytes = at.checked_add(size).and_then(|end| data.get(*at..end)).ok_or_else(|| Error::new("This save ends too early."))?;
        fields.push(Field { key, kind, data: Data::Bytes(bytes.to_vec()) });
        *at += size;
    }
    Ok(fields)
}

fn write_length(mut value: usize, out: &mut Vec<u8>) {
    while value > 0x7F {
        out.push((value & 0x7F) as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn write_fields(fields: &[Field], out: &mut Vec<u8>) {
    for field in fields {
        out.extend(field.key.to_le_bytes());
        out.push(field.kind);
        match &field.data {
            Data::List(fields) => {
                write_length(fields.len(), out);
                write_fields(fields, out);
            }
            Data::Bytes(bytes) => {
                if [TEXT, BLOB].contains(&field.kind) {
                    write_length(bytes.len(), out);
                }
                out.extend(bytes);
            }
        }
    }
}

fn find_field(fields: &[Field], key: u32) -> Option<&Field> {
    fields.iter().find_map(|field| match &field.data {
        Data::List(inner) => find_field(inner, key),
        Data::Bytes(_) => (field.key == key).then_some(field),
    })
}

fn find_field_mut(fields: &mut [Field], key: u32) -> Option<&mut Field> {
    fields.iter_mut().find_map(|field| match field {
        Field { data: Data::List(inner), .. } => find_field_mut(inner, key),
        found => (found.key == key).then_some(found),
    })
}

/// The list that holds a record, and its place there.
fn holder(fields: &mut Vec<Field>, key: u32) -> Option<(&mut Vec<Field>, usize)> {
    if let Some(index) = fields.iter().position(|field| field.key == key && matches!(field.data, Data::Bytes(_))) {
        return Some((fields, index));
    }
    fields.iter_mut().find_map(|field| match &mut field.data { Data::List(inner) => holder(inner, key), Data::Bytes(_) => None })
}

// ---- The items ----

/// A weapon with its upgrade paths: [path, first ID, first level, how many, first sort number].
struct Weapon { name: String, category: &'static str, icon: String, durability: i64, runs: Vec<[u32; 5]> }

struct Known { name: String, category: &'static str, icon: String, durability: i64, sort: u32, most: i64 }

struct Tables { data: Value, weapons: HashMap<u32, Weapon>, others: HashMap<(u32, u32), Known>, world: Value }

fn weapon_group(icon: &str) -> &'static str {
    match icon { "shield" => "Shields", "bow" | "crossbow" => "Bows", "catalyst" => "Catalysts", _ => "Weapons" }
}

const GOODS: [(&str, &str); 4] = [("Consumables", "potion"), ("Upgrade materials", "ore"), ("Demon souls", "soul"), ("Key items", "key")];

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let data = Table::new(crate::data::text("save-editors/demons-souls/items.json")).0;
        let weapon = |row: &Value| Weapon { name: row[1].string(), category: weapon_group(row[2].text()), icon: row[2].string(), durability: number(row, 3).into(),
            runs: crate::js::list(&row[4]).iter().map(|run| std::array::from_fn(|index| number(run, index))).collect() };
        let mut others = HashMap::new();
        for row in crate::js::list(&data["ammo"]) {
            others.insert((WEAPON, number(row, 0)), Known { name: row[1].string(), category: AMMO, icon: row[2].string(), durability: 0, sort: number(row, 3), most: BAG_MOST });
        }
        for row in crate::js::list(&data["armor"]) {
            others.insert((ARMOR, number(row, 0)), Known { name: row[1].string(), category: "Armor", icon: row[2].string(), durability: number(row, 3).into(), sort: number(row, 4), most: 1 });
        }
        for row in crate::js::list(&data["rings"]) {
            others.insert((RING, number(row, 0)), Known { name: row[1].string(), category: "Rings", icon: "ring".into(), durability: 0, sort: number(row, 2), most: 1 });
        }
        for (category, icon) in GOODS {
            for row in crate::js::list(&data["goods"][category]) {
                others.insert((GOOD, number(row, 0)), Known { name: row[1].string(), category, icon: icon.into(), durability: 0, sort: number(row, 2),
                    most: row[3].as_i64().unwrap_or(GOODS_MOST) });
            }
        }
        Tables {
            weapons: crate::js::list(&data["weapons"]).iter().map(|row| (number(row, 0), weapon(row))).collect(),
            world: Table::new(crate::data::text("save-editors/demons-souls/world.json")).0,
            others, data,
        }
    })
}

fn paths() -> Vec<&'static str> {
    crate::js::list(&tables().data["paths"]).iter().map(Js::text).collect()
}

impl Weapon {
    fn highest(&self, path: u32) -> Option<u32> {
        self.runs.iter().filter(|run| run[0] == path).map(|run| run[2] + run[3] - 1).max()
    }

    /// (ID, sort number) of a level of a path. The paths start at +1.
    fn variant(&self, path: u32, level: &Value) -> Result<(u32, u32)> {
        let Some(highest) = self.highest(path) else { bail!("{} has no {} path.", self.name, paths().get(path as usize).unwrap_or(&"other")) };
        let level = clamp_or(level, 0, 0, highest.into(), &format!("Upgrade of {}", self.name))? as u32;
        let level = level.max(self.runs.iter().filter(|run| run[0] == path).map(|run| run[2]).min().unwrap_or(0));
        let run = self.runs.iter().find(|run| run[0] == path && (run[2]..run[2] + run[3]).contains(&level));
        run.map(|run| (run[1] + level - run[2], run[4] + level - run[2])).ok_or_else(|| Error::new(format!("{} +{level} does not exist.", self.name)))
    }
}

/// How many of an item the game lets the character carry, or the box hold.
fn most(kind: u32, id: u32, stored: bool) -> i64 {
    if stored { BOX_MOST } else { tables().others.get(&(kind, id)).map_or(GOODS_MOST, |item| item.most) }
}

/// What an item of the save is.
struct Found { name: String, category: &'static str, icon: String, stack: bool, durability: i64, upgrade: Option<(&'static Weapon, u32, u32)> }

fn known(kind: u32, id: u32) -> Found {
    if let Some(weapon) = (kind == WEAPON).then(|| tables().weapons.get(&(id / 100 * 100))).flatten() {
        if let Some(run) = weapon.runs.iter().find(|run| (run[1]..run[1] + run[3]).contains(&id)) {
            return Found { name: weapon.name.clone(), category: weapon.category, icon: weapon.icon.clone(), stack: false, durability: weapon.durability,
                upgrade: Some((weapon, run[0], run[2] + id - run[1])) };
        }
    }
    if let Some(item) = tables().others.get(&(kind, id)) {
        return Found { name: item.name.clone(), category: item.category, icon: item.icon.clone(), stack: kind == GOOD || item.category == AMMO, durability: item.durability, upgrade: None };
    }
    let category = match kind { WEAPON => "Weapons", ARMOR => "Armor", RING => "Rings", _ => "Consumables" };
    Found { name: format!("Unknown item {id}"), category, icon: String::new(), stack: kind == GOOD, durability: 0, upgrade: None }
}

fn full_name(found: &Found) -> String {
    match found.upgrade {
        Some((_, path, level)) if path > 0 => format!("{} {} +{level}", paths()[path as usize], found.name),
        Some((_, _, level)) if level > 0 => format!("{} +{level}", found.name),
        _ => found.name.clone(),
    }
}

/// What to write for an item chosen in the catalog.
struct Wanted { kind: u32, id: u32, sort: u32, durability: i64, stack: bool, name: String }

fn wanted(item: &Value) -> Result<Wanted> {
    let (category, base) = (item.key("category").text(), id(item.key("id"))?);
    if WEAPON_GROUPS.contains(&category) {
        let weapon = tables().weapons.get(&base).ok_or_else(|| Error::new(format!("Unknown item {base}.")))?;
        let path = clamp_or(item.key("infusion"), 0, 0, paths().len() as i64 - 1, "Path")? as u32;
        let (id, sort) = weapon.variant(path, item.key("level"))?;
        return Ok(Wanted { kind: WEAPON, id, sort, durability: weapon.durability, stack: false, name: full_name(&known(WEAPON, id)) });
    }
    let kind = match category { AMMO => WEAPON, "Armor" => ARMOR, "Rings" => RING, _ => GOOD };
    let item = tables().others.get(&(kind, base)).ok_or_else(|| Error::new(format!("Unknown item {base}.")))?;
    Ok(Wanted { kind, id: base, sort: item.sort, durability: item.durability, stack: kind == GOOD || category == AMMO, name: item.name.clone() })
}

/// An item carried by the character (`index` is its reference) or in the box.
#[derive(Clone)]
struct Slot { index: i64, kind: u32, id: u32, quantity: i64, variation: i64, display: i64, durability: i64, hits: i64, gone: bool }

struct Save { path: PathBuf, fields: Vec<Field>, bag: Vec<Slot>, stored: Vec<Slot> }

fn slot_keys(name: &str, parts: &[(&str, u8)]) -> HashMap<u32, (usize, usize)> {
    (0..SLOTS).flat_map(|index| parts.iter().enumerate().map(move |(part, (part_name, _))| (key(&format!("{name}{index:02}_{part_name}")), (index, part)))).collect()
}

fn bag_keys() -> &'static HashMap<u32, (usize, usize)> {
    static KEYS: OnceLock<HashMap<u32, (usize, usize)>> = OnceLock::new();
    KEYS.get_or_init(|| slot_keys("EQUIPMENT_INVENTORY", &BAG_PARTS))
}

fn box_keys() -> &'static HashMap<u32, (usize, usize)> {
    static KEYS: OnceLock<HashMap<u32, (usize, usize)>> = OnceLock::new();
    KEYS.get_or_init(|| slot_keys("EQUIPMENT_STORAGEBOX", &BOX_PARTS))
}

/// The numbers of each slot of a list, in the order of its parts.
fn read_slots<const N: usize>(fields: &[Field], keys: &HashMap<u32, (usize, usize)>, count: &str) -> Result<Vec<[i64; N]>> {
    let mut found: Vec<[Option<i64>; N]> = Vec::new();
    for field in fields {
        if let Some((index, part)) = keys.get(&field.key) {
            if found.len() <= *index {
                found.resize(*index + 1, [None; N]);
            }
            found[*index][*part] = Some(field.number());
        }
    }
    let counted = find_field(fields, key(count)).map_or(-1, Field::number);
    let whole = found.iter().map(|slot| slot.iter().copied().collect::<Option<Vec<i64>>>()?.try_into().ok()).collect::<Option<Vec<[i64; N]>>>();
    match whole { Some(slots) if slots.len() as i64 == counted => Ok(slots), _ => unknown() }
}

impl Save {
    fn read(path: &Path) -> Result<Self> {
        let path = if path.is_dir() { path.join("USR-DATA") } else { path.into() };
        if !path.is_file() {
            bail!("USR-DATA was not found: choose the decrypted Demon's Souls save.");
        }
        Self::parse(path.clone(), &files::read(&path)?)
    }

    fn parse(path: PathBuf, data: &[u8]) -> Result<Self> {
        if data.len() < 16 || data.u32(0)? != VERSION || data.u32(8)? as usize != data.len() - 16 {
            bail!("This file is not a decrypted Demon's Souls save (PS5).");
        }
        let fields = read_fields(data, &mut 16, None, 0)?;
        if find_field(&fields, key("PLAYER_NAME")).is_none() {
            bail!("This is the options save. Open the character save (SAVEDATA0PlayerProfile).");
        }
        let bag = read_slots::<8>(&fields, bag_keys(), "EQUIPMENT_INVENTORY_COUNT")?.into_iter().map(|[index, kind, id, quantity, variation, display, durability, hits]|
            Slot { index, kind: kind as u32 & 0xF000_0000, id: id as u32, quantity, variation, display, durability, hits, gone: false }).collect();
        let stored = read_slots::<6>(&fields, box_keys(), "EQUIPMENT_STORAGEBOX_COUNT")?.into_iter().enumerate().map(|(index, [kind, display, low, high, durability, hits])|
            Slot { index: index as i64, kind: kind as u32 & 0xF000_0000, id: kind as u32 & 0x0FFF_FFFF, quantity: low | (high & 3) << 8, variation: 0, display, durability, hits, gone: false }).collect();
        let save = Self { path, fields, bag, stored };
        if save.bytes() != data[16..] {
            return unknown();
        }
        Ok(save)
    }

    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        write_fields(&self.fields, &mut out);
        out
    }

    fn file(&self) -> Vec<u8> {
        let body = self.bytes();
        let mut out: Vec<u8> = [VERSION, hash(&body), body.len() as u32, 1].iter().flat_map(|number| number.to_le_bytes()).collect();
        out.extend(body);
        out
    }

    fn number(&self, name: &str) -> i64 {
        find_field(&self.fields, key(name)).map_or(0, Field::number)
    }

    fn put(&mut self, name: &str, value: i64) {
        if let Some(field) = find_field_mut(&mut self.fields, key(name)) {
            field.put(value);
        }
    }

    fn name(&self) -> String {
        match find_field(&self.fields, key("PLAYER_NAME")) {
            Some(Field { data: Data::Bytes(bytes), .. }) => String::from_utf8_lossy(bytes).trim_end_matches('\0').to_string(),
            _ => String::new(),
        }
    }

    /// The references of the worn items (true), then the quick items.
    fn used(&self) -> HashMap<i64, bool> {
        let held = |name: String| find_field(&self.fields, key(&name)).map(Field::number).filter(|index| *index >= 0);
        let quick = (0..100).filter_map(|slot| held(format!("EQUIPMENT_EQUIPITEM{slot:02}"))).map(|index| (index, false));
        let mut used: HashMap<i64, bool> = quick.collect();
        used.extend((0..15).filter_map(|slot| held(format!("EQUIPMENT_SLOT{slot:02}_INVENTORYID"))).map(|index| (index, true)));
        used
    }

    // ---- Event flags ----

    fn flags(&self, list: u32) -> &[u8] {
        match find_field(&self.fields, list) { Some(Field { data: Data::Bytes(bytes), .. }) => bytes, _ => &[] }
    }

    fn flag(&self, flag: usize) -> bool {
        self.flags(FLAGS).get(flag / 8).is_some_and(|byte| byte >> (flag % 8) & 1 == 1)
    }

    fn set_flag(&mut self, list: u32, flag: usize, on: bool) {
        if let Some(Field { data: Data::Bytes(bytes), .. }) = find_field_mut(&mut self.fields, list) {
            if let Some(byte) = bytes.get_mut(flag / 8) {
                *byte = if on { *byte | 1 << (flag % 8) } else { *byte & !(1 << (flag % 8)) };
            }
        }
    }

    /// The map where the character is (1 is the Nexus).
    fn map(&self) -> usize {
        find_field(&self.fields, key("MAPUID")).map_or(0, |field| (field.number() as u32 >> 24) as usize)
    }

    fn map_flag(&self, map: usize, flag: usize) -> bool {
        let Some((first, size, list)) = MAP_FLAGS.into_iter().find(|(first, size, _)| (*first..first + size).contains(&flag)) else { return false };
        let bit = (map - 1) * size + flag - first;
        self.flags(list).get(bit / 8).is_some_and(|byte| byte >> (bit % 8) & 1 == 1)
    }

    fn set_map_flag(&mut self, map: usize, flag: usize, on: bool) {
        let Some((first, size, list)) = MAP_FLAGS.into_iter().find(|(first, size, _)| (*first..first + size).contains(&flag)) else { return };
        self.set_flag(list, (map - 1) * size + flag - first, on);
        if map == self.map() {
            self.set_flag(FLAGS, flag, on);
        }
    }

    // ---- What the interface shows ----

    fn inventory(&self) -> Vec<Value> {
        let used = self.used();
        let show = |slot: &Slot, place: &str| {
            let found = known(slot.kind, slot.id);
            let held = used.get(&slot.index).filter(|_| place == BAG);
            let mut item = json!({ "ref": format!("{place}:{}", slot.index), "id": slot.id, "name": found.name, "category": found.category, "icon": found.icon,
                "place": place, "quantity": slot.quantity, "max": if found.stack { most(slot.kind, slot.id, place == BOX) } else { 1 },
                "editable": found.stack, "removable": held.is_none(), "movable": held.is_none(), "replaceable": true });
            if place == BOX {
                item["where"] = "Storage box".into();
            }
            if let Some(worn) = held {
                item["worn"] = true.into();
                item["note"] = if *worn { "Worn" } else { "Quick item" }.into();
            }
            if found.durability > 0 {
                item["durability"] = slot.durability.into();
                item["durabilityMax"] = found.durability.into();
            }
            if let Some((weapon, path, level)) = found.upgrade {
                let choices: Vec<u32> = (0..paths().len() as u32).filter(|path| weapon.highest(*path).is_some()).collect();
                item["level"] = level.into();
                item["levelMax"] = weapon.highest(0).unwrap_or(0).into();
                item["infusion"] = path.into();
                item["infusions"] = choices.into();
            }
            item
        };
        let bag = self.bag.iter().filter(|slot| !NOTHING.contains(&(slot.kind, slot.id)));
        bag.map(|slot| show(slot, BAG)).chain(self.stored.iter().map(|slot| show(slot, BOX))).collect()
    }

    fn panels(&self) -> Vec<Value> {
        let world = &tables().world;
        let rows = |name: &str| crate::js::list(&world[name]);
        let mut panels = Vec::new();
        let tendency = |name: &str, label: &str| {
            let value = [format!("TENDENCY_{name}_BLACKWHITE"), format!("TENDENCY_{name}_LEFTRIGHT")].iter().map(|name| self.number(name)).find(|value| *value != 0).unwrap_or(0);
            crate::js::merge(&entry(name, label, value, -TENDENCY_MOST, TENDENCY_MOST), json!({ "slider": ["Pure Black", "Neutral", "Pure White"] }))
        };
        let mut worlds = vec![crate::js::merge(&entry("PLAYER", "Character", self.number("TENDENCY_PLAYER_BLACKWHITE"), -TENDENCY_MOST, TENDENCY_MOST),
            json!({ "slider": ["Pure Black", "Neutral", "Pure White"] }))];
        worlds.extend(rows("worlds").iter().filter(|row| number(row, 0) > 0).map(|row| tendency(&format!("WORLD{:02}", number(row, 0)), row[1].text())));
        panels.push(panel("tendency", "Tendency", worlds, "-200 is Pure Black, 200 is Pure White. The game applies it when the area loads."));
        for (name, title) in [("spells", "Spells learned"), ("miracles", "Miracles learned")] {
            let entries = rows(name).iter().map(|row| toggle(number(row, 0), row[1].text(), self.number(&magic(number(row, 0))) & LEARNED != 0)).collect();
            panels.push(panel(name, title, entries, ""));
        }
        let grouped = |mut entry: Value, group: &str| { entry["group"] = group.into(); entry };
        let bosses = rows("bosses").iter().map(|row| grouped(toggle(number(row, 0), row[1].text(), self.flag(number(row, 0) as usize)), row[2].text())).collect();
        panels.push(panel("bosses", "Demons defeated", bosses, "Ticked: its Demon's Soul goes in your inventory if you never took it. Unticked: the demon is back, with its soul."));
        let people = rows("npcs").iter().map(|row| {
            let states = crate::js::list(&row[3]);
            let names: Vec<&str> = states.iter().map(|state| state[1].text()).collect();
            grouped(choice(row[0].text(), row[1].text(), states.iter().position(|state| self.flag(number(state, 0) as usize)), &names), row[2].text())
        }).collect();
        panels.push(panel("people", "People", people, "Where each person is in their story. Bring back a dead merchant, or make a hostile one forget."));
        let pickups = rows("pickups").iter().map(|row| {
            let (map, flag) = (number(row, 0), number(row, 1));
            grouped(toggle(format!("{map}:{flag}"), row[3].text(), self.map_flag(map as usize, flag as usize)), row[2].text())
        }).collect();
        panels.push(panel("pickups", "Items picked up on the maps", pickups, "Untick an item to find it again on the map. Ticking one does not give it: use Add items."));
        panels
    }

    fn show(&self) -> Value {
        let class = self.number("PLAYER_ARCHETYPE");
        let classes: Vec<&str> = crate::js::list(&tables().data["classes"]).iter().map(|row| row[0].text()).collect();
        let mut fields = vec![field("Name", self.name(), "Character", 1, 16)];
        fields.push(crate::js::merge(&field("Class", class, "Character", 0, classes.len() as i64 - 1), json!({ "options": classes })));
        fields.push(crate::js::merge(&labeled(field("Body", self.number("PLAYER_ISMALE"), "Character", 0, 1), "Body type"), json!({ "options": BODY_TYPES })));
        let stats: Vec<i64> = STATS.iter().map(|(_, name)| self.number(&format!("PLAYER_CURRENT{name}"))).collect();
        fields.extend(STATS.iter().zip(&stats).map(|((label, _), value)| field(label, *value, "Attributes", 1, 99)));
        fields.push(level(stats.iter().sum::<i64>() - LEVEL_BASE, 712, LEVEL_BASE));
        fields.push(field("Souls", self.number("PLAYER_SOULS"), "Character", 0, 999_999_999));
        for (label, name, note) in GAUGES {
            fields.push(noted(field(label, self.number(&format!("PLAYER_BASEMAX{name}")), "Character", 1, 9999), note));
        }
        let inventory = self.inventory();
        let categories: Vec<String> = catalog().as_object().map(|all| all.keys().cloned().collect()).unwrap_or_default();
        // The paths other than the standard one stop at the highest level of their weapons.
        let levels: Vec<Value> = (0..paths().len() as u32).map(|path| if path == 0 { Value::Null } else {
            tables().weapons.values().filter_map(|weapon| weapon.highest(path)).max().unwrap_or(5).into()
        }).collect();
        let over = inventory.iter().any(|item| item["place"] == BAG && item["editable"] == true && item["quantity"].as_i64() > item["max"].as_i64());
        let warnings: &[&str] = if over { &["Some stacks are above the limit of the game: it can take the whole stack at the first use. Use “Quantities the game accepts” in the quick changes."] } else { &[] };
        let played = self.number("PLAYTIME") / 1000; // milliseconds
        fields.push(labeled(time_field("PlayTime", played, "Character"), "Play time"));
        json!({ "id": "0", "file": files::name_of(&self.path), "name": self.name(), "fields": fields, "inventory": inventory, "canAdd": categories,
            "infusions": paths(), "infusionLabel": "Path", "infusionLevels": levels, "separateCopies": ["Weapons", "Shields", "Bows", "Catalysts", "Armor", "Rings"],
            "places": [place(BAG, "Inventory", SLOTS), place(BOX, "Storage box", SLOTS)], "groups": [WEAPON_GROUPS.to_vec(), vec![AMMO], vec!["Armor"], vec!["Rings"],
                GOODS.map(|goods| goods.0).to_vec()],
            "about": [["Class", classes.get(class.max(0) as usize).copied().unwrap_or("Unknown")], ["Play time", hours(played)], ["Demons slain", self.number("DEMONSKILLED").to_string()]],
            "panels": self.panels(), "warnings": warnings })
    }

    // ---- Changes ----

    fn change_fields(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        let mut stats_changed = false;
        for (name, value) in each(changes, "fields") {
            if let Some((label, stat)) = STATS.iter().find(|stat| stat.0 == name) {
                let value = clamp(value, 1, 99, label)?;
                for start in ["BASE", "CURRENT"] {
                    self.put(&format!("PLAYER_{start}{stat}"), value);
                }
                stats_changed = true;
                done.push(format!("{label} = {value}"));
            } else if let Some((label, gauge, _)) = GAUGES.iter().find(|gauge| gauge.0 == name) {
                let value = clamp(value, 1, 9999, label)?;
                // The soul form keeps its part of the maximum.
                let (whole, now) = (self.number(&format!("PLAYER_BASEMAX{gauge}")).max(1), self.number(&format!("PLAYER_CURRENTMAX{gauge}")));
                let now = (value * now + whole / 2) / whole;
                for (start, value) in [("BASEMAX", value), ("CURRENTMAX", now), ("CURRENT", now)] {
                    self.put(&format!("PLAYER_{start}{gauge}"), value);
                }
                done.push(format!("{label} = {value}"));
            } else {
                match name {
                    "Name" => {
                        let name = value.string().trim().to_string();
                        if name.is_empty() || name.encode_utf16().count() > 16 {
                            bail!("The name must have 1 to 16 characters.");
                        }
                        if let Some(field) = find_field_mut(&mut self.fields, key("PLAYER_NAME")) {
                            field.data = Data::Bytes(name.clone().into_bytes());
                        }
                        done.push(format!("Name = {name}"));
                    }
                    "Souls" => {
                        let souls = clamp(value, 0, 999_999_999, name)?;
                        self.put("PLAYER_SOULS", souls);
                        done.push(format!("Souls = {souls}"));
                    }
                    "PlayTime" => {
                        let played = clamp(value, 0, LONGEST, "Play time")?;
                        self.put("PLAYTIME", played * 1000);
                        done.push(format!("Play time = {}", hours(played)));
                    }
                    "Class" => {
                        let classes = crate::js::list(&tables().data["classes"]);
                        let class = clamp(value, 0, classes.len() as i64 - 1, name)?;
                        self.put("PLAYER_ARCHETYPE", class);
                        done.push(format!("Class = {}", classes[class as usize][0].text()));
                    }
                    "Body" => {
                        let body = clamp(value, 0, 1, "Body type")?;
                        self.put("PLAYER_ISMALE", body);
                        done.push(format!("Body type = {}", BODY_TYPES[body as usize]));
                    }
                    _ => {}
                }
            }
        }
        if stats_changed {
            let sum: i64 = STATS.iter().map(|(_, stat)| self.number(&format!("PLAYER_CURRENT{stat}"))).sum();
            if self.number("PLAYER_TOTALADDPARAM") > 0 {
                self.put("PLAYER_TOTALADDPARAM", sum);
            }
            done.push(format!("Level = {}", sum - LEVEL_BASE));
        }
        Ok(())
    }

    fn slot(&mut self, reference: &str) -> Result<(bool, usize)> {
        let (place, index) = reference.split_once(':').unwrap_or_default();
        let (stored, slots) = match place { BAG => (false, &self.bag), BOX => (true, &self.stored), _ => return gone() };
        match slots.iter().position(|slot| slot.index.to_string() == index && !slot.gone) { Some(at) => Ok((stored, at)), None => gone() }
    }

    fn at(&mut self, (stored, at): (bool, usize)) -> &mut Slot {
        if stored { &mut self.stored[at] } else { &mut self.bag[at] }
    }

    fn put_in(&mut self, stored: bool, mut slot: Slot, stack: bool) -> Result<i64> {
        let most = most(slot.kind, slot.id, stored);
        let slots = if stored { &mut self.stored } else { &mut self.bag };
        if let Some(held) = slots.iter_mut().find(|held| stack && !held.gone && (held.kind, held.id) == (slot.kind, slot.id)) {
            held.quantity = (held.quantity + slot.quantity).min(most);
            return Ok(held.quantity);
        }
        if slots.iter().filter(|slot| !slot.gone).count() >= SLOTS {
            bail!("The {} is full.", if stored { STORAGE } else { "inventory" });
        }
        slot.quantity = slot.quantity.min(most);
        let quantity = slot.quantity;
        if stored {
            slot.index = self.stored.iter().map(|slot| slot.index).max().unwrap_or(-1) + 1;
            self.stored.push(slot);
        } else {
            // The game gives the lowest free reference, and sorts the list by it.
            let used: HashSet<i64> = self.bag.iter().flat_map(|slot| [slot.index, slot.variation]).chain(self.used().into_keys()).collect();
            slot.index = (0..0xFFFF).find(|index| !used.contains(index)).unwrap_or(0xFFFF);
            slot.variation = slot.index;
            slot.display = (slot.display & !0xFFFF) | slot.index;
            self.bag.push(slot);
        }
        Ok(quantity)
    }

    /// A ring counts for the trophy as soon as the character has it.
    fn remember_ring(&mut self, id: u32) {
        const COUNT: &str = "TROPHIES_RING_COUNT";
        let count = self.number(COUNT);
        if (0..count).any(|ring| self.number(&format!("TROPHIES_RING{ring:02}")) == i64::from(id)) || count > 98 {
            return;
        }
        if let Some((fields, at)) = holder(&mut self.fields, key(COUNT)) {
            fields[at].put(count + 1);
            fields.insert(at, Field::new(&format!("TROPHIES_RING{count:02}"), INT, id.into()));
        }
    }

    fn add(&mut self, item: &Value, done: &mut Vec<String>) -> Result<()> {
        let new = wanted(item)?;
        let stored = item.key("to").text() == BOX;
        let quantity = if new.stack { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?.min(most(new.kind, new.id, stored)) } else { 1 };
        let copies = if new.stack { 1 } else { clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")? };
        let mut held = 0;
        for _ in 0..copies {
            let slot = Slot { index: 0, kind: new.kind, id: new.id, quantity, variation: 0, display: if stored { -1 } else { i64::from(new.sort) << 16 },
                durability: new.durability, hits: 0, gone: false };
            held = self.put_in(stored, slot, new.stack)?;
        }
        if new.kind == RING {
            self.remember_ring(new.id);
        }
        done.push(format!("{}{}", added(&new.name, new.stack.then_some(held), copies), if stored { " in the storage box" } else { "" }));
        Ok(())
    }

    /// Writes another item in a slot; a worn item stays worn.
    fn become_item(&mut self, at: (bool, usize), new: &Wanted, keep_sort: bool) -> Result<()> {
        let index = self.at(at).index;
        let worn = !at.0 && self.used().get(&index) == Some(&true);
        let slot = self.at(at);
        let (old, next) = (known(slot.kind, slot.id), known(new.kind, new.id));
        if slot.kind != new.kind || old.stack != next.stack || worn && new.kind == ARMOR && old.icon != next.icon {
            bail!("{} cannot become {}.", old.name, next.name);
        }
        slot.id = new.id;
        slot.durability = if keep_sort { slot.durability.min(new.durability) } else { new.durability };
        if !keep_sort {
            slot.hits = 0;
            if slot.display >= 0 {
                slot.display = i64::from(new.sort) << 16 | (slot.display & 0xFFFF);
            }
        }
        // The worn and quick items are also named by their ID.
        for place in (0..100).filter(|_| !at.0) {
            if find_field(&self.fields, key(&format!("EQUIPMENT_SLOT{place:02}_INVENTORYID"))).is_some_and(|field| field.number() == index) {
                self.put(&format!("EQUIPMENT_SLOT{place:02}_EQUIPMENTID"), new.id.into());
            }
        }
        Ok(())
    }

    fn change_items(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        for (reference, quantity) in each(changes, "quantities") {
            let at = self.slot(reference)?;
            let slot = self.at(at);
            let found = known(slot.kind, slot.id);
            if !found.stack {
                bail!("{} has no quantity to change.", found.name);
            }
            slot.quantity = clamp(quantity, 1, QUANTITY_MAX, "Quantity")?.min(most(slot.kind, slot.id, at.0));
            done.push(format!("{} x{}", found.name, slot.quantity));
        }
        for (reference, level, path) in upgrades(changes) {
            let at = self.slot(reference)?;
            let slot = self.at(at);
            let found = known(slot.kind, slot.id);
            let Some((weapon, old_path, old_level)) = found.upgrade else { bail!("{} cannot be upgraded.", found.name) };
            let path = clamp_or(path, old_path.into(), 0, paths().len() as i64 - 1, "Path")? as u32;
            let level = if level.is_null() { old_level.min(weapon.highest(path).unwrap_or(0)).into() } else { level.clone() };
            let (id, sort) = weapon.variant(path, &level)?;
            let name = full_name(&known(WEAPON, id));
            self.become_item(at, &Wanted { kind: WEAPON, id, sort, durability: weapon.durability, stack: false, name: name.clone() }, true)?;
            done.push(name);
        }
        for (reference, item) in each(changes, "replace") {
            let at = self.slot(reference)?;
            let slot = self.at(at);
            let old = full_name(&known(slot.kind, slot.id));
            let new = wanted(item)?;
            self.become_item(at, &new, false)?;
            if new.kind == RING {
                self.remember_ring(new.id);
            }
            done.push(replaced(&old, &new.name));
        }
        for reference in list(changes, "repair") {
            let at = self.slot(&reference.string())?;
            let slot = self.at(at);
            let found = known(slot.kind, slot.id);
            slot.durability = found.durability.max(slot.durability);
            slot.hits = 0;
            done.push(format!("{} repaired", found.name));
        }
        for (reference, to_box) in moves(changes)? {
            let at = self.slot(reference)?;
            if at.0 == to_box {
                continue;
            }
            let slot = self.at(at).clone();
            let found = known(slot.kind, slot.id);
            if !at.0 && self.used().contains_key(&slot.index) {
                return worn(&found.name);
            }
            let target = if to_box { &self.stored } else { &self.bag };
            let held = target.iter().find(|held| found.stack && !held.gone && (held.kind, held.id) == (slot.kind, slot.id)).map_or(0, |held| held.quantity);
            let Some(part) = fitting(&found.name, slot.quantity, held, most(slot.kind, slot.id, to_box), done) else { continue };
            let left = self.at(at);
            left.quantity -= part;
            left.gone = part == slot.quantity;
            let sort = wanted_sort(&slot);
            let slot = Slot { quantity: part, display: if slot.display < 0 && !to_box { sort << 16 } else { slot.display }, ..slot };
            self.put_in(to_box, slot, found.stack)?;
            done.push(moved(&found.name, to_box, STORAGE));
        }
        for reference in list(changes, "remove") {
            let at = self.slot(&reference.string())?;
            let slot = self.at(at).clone();
            let found = known(slot.kind, slot.id);
            if !at.0 && self.used().contains_key(&slot.index) {
                return worn(&found.name);
            }
            self.at(at).gone = true;
            done.push(format!("{} removed", full_name(&found)));
        }
        for item in list(changes, "add") {
            self.add(item, done)?;
        }
        self.write_items()
    }

    /// Writes the two lists again in the records of the save.
    fn write_items(&mut self) -> Result<()> {
        self.bag.retain(|slot| !slot.gone);
        self.stored.retain(|slot| !slot.gone);
        self.bag.sort_by_key(|slot| slot.index);
        let bag: Vec<Field> = self.bag.iter().enumerate().flat_map(|(index, slot)| {
            let values = [slot.index, i64::from(slot.kind), i64::from(slot.id), slot.quantity, slot.variation, slot.display, slot.durability, slot.hits];
            BAG_PARTS.iter().zip(values).map(move |((name, kind), value)| Field::new(&format!("EQUIPMENT_INVENTORY{index:02}_{name}"), *kind, value))
        }).collect();
        let stored: Vec<Field> = self.stored.iter().enumerate().flat_map(|(index, slot)| {
            let values = [i64::from(slot.kind | slot.id), slot.display, slot.quantity & 0xFF, slot.quantity >> 8, slot.durability, slot.hits];
            BOX_PARTS.iter().zip(values).map(move |((name, kind), value)| Field::new(&format!("EQUIPMENT_STORAGEBOX{index:02}_{name}"), *kind, value))
        }).collect();
        for (keys, new, count, slots, after) in [(bag_keys(), bag, "EQUIPMENT_INVENTORY_COUNT", self.bag.len(), true), (box_keys(), stored, "EQUIPMENT_STORAGEBOX_COUNT", self.stored.len(), false)] {
            let first = self.fields.iter().position(|field| keys.contains_key(&field.key));
            self.fields.retain(|field| !keys.contains_key(&field.key));
            // An empty list goes next to its count: after it for the inventory, before it for the box.
            let count_key = key(count);
            let counted = self.fields.iter().position(|field| field.key == count_key || matches!(&field.data, Data::List(inner) if find_field(inner, count_key).is_some()));
            let Some(at) = first.or(counted.map(|at| at + usize::from(after))) else { return unknown() };
            self.fields.splice(at..at, new);
            self.put(count, slots as i64);
        }
        Ok(())
    }

    fn learn(&mut self, spell: u32, on: bool) -> Result<()> {
        let name = magic(spell);
        if let Some(field) = find_field_mut(&mut self.fields, key(&name)) {
            let state = field.number();
            field.put(if on { state | LEARNED | 1 } else { state & !LEARNED });
            return Ok(());
        }
        if on {
            // The spells are in the order of their numbers, before the selected one.
            let later: Vec<u32> = ["spells", "miracles"].iter().flat_map(|name| crate::js::list(&tables().world[name])).map(|row| number(row, 0)).filter(|id| *id > spell).map(|id| key(&magic(id))).collect();
            let at = self.fields.iter().position(|field| later.contains(&field.key) || field.key == SPELL_SELECTED);
            let Some(at) = at else { return unknown() };
            self.fields.insert(at, Field::new(&name, INT, LEARNED | 1));
        }
        Ok(())
    }

    fn change_world(&mut self, panels: &Value, done: &mut Vec<String>) -> Result<()> {
        let world = &tables().world;
        let row = |list: &str, wanted: &str| -> Result<&'static Value> {
            let found = crate::js::list(&world[list]).iter().find(|row| row[0].string() == wanted);
            found.ok_or_else(|| Error::new(format!("Unknown entry {wanted}.")))
        };
        for (name, value) in each(panels, "tendency") {
            let label = if name == "PLAYER" { "Character" } else { row("worlds", &name.replace("WORLD0", ""))?[1].text() };
            let value = clamp(value, -TENDENCY_MOST, TENDENCY_MOST, label)?;
            self.put(&format!("TENDENCY_{name}_BLACKWHITE"), value);
            if name != "PLAYER" {
                self.put(&format!("TENDENCY_{name}_LEFTRIGHT"), value);
            }
            done.push(format!("{label}: tendency {value}"));
        }
        for list in ["spells", "miracles"] {
            for (spell, value) in each(panels, list) {
                let row = row(list, spell)?;
                self.learn(number(row, 0), on(value))?;
                done.push(format!("{} {}", row[1].text(), if on(value) { "learned" } else { "forgotten" }));
            }
        }
        for (boss, value) in each(panels, "bosses") {
            let row = row("bosses", boss)?;
            let (flag, map, soul) = (number(row, 0) as usize, number(row, 3) as usize, number(row, 4) as usize);
            self.set_flag(FLAGS, flag, on(value));
            if on(value) && !self.flag(soul) {
                for item in crate::js::list(&row[7]) {
                    let (ring, id) = (item[0] == "Ring", number(item, 1));
                    let known = &tables().others[&(if ring { RING } else { GOOD }, id)];
                    self.add(&json!({ "id": id, "category": known.category }), done)?;
                }
                self.write_items()?;
            } else if !on(value) {
                let numbers = |value: &Value| crate::js::list(value).iter().map(|flag| flag.as_u64().unwrap_or(0) as usize).collect::<Vec<_>>();
                numbers(&row[5]).into_iter().for_each(|flag| self.set_flag(FLAGS, flag, false));
                numbers(&row[6]).into_iter().for_each(|flag| self.set_map_flag(map, flag, false));
            }
            self.set_flag(FLAGS, soul, on(value));
            done.push(format!("{}: {}", row[1].text(), if on(value) { "defeated" } else { "alive" }));
        }
        for (person, value) in each(panels, "people") {
            let row = row("npcs", person)?;
            let states: Vec<usize> = crate::js::list(&row[3]).iter().map(|state| number(state, 0) as usize).collect();
            let chosen = clamp(value, 0, states.len() as i64 - 1, row[1].text())? as usize;
            let before = states.iter().copied().find(|flag| self.flag(*flag));
            for flag in &states {
                self.set_flag(FLAGS, flag + PREVIOUS, false);
                self.set_flag(FLAGS, *flag, *flag == states[chosen]);
            }
            if let Some(before) = before.filter(|before| *before != states[chosen]) {
                self.set_flag(FLAGS, before + PREVIOUS, true);
            }
            done.push(format!("{}: {}", row[1].text(), row[3][chosen][1].text()));
        }
        let mut taken = [0, 0];
        for (pickup, value) in each(panels, "pickups") {
            let place = pickup.split_once(':').and_then(|(map, flag)| Some((map.parse::<usize>().ok()?, flag.parse::<usize>().ok()?)));
            let Some((map, flag)) = place.filter(|(map, _)| (1..=8).contains(map)) else { bail!("Unknown entry {pickup}.") };
            self.set_map_flag(map, flag, on(value));
            taken[usize::from(on(value))] += 1;
        }
        for (count, words) in taken.iter().zip(["back on the maps", "marked as picked up"]).filter(|(count, _)| **count > 0) {
            done.push(format!("{count} item{} {words}", if *count > 1 { "s" } else { "" }));
        }
        Ok(())
    }
}

fn wanted_sort(slot: &Slot) -> i64 {
    match known(slot.kind, slot.id).upgrade {
        Some((weapon, path, level)) => weapon.variant(path, &level.into()).map_or(0, |(_, sort)| sort.into()),
        None => tables().others.get(&(slot.kind, slot.id)).map_or(0, |item| item.sort.into()),
    }
}

fn magic(spell: u32) -> String {
    format!("MAGIC_STATE{spell:08}")
}

pub fn inspect(path: &Path) -> Result {
    Ok(json!({ "editor": "demons-souls", "characters": [Save::read(path)?.show()] }))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let mut save = Save::read(path)?;
    let mut done = Vec::new();
    save.change_fields(changes, &mut done)?;
    if touches(changes, &ITEM_CHANGES) {
        save.change_items(changes, &mut done)?;
    }
    save.change_world(changes.key("panels"), &mut done)?;
    let data = save.file();
    Save::parse(save.path.clone(), &data)?; // the edited save must still read
    write(&save.path, &data)?;
    Ok(json!({ "written": [files::name_of(&save.path)], "changes": done }))
}

pub fn catalog() -> Value {
    let tables = tables();
    let mut out = Map::new();
    let mut weapons: Vec<(&u32, &Weapon)> = tables.weapons.iter().collect();
    weapons.sort_by_key(|(id, _)| **id);
    for group in WEAPON_GROUPS {
        out.insert(group.into(), weapons.iter().filter(|(_, weapon)| weapon.category == group).map(|(id, weapon)| {
            let choices: Vec<u32> = (0..paths().len() as u32).filter(|path| weapon.highest(*path).is_some()).collect();
            crate::js::merge(&offer(**id, &weapon.name, weapon.highest(0).unwrap_or(0), choices.len() > 1), json!({ "icon": weapon.icon, "infusions": choices }))
        }).collect());
    }
    let mut others: Vec<(&(u32, u32), &Known)> = tables.others.iter().collect();
    others.sort_by_key(|((_, id), _)| *id);
    for category in [AMMO, "Armor", "Rings"].into_iter().chain(GOODS.map(|goods| goods.0)) {
        out.insert(category.into(), others.iter().filter(|(_, item)| item.category == category).map(|((_, id), item)| {
            crate::js::merge(&offer(*id, &item.name, 0, false), json!({ "icon": item.icon }))
        }).collect());
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stack_stops_at_the_limit_of_the_game() {
        // Crescent Moon Grass, Full Moon Grass, Dark Moon Grass, Throwing Knife, a key, an arrow.
        for (kind, id, limit) in [(GOOD, 1000, 50), (GOOD, 1003, 25), (GOOD, 1009, 10), (GOOD, 1011, 99), (GOOD, 9, 1), (WEAPON, 160_000, 999)] {
            assert_eq!(most(kind, id, false), limit, "{id}");
            assert_eq!(most(kind, id, true), BOX_MOST);
        }
    }
}
