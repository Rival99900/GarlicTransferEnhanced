//! Sekiro: Shadows Die Twice (decrypted PS4 saves, userdata0000 to 0009).
//!
//! Every value has a fixed place in the file. The places come from
//! alfizari/Sekiro-Save-Editor (Apache-2.0) and the flags of the world from
//! ThisIsAkill/soulsave (GPL-3.0); both were checked on real PS4 saves.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::Path;
use std::sync::OnceLock;

const SIZE: usize = 0x10_0000;
/// (key, name, place, bytes, copies in a row, lowest, highest)
type Number = (&'static str, &'static str, usize, usize, usize, i64, i64);
const NUMBERS: [Number; 8] = [
    ("Attack", "Attack Power", 0x3449C, 4, 1, 1, 99),
    ("Vitality", "Maximum vitality", 0x3446C, 4, 3, 1, MOST),
    ("Posture", "Maximum posture", 0x34488, 4, 3, 1, MOST),
    ("Sen", "Sen", 0x344D0, 4, 1, 0, MOST),
    ("Experience", "Skill experience", 0x345B4, 4, 1, 0, MOST),
    ("Emblems", "Spirit Emblems carried at most", 0x3459A, 2, 1, 0, 999),
    ("Journey", "Journey", 0x33F34, 1, 1, 0, 7),
    ("PlayTime", "Play time", 0x33F80, 4, 1, 0, LONGEST),
];
const CYCLES: [&str; 8] = ["First game", "NG+1", "NG+2", "NG+3", "NG+4", "NG+5", "NG+6", "NG+7"];

// The weapons and the outfits have a state each; the inventory points to it.
const STATES: usize = 0x35614;
const STATE: usize = 0x3C;
const STATE_COUNT: usize = 6144;
const KEPT_STATES: usize = 145;
const LINE: usize = 16;
/// The items found at least once: (item, 1).
const FOUND: usize = 0xA1954;
/// Far above any blow, and low enough for the game to compute with.
const ENDURING: i64 = 999_999;
const FOUND_MOST: usize = 0x800;

/// A part of the inventory. Its counters: the highest number, the items, the key items.
struct Part { start: usize, lines: usize, counters: usize, key: bool, storage: bool }
const PARTS: [Part; 3] = [
    Part { start: 0x8F70C, lines: 0x700, counters: 0x8F6FC, key: false, storage: false },
    Part { start: 0x9670C, lines: 0x200, counters: 0x8F6FC, key: true, storage: false },
    Part { start: 0x987A0, lines: 0x900, counters: 0x98790, key: false, storage: true },
];

const GOODS: u32 = 0xB000_0000;
const WEAPON: u32 = 0x8000_0000;

const CONSUMABLES: &str = "Consumables";
const MATERIALS: &str = "Upgrade materials";
const TOOLS: &str = "Prosthetic Tools";
const ARTS: &str = "Combat Arts";
const SKILLS: &str = "Skills";
const ADDED: [&str; 9] = [CONSUMABLES, MATERIALS, TOOLS, ARTS, SKILLS, "Ninjutsu", "Memories", "Attire", "Key items"];
const SINGLE: [&str; 7] = [TOOLS, ARTS, SKILLS, "Ninjutsu", "Memories", "Attire", "Key items"];
/// Prayer Beads and Gourd Seeds are with the key items.
const KEPT_WITH_KEYS: [u32; 3] = [4000, 4400, 9009];

/// The entry of the skill menu that goes with each combat art.
const ART_PAIRS: [(u32, u32); 19] = [(5100, 210_000), (5200, 310_000), (5300, 410_000), (5400, 671_000), (5500, 411_000), (5600, 672_000), (5700, 670_000), (5800, 511_000), (5900, 510_000), (6000, 211_000), (6100, 673_000), (7000, 310_100), (7100, 410_100),
    (7200, 611_100), (7300, 612_100), (7400, 511_100), (7500, 510_100), (7600, 610_100), (7700, 674_000)];
