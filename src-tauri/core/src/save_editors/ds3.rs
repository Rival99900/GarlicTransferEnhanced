//! Dark Souls III (PS4 save, also played on PS5).
//!
//! Save layout and item tables from alfizari's Dark Souls 3 Save Editor
//! (https://github.com/alfizari/Dark-Souls-3-Save-Editor-PS4-PC, MIT),
//! rewritten without the code that closed the editor on some saves.
//!
//! A decrypted PS4 save holds one userdataNNNN file per character slot. The
//! editor reads it with a 4-byte prefix (00 00 0C 00) so its offsets match the
//! PC layout; the prefix is removed again on writing.
//!
//! Weapons and armor have a record of 60 bytes in the item table at the start
//! of the file (8 bytes for an empty entry). A new one takes the place of an
//! empty entry; what follows moves by 52 bytes, taken from the unused end.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::OnceLock;

const PREFIX: [u8; 4] = [0, 0, 0x0C, 0];

// Before the fixed point of the character.
const SOULS: usize = 219;
const GAUGES: [(&str, usize); 3] = [("HP", 303), ("FP", 291), ("Stamina", 275)];
const STATS: [(&str, usize); 9] = [("Vigor", 267), ("Attunement", 263), ("Endurance", 259), ("Vitality", 227), ("Strength", 255), ("Dexterity", 251),
    ("Intelligence", 247), ("Faith", 243), ("Luck", 239)];
const LEVEL: usize = 223;
const LEVEL_BASE: i64 = 89; // level = sum of the nine attributes - 89 (a Deprived: 9 x 10 = 90, level 1)

const WEAPON: u32 = 0x8000_0000;
const ARMOR: u32 = 0x9000_0000;
const RING: u32 = 0xA000_0000;
const GOOD: u32 = 0xB000_0000;
/// Empty hand (fists) and "No Helm" to "No Leggings".
const NOTHING: [u32; 6] = [u32::MAX, 110_000, 0x100D_BBA0, 0x100D_BF88, 0x100D_C370, 0x100D_C758];
const INFUSIONS: [&str; 16] = ["None", "Heavy", "Sharp", "Refined", "Simple", "Crystal", "Fire", "Chaos", "Lightning", "Deep", "Dark", "Poison", "Blood",
    "Raw", "Blessed", "Hollow"];
const AMMO: &str = "Arrows and bolts";

const TABLE: usize = 0x70;
const TABLE_ENTRIES: usize = 6144;
const RECORD: usize = 60;
const INVENTORY_SIZE: usize = 0x7800; // then the number of key items and 256 of them
const KEY_ITEMS: (usize, usize) = (0x7804, 0x8804);
const BOX_MOST: i64 = 600; // of the same good
const STORAGE: &str = "Storage Box";
/// Handles of the worn items, after the item table; their IDs are before them.
const WORN: std::ops::Range<usize> = 0x2BC..0x310;
const WORN_IDS: usize = 0x58;
const TAIL_KEPT: usize = 0xD; // last bytes of the file, never moved
/// What follows the handle and the item ID of a new record.
const WEAPON_RECORD: [u8; 9] = [0x4B, 0, 0, 0, 0, 0, 0, 0, 1];
const ARMOR_RECORD: [u8; 9] = [0x68, 1, 0, 0, 0, 0, 0, 0, 1];

fn table() -> &'static super::common::Table {
    static TABLE: OnceLock<super::common::Table> = OnceLock::new();
    TABLE.get_or_init(|| super::common::Table::new(include_str!("../../data/save-editors/dark-souls-3/items.json")))
}

/// {"bonfires"/"bosses": [[name, offset, bits, size]...]}
fn world() -> &'static Value {
    static TABLE: OnceLock<super::common::Table> = OnceLock::new();
    &TABLE.get_or_init(|| super::common::Table::new(include_str!("../../data/save-editors/dark-souls-3/world.json"))).0
}

fn items() -> &'static Items {
    static ITEMS: OnceLock<Items> = OnceLock::new();
    ITEMS.get_or_init(|| table().rows().flat_map(|(category, rows)| rows.iter().map(move |row| (number(row, 0), row_item(category, row)))).collect())
}

