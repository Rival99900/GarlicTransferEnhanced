//! Dark Souls: Remastered (PS4 save, also played on PS5).
//!
//! Character offsets from alfizari's Dark Souls Remastered Save Editor
//! (https://github.com/alfizari/Dark-Souls-Remastered-Save-Editor, Apache-2.0),
//! rewritten. Item lists, upgrades and infusions from DSR-Gadget
//! (https://github.com/JKAnderson/DSR-Gadget, GPL-3.0).
//!
//! Changes from the first editor, as the Apache License asks: everything is
//! found from the marker after the attributes instead of a fixed PS4 header of
//! 0x14 bytes (some saves have 0x10: "Nothing shows up"), and the item list is
//! read from its real start to its real end: 2048 slots of 28 bytes, 64 for the
//! key items, then the others; an empty slot can sit between two items. The
//! game keeps the number of items before it and the last slot used after it.
//!
//! The bottomless box is a second list of 2048 slots, 32 bytes each (its format
//! was described by MarkH221's DSSE-Web, https://github.com/MarkH221/DSSE-Web).
//! The worn items are named by their slot, and once more by their ID.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

const MARKER: [u8; 21] = [0, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255];
// Before the marker.
const NAMES: [usize; 2] = [0x10F, 139];
const SOULS: usize = 291;
const HP: usize = 419; // current, maximum, base
const STAMINA: usize = 391; // current, maximum, base
const LEVEL: usize = 295;
const HUMANITY: usize = 307;
const STATS: [(&str, usize); 8] = [("Vitality", 375), ("Attunement", 367), ("Endurance", 359), ("Strength", 351), ("Dexterity", 343),
    ("Resistance", 303), ("Intelligence", 335), ("Faith", 327)];
const LEVEL_BASE: i64 = 81; // level = sum of the eight attributes - 81 (a Knight: 86 - 81 = 5)
// After the marker.
const NG: usize = 0x1E3A7;
const ITEM_COUNT: usize = 0x14D; // items, key items, number of slots, then the list
const LIST: usize = 0x159;
const SLOTS: usize = 2048;
const KEY_SLOTS: usize = 64;
const SLOT: usize = 28;
const EMPTY: u32 = u32::MAX;
const BOX_LIST: usize = 0xE28D; // then the last slot used
const BOX_SLOT: usize = 32;
const BOX_EMPTY: [u32; 8] = [EMPTY, EMPTY, 0, EMPTY, 0, 0, 0, 0];
const BOX_MOST: i64 = 99; // of the same good
const STORAGE: &str = "Bottomless Box";
/// Slots of the worn items and quick items, then their IDs.
const WORN: usize = 0x91;
const WORN_IDS: usize = 0xFD;
const WORN_COUNT: usize = 20;
const GROUPS: [&[&str]; 4] = [&["Weapons", "Shields"], &["Armor"], &["Rings"], &["Consumables", "Spells", "Upgrade materials", "Key items"]];
const WEAPON: u32 = 0;
const ARMOR: u32 = 0x1000_0000;
const RING: u32 = 0x2000_0000;
const GOOD: u32 = 0x4000_0000;
const KINDS: [(&str, u32); 8] = [("Weapons", WEAPON), ("Shields", WEAPON), ("Armor", ARMOR), ("Rings", RING), ("Consumables", GOOD),
    ("Spells", GOOD), ("Upgrade materials", GOOD), ("Key items", GOOD)];

// DSR-Gadget: what an item can become.
const UNIQUE: u32 = 1;
const ARMOR_10: u32 = 2;
const INFUSABLE: u32 = 3;
const RESTRICTED: u32 = 4;
const PYRO: u32 = 5;
const PYRO_ASCENDED: u32 = 6;
const INFUSIONS: [&str; 10] = ["Normal", "Crystal", "Lightning", "Raw", "Magic", "Enchanted", "Divine", "Occult", "Fire", "Chaos"];
const INFUSION_LEVELS: [u32; 10] = [15, 5, 5, 5, 10, 5, 10, 5, 10, 5];
const NOT_FOR_RESTRICTED: [u32; 4] = [3, 5, 7, 9]; // shields and crossbows

// Fast travel: the Lordvessel, then the known bonfires.
const WARP: usize = 0x1F015;
const WARP_ALL: [(usize, u8); 3] = [(0x1EFD2, 0xF0), (0x1EFD3, 0xFF), (0x1EFD4, 0xFF)];

