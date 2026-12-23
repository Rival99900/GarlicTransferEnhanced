//! Dark Souls II: Scholar of the First Sin (PS4 save, also played on PS5).
//!
//! Character offsets from alfizari's Dark Souls 2 Save Editor
//! (https://github.com/alfizari/Dark-Souls-2-Save-Editor-PS4-PC, MIT),
//! rewritten. Item names and bonfires from the DS2S-META project (MIT, Nordgaren and pseudostripy).
//!
//! A decrypted PS4 save holds userdata0001 to userdata0010 (one character
//! each, with its inventory), userdata0011 to userdata0020 (the world of the
//! same character), userdata0021 (a copy of the game's own tables) and a
//! backupNNNN copy of some of them. An edit can write several of these files:
//! they only work together, so the interface names every file to put back, and
//! warns when the character and its world come from two different exports.
//!
//!   - The attributes: every value stays in the game's range (a 20000 is
//!     refused by the game), the level follows them, and the copies in the
//!     world file and in backupNNNN change too.
//!   - The maximum HP, stamina, equip load and defenses, the uses of a spell
//!     after a rest and what the rings do are not in the character: the game
//!     computes them with its own tables. The copy in userdata0021 does not
//!     count: changed there, even with a newer version, nothing moves in game.
//!   - The item box: the same list as the inventory, with a mark (byte 5 of the
//!     slot is 1). A stack stops at 99 there; the game itself cuts a bigger one
//!     in stacks of 99 when it leaves the box.
//!   - The worn items are named by their ID only.
//!   - Bonfires: the world file keeps the sorted bonfire IDs, then one byte
//!     for each: 0 (never lit) or 2 x intensity - 1.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const NAME: usize = 960;
const SOULS: usize = 60;
const NG: usize = 1028;
const LEVEL: usize = 0x38;
/// The nine attributes, as the game stores them from here, two bytes each.
const STATS: usize = 0x20;
const STAT_NAMES: [&str; 9] = ["Vigor", "Endurance", "Vitality", "Attunement", "Strength", "Dexterity", "Intelligence", "Faith", "Adaptability"];
const LEVEL_BASE: i64 = 53; // level = sum of the attributes - 53 (the backup of a Warrior: 65 - 53 = 12)
/// Where the character was when the file was written: area, then block (19, 10: m10_19).
const CHARACTER_MAP: usize = 0x3BE;
const WORLD_MAP: usize = 0x22;
const INVENTORY: (usize, usize) = (0x1E2C, 0x10E1C);
const KEYS: (usize, usize) = (0x10E30, 0x11DF0);
const SLOT_SIZE: u64 = 111_292;
const IN_BOX: usize = 5;
const BOX_MOST: i64 = 99;
const STORAGE: &str = "item box";
/// IDs of the worn weapons, armor, arrows and rings, then of the quick items.
const WORN: std::ops::Range<usize> = 0x18C..0x1DC;
const QUICK: std::ops::Range<usize> = 0x1DC..0x204;
const WORN_ARMOR: u32 = 10_000_000; // more in the inventory than among the worn items
const GROUPS: [&[&str]; 5] = [&["Weapons"], &["Armor"], &["Rings"], &["Spells"], &["Goods", "Arrows and bolts", "Upgrade materials"]];
const STACKABLE: [&str; 6] = ["Goods", "Arrows and bolts", "Spells", "Upgrade materials", "Key items", "Gestures"];
const INFUSIONS: [&str; 10] = ["None", "Fire", "Magic", "Lightning", "Dark", "Poison", "Bleed", "Raw", "Enchanted", "Mundane"];
const RING_DURABILITY: f32 = 120.0;

const BONFIRE_IDS: [u16; 4] = [2650, 4650, 10655, 10660];
const BONFIRES: usize = 256; // IDs of two bytes, then the levels
const BONFIRE_MAX: i64 = 99;

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(include_str!("../../data/save-editors/dark-souls-2/items.json")))
}