/// What can become what: weapons, armor, rings, arrows, every good.
fn group(kind: u32, category: &str) -> &'static str {
    match kind { _ if category == AMMO => AMMO, WEAPON => "Weapons", ARMOR => "Armor", RING => "Rings", _ => "Goods" }
}

fn groups() -> Vec<Vec<&'static str>> {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for category in table().categories() {
        let name = group(kind_of(category), category);
        match groups.iter_mut().find(|group| group.0 == name) { Some(group) => group.1.push(category), None => groups.push((name, vec![category])) }
    }
    groups.into_iter().map(|group| group.1).collect()
}

/// Head, body, hands or legs.
fn piece(id: u32) -> u32 {
    (id & 0x0FFF_FFFF) / 1000 % 10
}

fn kind_of(category: &str) -> u32 {
    match category {
        "Weapons" | AMMO => WEAPON,
        "Armor" => ARMOR,
        "Rings" => RING,
        _ => GOOD,
    }
}

fn category_of(kind: u32) -> Option<&'static str> {
    Some(match kind { WEAPON => "Weapons", ARMOR => "Armor", RING => "Rings", GOOD => "Other goods", _ => return None })
}

/// (base ID, level, infusion) of a weapon ID: 2010805 is 2010000 (Long Sword), Lightning, +5.
fn split(kind: u32, id: u32) -> (u32, u32, u32) {
    let rest = id % 10000;
    if kind != WEAPON || items().contains_key(&id) || !items().contains_key(&(id - rest)) || rest >= 1600 || rest % 100 > 10 {
        return (id, 0, 0);
    }
    (id - rest, rest % 100, rest / 100)
}

fn join(base: u32, level: &Value, infusion: &Value) -> Result<u32> {
    let item = &items()[&base];
    if item.category != "Weapons" {
        return Ok(base);
    }
    let infusion = clamp_or(infusion, 0, 0, INFUSIONS.len() as i64 - 1, "Infusion")? as u32;
    if infusion > 0 && !item.infusable {
        bail!("{} cannot be infused.", item.name);
    }
    Ok(base + infusion * 100 + clamp_or(level, 0, 0, item.highest.into(), &format!("Upgrade of {}", item.name))? as u32)
}

struct Record { at: usize, handle: u32 }

/// Where the parts of a character are.
struct Layout { table: Vec<Record>, fixed: usize, name: usize, inventory: usize, storage: usize, ng: usize, flags: usize }

impl Layout {
    fn read(data: &[u8]) -> Result<Self> {
        let (mut table, mut end) = (Vec::with_capacity(TABLE_ENTRIES), TABLE);
        for _ in 0..TABLE_ENTRIES {
            let handle = data.u32(end)?;
            table.push(Record { at: end, handle });
            end += if [WEAPON, ARMOR].contains(&(handle & 0xF000_0000)) { RECORD } else { 8 };
        }
        let fixed = end + 0x13F;
        let inventory = fixed + 0x1DD;
        let above = inventory + 0x8808 + 0x11C;
        let storage = above + 4 + data.u32(above)? as usize * 8 + 0x18C + 4;
        let gestures = storage + 0x8800 + 0xC + 0xA4;
        let ng = gestures + 4 + data.u32(gestures)? as usize * 4 + 0x92;
        Ok(Self { table, fixed, name: end + 120, inventory, storage, ng, flags: ng + 0xBCC })
    }

    /// Where a handle is among the worn items.
    fn worn(&self, data: &[u8], handle: u32) -> Vec<usize> {
        let start = self.fixed - 0x13F;
        WORN.step_by(4).map(|at| start + at).filter(|at| data.u32(*at).is_ok_and(|worn| worn == handle)).collect()
    }

    /// End of the last part of the file the game reads.
    fn critical_end(&self, data: &[u8]) -> Result<usize> {
        let unknown = || Error::new("This character has an unknown layout: nothing was changed.");
        let mut at = self.flags + 0x33E5E;
        for gap in [0, 0, 0, 0xE + 0x6A, 4] {
            at += gap;
            at += 4 + data.u32(at).map_err(|_| unknown())? as usize;
        }
        if at > data.len() { Err(unknown()) } else { Ok(at) }
    }