struct Known { name: String, category: &'static str, upgrade: u32 }

impl Known {
    fn infusable(&self) -> bool {
        matches!(self.upgrade, INFUSABLE | RESTRICTED)
    }

    fn pyro(&self) -> bool {
        matches!(self.upgrade, PYRO | PYRO_ASCENDED)
    }
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(include_str!("../../data/save-editors/dark-souls-1/items.json")))
}

fn kind_of(category: &str) -> Option<(&'static str, u32)> {
    KINDS.into_iter().find(|kind| kind.0 == category)
}

fn items() -> &'static HashMap<(u32, u32), Known> {
    static ITEMS: OnceLock<HashMap<(u32, u32), Known>> = OnceLock::new();
    ITEMS.get_or_init(|| {
        let mut items = HashMap::new();
        for row in crate::js::list(&table().0["Names only"]) {
            let (category, kind) = kind_of(row[0].text()).unwrap();
            items.insert((kind, number(row, 1)), Known { name: row[2].string(), category, upgrade: 0 });
        }
        for (category, kind) in KINDS {
            for row in crate::js::list(&table().0[category]) {
                items.insert((kind, number(row, 0)), Known { name: row[1].string(), category, upgrade: number(row, 2) });
            }
        }
        items
    })
}

fn highest(upgrade: u32, infusion: u32) -> u32 {
    match upgrade {
        UNIQUE | PYRO_ASCENDED => 5,
        ARMOR_10 => 10,
        INFUSABLE | RESTRICTED => INFUSION_LEVELS.get(infusion as usize).copied().unwrap_or(0),
        PYRO => 15,
        _ => 0,
    }
}

/// (base ID, level, infusion) of a weapon or armor ID: 201305 is 201000 (Longsword), Raw, +5.
fn split(kind: u32, id: u32) -> (u32, u32, u32) {
    let base = id - id % 1000;
    let rest = id - base;
    match items().get(&(kind, base)) {
        Some(known) if (kind == WEAPON || kind == ARMOR) && !items().contains_key(&(kind, id)) => {
            if known.pyro() { (base, rest / 100, 0) } else { (base, rest % 100, rest / 100) }
        }
        _ => (id, 0, 0),
    }
}

fn join(kind: u32, base: u32, level: &Value, infusion: &Value) -> Result<u32> {
    let known = &items()[&(kind, base)];
    let infusion = clamp_or(infusion, 0, 0, INFUSIONS.len() as i64 - 1, "Infusion")? as u32;
    if infusion > 0 && !known.infusable() {
        bail!("{} cannot be infused.", known.name);
    }
    if known.upgrade == RESTRICTED && NOT_FOR_RESTRICTED.contains(&infusion) {
        bail!("{} cannot get the {} infusion.", known.name, INFUSIONS[infusion as usize]);
    }
    let level = clamp_or(level, 0, 0, highest(known.upgrade, infusion).into(), &format!("Upgrade of {}", known.name))? as u32;
    Ok(if known.pyro() { base + level * 100 } else { base + infusion * 100 + level })
}

/// An item of the inventory or of the box.
struct Place { at: usize, stored: bool, kind: u32, id: u32, base: u32, level: u32, infusion: u32, name: String, category: &'static str }

/// The bytes of a character, read from its marker.
struct Character { data: Vec<u8>, marker: usize }

impl Character {
    fn new(data: Vec<u8>) -> Result<Self> {
        let marker = find(&data, &MARKER, 0).filter(|at| *at >= 0x200).ok_or_else(|| Error::new("Not a Dark Souls: Remastered character."))?;
        Ok(Self { data, marker })
    }

    fn before(&self, distance: usize) -> Result<u32> {
        self.data.u32(self.marker - distance)
    }

    fn put_before(&mut self, distance: usize, value: i64) -> Result<()> {
        self.data.put32(self.marker - distance, value)
    }

    fn list(&self) -> usize {
        self.marker + LIST
    }

    fn slots(&self, slots: std::ops::Range<usize>) -> impl Iterator<Item = (usize, usize)> {
        let start = self.list();
        slots.map(move |index| (index, start + index * SLOT))
    }

    fn empty(&self, at: usize) -> bool {
        self.data.u32(at).unwrap_or(EMPTY) == EMPTY || self.data.u32(at + 4).unwrap_or(EMPTY) == EMPTY
    }