/// [ID, area, name]
fn bonfires() -> &'static [Value] {
    static TABLE: OnceLock<Table> = OnceLock::new();
    crate::js::list(&TABLE.get_or_init(|| Table::new(include_str!("../../data/save-editors/dark-souls-2/bonfires.json"))).0["bonfires"])
}

fn items() -> &'static Items {
    static ITEMS: OnceLock<Items> = OnceLock::new();
    ITEMS.get_or_init(|| table().rows().flat_map(|(category, rows)| rows.iter().map(move |row| {
        (number(row, 0), Item { infusable: category == "Weapons", ..row_item(category, row) })
    })).collect())
}

fn stackable(category: &str) -> bool {
    STACKABLE.contains(&category)
}

fn durability(id: u32) -> f32 {
    let row = table().rows().flat_map(|(_, rows)| rows).find(|row| number(row, 0) == id);
    row.and_then(|row| row.get(3)).and_then(Value::as_f64).map_or(RING_DURABILITY, |value| value as f32)
}

// ---- The files of a character ----

fn slot_files(path: &Path) -> Result<Vec<PathBuf>> {
    let slot = |file: &PathBuf| userdata_number(&files::name_of(file)).is_some_and(|number| (1..=10).contains(&number));
    Ok(userdata_files(path)?.into_iter().filter(|file| slot(file) && files::stat(file).is_some_and(|stat| stat.len() == SLOT_SIZE)).collect())
}

fn world_file(file: &Path) -> PathBuf {
    let number = userdata_number(&files::name_of(file)).unwrap_or(0);
    file.with_file_name(format!("userdata{:04}", number + 10))
}

/// "Iron Keep / Belfry Sol": the areas of a map number.
fn area(map: [u8; 2]) -> Option<String> {
    if ![10, 20, 50].contains(&map[1]) {
        return None;
    }
    let mut names: Vec<&str> = Vec::new();
    for bonfire in bonfires().iter().filter(|bonfire| number(bonfire, 0) / 1000 == u32::from(map[0])) {
        if !names.contains(&bonfire[1].text()) {
            names.push(bonfire[1].text());
        }
    }
    Some(names.join(" / ")).filter(|names| !names.is_empty())
}

/// The game writes the character and its world together: two different areas
/// mean that one of the files comes from another export. A bonfire lit where
/// the character is proves the contrary.
fn other_export(character: &[u8], file: &Path) -> Option<Value> {
    let world = world_file(file);
    let map: [u8; 2] = character.at(CHARACTER_MAP).ok()?;
    let data = files::read(&world).ok()?;
    let (mine, its) = (area(map)?, area(data.at(WORLD_MAP).ok()?)?);
    let lit_here = Bonfires::find(&data).is_some_and(|bonfires| bonfires.ids.iter().enumerate()
        .any(|(index, id)| id / 1000 == u16::from(map[0]) && data.byte(bonfires.levels + index).is_ok_and(|level| level > 0)));
    (mine != its && !lit_here).then(|| json!({ "character": files::name_of(file), "characterArea": mine, "world": files::name_of(&world), "worldArea": its }))
}

// ---- Bonfires ----

struct Bonfires { ids: Vec<u16>, levels: usize }

impl Bonfires {
    fn find(world: &[u8]) -> Option<Self> {
        let start = find(world, &BONFIRE_IDS.iter().flat_map(|id| id.to_le_bytes()).collect::<Vec<_>>(), 0)?;
        let ids = (0..BONFIRES).map_while(|index| world.u16(start + index * 2).ok().filter(|id| *id != 0)).collect();
        Some(Self { ids, levels: start + BONFIRES * 2 })
    }