    fn regions(&self) -> [(&'static str, usize, usize); 3] {
        [("", self.inventory, self.inventory + INVENTORY_SIZE), ("Key items", self.inventory + KEY_ITEMS.0, self.inventory + KEY_ITEMS.1),
            ("Storage box", self.storage, self.storage + INVENTORY_SIZE)]
    }

    /// The bits of a bonfire area or a boss: (place, bits).
    fn flag(&self, row: &Value) -> (usize, Vec<u8>) {
        let bits = row[2].as_u64().unwrap_or(0).to_le_bytes();
        (self.flags - 0x12 + number(row, 1) as usize, bits[..number(row, 3) as usize].to_vec())
    }
}

fn read(path: &Path) -> Result<Vec<u8>> {
    let data = files::read(path)?;
    if data.len() < 0x10000 {
        bail!("{} is too small for a Dark Souls III character.", files::name_of(path));
    }
    Ok([&PREFIX[..], &data].concat())
}

fn show(file: &str, data: &[u8]) -> Result<Option<Value>> {
    let layout = Layout::read(data)?;
    let name = name_at(data, layout.name)?;
    if name.is_empty() {
        return Ok(None);
    }
    let fixed = layout.fixed;
    let mut fields = vec![field("Name", name.clone(), "Character", 1, 16)];
    for (key, at) in STATS {
        fields.push(field(key, data.u16(fixed - at)?, "Attributes", 1, 99));
    }
    fields.push(level(data.u16(fixed - LEVEL)?, 802, LEVEL_BASE));
    fields.push(field("Souls", data.u32(fixed - SOULS)?, "Character", 0, 999_999_999));
    for (key, at) in GAUGES {
        fields.push(noted(field(key, data.u32(fixed - at)?, "Character", 0, 999_999_999), COMPUTED));
    }
    fields.push(labeled(field("NG+", data.u16(layout.ng)?, "Character", 0, 7), "New Game+"));
    let mut inventory = Vec::new();
    for (place, start, end) in layout.regions() {
        for at in (start..end).step_by(16) {
            let (handle, id, quantity) = (data.u32(at)?, data.u32(at + 4)?, data.u32(at + 8)?);
            let kind = handle & 0xF000_0000;
            let Some(standard) = category_of(kind).filter(|_| !NOTHING.contains(&id)) else { continue };
            let (base, level, infusion) = split(kind, id);
            let known = items().get(&base).cloned().unwrap_or_else(|| Item { name: format!("Unknown item 0x{id:08X}"), category: standard.into(), ..Item::default() });
            let stack = kind == GOOD || known.category == AMMO;
            let mut item = json!({ "ref": at.to_string(), "id": id, "name": known.name, "category": known.category, "quantity": quantity,
                "max": if stack { QUANTITY_MAX } else { 1 }, "editable": stack, "removable": place != "Key items" });
            item["place"] = if place == "Storage box" { BOX } else { BAG }.into();
            if !place.is_empty() {
                item["where"] = place.into();
            }
            let worn = place.is_empty() && !layout.worn(data, handle).is_empty();
            item["replaceable"] = (place != "Key items" && items().contains_key(&base)).into();
            item["movable"] = (place != "Key items" && !worn && !known.name.contains("Estus Flask")).into();
            if worn {
                item["worn"] = true.into();
                item["note"] = "Worn".into();
                item["removable"] = false.into();
            }
            if kind == WEAPON && known.highest > 0 {
                item["level"] = level.into();
                item["levelMax"] = level.max(known.highest).into();
            }
            if known.infusable {
                item["infusion"] = infusion.into();
            }
            inventory.push(item);
        }
    }
    let mut panels = Vec::new();
    for (key, title, note) in [("bonfires", "Bonfires by area", "Lights every bonfire of the area."),
        ("bosses", "Bosses defeated", "A boss you never reached can leave its doors or its soul out of step: keep the backup.")] {
        let mut entries = Vec::new();
        for row in crate::js::list(&world()[key]) {
            let (at, bits) = layout.flag(row);
            let lit = bits.iter().enumerate().map(|(index, bits)| Ok(data.byte(at + index)? & bits == *bits)).collect::<Result<Vec<_>>>()?;
            entries.push(toggle(row[0].text(), row[0].text(), lit.iter().all(|lit| *lit)));
        }
        panels.push(panel(key, title, entries, note));
    }
    Ok(Some(json!({ "id": file, "file": file, "name": name, "fields": fields, "inventory": inventory, "canAdd": table().categories(), "infusions": INFUSIONS,
        "separateCopies": ["Weapons", "Armor", "Rings"], "panels": panels, "warnings": [], "groups": groups(),
        "places": [place(BAG, "Inventory", INVENTORY_SIZE / 16), place(BOX, STORAGE, INVENTORY_SIZE / 16)] })))
}

pub fn inspect(path: &Path) -> Result {
    let shown = |file: &Path| read(file).and_then(|data| show(&files::name_of(file), &data)).ok().flatten();
    let characters: Vec<Value> = userdata_files(path)?.iter().filter_map(|file| shown(file)).collect();
    if characters.is_empty() {
        bail!("No Dark Souls III character found: choose the decrypted save folder (userdata files).");
    }
    Ok(json!({ "editor": "dark-souls-3", "characters": characters }))
}

fn free_slots(data: &[u8], start: usize) -> Vec<usize> {
    (start..start + INVENTORY_SIZE).step_by(16).filter(|at| data.u32(*at).is_ok_and(|handle| handle == 0)).take(2).collect()
}

/// The next sort index: 12 bits, one more than the highest one in the inventory.
fn sort_index(data: &[u8], layout: &Layout) -> Result<u16> {
    let mut highest = 0;
    for at in (layout.inventory..layout.inventory + INVENTORY_SIZE).step_by(16) {
        if data.u32(at)? != 0 {
            highest = highest.max(data.u16(at + 12)? & 0xFFF);
        }
    }
    Ok((highest + 1).min(0xFFF) | u16::from(random()[0] & 0xF0) << 8)
}

/// The inventory has two counters (before and after its list), the storage box one.
fn count(data: &mut [u8], layout: &Layout, change: i64, storage: bool) -> Result<()> {
    if storage {
        let at = layout.storage - 4;
        let count = i64::from(data.u32(at)?) + change;
        return data.put32(at, count.max(0));
    }
    for at in [layout.inventory - 4, layout.inventory + 0x89E5 - 0x1DD] {
        let count = i64::from(data.u16(at)?) + change;
        data.put16(at, count)?;
    }
    Ok(())
}

/// Adds a weapon or an armor piece to the item table; returns its handle.
fn new_record(data: &mut Vec<u8>, kind: u32, id: u32) -> Result<u32> {
    let layout = Layout::read(data)?;
    let free: Vec<usize> = layout.table.iter().filter(|record| record.handle == 0).map(|record| record.at).collect();
    let number = layout.table.iter().filter(|record| record.handle != 0).map(|record| record.handle & 0xFFFF).max().unwrap_or(0) + 1;
    if free.len() < 5 || number > 0xFFFF {
        bail!("The game has no room for another weapon or armor piece.");
    }
    let (size, moved) = (data.len(), RECORD - 8);
    if layout.critical_end(data)? + moved > size - moved - TAIL_KEPT {
        bail!("This character has no room for another weapon or armor piece.");
    }
    let handle = kind | 0x80_0000 | number;
    let mut record = [0u8; RECORD];
    record.put_all(0, &[handle, id])?;
    record.set(8, if kind == WEAPON { &WEAPON_RECORD } else { &ARMOR_RECORD })?;
    for empty in 0..5 {
        record[23 + empty * 8] = 0x80;
    }
    data.splice(free[0]..free[0] + 8, record);
    data.drain(size - TAIL_KEPT..size - TAIL_KEPT + moved);
    Ok(handle)
}

/// Puts an item in the inventory or the storage box, on its own slot.
fn put(data: &mut [u8], (handle, id): (u32, u32), quantity: i64, to_box: bool) -> Result<bool> {
    let layout = Layout::read(data)?;
    let free = free_slots(data, if to_box { layout.storage } else { layout.inventory });
    if free.len() < 2 {
        return Ok(false);
    }
    let sort = sort_index(data, &layout)?;
    data.put_all(free[0], &[handle, id, quantity as u32, u32::from(sort) | 0x1FCF_0000])?;
    count(data, &layout, 1, to_box)?;
    Ok(true)
}

fn stack_of(data: &[u8], start: usize, id: u32) -> Option<usize> {
    (start..start + INVENTORY_SIZE).step_by(16).find(|at| data.u32(*at).is_ok_and(|handle| handle != 0) && data.u32(at + 4).is_ok_and(|held| held == id))
}

fn add(data: &mut Vec<u8>, item: &Value, done: &mut Vec<String>) -> Result<()> {
    let base = id(item.key("id"))?;
    let known = items().get(&base).ok_or_else(|| Error::new(format!("Unknown item {base}.")))?;
    let kind = kind_of(&known.category);
    let stack = kind == GOOD || known.category == AMMO;
    let quantity = if stack { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")? } else { 1 };
    let copies = if stack { 1 } else { clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")? };
    let id = join(base, item.key("level"), item.key("infusion"))?;
    let to_box = item.key("to").text() == BOX;
    let (quantity, place) = if to_box { (quantity.min(if stack { BOX_MOST } else { 1 }), " in the storage box") } else { (quantity, "") };
    if stack {
        let layout = Layout::read(data)?;
        if let Some(at) = stack_of(data, if to_box { layout.storage } else { layout.inventory }, id) {
            let held = i64::from(data.u32(at + 8)?);
            let quantity = if to_box { held.max((held + quantity).min(BOX_MOST)) } else { more(held, quantity) };
            data.put32(at + 8, quantity)?;
            done.push(format!("{} x{quantity}{place}", known.name));
            return Ok(());
        }
    }
    for _ in 0..copies {
        let handle = if kind == WEAPON || kind == ARMOR { new_record(data, kind, id)? } else { kind | (id & 0x00FF_FFFF) };
        // A full inventory goes on in the storage box.
        if !put(data, (handle, id), quantity, to_box)? && !put(data, (handle, id), quantity, true)? {
            bail!("The inventory and the storage box are full.");
        }
    }
    done.push(format!("{}{place}", added(&known.name, stack.then_some(quantity), copies)));
    Ok(())
}

fn replace(data: &mut [u8], found: &Listed, new: &Value, done: &mut Vec<String>) -> Result<()> {
    let base = id(new.key("id"))?;
    let known = items().get(&base).ok_or_else(|| Error::new(format!("Unknown item {base}.")))?;
    let (layout, old_kind, kind) = (Layout::read(data)?, found.handle & 0xF000_0000, kind_of(&known.category));
    let same = group(old_kind, &found.item.category) == group(kind, &known.category);
    let (id, old) = (join(base, new.key("level"), new.key("infusion"))?, data.u32(found.at + 4)?);
    let worn = layout.worn(data, found.handle);
    if !same || found.place == "Key items" || !worn.is_empty() && kind == ARMOR && piece(old) != piece(id) {
        bail!("{} cannot become {}.", found.item.name, known.name);
    }
    let start = if found.place.is_empty() { layout.inventory } else { layout.storage };
    let handle = if kind == WEAPON || kind == ARMOR { found.handle } else { kind | (id & 0x00FF_FFFF) };
    if handle != found.handle && stack_of(data, start, id).is_some() {
        bail!("{} is already there: change its quantity instead.", known.name);
    }
    if let Some(record) = layout.table.iter().rev().find(|record| record.handle == found.handle) {
        data.put32(record.at + 4, id.into())?;
    }
    data.put_all(found.at, &[handle, id])?;
    for at in worn {
        data.put32(at, handle.into())?;
        rename_worn(data, at, old, id)?;
    }
    done.push(replaced(&found.item.name, &known.name));
    Ok(())
}

/// The ID of a worn item, with or without its kind.
fn rename_worn(data: &mut [u8], at: usize, old: u32, new: u32) -> Result<()> {
    let at = at - WORN_IDS;
    let held = data.u32(at)?;
    if held == old {
        data.put32(at, new.into())?;
    } else if held == old & 0x0FFF_FFFF {
        data.put32(at, (new & 0x0FFF_FFFF).into())?;
    }
    Ok(())
}

fn move_item(data: &mut [u8], found: &Listed, to_box: bool, done: &mut Vec<String>) -> Result<()> {
    let layout = Layout::read(data)?;
    if found.place == "Key items" {
        bail!("Key items cannot go in the storage box.");
    }
    if to_box != found.place.is_empty() {
        return Ok(());
    }
    if !to_box || layout.worn(data, found.handle).is_empty() {
        let (id, quantity) = (data.u32(found.at + 4)?, i64::from(data.u32(found.at + 8)?));
        let stack = found.handle & 0xF000_0000 == GOOD || found.item.category == AMMO;
        let other = stack_of(data, if to_box { layout.storage } else { layout.inventory }, id).filter(|_| stack);
        let held = other.map_or(Ok(0), |at| data.u32(at + 8))?.into();
        let Some(part) = fitting(&found.item.name, quantity, held, if to_box && stack { BOX_MOST } else { i64::MAX }, done) else { return Ok(()) };
        match other {
            Some(at) => data.put32(at + 8, held + part)?,
            None => {
                if !put(data, (found.handle, id), part, to_box)? {
                    bail!("The {} is full.", if to_box { "storage box" } else { "inventory" });
                }
            }
        }
        if part < quantity {
            data.put32(found.at + 8, quantity - part)?;
        } else {
            data.set(found.at, &[0; 16])?;
            count(data, &layout, -1, !to_box)?;
        }
        done.push(moved(&found.item.name, to_box, "storage box"));
        return Ok(());
    }
    worn(&found.item.name)
}

struct Listed { at: usize, handle: u32, base: u32, level: u32, infusion: u32, item: Item, place: &'static str }

fn listed(data: &[u8], layout: &Layout, reference: &str) -> Result<Listed> {
    let Some(at) = reference.parse::<usize>().ok() else { return gone() };
    let Some((place, ..)) = layout.regions().into_iter().find(|(_, start, end)| slot_in(at, *start, *end, 16)) else { return gone() };
    let (handle, id) = (data.u32(at)?, data.u32(at + 4)?);
    if handle == 0 {
        return gone();
    }
    let (base, level, infusion) = split(handle & 0xF000_0000, id);
    let item = items().get(&base).cloned().unwrap_or_else(|| Item { name: format!("0x{id:08X}"), ..Item::default() });
    Ok(Listed { at, handle, base, level, infusion, item, place })
}

fn change_items(data: &mut Vec<u8>, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let layout = Layout::read(data)?;
    for (reference, quantity) in each(changes, "quantities") {
        let found = listed(data, &layout, reference)?;
        if found.handle & 0xF000_0000 != GOOD && found.item.category != AMMO {
            bail!("Only the quantity of goods can be changed.");
        }
        let quantity = clamp(quantity, 1, QUANTITY_MAX, "Quantity")?;
        data.put32(found.at + 8, quantity)?;
        done.push(format!("{} x{quantity}", found.item.name));
    }
    for (reference, new_level, new_infusion) in upgrades(changes) {
        let found = listed(data, &layout, reference)?;
        let record = layout.table.iter().rev().find(|record| record.handle == found.handle);
        let Some(record) = record.filter(|_| items().contains_key(&found.base)) else { bail!("{} cannot be upgraded.", found.item.name) };
        let kept = |new: &Value, held: u32| if new.is_null() { held.into() } else { new.clone() };
        let (id, old) = (join(found.base, &kept(new_level, found.level), &kept(new_infusion, found.infusion))?, data.u32(found.at + 4)?);
        for at in layout.worn(data, found.handle) {
            rename_worn(data, at, old, id)?;
        }
        data.put32(found.at + 4, id.into())?;
        data.put32(record.at + 4, id.into())?;
        let (_, level, infusion) = split(WEAPON, id);
        done.push(upgraded(&found.item.name, level, if infusion > 0 { INFUSIONS[infusion as usize] } else { "" }));
    }
    for (reference, new) in each(changes, "replace") {
        let found = listed(data, &layout, reference)?;
        replace(data, &found, new, done)?;
    }
    for (reference, to_box) in moves(changes)? {
        let found = listed(data, &layout, reference)?;
        move_item(data, &found, to_box, done)?;
    }
    // The record of a removed weapon stays in the item table: the game cleans it.
    for reference in list(changes, "remove") {
        let found = listed(data, &layout, &reference.string())?;
        if found.place == "Key items" {
            bail!("Key items cannot be removed.");
        }
        if found.place.is_empty() && !layout.worn(data, found.handle).is_empty() {
            return worn(&found.item.name);
        }
        data.set(found.at, &[0; 16])?;
        count(data, &layout, -1, !found.place.is_empty())?;
        done.push(format!("{} removed", found.item.name));
    }
    list(changes, "add").iter().try_for_each(|item| add(data, item, done))
}

fn change_world(data: &mut [u8], layout: &Layout, panels: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, words) in [("bonfires", ["not lit", "lit"]), ("bosses", ["alive", "defeated"])] {
        for (name, value) in each(panels, key) {
            let Some(row) = crate::js::list(&world()[key]).iter().find(|row| row[0] == name) else { bail!("Unknown entry {name}.") };
            let (at, bits) = layout.flag(row);
            for (index, bits) in bits.iter().enumerate() {
                let byte = data.byte(at + index)?;
                data.set(at + index, &[if on(value) { byte | bits } else { byte & !bits }])?;
            }
            done.push(format!("{name}: {}", words[usize::from(on(value))]));
        }
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(userdata_files(path)?, changes)?;
    let mut data = read(&file)?;
    let size = data.len();
    let layout = Layout::read(&data)?;
    let fixed = layout.fixed;
    let (mut done, mut stats_changed) = (Vec::new(), false);
    for (key, value) in each(changes, "fields") {
        if let Some((_, at)) = STATS.iter().find(|stat| stat.0 == key) {
            let value = clamp(value, 1, 99, key)?;
            data.put16(fixed - at, value)?;
            stats_changed = true;
            done.push(format!("{key} = {value}"));
        } else if let Some((_, at)) = [("Souls", SOULS)].iter().chain(&GAUGES).find(|gauge| gauge.0 == key) {
            let value = clamp(value, 0, 999_999_999, key)?;
            data.put32(fixed - at, value)?;
            done.push(format!("{key} = {value}"));
        } else if key == "Name" {
            let (name, bytes) = new_name(value, 16, 32)?;
            data.set(layout.name, &bytes)?;
            done.push(format!("Name = {name}"));
        } else if key == "NG+" {
            let round = clamp(value, 0, 7, "New Game+")?;
            data.put16(layout.ng, round)?;
            done.push(format!("New Game+ = {round}"));
        }
    }
    if stats_changed {
        let sum = STATS.iter().map(|(_, at)| data.u16(fixed - at).map(i64::from)).sum::<Result<i64>>()?;
        let level = (sum - LEVEL_BASE).max(1);
        data.put16(fixed - LEVEL, level)?;
        done.push(format!("Level = {level}"));
    }
    change_world(&mut data, &layout, changes.key("panels"), &mut done)?;
    if touches(changes, &ITEM_CHANGES) {
        change_items(&mut data, changes, &mut done)?;
    }
    if data.len() != size {
        bail!("The save would change size: nothing was changed.");
    }
    write(&file, &data[PREFIX.len()..])?;
    Ok(json!({ "written": [files::name_of(&file)], "changes": done }))
}

pub fn catalog() -> Value {
    let rows = |rows: &[Value]| -> Value { rows.iter().map(|row| offer(row[0].clone(), row[1].text(), number(row, 2), number(row, 3) != 0)).collect() };
    table().rows().map(|(category, list)| (category.to_string(), rows(list))).collect::<serde_json::Map<_, _>>().into()
}