    fn check_list(&self) -> Result<()> {
        if self.data.u32(self.list() - 4)? as usize != SLOTS || self.list() + SLOTS * SLOT > self.data.len() {
            bail!("The inventory of this character was not found.");
        }
        Ok(())
    }

    /// The slots of the bottomless box, when it looks like one.
    fn stored(&self) -> Option<Vec<usize>> {
        let start = self.marker + BOX_LIST;
        let slots: Vec<usize> = (0..SLOTS).map(|index| start + index * BOX_SLOT).collect();
        let valid = |at: &usize| {
            let slot: Option<Vec<u32>> = (0..8).map(|part| self.data.u32(at + part * 4).ok()).collect();
            slot.is_some_and(|slot| slot == BOX_EMPTY || [WEAPON, ARMOR, RING, GOOD].contains(&(slot[0] & 0xF000_0000)) && slot[5..] == [0, 0, 0])
        };
        slots.iter().all(valid).then_some(slots)
    }

    /// Where a slot is named among the worn items.
    fn worn(&self, at: usize) -> Vec<usize> {
        let index = (at - self.list()) / SLOT;
        (0..WORN_COUNT).filter(|place| self.data.u32(self.marker + WORN + place * 4).is_ok_and(|worn| worn as usize == index)).collect()
    }

    fn shown(&self, reference: String, kind: u32, id: u32, quantity: u32) -> Option<Value> {
        let (base, level, infusion) = split(kind, id);
        if base == 900_000 {
            return None; // "Fists": an empty hand, not an item
        }
        let known = items().get(&(kind, base));
        let goods = kind == GOOD;
        let mut item = json!({ "ref": reference, "id": id, "category": known.map_or("Other", |known| known.category),
            "name": known.map_or_else(|| format!("Unknown item {id}"), |known| known.name.clone()), "quantity": if goods { quantity } else { 1 },
            "max": if goods { QUANTITY_MAX } else { 1 }, "editable": goods, "removable": true, "movable": true, "replaceable": known.is_some(), "place": BAG });
        if known.is_some_and(|known| kept(&known.name)) {
            item["movable"] = false.into();
            item["replaceable"] = false.into();
        }
        if let Some(known) = known {
            let highest = highest(known.upgrade, infusion);
            if highest > 0 {
                item["level"] = level.into();
                item["levelMax"] = highest.into();
            }
            if known.infusable() {
                item["infusion"] = infusion.into();
                if known.upgrade == RESTRICTED {
                    item["infusions"] = (0..INFUSIONS.len() as u32).filter(|infusion| !NOT_FOR_RESTRICTED.contains(infusion)).collect::<Vec<_>>().into();
                }
            }
        }
        Some(item)
    }

    fn inventory(&self) -> Result<Vec<Value>> {
        self.check_list()?;
        let mut inventory = Vec::new();
        for (index, at) in self.slots(0..SLOTS).filter(|(_, at)| !self.empty(*at)) {
            let (kind, id, quantity) = (self.data.u32(at)? & 0xF000_0000, self.data.u32(at + 4)?, self.data.u32(at + 8)?);
            let Some(mut item) = self.shown(at.to_string(), kind, id, quantity) else { continue };
            if let Some(place) = self.worn(at).first() {
                item["worn"] = true.into();
                item["note"] = if kind == GOOD && *place > 13 { "Quick item" } else { "Worn" }.into();
                item["removable"] = false.into();
                item["movable"] = false.into();
            } else if index < KEY_SLOTS {
                item["movable"] = false.into();
            }
            inventory.push(item);
        }
        for (index, at) in self.stored().into_iter().flatten().enumerate() {
            let whole = self.data.u32(at)?;
            if whole == EMPTY {
                continue;
            }
            if let Some(mut item) = self.shown(format!("box:{index}"), whole & 0xF000_0000, whole & 0x0FFF_FFFF, self.data.u32(at + 8)? & 0xFFFF) {
                item["place"] = BOX.into();
                item["where"] = STORAGE.into();
                item["max"] = if item["editable"] == true { BOX_MOST } else { 1 }.into();
                inventory.push(item);
            }
        }
        Ok(inventory)
    }

