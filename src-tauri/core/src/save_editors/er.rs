//! Elden Ring (PS4 and PS5 saves, memory.dat).
//!
//! Offsets and item tables from alfizari's Elden Ring Save Editor
//! (https://github.com/alfizari/Elden-Ring-Save-Editor, MIT), rewritten.
//!
//! memory.dat: a 0x70-byte header, ten character slots of 0x280000 bytes, then
//! the profile and the regulation. The PS4 and PS5 games use the same file. The
//! item table of a slot starts at 0x10 in older saves and at 0x20 in newer
//! ones: the start is the one where the attributes match the level (level = sum
//! of the eight attributes - 79), so nothing is read from a wrong offset.
//!
//! A slot is read in two parts: the 5120 entries of the item table (21 bytes
//! for a weapon, 16 for an armor piece, 8 for the rest) and what follows, the
//! body. A new weapon takes an empty entry, the body moves by a few bytes,
//! taken from the unused end of the slot. Every offset below is in the body.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const HEADER: usize = 0x70;
const SLOT: usize = 0x28_0000;
const SLOTS: usize = 10;
const TABLE_STARTS: [usize; 2] = [0x20, 0x10];
const TABLE_ENTRIES: usize = 5120;
const WEAPON: u32 = 0x8000_0000;
const ARMOR: u32 = 0x9000_0000;
const TALISMAN: u32 = 0xA000_0000;
const GOOD: u32 = 0xB000_0000;
const ASH: u32 = 0xC000_0000;
const FREE_ENTRY: [u8; 8] = [0, 0, 0, 0, 255, 255, 255, 255];

const NAME: usize = 0x94;
const MAGIC: usize = 0x1AF;
// Before MAGIC.
const STATS: [(&str, usize); 8] = [("Vigor", 379), ("Mind", 375), ("Endurance", 371), ("Strength", 367), ("Dexterity", 363), ("Intelligence", 359),
    ("Faith", 355), ("Arcane", 351)];
const GAUGES: [(&str, usize); 3] = [("HP", 423), ("FP", 411), ("Stamina", 395)]; // current, maximum and base maximum
const LEVEL: usize = 335;
const RUNES: usize = 331;
const LEVEL_BASE: i64 = 79;
const NG_MARK: [u8; 14] = [255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
const NG_DISTANCE: usize = 280;

const INVENTORY: (usize, usize) = (MAGIC + 505, MAGIC + 505 + 2688 * 12);
const KEY_ITEMS: (usize, usize) = (MAGIC + 32765, MAGIC + 32765 + 384 * 12);
const COUNTERS: [usize; 3] = [MAGIC + 501, MAGIC + 37373, MAGIC + 37377]; // items, next equipment index, next sort index
const STORAGE_ITEMS: usize = 1920;

/// Unarmed, then "no helm" to "no leggings".
const NOTHING: [u32; 5] = [110_000, 0x1000_0000 + 10000, 0x1000_0000 + 10100, 0x1000_0000 + 10200, 0x1000_0000 + 10300];
const AFFINITIES: [&str; 13] = ["Standard", "Heavy", "Keen", "Quality", "Fire", "Flame Art", "Lightning", "Sacred", "Magic", "Cold", "Poison", "Blood", "Occult"];
const AMMO: &str = "Arrows and bolts";
const NAMES_ONLY: &str = "Names only"; // flasks, notes... shown in the inventory, not offered to add
const PANELS: [(&str, &str, &str, [&str; 2]); 5] = [
    ("graces", "Sites of Grace", "A lit grace can be used for fast travel.", ["not lit", "lit"]),
    ("maps", "Map fragments", "", ["not found", "found"]),
    ("whetblades", "Whetblades", "", ["not found", "found"]),
    ("cookbooks", "Cookbooks", "", ["not found", "found"]),
    ("bosses", "Bosses defeated", "Only the boss is marked: its reward is not added. Keep the backup.", ["alive", "defeated"]),
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(include_str!("../../data/save-editors/elden-ring/items.json")))
}

/// {panel: [[flag, name, offset, bit]...]}
fn world() -> &'static Value {
    static TABLE: OnceLock<Table> = OnceLock::new();
    &TABLE.get_or_init(|| Table::new(include_str!("../../data/save-editors/elden-ring/world.json"))).0
}