/// The object the Sculptor asks for, which opens each family of tools.
const TOOL_GOODS: [(u32, u32); 12] = [(70_000, 9700), (70_300, 9701), (71_000, 9710), (72_000, 9720), (73_000, 9730), (74_000, 9740), (75_000, 9750), (76_000, 9760), (77_000, 9770), (78_000, 9780), (79_000, 9790), (79_200, 9791)];
/// The item that goes with a skill: medicine, breath, karma.
const SKILL_GOODS: [(u32, u32); 7] = [(640_200, 2470), (640_300, 2471), (640_400, 2472), (650_400, 2475), (660_100, 2480), (660_300, 2481), (680_000, 2420)];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/sekiro/items.json")))
}

/// {panel: [[flag, name, area, place, bit]]}
fn world() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/sekiro/world.json")))
}
const PANELS: [(&str, &str, &str); 4] = [("idols", "Sculptor's Idols", "An idol that is lit can be used for travel."), ("bosses", "Bosses", "On: defeated. Turn one off to fight it again."), ("minibosses", "Mini-bosses", "On: defeated."), ("endings", "Endings", "The endings already reached.")];

fn is_weapon(category: &str) -> bool {
    [TOOLS, ARTS, SKILLS].contains(&category)
}

fn row_of(id: u32, weapon: bool) -> Option<(&'static str, &'static Value)> {
    table().rows().filter(|(category, _)| is_weapon(category) == weapon).find_map(|(category, rows)| rows.iter().find(|row| number(row, 0) == id).map(|row| (category, row)))
}

// ---- The inventory ----

/// A line: `handle | item | quantity | number and order`
#[derive(Clone, Copy)]
struct Line { at: usize, part: usize, handle: u32, id: u32, quantity: u32 }

impl Line {
    fn storage(&self) -> bool { PARTS[self.part].storage }
    fn weapon(&self) -> bool { self.handle & 0xF000_0000 == WEAPON }
    fn row(&self) -> Option<(&'static str, &'static Value)> {
        if self.weapon() { row_of(self.id, true) } else if self.handle & 0xF000_0000 == GOODS { row_of(self.id, false) } else { None }
    }
}

fn lines(data: &[u8]) -> Vec<Line> {
    PARTS.iter().enumerate().flat_map(|(index, part)| (0..part.lines).map(move |line| (index, part.start + line * LINE))).filter_map(|(part, at)| {
        let (handle, item, quantity) = (data.u32(at).ok()?, data.u32(at + 4).ok()?, data.u32(at + 8).ok()?);
        (handle != 0).then_some(Line { at, part, handle, id: item & 0xFF_FFFF, quantity })
    }).collect()
}

fn line(data: &[u8], reference: &str) -> Result<Line> {
    lines(data).into_iter().find(|line| line.at.to_string() == reference).ok_or_else(|| Error::new("This item is no longer in the inventory."))
}

fn owns(data: &[u8], id: u32, weapon: bool) -> bool {
    lines(data).iter().any(|line| line.id == id && line.weapon() == weapon)
}

/// Where the game sorts an item: the same as in the saves, or next to its neighbours.
fn order_of(id: u32, weapon: bool) -> u32 {
    row_of(id, weapon).map_or(if weapon { 800_000 } else { 3000 }, |(_, row)| number(row, 2))
}

/// Puts an item in the first free line of a part, with the number of that line.
fn put(data: &mut [u8], part: usize, handle: u32, item: u32, quantity: i64, order: u32) -> Result<()> {
    let place = &PARTS[part];
    let free = (0..place.lines).find(|line| data.u32(place.start + line * LINE).is_ok_and(|handle| handle == 0)).ok_or_else(|| Error::new(if place.storage { "The storage is full." } else { "The inventory is full." }))?;
    let number = free as u32 + if place.key { 0 } else { 0x100 };
    data.put_all(place.start + free * LINE, &[handle, item, quantity as u32, order << 12 | number])?;
    let (highest, count) = (place.counters, place.counters + if place.key { 8 } else { 4 });
    let (now, held) = (data.u32(highest)?, data.u32(count)?);
    data.put32(highest, now.max(number).into())?;
    data.put32(count, i64::from(held) + 1)?;
    Ok(())
}