    fn show(&self, file: &str) -> Result<Option<Value>> {
        let name = name_at(&self.data, self.marker - NAMES[0])?;
        if name.is_empty() {
            return Ok(None);
        }
        let mut fields = vec![field("Name", name.clone(), "Character", 1, 13)];
        let mut warnings = Vec::new();
        let mut above = false;
        for (key, at) in STATS {
            let value = self.before(at)?;
            above |= value > 99;
            fields.push(field(key, value, "Attributes", 1, 99));
        }
        fields.extend([
            level(self.before(LEVEL)?, 713, LEVEL_BASE),
            field("Humanity", self.before(HUMANITY)?, "Character", 0, MOST),
            field("Souls", self.before(SOULS)?, "Character", 0, 999_999_999),
            noted(field("HP", self.before(HP - 4)?, "Character", 1, 999_999_999), &format!("Maximum HP. {COMPUTED}")),
            noted(field("Stamina", self.before(STAMINA - 4)?, "Character", 1, 999_999_999), &format!("Maximum stamina. {COMPUTED}")),
            labeled(field("NG+", self.data.byte(self.marker + NG)?, "Character", 0, 7), "New Game+"),
        ]);
        let inventory = self.inventory().unwrap_or_else(|error| {
            warnings.push(error.message);
            Vec::new()
        });
        if above {
            warnings.push("Some attributes are above 99: the game does not accept them. Set them between 1 and 99.".into());
        }
        let everywhere = WARP_ALL.iter().map(|(at, value)| Ok(self.data.byte(self.marker + at)? == *value)).collect::<Result<Vec<_>>>()?;
        let world = panel("world", "Fast travel", vec![
            toggle("warp", "Warp between bonfires (Lordvessel)", self.data.byte(self.marker + WARP)? != 0),
            toggle("warpAll", "Every warp destination", everywhere.iter().all(|on| *on)),
        ], "");
        let mut places = vec![place(BAG, "Inventory", SLOTS - KEY_SLOTS)];
        if self.stored().is_some() {
            places.push(place(BOX, STORAGE, SLOTS));
        }
        Ok(Some(json!({ "id": file, "file": file, "name": name, "fields": fields, "inventory": inventory, "warnings": warnings, "places": places, "groups": GROUPS,
            "canAdd": KINDS.map(|kind| kind.0), "infusions": INFUSIONS, "infusionLevels": INFUSION_LEVELS,
            "separateCopies": ["Weapons", "Shields", "Armor", "Rings", "Spells"], "panels": [world] })))
    }

    fn used(&self) -> Vec<usize> {
        self.slots(0..SLOTS).filter(|(_, at)| !self.empty(*at)).map(|(index, _)| index).collect()
    }

    /// The number of items (all, then key items) and the last slot used, as
    /// the game keeps them: moved by what changed, never counted again.
    fn count(&mut self, before: &[usize]) -> Result<()> {
        let used = self.used();
        let keys = |used: &[usize]| used.iter().filter(|index| **index < KEY_SLOTS).count() as i64;
        for (offset, change) in [(ITEM_COUNT, used.len() as i64 - before.len() as i64), (ITEM_COUNT + 4, keys(&used) - keys(before))] {
            let at = self.marker + offset;
            let count = i64::from(self.data.u32(at)?) + change;
            self.data.put32(at, count.max(0))?;
        }
        let last = self.list() + SLOTS * SLOT;
        let highest = i64::from(self.data.u32(last)?).max(used.last().map_or(0, |index| *index as i64));
        self.data.put32(last, highest)
    }

    /// (kind, ID, name, category) of an item chosen in the catalog.
    fn wanted(item: &Value) -> Result<(u32, u32, &'static str, &'static str)> {
        let base = id(item.key("id"))?;
        let found = kind_of(item.key("category").text()).and_then(|(_, kind)| Some((kind, items().get(&(kind, base))?)));
        let Some((kind, known)) = found else { bail!("Unknown item {base}.") };
        let gear = kind == WEAPON || kind == ARMOR;
        Ok((kind, if gear { join(kind, base, item.key("level"), item.key("infusion"))? } else { base }, &known.name, known.category))
    }

    /// Same durability as another copy, or a value every weapon and armor accepts.
    fn durability(&self, kind: u32, id: u32) -> Result<u32> {
        if kind != WEAPON && kind != ARMOR {
            return Ok(0);
        }
        for (_, at) in self.slots(0..SLOTS).filter(|(_, at)| !self.empty(*at)) {
            if self.data.u32(at)? == kind && self.data.u32(at + 4)? / 1000 == id / 1000 {
                return self.data.u32(at + 20);
            }
        }
        Ok(100)
    }