fn kind_of(category: &str) -> u32 {
    match category {
        "Weapons" | AMMO => WEAPON,
        "Armor" => ARMOR,
        "Talismans" => TALISMAN,
        "Ashes of War" => ASH,
        _ => GOOD,
    }
}

fn category_of(kind: u32) -> Option<&'static str> {
    Some(match kind { WEAPON => "Weapons", ARMOR => "Armor", TALISMAN => "Talismans", GOOD => "Other goods", ASH => "Ashes of War", _ => return None })
}

/// A good or a talisman uses its inventory handle as an ID (the plain numbers overlap).
fn by_handle(kind: u32) -> bool {
    kind == GOOD || kind == TALISMAN
}

fn full_id(category: &str, row: &Value) -> u32 {
    let kind = kind_of(category);
    number(row, 0) | if by_handle(kind) { kind } else { 0 }
}

fn items() -> &'static Items {
    static ITEMS: OnceLock<Items> = OnceLock::new();
    ITEMS.get_or_init(|| table().rows().flat_map(|(category, rows)| rows.iter().map(move |row| {
        (full_id(category, row), row_item(if category == NAMES_ONLY { "Other goods" } else { category }, row))
    })).collect())
}

/// (base ID, level, affinity) of a weapon ID: 2000825 is 2000000 (Longsword), Magic, +25.
fn split(kind: u32, id: u32) -> (u32, u32, u32) {
    let rest = id % 10000;
    if kind != WEAPON || items().contains_key(&id) || !items().contains_key(&(id - rest)) || rest >= AFFINITIES.len() as u32 * 100 || rest % 100 > 25 {
        return (id, 0, 0);
    }
    (id - rest, rest % 100, rest / 100)
}

fn join(base: u32, level: &Value, affinity: &Value) -> Result<u32> {
    let item = &items()[&base];
    if item.category != "Weapons" {
        return Ok(base);
    }
    let affinity = clamp_or(affinity, 0, 0, AFFINITIES.len() as i64 - 1, "Affinity")? as u32;
    if affinity > 0 && !item.infusable {
        bail!("The affinity of {} cannot change.", item.name);
    }
    Ok(base + affinity * 100 + clamp_or(level, 0, 0, item.highest.into(), &format!("Upgrade of {}", item.name))? as u32)
}

fn memory(path: &Path) -> Result<(PathBuf, Vec<u8>)> {
    let path = memory_file(path, "Elden Ring")?;
    let data = files::read(&path)?;
    if data.len() < HEADER + SLOT * SLOTS {
        bail!("memory.dat is too small for an Elden Ring save.");
    }
    Ok((path, data))
}

/// memory.dat, in a folder or chosen itself.
pub fn memory_file(path: &Path, game: &str) -> Result<PathBuf> {
    let path = if path.is_dir() { path.join("memory.dat") } else { path.into() };
    if !path.is_file() {
        bail!("memory.dat was not found: choose the decrypted {game} save.");
    }
    Ok(path)
}

fn slot_range(index: usize) -> std::ops::Range<usize> {
    HEADER + index * SLOT..HEADER + (index + 1) * SLOT
}

/// One character slot: its item table (a list of entries) and its body.
struct Slot { head: Vec<u8>, entries: Vec<Vec<u8>>, body: Vec<u8>, handles: HashMap<u32, usize>, storage: usize, flags: usize, end: usize }

fn record(kind: u32) -> usize {
    match kind { WEAPON => 21, ARMOR => 16, _ => 8 }
}

impl Slot {
    fn read(data: &[u8]) -> Result<Self> {
        for start in TABLE_STARTS {
            let (mut entries, mut at) = (Vec::with_capacity(TABLE_ENTRIES), start);
            for _ in 0..TABLE_ENTRIES {
                let size = record(data.u32(at)? & 0xF000_0000);
                entries.push(data.get(at..at + size).ok_or_else(|| Error::new("This save ends too early."))?.to_vec());
                at += size;
            }
            let body = data[at..].to_vec();
            let stats = STATS.iter().map(|(_, distance)| body.u32(place(*distance)).map(i64::from)).collect::<Result<Vec<_>>>()?;
            let level = i64::from(body.u32(place(LEVEL))?);
            if stats.iter().all(|value| (1..=99).contains(value)) && level == stats.iter().sum::<i64>() - LEVEL_BASE {
                let handles = entries.iter().enumerate().filter_map(|(index, entry)| Some((entry.u32(0).ok().filter(|handle| *handle != 0)?, index))).collect();
                let mut slot = Self { head: data[..start].to_vec(), entries, body, handles, storage: 0, flags: 0, end: 0 };
                slot.walk()?;
                return Ok(slot);
            }
        }
        bail!("This character slot does not look like an Elden Ring character.")
    }