fn take(data: &mut [u8], line: Line) -> Result<()> {
    data.put_all(line.at, &[0, u32::MAX, 0, 0])?;
    let place = &PARTS[line.part];
    let count = place.counters + if place.key { 8 } else { 4 };
    let held = data.u32(count)?;
    data.put32(count, i64::from(held.saturating_sub(1)))
}

/// The game keeps the list of what was found once, for its "new" marks.
fn note_found(data: &mut [u8], item: u32) -> Result<()> {
    let count = data.u32(FOUND)? as usize;
    let known = (0..FOUND_MOST).any(|index| data.u32(FOUND + 4 + index * 8).is_ok_and(|found| found == item));
    if known || count >= FOUND_MOST || data.u32(FOUND + 4 + count * 8)? != 0 { return Ok(()); }
    data.put_all(FOUND + 4 + count * 8, &[item, 1])?;
    data.put32(FOUND, count as i64 + 1)
}

fn add_goods(data: &mut [u8], id: u32, quantity: i64, storage: bool, keys: bool) -> Result<i64> {
    let part = if storage { 2 } else { usize::from(keys) };
    if let Some(held) = lines(data).into_iter().find(|line| line.id == id && line.handle & 0xF000_0000 == GOODS && line.storage() == storage) {
        let quantity = if keys && !KEPT_WITH_KEYS.contains(&id) { i64::from(held.quantity) } else { more(held.quantity.into(), quantity) };
        data.put32(held.at + 8, quantity)?;
        return Ok(quantity);
    }
    put(data, part, GOODS | id, 0x4000_0000 | id, quantity, order_of(id, false))?;
    note_found(data, 0x4000_0000 | id)?;
    Ok(quantity)
}

/// A combat art, a tool or a skill: a state, then a line that points to it.
fn add_weapon(data: &mut [u8], id: u32, order: u32) -> Result<()> {
    if owns(data, id, true) { return Ok(()); }
    let state = |index: usize| STATES + index * STATE;
    let last = (0..STATE_COUNT).rev().find(|index| data.u32(state(*index)).is_ok_and(|handle| handle != 0)).map_or(KEPT_STATES, |index| index + 1);
    let free = (last.max(KEPT_STATES)..STATE_COUNT).chain(KEPT_STATES..last).find(|index| data.u32(state(*index)).is_ok_and(|handle| handle == 0)).ok_or_else(|| Error::new("The inventory is full."))?;
    let handle = WEAPON | 0x80_0000 | free as u32;
    data.set(state(free), &[0; STATE])?;
    data.put_all(state(free), &[handle, id, 0, 0, 1])?;
    put(data, 0, handle, id, 1, order)
}

/// Everything that goes with an art, a tool or a skill.
fn learn(data: &mut [u8], id: u32, category: &str) -> Result<()> {
    add_weapon(data, id, order_of(id, true))?;
    match category {
        ARTS => if let Some((_, menu)) = ART_PAIRS.iter().find(|pair| pair.0 == id) { add_weapon(data, *menu, 600_000 + (order_of(id, true) - 950_000))?; },
        TOOLS => {
            if !id.is_multiple_of(1000) { add_weapon(data, id / 100 * 1000, order_of(id, true) - 300_000)?; }
            let family = id / 1000 * 1000;
            for (_, goods) in TOOL_GOODS.iter().filter(|pair| pair.0 == id || pair.0 == family) { add_goods(data, *goods, 1, false, false)?; }
            // An upgrade needs its first tool.
            if id != family { add_weapon(data, family, order_of(family, true))?; }
        }
        _ => if let Some((_, goods)) = SKILL_GOODS.iter().find(|pair| pair.0 == id) { add_goods(data, *goods, 1, false, false)?; },
    }
    Ok(())
}