    fn panel(&self, world: &[u8], file: &str) -> Result {
        let entries = self.ids.iter().enumerate().map(|(index, id)| {
            let known = bonfires().iter().find(|bonfire| number(bonfire, 0) == u32::from(*id));
            let name = known.map_or_else(|| format!("Bonfire {id}"), |known| known[2].string());
            let level = u32::from(world.byte(self.levels + index)?).div_ceil(2);
            Ok(grouped(entry(id, &name, level, 0, BONFIRE_MAX), known.map_or("Other", |known| known[1].text())))
        }).collect::<Result<Vec<_>>>()?;
        Ok(kept_in(panel("bonfires", "Bonfires", entries, "Intensity of each bonfire: 0 is not found yet, 1 is lit, each Bonfire Ascetic adds 1. Any value from 1 lets you travel there."), file))
    }
}

fn grouped(mut entry: Value, group: &str) -> Value {
    entry["group"] = group.into();
    entry
}

/// The file a panel is written in, when it is not the one of the character.
fn kept_in(mut panel: Value, file: &str) -> Value {
    panel["file"] = file.into();
    panel
}

// ---- A character ----

fn read_stats(data: &[u8]) -> Result<Vec<u16>> {
    (0..STAT_NAMES.len()).map(|index| data.u16(STATS + index * 2)).collect()
}

/// The first copy of each worn or quick item: (place, quick item).
fn worn_items(data: &[u8]) -> Result<Vec<(usize, bool)>> {
    let mut found: Vec<(usize, bool)> = Vec::new();
    for (range, quick) in [(WORN, false), (QUICK, true)] {
        for at in range.step_by(4) {
            let id = data.u32(at)?;
            let same = |slot: &usize| data.u32(*slot).is_ok_and(|held| held != 0 && (held == id || held == id.wrapping_add(WORN_ARMOR) && items().get(&held).is_some_and(|item| item.category == "Armor")));
            if let Some(slot) = (INVENTORY.0..INVENTORY.1).step_by(16).filter(|slot| data[slot + IN_BOX] == 0).find(same) {
                if !found.iter().any(|(at, _)| *at == slot) {
                    found.push((slot, quick));
                }
            }
        }
    }
    Ok(found)
}