    /// Follows the parts of the body that change size, up to the last one the game reads.
    fn walk(&mut self) -> Result<()> {
        let body = &self.body;
        let mut at = 0x1B0 + 0xD0 + 0x58 + 0x1C + 0x58 + 0x58 + 0x9010 + 0x74 + 0x8C + 0x18;
        at += body.u32(at)? as usize * 8 + 4; // equipped projectiles
        at += 0x9C + 0xC + 0x12F;
        self.storage = at;
        at += 0x6010 + 0x100;
        at += body.u32(at)? as usize * 4 + 4; // visited regions
        at += 0x29 + 0x4C + 0x1008 + 0x34 + 0x1B588 + 0x408 + 0x1D;
        self.flags = at;
        at += 0x1B_F99F + 1;
        for _ in 0..5 {
            at += 4 + body.u32(at)? as usize;
            if at > body.len() {
                bail!("This character has an unknown layout: nothing was changed.");
            }
        }
        self.end = at + 0x3F + 8 + 5 + 0x20004 + 0xC + 0xC + 0x10 + 8 + 0x20 + 0x32 + 0x80;
        Ok(())
    }

    fn item_id(&self, handle: u32) -> u32 {
        if by_handle(handle & 0xF000_0000) {
            return handle;
        }
        self.handles.get(&handle).and_then(|index| self.entries[*index].u32(4).ok()).unwrap_or(0)
    }

    /// Adds a weapon, an armor piece or an ash of war to the item table; returns its handle.
    fn new_entry(&mut self, kind: u32, id: u32) -> Result<u32> {
        let first_weapon = self.entries.iter().position(|entry| entry.len() == record(WEAPON)).unwrap_or(0);
        let places = if kind == ASH { 0..first_weapon } else { first_weapon + 1..self.entries.len() };
        let free = places.into_iter().find(|index| self.entries[*index] == FREE_ENTRY);
        let number = self.handles.keys().map(|handle| handle & 0xFFFF).max().unwrap_or(0) + 1;
        let Some(free) = free.filter(|_| number <= 0xFFFF) else { bail!("The game has no room for another weapon, armor piece or ash of war.") };
        let handle = kind | 0x80_0000 | number;
        let mut entry = vec![0; record(kind)];
        entry.put_all(0, &[handle, id])?;
        self.entries[free] = entry;
        self.handles.insert(handle, free);
        Ok(handle)
    }

    fn write(&self) -> Result<Vec<u8>> {
        let mut out = [self.head.clone(), self.entries.concat()].concat();
        if out.len() + self.end > SLOT {
            bail!("This character has no room for that many weapons and armor pieces.");
        }
        let room = SLOT - out.len();
        out.extend(&self.body[..room.min(self.body.len())]);
        out.resize(SLOT, 0);
        Ok(out)
    }