    /// Puts an item in the inventory or in the box; returns the quantity of its stack.
    fn put(&mut self, to_box: bool, (kind, id): (u32, u32), quantity: i64, stack: bool, state: (u32, u32), keys: bool) -> Result<i64> {
        if to_box {
            let slots = self.stored().ok_or_else(|| Error::new("The Bottomless Box of this character was not found."))?;
            if let Some(at) = slots.iter().find(|at| stack && self.data.u32(**at).is_ok_and(|held| held == kind | id)) {
                let held = i64::from(self.data.u32(at + 8)? & 0xFFFF);
                let quantity = held.max((held + quantity).min(BOX_MOST));
                self.data.put32(at + 8, quantity | 0x1_0000)?;
                return Ok(quantity);
            }
            let (index, at) = slots.iter().copied().enumerate().find(|(_, at)| self.data.u32(*at).is_ok_and(|held| held == EMPTY)).ok_or_else(|| Error::new("The Bottomless Box is full."))?;
            let (quantity, sort) = (quantity.min(BOX_MOST), u32::from(u16::from_le_bytes(random())) << 12 | index as u32);
            self.data.put_all(at, &[kind | id, sort, quantity as u32 | 0x1_0000, state.0, state.1, 0, 0, 0])?;
            let last = slots[0] + SLOTS * BOX_SLOT;
            let highest = self.data.u32(last)?.max(index as u32);
            self.data.put32(last, highest.into())?;
            return Ok(quantity);
        }
        if stack {
            for (_, at) in self.slots(0..SLOTS).filter(|(_, at)| !self.empty(*at)).collect::<Vec<_>>() {
                if self.data.u32(at)? & 0xF000_0000 == kind && self.data.u32(at + 4)? == id {
                    let quantity = more(self.data.u32(at + 8)?.into(), quantity);
                    self.data.put32(at + 8, quantity)?;
                    return Ok(quantity);
                }
            }
        }
        let places = if keys { 0..KEY_SLOTS } else { KEY_SLOTS..SLOTS };
        let (index, at) = self.slots(places).find(|(_, at)| self.empty(*at)).ok_or_else(|| Error::new("The inventory is full."))?;
        let sort = u32::from(u16::from_le_bytes(random())) << 12 | index as u32;
        self.data.put_all(at, &[kind, id, quantity as u32, sort, 1, state.0, state.1])?;
        Ok(quantity)
    }

    fn held_in_box(&self, whole: u32) -> Result<i64> {
        let slot = self.stored().into_iter().flatten().find(|at| self.data.u32(*at).is_ok_and(|held| held == whole));
        slot.map_or(Ok(0), |at| self.data.u32(at + 8).map(|quantity| i64::from(quantity & 0xFFFF)))
    }

    fn clear(&mut self, place: &Place) -> Result<()> {
        if place.stored {
            return self.data.put_all(place.at, &BOX_EMPTY);
        }
        let index = (place.at - self.list()) / SLOT;
        self.data.put_all(place.at, &[EMPTY, EMPTY, 0, index as u32, 0, EMPTY, 0])
    }