fn show(file: &Path, data: &[u8]) -> Result<Option<Value>> {
    let name = name_at(data, NAME)?;
    if name.is_empty() || !printable(&name) {
        return Ok(None);
    }
    let stats = read_stats(data)?;
    let mut fields = vec![field("Name", name.clone(), "Character", 1, 16), field("Souls", data.u32(SOULS)?, "Character", 0, 999_999_999),
        labeled(field("NG+", data.u16(NG)?, "Character", 0, 8), "New Game+")];
    fields.extend(STAT_NAMES.iter().zip(&stats).map(|(key, value)| field(key, *value, "Attributes", 1, 99)));
    fields.push(noted(level(data.u32(LEVEL)?, 838, LEVEL_BASE), "Follows the attributes (sum - 53). The game computes the maximum HP, stamina, equip load and defenses from them too: a save cannot change those."));
    let mut warnings = Vec::new();
    if !stats.iter().all(|value| (1..=99).contains(value)) {
        warnings.push("Some attributes are above 99: the game does not accept them, so it keeps its own copy. Set them between 1 and 99.".to_string());
    }
    let mut panels = Vec::new();
    let world_file = world_file(file);
    if let Ok(world) = files::read(&world_file) {
        if let Some(bonfires) = Bonfires::find(&world) {
            panels.push(bonfires.panel(&world, &files::name_of(&world_file))?);
        }
    }
    let mut inventory = Vec::new();
    let worn = worn_items(data)?;
    for at in [INVENTORY, KEYS].into_iter().flat_map(|(start, end)| (start..end).step_by(16)) {
        let id = data.u32(at)?;
        if id == 0 {
            continue;
        }
        let known = items().get(&id).cloned().unwrap_or_else(|| Item { name: format!("Unknown item 0x{id:08X}"), category: "Other".into(), ..Item::default() });
        // Weapons, armor and rings keep their durability (a float) where goods keep a count.
        let stack = stackable(&known.category);
        let mut item = json!({ "ref": at.to_string(), "id": id, "name": known.name, "category": known.category, "quantity": if stack { data.u32(at + 8)? } else { 1 },
            "max": if stack { QUANTITY_MAX } else { 1 }, "editable": stack, "removable": true, "place": BAG,
            "movable": at < INVENTORY.1, "replaceable": GROUPS.iter().any(|group| group.contains(&known.category.as_str())) });
        if kept(&known.name) {
            item["movable"] = false.into();
            item["replaceable"] = false.into();
        }
        if data[at + IN_BOX] == 1 && at < INVENTORY.1 {
            item["place"] = BOX.into();
            item["where"] = "Item box".into();
            if stack {
                item["max"] = BOX_MOST.max(data.u32(at + 8)?.into()).into();
            }
        }
        if let Some((_, quick)) = worn.iter().find(|(slot, _)| *slot == at) {
            item["worn"] = true.into();
            item["note"] = if *quick { "Quick item" } else { "Worn" }.into();
            for action in ["removable", "movable", "replaceable"] {
                item[action] = false.into();
            }
        }
        if !stack && known.category != "Rings" {
            item["durability"] = (data.f32(at + 8)?.max(0.0) as i64).into();
            item["durabilityMax"] = (durability(id) as i64).into();
        }
        if ["Weapons", "Armor"].contains(&known.category.as_str()) && known.highest > 0 {
            item["level"] = data.byte(at + 12)?.into();
            item["levelMax"] = known.highest.into();
        }
        if known.infusable {
            item["infusion"] = data.byte(at + 13)?.into();
        }
        inventory.push(item);
    }
    let other_export = other_export(data, file);
    let file = files::name_of(file);
    Ok(Some(json!({ "id": file, "file": file, "name": name, "fields": fields, "inventory": inventory, "warnings": warnings, "stackLimit": BOX_MOST, "canAdd": table().categories(),
        "infusions": INFUSIONS, "separateCopies": ["Weapons", "Armor", "Rings", "Spells", "Gestures"], "panels": panels, "otherExport": other_export,
        "places": [place(BAG, "Inventory", (INVENTORY.1 - INVENTORY.0) / 16), place(BOX, "Item box", 0)], "groups": GROUPS })))
}

pub fn inspect(path: &Path) -> Result {
    let mut characters = Vec::new();
    for file in slot_files(path)? {
        characters.extend(show(&file, &files::read(&file)?)?);
    }
    if characters.is_empty() {
        bail!("No Dark Souls II character found: choose the decrypted save folder (userdata files).");
    }
    Ok(json!({ "editor": "dark-souls-2", "characters": characters }))
}

// ---- Changes ----

/// Copies of the attributes in the world file of the same character: nine
/// values of 1 to 99, two more values, then the character name.
fn stat_copies(world: &[u8], name: &str) -> Vec<usize> {
    let pattern = [utf16(name), vec![0, 0]].concat();
    let (mut found, mut start) = (Vec::new(), 0);
    while let Some(index) = find(world, &pattern, start) {
        start = index + 1;
        if index >= 22 && (0..9).all(|stat| world.u16(index - 22 + stat * 2).is_ok_and(|value| (1..=99).contains(&value))) {
            found.push(index - 22);
        }
    }
    found
}

/// The 16 bytes of an item chosen in the catalog, and what it is.
fn wanted(item: &Value, quantity: i64) -> Result<([u8; 16], &'static Item)> {
    let id = id(item.key("id"))?;
    let known = items().get(&id).ok_or_else(|| Error::new(format!("Unknown item {id}.")))?;
    let mut slot = [0u8; 16];
    slot.put32(0, id.into())?;
    if stackable(&known.category) {
        slot.put32(8, quantity)?;
    } else {
        slot.set(8, &durability(id).to_le_bytes())?;
        slot[12] = clamp_or(item.key("level"), 0, 0, known.highest.into(), "Upgrade")? as u8;
        if known.infusable {
            slot[13] = clamp_or(item.key("infusion"), 0, 0, INFUSIONS.len() as i64 - 1, "Infusion")? as u8;
        }
    }
    Ok((slot, known))
}