    fn regions(&self) -> [(&'static str, usize, usize); 3] {
        [("", INVENTORY.0, INVENTORY.1), ("Key items", KEY_ITEMS.0, KEY_ITEMS.1), ("Storage box", self.storage + 4, self.storage + 4 + STORAGE_ITEMS * 12)]
    }

    fn flag(&self, row: &Value) -> (usize, u8) {
        (self.flags + number(row, 2) as usize, 1 << number(row, 3))
    }

    fn round(&self) -> Option<usize> {
        find(&self.body, &NG_MARK, 0).filter(|at| *at > NG_DISTANCE).map(|at| at - NG_DISTANCE)
    }

    fn inventory(&self) -> Result<Vec<Value>> {
        let mut inventory = Vec::new();
        for (region, start, end) in self.regions() {
            for at in (start..end).step_by(12) {
                let (handle, quantity) = (self.body.u32(at)?, i64::from(self.body.u32(at + 4)?));
                let kind = handle & 0xF000_0000;
                let Some(standard) = category_of(kind) else { continue };
                let id = self.item_id(handle);
                if id == 0 || NOTHING.contains(&id) {
                    continue;
                }
                let (base, level, affinity) = split(kind, id);
                let known = items().get(&base).cloned().unwrap_or_else(|| Item { name: format!("Unknown item 0x{id:08X}"), category: standard.into(), ..Item::default() });
                let stack = kind == GOOD || known.category == AMMO;
                let mut item = json!({ "ref": at.to_string(), "id": id, "name": known.name, "category": known.category, "quantity": quantity,
                    "max": if stack { quantity.max(QUANTITY_MAX) } else { 1 }, "editable": stack, "removable": region != "Key items" });
                if !region.is_empty() {
                    item["where"] = region.into();
                }
                if known.highest > 0 {
                    item["level"] = level.into();
                    item["levelMax"] = level.max(known.highest).into();
                }
                if known.infusable {
                    item["infusion"] = affinity.into();
                }
                inventory.push(item);
            }
        }
        Ok(inventory)
    }

    fn show(&self, index: usize) -> Result<Option<Value>> {
        let body = &self.body;
        let name = name_at(body, NAME)?;
        if name.is_empty() {
            return Ok(None);
        }
        let mut fields = vec![field("Name", name.clone(), "Character", 1, 16)];
        for (key, distance) in STATS {
            fields.push(field(key, body.u32(place(distance))?, "Attributes", 1, 99));
        }
        fields.push(level(body.u32(place(LEVEL))?, 713, LEVEL_BASE));
        fields.push(field("Runes", body.u32(place(RUNES))?, "Character", 0, 999_999_999));
        for (key, distance) in GAUGES {
            fields.push(noted(field(key, body.u32(place(distance))?, "Character", 0, 1_000_000_000), "The game can compute it again from the attributes."));
        }
        if let Some(at) = self.round() {
            fields.push(labeled(field("NG+", body.byte(at)?, "Character", 0, 7), "New Game+"));
        }
        let mut panels = Vec::new();
        for (key, title, note, _) in PANELS {
            let entries = crate::js::list(&world()[key]).iter().map(|row| {
                let (at, bit) = self.flag(row);
                Ok(toggle(row[0].string(), row[1].text(), body.byte(at)? & bit != 0))
            }).collect::<Result<Vec<_>>>()?;
            panels.push(panel(key, title, entries, note));
        }
        Ok(Some(json!({ "id": index.to_string(), "file": "memory.dat", "slot": index + 1, "name": name, "fields": fields, "inventory": self.inventory()?,
            "canAdd": table().categories().into_iter().filter(|category| *category != NAMES_ONLY).collect::<Vec<_>>(), "infusions": AFFINITIES,
            "infusionLabel": "Affinity", "separateCopies": ["Weapons", "Armor", "Talismans", "Ashes of War"], "panels": panels,
            "warnings": ["The load screen keeps the old level until the game saves again."] })))
    }

    // ---- Changes ----

    fn change_fields(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        let mut stats_changed = false;
        for (key, value) in each(changes, "fields") {
            if let Some((_, distance)) = STATS.iter().find(|stat| stat.0 == key) {
                let value = clamp(value, 1, 99, key)?;
                self.body.put32(place(*distance), value)?;
                stats_changed = true;
                done.push(format!("{key} = {value}"));
            } else if let Some((_, distance)) = GAUGES.iter().find(|gauge| gauge.0 == key) {
                let value = clamp(value, 1, 1_000_000_000, key)?;
                self.body.put_all(place(*distance), &[value as u32; 3])?;
                done.push(format!("{key} = {value}"));
            } else if key == "Name" {
                let (name, bytes) = new_name(value, 16, 32)?;
                self.body.set(NAME, &bytes)?;
                done.push(format!("Name = {name}"));
            } else if key == "Runes" {
                let value = clamp(value, 0, 999_999_999, key)?;
                self.body.put32(place(RUNES), value)?;
                done.push(format!("Runes = {value}"));
            } else if let Some(at) = self.round().filter(|_| key == "NG+") {
                let value = clamp(value, 0, 7, "New Game+")?;
                self.body.set(at, &[value as u8])?;
                done.push(format!("New Game+ = {value}"));
            }
        }
        if stats_changed {
            let sum = STATS.iter().map(|(_, distance)| self.body.u32(place(*distance)).map(i64::from)).sum::<Result<i64>>()?;
            self.body.put32(place(LEVEL), sum - LEVEL_BASE)?;
            done.push(format!("Level = {}", sum - LEVEL_BASE));
        }
        Ok(())
    }

    fn change_world(&mut self, panels: &Value, done: &mut Vec<String>) -> Result<()> {
        for (key, .., words) in PANELS {
            for (flag, value) in each(panels, key) {
                let Some(row) = crate::js::list(&world()[key]).iter().find(|row| row[0].string() == flag) else { bail!("Unknown entry {flag}.") };
                let (at, bit) = self.flag(row);
                let byte = self.body.byte(at)?;
                self.body.set(at, &[if on(value) { byte | bit } else { byte & !bit }])?;
                done.push(format!("{}: {}", row[1].text(), words[usize::from(on(value))]));
            }
        }
        Ok(())
    }

    /// One more or one less item in the inventory; the two indexes only grow.
    fn count(&mut self, change: i64) -> Result<()> {
        for at in &COUNTERS[..if change > 0 { 3 } else { 1 }] {
            let count = i64::from(self.body.u32(*at)?) + change;
            self.body.put32(*at, count.max(0))?;
        }
        Ok(())
    }

    fn count_storage(&mut self, change: i64) -> Result<()> {
        let count = i64::from(self.body.u32(self.storage)?) + change;
        self.body.put32(self.storage, count.max(0))?;
        if change > 0 {
            let (second, third) = (self.storage + 0x6008, self.storage + 0x600C);
            let next = i64::from(self.body.u32(second)?);
            self.body.put32(second, if next != 0 { next + 1 } else { 0x80 })?;
            let next = i64::from(self.body.u32(third)?) + 1;
            self.body.put32(third, next)?;
        }
        Ok(())
    }

    /// Puts an item in the inventory, or in the storage box once it is full.
    fn place(&mut self, handle: u32, quantity: i64) -> Result<()> {
        for (region, start, end) in self.regions().into_iter().filter(|region| region.0 != "Key items") {
            let highest = |start: usize, end: usize| -> Result<u32> {
                let used = (start..end).step_by(12).filter(|at| self.body.u32(*at).is_ok_and(|handle| handle != 0));
                Ok(used.map(|at| self.body.u32(at + 8)).collect::<Result<Vec<_>>>()?.into_iter().max().unwrap_or(0))
            };
            let mut sort = highest(start, end)?;
            let free: Vec<usize> = (start..end).step_by(12).filter(|at| self.body.u32(*at).is_ok_and(|handle| handle == 0)).take(2).collect();
            if free.len() < 2 {
                continue;
            }
            if region.is_empty() {
                sort = sort.max(highest(KEY_ITEMS.0, KEY_ITEMS.1)?);
            }
            self.body.put_all(free[0], &[handle, quantity as u32, sort + 2])?;
            return if region.is_empty() { self.count(1) } else { self.count_storage(1) };
        }
        bail!("The inventory and the storage box are full.")
    }

    fn add(&mut self, item: &Value, done: &mut Vec<String>) -> Result<()> {
        let base = id(item.key("id"))?;
        let known = items().get(&base).ok_or_else(|| Error::new(format!("Unknown item {base}.")))?;
        let kind = kind_of(&known.category);
        let stack = kind == GOOD || known.category == AMMO;
        let quantity = if stack { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")? } else { 1 };
        let copies = if stack { 1 } else { clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")? };
        let id = join(base, item.key("level"), item.key("infusion"))?;
        if stack {
            for at in [INVENTORY, KEY_ITEMS].into_iter().flat_map(|(start, end)| (start..end).step_by(12)) {
                let handle = self.body.u32(at)?;
                if handle != 0 && handle & 0xF000_0000 == kind && self.item_id(handle) == id {
                    let quantity = more(self.body.u32(at + 4)?.into(), quantity);
                    self.body.put32(at + 4, quantity)?;
                    done.push(format!("{} x{quantity}", known.name));
                    return Ok(());
                }
            }
        }
        for _ in 0..copies {
            let handle = if by_handle(kind) { id } else { self.new_entry(kind, id)? };
            self.place(handle, quantity)?;
        }
        done.push(added(&known.name, stack.then_some(quantity), copies));
        Ok(())
    }

    fn listed(&self, reference: &str) -> Result<Listed> {
        let Some(at) = reference.parse::<usize>().ok() else { return gone() };
        let Some((region, ..)) = self.regions().into_iter().find(|(_, start, end)| slot_in(at, *start, *end, 12)) else { return gone() };
        let handle = self.body.u32(at)?;
        if handle == 0 {
            return gone();
        }
        let id = self.item_id(handle);
        let (base, level, affinity) = split(handle & 0xF000_0000, id);
        let item = items().get(&base).cloned().unwrap_or_else(|| Item { name: format!("0x{id:08X}"), ..Item::default() });
        Ok(Listed { at, handle, base, level, affinity, item, region })
    }

    fn change_items(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        for (reference, quantity) in each(changes, "quantities") {
            let found = self.listed(reference)?;
            if found.handle & 0xF000_0000 != GOOD && found.item.category != AMMO {
                bail!("Only the quantity of goods can be changed.");
            }
            let quantity = clamp(quantity, 1, QUANTITY_MAX, "Quantity")?;
            self.body.put32(found.at + 4, quantity)?;
            done.push(format!("{} x{quantity}", found.item.name));
        }
        for (reference, new_level, new_affinity) in upgrades(changes) {
            let found = self.listed(reference)?;
            let Some(entry) = self.handles.get(&found.handle).copied().filter(|_| items().contains_key(&found.base)) else { bail!("{} cannot be upgraded.", found.item.name) };
            let kept = |new: &Value, held: u32| if new.is_null() { held.into() } else { new.clone() };
            let id = join(found.base, &kept(new_level, found.level), &kept(new_affinity, found.affinity))?;
            self.entries[entry].put32(4, id.into())?;
            let (_, level, affinity) = split(WEAPON, id);
            done.push(upgraded(&found.item.name, level, if affinity > 0 { AFFINITIES[affinity as usize] } else { "" }));
        }
        // The entry of a removed weapon stays in the item table: the game cleans it.
        for reference in list(changes, "remove") {
            let found = self.listed(&reference.string())?;
            if found.region == "Key items" {
                bail!("Key items cannot be removed.");
            }
            self.body.set(found.at, &[0; 12])?;
            if found.region.is_empty() { self.count(-1)? } else { self.count_storage(-1)? }
            done.push(format!("{} removed", found.item.name));
        }
        list(changes, "add").iter().try_for_each(|item| self.add(item, done))
    }
}

struct Listed { at: usize, handle: u32, base: u32, level: u32, affinity: u32, item: Item, region: &'static str }

/// The attributes sit before MAGIC.
fn place(distance: usize) -> usize {
    MAGIC - distance
}

pub fn inspect(path: &Path) -> Result {
    let (_, data) = memory(path)?;
    let shown = |index: usize| Slot::read(&data[slot_range(index)]).and_then(|slot| slot.show(index)).ok().flatten();
    let characters: Vec<Value> = (0..SLOTS).filter_map(shown).collect();
    if characters.is_empty() {
        bail!("No Elden Ring character found in this memory.dat.");
    }
    Ok(json!({ "editor": "elden-ring", "characters": characters }))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (path, mut data) = memory(path)?;
    let range = slot_range(clamp_or(changes.key("character"), -1, 0, SLOTS as i64 - 1, "Character")? as usize);
    let mut slot = Slot::read(&data[range.clone()])?;
    let mut done = Vec::new();
    slot.change_fields(changes, &mut done)?;
    slot.change_world(changes.key("panels"), &mut done)?;
    if touches(changes, &ITEM_CHANGES) {
        slot.change_items(changes, &mut done)?;
    }
    let written = slot.write()?;
    Slot::read(&written)?; // the edited slot must still read
    data[range].copy_from_slice(&written);
    write(&path, &data)?;
    Ok(json!({ "written": [files::name_of(&path)], "changes": done }))
}

pub fn catalog() -> Value {
    table().rows().filter(|(category, _)| *category != NAMES_ONLY).map(|(category, rows)| {
        let rows: Value = rows.iter().map(|row| offer(full_id(category, row), row[1].text(), number(row, 2), number(row, 3) != 0)).collect();
        (category.to_string(), rows)
    }).collect::<serde_json::Map<_, _>>().into()
}