// ---- What the interface shows ----

fn read(path: &Path) -> Result<Vec<u8>> {
    let data = files::read(path)?;
    if data.len() < SIZE { bail!("{} is not a Sekiro save.", files::name_of(path)); }
    if data[..].u32(0x3446C)? == 0 && data[..].u32(0x8F700)? == 0 { bail!("{} has no character yet.", files::name_of(path)); }
    Ok(data)
}

fn value_of(data: &[u8], number: &Number) -> Result<i64> {
    Ok(match number.3 { 1 => data.byte(number.2)?.into(), 2 => data.u16(number.2)?.into(), _ => data.u32(number.2)?.into() })
}

fn fields(data: &[u8]) -> Result<Vec<Value>> {
    NUMBERS.iter().map(|number| {
        let value = value_of(data, number)?;
        let shown = |group: &str| labeled(field(number.0, value, group, number.5, number.6.max(value)), number.1);
        Ok(match number.0 {
            "PlayTime" => labeled(time_field(number.0, value, "Wolf"), number.1),
            "Journey" if value < 8 => merge(&shown("Wolf"), json!({ "options": CYCLES })),
            "Attack" => noted(shown("Wolf"), "99 is the most the game gives."),
            "Vitality" | "Posture" => noted(shown("Wolf"), "The game can compute it again from the Prayer Necklaces."),
            _ => shown("Wolf"),
        })
    }).collect()
}

fn inventory(data: &[u8]) -> Vec<Value> {
    lines(data).into_iter().filter_map(|line| {
        let (category, row) = line.row()?;
        let stack = [CONSUMABLES, MATERIALS].contains(&category);
        let many = (stack || category == "Key items") && line.quantity != 0;
        Some(json!({ "ref": line.at.to_string(), "id": line.id, "category": category, "name": row[1], "quantity": if many { line.quantity } else { 1 }, "max": if many { QUANTITY_MAX } else { 1 }, "editable": many, "stack": many && stack, "removable": stack && !PARTS[line.part].key,
            "movable": stack && !PARTS[line.part].key, "place": if line.storage() { BOX } else { BAG } }))
    }).collect()
}

fn panels(data: &[u8]) -> Vec<Value> {
    PANELS.iter().map(|(id, title, note)| {
        let lines = crate::js::list(&world().0[*id]).iter().map(|row| {
            let on = data.byte(number(row, 3) as usize).is_ok_and(|byte| byte >> number(row, 4) & 1 == 1);
            let mut entry = toggle(number(row, 0), row[1].text(), on);
            if !row[2].text().is_empty() { entry["group"] = row[2].clone(); }
            entry
        }).collect();
        panel(id, title, lines, note)
    }).collect()
}