/// The stack of an item in a place, if there is one.
fn stack_of(data: &[u8], (start, end): (usize, usize), id: u32, in_box: bool) -> Option<usize> {
    (start..end).step_by(16).find(|at| data.u32(*at).is_ok_and(|held| held == id) && (data[at + IN_BOX] == 1) == in_box)
}

fn free_slot(data: &[u8], (start, end): (usize, usize)) -> Result<usize> {
    (start..end).step_by(16).find(|at| data.u32(*at).is_ok_and(|id| id == 0)).ok_or_else(|| Error::new("The inventory and the item box are full: they share the same slots."))
}

fn add(data: &mut [u8], item: &Value, done: &mut Vec<String>) -> Result<()> {
    let quantity = clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?;
    let copies = clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
    let (mut slot, known) = wanted(item, quantity)?;
    let id = slot.u32(0)?;
    let (list, stack) = (if known.category == "Key items" { KEYS } else { INVENTORY }, stackable(&known.category));
    let to_box = item.key("to").text() == BOX && list == INVENTORY;
    let quantity = if to_box && stack { quantity.min(BOX_MOST) } else { quantity };
    let place = if to_box { " in the item box" } else { "" };
    if let Some(at) = stack_of(data, list, id, to_box).filter(|_| stack && !(known.category == "Spells" && copies > 1)) {
        let held = i64::from(data.u32(at + 8)?);
        let quantity = if to_box { held.max((held + quantity).min(BOX_MOST)) } else { more(held, quantity) };
        data.put32(at + 8, quantity)?;
        done.push(format!("{} x{quantity}{place}", known.name));
        return Ok(());
    }
    if stack {
        slot.put32(8, quantity)?;
    }
    slot[IN_BOX] = u8::from(to_box);
    for _ in 0..copies {
        let free = free_slot(data, list)?;
        data.set(free, &slot)?;
    }
    done.push(format!("{}{place}", added(&known.name, stack.then_some(quantity), copies)));
    Ok(())
}

/// The item box and the inventory share their slots: only the mark changes,
/// and a stack joins the one that is already there.
fn move_item(data: &mut [u8], at: usize, item: &Item, to_box: bool, done: &mut Vec<String>) -> Result<()> {
    if at >= INVENTORY.1 {
        bail!("{} cannot go in the item box.", item.name);
    }
    if (data[at + IN_BOX] == 1) == to_box {
        return Ok(());
    }
    let stack = stackable(&item.category) && item.category != "Spells";
    let id = data.u32(at)?;
    let other = stack_of(data, INVENTORY, id, to_box).filter(|_| stack);
    let quantity = i64::from(data.u32(at + 8)?);
    let held = other.map_or(Ok(0), |at| data.u32(at + 8))?.into();
    let Some(part) = fitting(&item.name, quantity, held, if to_box && stack { BOX_MOST } else { i64::MAX }, done) else { return Ok(()) };
    match other {
        Some(other) => {
            data.put32(other + 8, held + part)?;
            if part < quantity { data.put32(at + 8, quantity - part)? } else { data.set(at, &[0; 16])? }
        }
        None if part < quantity => {
            let mut slot = data.at::<16>(at)?;
            slot.put32(8, part)?;
            slot[IN_BOX] = u8::from(to_box);
            data.put32(at + 8, quantity - part)?;
            let free = free_slot(data, INVENTORY)?;
            data.set(free, &slot)?;
        }
        None => data[at + IN_BOX] = u8::from(to_box),
    }
    done.push(moved(&item.name, to_box, STORAGE));
    Ok(())
}