    fn add(&mut self, item: &Value, done: &mut Vec<String>) -> Result<()> {
        let (kind, id, name, category) = Self::wanted(item)?;
        let (goods, to_box) = (kind == GOOD, item.key("to").text() == BOX);
        let mut quantity = if goods { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")? } else { 1 };
        let copies = clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let (stack, durability) = (goods && !(category == "Spells" && copies > 1), self.durability(kind, id)?);
        for _ in 0..if stack { 1 } else { copies } {
            quantity = self.put(to_box, (kind, id), quantity, stack, (durability, 0), category == "Key items")?;
        }
        done.push(format!("{}{}", added(name, goods.then_some(quantity), copies), if to_box { " in the Bottomless Box" } else { "" }));
        Ok(())
    }

    fn item(&self, reference: &str) -> Result<Place> {
        let (stored, at) = match reference.strip_prefix("box:") {
            Some(index) => (true, index.parse::<usize>().ok().and_then(|index| self.stored()?.get(index).copied()).filter(|at| self.data.u32(*at).is_ok_and(|held| held != EMPTY))),
            None => (false, reference.parse().ok().filter(|at| slot_in(*at, self.list(), self.list() + SLOTS * SLOT, SLOT) && !self.empty(*at))),
        };
        let Some(at) = at else { return gone() };
        let (whole, id) = (self.data.u32(at)?, self.data.u32(at + 4)?);
        let (kind, id) = (whole & 0xF000_0000, if stored { whole & 0x0FFF_FFFF } else { id });
        let (base, level, infusion) = split(kind, id);
        let known = items().get(&(kind, base));
        Ok(Place { at, stored, kind, id, base, level, infusion, name: known.map_or_else(|| format!("Item {base}"), |known| known.name.clone()), category: known.map_or("Other", |known| known.category) })
    }

    /// Writes another ID in a slot, and among the worn items.
    fn set_id(&mut self, place: &Place, kind: u32, id: u32) -> Result<()> {
        if place.stored {
            return self.data.put32(place.at, (kind | id).into());
        }
        self.data.put_all(place.at, &[kind, id])?;
        for worn in self.worn(place.at) {
            self.data.put32(self.marker + WORN_IDS + worn * 4, id.into())?;
        }
        Ok(())
    }

    fn change_items(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        let before = self.used();
        for (reference, quantity) in each(changes, "quantities") {
            let place = self.item(reference)?;
            if place.kind != GOOD {
                bail!("Only the quantity of goods can be changed.");
            }
            let mut quantity = clamp(quantity, 1, QUANTITY_MAX, "Quantity")?;
            if place.stored {
                quantity = quantity.min(BOX_MOST);
            }
            self.data.put32(place.at + 8, if place.stored { quantity | 0x1_0000 } else { quantity })?;
            done.push(format!("{} x{quantity}", place.name));
        }
        for (reference, new_level, new_infusion) in upgrades(changes) {
            let place = self.item(reference)?;
            let Some(known) = items().get(&(place.kind, place.base)) else { bail!("{} cannot be upgraded.", place.name) };
            let infusion = clamp_or(new_infusion, place.infusion.into(), 0, INFUSIONS.len() as i64 - 1, "Infusion")? as u32;
            let level = if new_level.is_null() { place.level.min(highest(known.upgrade, infusion)).into() } else { new_level.clone() };
            let id = join(place.kind, place.base, &level, &infusion.into())?;
            self.set_id(&place, place.kind, id)?;
            done.push(upgraded(&place.name, clamp(&level, 0, 99, "Upgrade")? as u32, if infusion > 0 { INFUSIONS[infusion as usize] } else { "" }));
        }
        for (reference, item) in each(changes, "replace") {
            let place = self.item(reference)?;
            let (kind, id, name, category) = Self::wanted(item)?;
            check_group(&GROUPS, (&place.name, place.category), (name, category))?;
            // Head, body, hands and legs: 1000 apart.
            if kind == ARMOR && !place.stored && !self.worn(place.at).is_empty() && place.id / 1000 % 10 != id / 1000 % 10 {
                bail!("{} cannot become {name}.", place.name);
            }
            let durability = self.durability(kind, id)?;
            self.set_id(&place, kind, id)?;
            self.data.put_all(place.at + if place.stored { 12 } else { 20 }, &[durability, 0])?;
            done.push(replaced(&place.name, name));
        }
        for (reference, to_box) in moves(changes)? {
            let place = self.item(reference)?;
            if place.stored == to_box {
                continue;
            }
            if to_box && kept(&place.name) {
                bail!("{} stays with the character: the game never stores it.", place.name);
            }
            if !place.stored && !self.worn(place.at).is_empty() {
                return worn(&place.name);
            }
            let quantity = i64::from(self.data.u32(place.at + 8)?) & if place.stored { 0xFFFF } else { 0xFFFF_FFFF };
            let state = if place.stored { 12 } else { 20 };
            let state = (self.data.u32(place.at + state)?, self.data.u32(place.at + state + 4)?);
            let stack = place.kind == GOOD && place.category != "Spells";
            let held = if to_box && stack { self.held_in_box(place.kind | place.id)? } else { 0 };
            let Some(part) = fitting(&place.name, quantity, held, if to_box && stack { BOX_MOST } else { i64::MAX }, done) else { continue };
            if part < quantity { self.data.put32(place.at + 8, quantity - part)? } else { self.clear(&place)? }
            self.put(to_box, (place.kind, place.id), part, stack, state, place.category == "Key items")?;
            done.push(moved(&place.name, to_box, STORAGE));
        }
        for reference in list(changes, "remove") {
            let place = self.item(&reference.string())?;
            if !place.stored && !self.worn(place.at).is_empty() {
                return worn(&place.name);
            }
            self.clear(&place)?;
            done.push(format!("{} removed", place.name));
        }
        for item in list(changes, "add") {
            self.add(item, done)?;
        }
        self.count(&before)
    }

    fn change_fields(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        let mut stats = STATS.iter().map(|(_, at)| self.before(*at).map(i64::from)).collect::<Result<Vec<_>>>()?;
        let mut changed = stats.iter().any(|value| *value > 99);
        for (key, value) in each(changes, "fields") {
            if let Some(index) = STATS.iter().position(|stat| stat.0 == key) {
                stats[index] = clamp(value, 1, 99, key)?;
                changed = true;
                done.push(format!("{key} = {}", stats[index]));
                continue;
            }
            match key {
                "Name" => {
                    let (name, bytes) = new_name(value, 13, 26)?;
                    for distance in NAMES {
                        self.data.set(self.marker - distance, &bytes)?;
                    }
                    done.push(format!("Name = {name}"));
                }
                "Souls" | "Humanity" => {
                    let (at, highest) = if key == "Souls" { (SOULS, 999_999_999) } else { (HUMANITY, MOST) };
                    let number = clamp(value, 0, highest, key)?;
                    self.put_before(at, number)?;
                    done.push(format!("{key} = {number}"));
                }
                "HP" | "Stamina" => {
                    let number = clamp(value, 1, 999_999_999, key)?;
                    self.data.put_all(self.marker - if key == "HP" { HP } else { STAMINA }, &[number as u32; 3])?;
                    done.push(format!("{key} = {number}"));
                }
                "NG+" => {
                    let number = clamp(value, 0, 7, "New Game+")?;
                    self.data.set(self.marker + NG, &[number as u8])?;
                    done.push(format!("New Game+ = {number}"));
                }
                _ => {}
            }
        }
        if changed {
            for (value, (_, at)) in stats.iter_mut().zip(STATS) {
                *value = (*value).clamp(1, 99);
                self.put_before(at, *value)?;
            }
            let level = (stats.iter().sum::<i64>() - LEVEL_BASE).max(1);
            self.put_before(LEVEL, level)?;
            done.push(format!("Level = {level}"));
        }
        Ok(())
    }

    fn change_world(&mut self, world: &Value, done: &mut Vec<String>) -> Result<()> {
        if let Some(all) = world.get("warpAll").map(on) {
            for (at, value) in WARP_ALL {
                self.data.set(self.marker + at, &[if all { value } else { 0 }])?;
            }
            done.push(format!("Every warp destination: {}", yes(all)));
        }
        if world.get("warp").is_some() || on(world.key("warpAll")) {
            let warp = world.get("warp").is_none_or(on);
            self.data.set(self.marker + WARP, &[if warp { 0x22 } else { 0 }])?;
            done.push(format!("Warp between bonfires: {}", yes(warp)));
        }
        Ok(())
    }
}

pub fn inspect(path: &Path) -> Result {
    let mut characters = Vec::new();
    for file in userdata_files(path)? {
        let data = files::read(&file)?;
        if let Ok(Some(character)) = Character::new(data).and_then(|character| character.show(&files::name_of(&file))) {
            characters.push(character);
        }
    }
    if characters.is_empty() {
        bail!("No Dark Souls: Remastered character found: choose the decrypted save folder (userdata files).");
    }
    Ok(json!({ "editor": "dark-souls-1", "characters": characters }))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(userdata_files(path)?, changes)?;
    let original = files::read(&file)?;
    let mut character = Character::new(original.clone())?;
    let mut done = Vec::new();
    character.change_fields(changes, &mut done)?;
    if touches(changes, &ITEM_CHANGES) {
        character.check_list()?;
        character.change_items(changes, &mut done)?;
    }
    character.change_world(changes.key("panels").key("world"), &mut done)?;
    let mut written = Vec::new();
    write_with_twin(&file, &original, &character.data, &mut written)?;
    Ok(json!({ "written": written, "changes": done }))
}

pub fn catalog() -> Value {
    let rows = |category: &str| -> Value {
        crate::js::list(&table().0[category]).iter().map(|row| {
            let upgrade = number(row, 2);
            offer(row[0].clone(), row[1].text(), highest(upgrade, 0), matches!(upgrade, INFUSABLE | RESTRICTED))
        }).collect()
    };
    KINDS.iter().map(|(category, _)| (category.to_string(), rows(category))).collect::<serde_json::Map<_, _>>().into()
}