fn presets(data: &[u8], fields: &[Value], items: &[Value], panels: &[Value]) -> Vec<Value> {
    let mut found = Vec::new();
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64()).unwrap_or(0);
    let catalog = catalog();
    let missing = |categories: &[&str], wanted: &dyn Fn(u64) -> bool| -> Vec<Value> {
        categories.iter().flat_map(|category| crate::js::list(&catalog[*category]).iter().map(move |entry| (*category, entry))).filter(|(category, entry)| entry["id"].as_u64().is_some_and(|id| wanted(id) && !owns(data, id as u32, is_weapon(category))))
            .map(|(category, entry)| merge(entry, json!({ "category": category, "copies": 1, "quantity": 1 }))).collect()
    };
    if value("Vitality") < ENDURING || value("Posture") < ENDURING {
        found.push(preset("god", "God mode", "heart", "A vitality and a posture no enemy can break.", json!({ "fields": { "Vitality": ENDURING.max(value("Vitality")), "Posture": ENDURING.max(value("Posture")) } })));
    }
    if value("Attack") < 98 { found.push(preset("attack", "Attack Power 98", "sword", "The highest one that counts in the game.", json!({ "fields": { "Attack": 98 } }))); }
    if value("Sen") < MOST { found.push(preset("money", "All the Sen", "soul", "The highest number the game shows.", json!({ "fields": { "Sen": MOST } }))); }
    if value("Experience") < 99_999_999 { found.push(preset("experience", "Skill points", "star", "Enough experience to learn everything.", json!({ "fields": { "Experience": 99_999_999 } }))); }
    let stacks: Map<String, Value> = items.iter().filter(|item| item["stack"] == true).filter_map(|item| {
        let most = if item["place"] == BOX { 999 } else { 99 };
        item["quantity"].as_i64().filter(|now| *now < most).map(|_| (item["ref"].string(), most.into()))
    }).collect();
    if !stacks.is_empty() { found.push(preset("stacks", "Fill every stack", "bag", "99 of each item you carry, 999 of each in storage.", json!({ "quantities": stacks }))); }
    let left: Map<String, Value> = panels.iter().filter(|panel| panel["id"] == "idols").flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect();
    if !left.is_empty() { found.push(preset("explore", "Every Sculptor's Idol", "map", "The whole map open for travel.", json!({ "panels": { "idols": left } }))); }
    for (id, name, note, categories) in [
        ("trophy-tools", "Trophy: Master of the Prosthetic", "Every prosthetic tool and all their upgrades. Also All Prosthetic Tools and Lazuline Upgrade.", &[TOOLS][..]),
        ("trophy-skills", "Trophy: Height of Technique", "Every combat art and every skill.", &[ARTS, SKILLS][..]),
        ("trophy-ninjutsu", "Trophy: All Ninjutsu Techniques", "The three ninjutsu.", &["Ninjutsu"][..]),
    ] {
        let add = missing(categories, &|_| true);
        if !add.is_empty() { found.push(preset(id, name, "trophy", note, json!({ "add": add }))); }
    }
    let beads = missing(&["Key items"], &|id| (4100..=4109).contains(&id));
    if !beads.is_empty() { found.push(preset("trophy-beads", "Trophy: Peak Physical Strength", "trophy", "The ten Prayer Necklaces.", json!({ "add": beads }))); }
    found
}