fn change_items(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let at = |data: &[u8], reference: &str| -> Result<(usize, Item)> {
        let listed = |at: &usize| [INVENTORY, KEYS].iter().any(|(start, end)| slot_in(*at, *start, *end, 16));
        let Some(at) = reference.parse().ok().filter(listed) else { return gone() };
        let id = data.u32(at)?;
        if id == 0 {
            return gone();
        }
        Ok((at, items().get(&id).cloned().unwrap_or_else(|| Item { name: format!("0x{id:08X}"), category: "Other".into(), ..Item::default() })))
    };
    for (reference, quantity) in each(changes, "quantities") {
        let (at, item) = at(data, reference)?;
        if !stackable(&item.category) {
            bail!("This item has no quantity to change.");
        }
        let mut quantity = clamp(quantity, 1, QUANTITY_MAX, "Quantity")?;
        if data[at + IN_BOX] == 1 {
            quantity = quantity.min(BOX_MOST);
        }
        data.put32(at + 8, quantity)?;
        done.push(format!("{} x{quantity}", item.name));
    }
    for (reference, level) in each(changes, "levels") {
        let (at, item) = at(data, reference)?;
        let level = clamp(level, 0, item.highest.into(), &format!("Upgrade of {}", item.name))?;
        data.set(at + 12, &[level as u8])?;
        done.push(format!("{} +{level}", item.name));
    }
    for (reference, infusion) in each(changes, "infusions") {
        let (at, item) = at(data, reference)?;
        if !item.infusable {
            bail!("Only weapons can be infused.");
        }
        let infusion = clamp(infusion, 0, INFUSIONS.len() as i64 - 1, "Infusion")?;
        data.set(at + 13, &[infusion as u8])?;
        done.push(format!("{}: {} infusion", item.name, INFUSIONS[infusion as usize]));
    }
    for (reference, new) in each(changes, "replace") {
        let (at, item) = at(data, reference)?;
        if worn_items(data)?.iter().any(|(slot, _)| *slot == at) {
            return worn(&item.name);
        }
        let quantity = data.u32(at + 8)?.into();
        let (mut slot, known) = wanted(new, quantity)?;
        check_group(&GROUPS, (&item.name, &item.category), (&known.name, &known.category))?;
        slot[IN_BOX] = data[at + IN_BOX];
        data.set(at, &slot)?;
        done.push(replaced(&item.name, &known.name));
    }
    for reference in list(changes, "repair") {
        let (at, item) = at(data, &reference.string())?;
        if !stackable(&item.category) {
            let whole = durability(data.u32(at)?).max(data.f32(at + 8)?);
            data.set(at + 8, &whole.to_le_bytes())?;
            done.push(format!("{} repaired", item.name));
        }
    }
    for (reference, to_box) in moves(changes)? {
        let (at, item) = at(data, reference)?;
        if to_box && kept(&item.name) {
            bail!("{} stays with the character: the game never stores it.", item.name);
        }
        if worn_items(data)?.iter().any(|(slot, _)| *slot == at) {
            return worn(&item.name);
        }
        move_item(data, at, &item, to_box, done)?;
    }
    for reference in list(changes, "remove") {
        let (at, item) = at(data, &reference.string())?;
        if worn_items(data)?.iter().any(|(slot, _)| *slot == at) {
            return worn(&item.name);
        }
        data.set(at, &[0; 16])?;
        done.push(format!("{} removed", item.name));
    }
    list(changes, "add").iter().try_for_each(|item| add(data, item, done))
}