fn show(path: &Path) -> Result {
    let data = read(path)?;
    let (fields, items, panels) = (fields(&data)?, inventory(&data), panels(&data));
    let presets = presets(&data, &fields, &items, &panels);
    let count = |id: &str| panels.iter().filter(|panel| panel["id"] == id).flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["value"] == 1).count();
    let slot = userdata_number(&files::name_of(path)).unwrap_or(0) + 1;
    Ok(json!({ "id": files::name_of(path), "file": files::name_of(path), "name": "Wolf", "place": format!("Slot {slot}"), "fields": fields, "inventory": items, "canAdd": ADDED, "separateCopies": SINGLE, "panels": panels, "panelsName": "World",
        "places": [place(BAG, "Inventory", 0), place(BOX, "Storage", 0)], "groups": [], "presets": presets, "about": [["Play time", hours(value_of(&data, &NUMBERS[7])?)], ["Bosses defeated", format!("{} of {}", count("bosses"), crate::js::list(&world().0["bosses"]).len())], ["Idols", format!("{} of {}", count("idols"), crate::js::list(&world().0["idols"]).len())]], "warnings": [] }))
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failure) = (Vec::new(), None);
    for file in userdata_files(path)?.into_iter().filter(|file| userdata_number(&files::name_of(file)).is_none_or(|number| number < 10)) {
        match show(&file) {
            Ok(character) => characters.push(character),
            Err(error) => { failure.get_or_insert(error); }
        }
    }
    if characters.is_empty() { return Err(failure.unwrap_or_else(|| Error::new("No Sekiro save in this folder: choose the decrypted save of the game."))); }
    Ok(json!({ "editor": "sekiro", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(ADDED.iter().map(|category| ((*category).into(), crate::js::list(&table().0[*category]).iter().map(|row| offer(number(row, 0), row[1].text(), 0, false)).collect())).collect())
}

// ---- Changes ----

fn change(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        let Some(number) = NUMBERS.iter().find(|number| number.0 == key) else { bail!("Unknown value {key}.") };
        let value = clamp(value, number.5, number.6.max(value_of(data, number)?), number.1)?;
        for copy in 0..number.4 { data.set(number.2 + copy * 4, &(value as u32).to_le_bytes()[..number.3])?; }
        done.push(match key { "PlayTime" => format!("Play time = {}", hours(value)), "Journey" if value < 8 => format!("Journey = {}", CYCLES[value as usize]), _ => format!("{} = {value}", number.1) });
    }
    let stacked = |line: &Line| line.row().filter(|(category, _)| [CONSUMABLES, MATERIALS].contains(category));
    for (at, quantity) in each(changes, "quantities") {
        let line = line(data, at)?;
        let Some((_, row)) = line.row().filter(|(category, _)| line.quantity != 0 && [CONSUMABLES, MATERIALS, "Key items"].contains(category)) else { bail!("The quantity of this item cannot change.") };
        let quantity = clamp(quantity, 0, QUANTITY_MAX, "Quantity")?;
        data.put32(line.at + 8, quantity)?;
        done.push(format!("{} x{quantity}", row[1].text()));
    }
    for (at, to_box) in moves(changes)? {
        let line = line(data, at)?;
        let Some((_, row)) = stacked(&line).filter(|_| !PARTS[line.part].key) else { bail!("This item cannot be stored.") };
        if line.storage() == to_box { continue; }
        add_goods(data, line.id, line.quantity.into(), to_box, false)?;
        take(data, line)?;
        done.push(moved(row[1].text(), to_box, "storage"));
    }
    for at in list(changes, "remove") {
        let line = line(data, &at.string())?;
        let Some((_, row)) = stacked(&line).filter(|_| !PARTS[line.part].key) else { bail!("This item cannot be removed.") };
        take(data, line)?;
        done.push(format!("{} removed", row[1].text()));
    }
    for item in list(changes, "add") {
        let (id, category) = (id(item.key("id"))?, item.key("category").text());
        let Some((_, row)) = row_of(id, is_weapon(category)).filter(|(known, _)| *known == category) else { bail!("Unknown item {id}.") };
        let name = row[1].text();
        if is_weapon(category) {
            learn(data, id, category)?;
            done.push(format!("{name} learned"));
            continue;
        }
        let stack = [CONSUMABLES, MATERIALS].contains(&category);
        let keys = !stack && category != "Ninjutsu" || KEPT_WITH_KEYS.contains(&id);
        let quantity = if stack { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")? } else { 1 };
        let held = add_goods(data, id, quantity, stack && !keys && item.key("to").text() == BOX, keys)?;
        done.push(if stack { format!("{name} x{held}") } else { format!("{name} added") });
    }
    for (panel, _, _) in PANELS {
        for (flag, value) in each(changes.key("panels"), panel) {
            let Some(row) = crate::js::list(&world().0[panel]).iter().find(|row| number(row, 0).to_string() == flag) else { bail!("Unknown entry {flag}.") };
            let (at, bit) = (number(row, 3) as usize, 1u8 << number(row, 4));
            let byte = data.byte(at)?;
            data.set(at, &[if on(value) { byte | bit } else { byte & !bit }])?;
            done.push(format!("{}: {}", row[1].text(), yes(on(value))));
        }
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(userdata_files(path)?, changes)?;
    let original = read(&file)?;
    let (mut data, mut done, mut written) = (original.clone(), Vec::new(), Vec::new());
    change(&mut data, changes, &mut done)?;
    write_with_twin(&file, &original, &data, &mut written)?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Folder(PathBuf);
    impl Folder {
        /// A save made here: no save of a player is kept with the sources.
        fn new(name: &str) -> Self {
            let mut data = vec![0u8; SIZE];
            for copy in 0..3 { data.put32(0x3446C + copy * 4, 320).unwrap(); data.put32(0x34488 + copy * 4, 300).unwrap(); }
            data.put32(0x3449C, 1).unwrap();
            data.put_all(PARTS[0].start, &[GOODS | 3020, 0x4000_0000 | 3020, 3, 1020 << 12 | 0x100]).unwrap();
            data.put_all(PARTS[0].counters, &[0x100, 1, 0]).unwrap();
            data.put_all(FOUND, &[1, 0x4000_0000 | 3020, 1]).unwrap();
            let folder = std::env::temp_dir().join(format!("gte-sekiro-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            for file in ["userdata0000", "backup0000"] { std::fs::write(folder.join(file), &data).unwrap(); }
            std::fs::write(folder.join("userdata0001"), vec![0u8; SIZE]).unwrap();
            Self(folder)
        }
        fn change(&self, mut changes: Value) -> Result { changes["character"] = "userdata0000".into(); apply(&self.0, &changes) }
        fn data(&self) -> Vec<u8> { std::fs::read(self.0.join("userdata0000")).unwrap() }
        fn has(&self, name: &str) -> Vec<Value> { inventory(&self.data()).into_iter().filter(|item| item["name"] == name).collect() }
    }
    impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn values_items_and_idols() {
        let save = Folder::new("values");
        assert_eq!(inspect(&save.0).unwrap()["characters"].as_array().unwrap().len(), 1);
        let pellet = save.has("Pellet")[0]["ref"].string();
        let result = save.change(json!({ "fields": { "Attack": 98, "Vitality": 5000, "Sen": 77 }, "quantities": { pellet: 50 }, "panels": { "idols": { "11110000": 1 }, "bosses": { "9301": 1 } } })).unwrap();
        assert_eq!(result["written"], json!(["userdata0000", "backup0000"]));
        let data = save.data();
        assert_eq!((data[..].u32(0x3449C).unwrap(), data[..].u32(0x34474).unwrap(), data[..].u32(0x344D0).unwrap(), data[5175], data[1242]), (98, 5000, 77, 0x80, 4));
        assert_eq!(save.has("Pellet")[0]["quantity"], 50);
    }

    #[test]
    fn arts_tools_and_places() {
        let save = Folder::new("arts");
        save.change(json!({ "add": [{ "id": 5200, "category": ARTS }, { "id": 70_100, "category": TOOLS }, { "id": 3000, "category": CONSUMABLES, "quantity": 9 }, { "id": 4000, "category": MATERIALS, "quantity": 4 }, { "id": 2100, "category": "Ninjutsu" }] })).unwrap();
        let data = save.data();
        for (id, weapon) in [(5200, true), (310_000, true), (70_100, true), (701_000, true), (70_000, true), (9700, false), (2100, false)] { assert!(owns(&data, id, weapon), "{id}"); }
        // Each line has the number of its place, and the counters follow.
        for line in lines(&data) { let part = &PARTS[line.part]; assert_eq!(data[..].u32(line.at + 12).unwrap() & 0xFFF, ((line.at - part.start) / LINE) as u32 + if part.key { 0 } else { 0x100 }); }
        assert_eq!((data[..].u32(0x8F6FC).unwrap(), data[..].u32(0x8F700).unwrap(), data[..].u32(0x8F704).unwrap()), (0x108, 9, 1));
        // A state is where its handle says.
        let art = lines(&data).into_iter().find(|line| line.id == 5200).unwrap();
        assert_eq!(data[..].u32(STATES + (art.handle & 0xFFFF) as usize * STATE + 4).unwrap(), 5200);
        save.change(json!({ "move": { save.has("Pellet")[0]["ref"].text(): BOX } })).unwrap();
        assert_eq!((save.has("Pellet").len(), save.has("Pellet")[0]["place"].clone()), (1, json!(BOX)));
        let again = save.data();
        assert_eq!((again[..].u32(0x8F700).unwrap(), again[..].u32(0x98794).unwrap()), (8, 1));
    }
}