/// The world file before and after the bonfires changed.
fn change_bonfires(file: &Path, panels: &Value, done: &mut Vec<String>) -> Result<(Vec<u8>, Vec<u8>)> {
    let original = files::read(world_file(file))?;
    let mut world = original.clone();
    let found = Bonfires::find(&world).ok_or_else(|| Error::new("The bonfires of this character were not found."))?;
    for (key, value) in each(panels, "bonfires") {
        let Some(index) = found.ids.iter().position(|id| id.to_string() == key) else { bail!("Unknown bonfire {key}.") };
        let known = bonfires().iter().find(|bonfire| bonfire[0].string() == key);
        let name = known.map_or_else(|| format!("Bonfire {key}"), |known| known[2].string());
        let level = clamp(value, 0, BONFIRE_MAX, &name)?;
        world.set(found.levels + index, &[(level * 2 - 1).max(0) as u8])?;
        done.push(format!("{name}: intensity {level}"));
    }
    Ok((original, world))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(slot_files(path)?, changes)?;
    let original = files::read(&file)?;
    let mut data = original.clone();
    let name = name_at(&data, NAME)?;
    let mut stats = read_stats(&data)?;
    let above = stats.iter().any(|value| *value > 99);
    let (mut done, mut written, mut stats_changed) = (Vec::new(), Vec::new(), false);
    let panels = changes.key("panels");
    for (key, value) in each(changes, "fields") {
        if let Some(index) = STAT_NAMES.iter().position(|name| *name == key) {
            stats[index] = clamp(value, 1, 99, key)? as u16;
            stats_changed = true;
            done.push(format!("{key} = {}", stats[index]));
            continue;
        }
        match key {
            "Name" => {
                let (name, bytes) = new_name(value, 16, 32)?;
                data.set(NAME, &bytes)?;
                done.push(format!("Name = {name}"));
            }
            "Souls" => {
                let souls = clamp(value, 0, 999_999_999, key)?;
                data.put32(SOULS, souls)?;
                done.push(format!("Souls = {souls}"));
            }
            "NG+" => {
                let round = clamp(value, 0, 8, "New Game+")?;
                data.put16(NG, round)?;
                done.push(format!("New Game+ = {round}"));
            }
            _ => {}
        }
    }
    if stats_changed || above {
        for (index, value) in stats.iter_mut().enumerate() {
            *value = (*value).clamp(1, 99);
            data.put16(STATS + index * 2, i64::from(*value))?;
        }
        let level = (stats.iter().map(|value| i64::from(*value)).sum::<i64>() - LEVEL_BASE).max(1);
        data.put32(LEVEL, level)?;
        done.push(format!("Level = {level}"));
    }
    change_items(&mut data, changes, &mut done)?;

    // Everything is checked before the first file is written.
    let world = if touches(panels, &["bonfires"]) { Some(change_bonfires(&file, panels, &mut done)?) } else { None };
    if let Some((original, world)) = world {
        write_with_twin(&world_file(&file), &original, &world, &mut written)?;
    }
    write_with_twin(&file, &original, &data, &mut written)?;
    // The attribute copies in the world file of this character (userdata00NN+10).
    // A world from another export stays as it is: it must not go back.
    let stats_changed = stats_changed && other_export(&original, &file).is_none();
    let world = world_file(&file);
    for target in [backup_twin(&world), Some(world)].into_iter().flatten().rev().filter(|target| stats_changed && files::is_file(target)) {
        let mut blob = files::read(&target)?;
        let copies = stat_copies(&blob, &name);
        for at in &copies {
            for (index, value) in stats.iter().enumerate() {
                blob.put16(at + index * 2, i64::from(*value))?;
            }
        }
        if !copies.is_empty() {
            write(&target, &blob)?;
            if !written.contains(&files::name_of(&target)) {
                written.push(files::name_of(&target));
            }
        }
    }
    Ok(json!({ "written": written, "changes": done }))
}

pub fn catalog() -> Value {
    let rows = |rows: &[Value]| -> Value { rows.iter().map(|row| {
        let mut offer = offer(row[0].clone(), row[1].text(), 0, false);
        if row.get(2).is_some() {
            offer["levelMax"] = row[2].clone();
        }
        offer
    }).collect() };
    table().rows().map(|(category, list)| (category.to_string(), rows(list))).collect::<serde_json::Map<_, _>>().into()
}
