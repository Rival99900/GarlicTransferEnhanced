//! Resident Evil 4, the 2005 game (savegame00.sav): twenty slots in one file,
//! with Separate Ways.
//!
//! The slots, their two checksums and the tables of items come from
//! RE4OGCabbyCodes (SirCabby) and UniversalSaveEditor (DanCarrillo11), made for
//! the PC. The PS4 file is the same. A new item takes a free place of the attaché
//! case, like in the game: a line keeps the middle of the item, in half cells.
use super::*;
use std::sync::OnceLock;

pub const FILE: &str = "savegame00.sav";
const SIZE: usize = 0xFFAA0;
const SLOTS: usize = 0x1EE8;
const SLOT: usize = 0xCAFC;
const VERSION: u32 = 0x402;
const DIFFICULTY: [usize; 2] = [0x3520, 0x3D];
const DIFFICULTIES: [(&str, u8); 4] = [("Very Easy", 1), ("Easy", 3), ("Normal", 5), ("Professional", 6)];
const ITEMS: usize = 0x373C;
/// The lines a new item can take. The game reads more of them.
const LINES: usize = 128;
const LINE: usize = 12;
const EMPTY: [u8; LINE] = [0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/// The attaché cases are objects: the largest one held is the one in use.
const CASES: [(u32, &str, i64, i64); 4] = [(124, "Small (10 x 6)", 10, 6), (125, "Medium (11 x 7)", 11, 7), (126, "Large (12 x 8)", 12, 8), (127, "Extra large (15 x 8)", 15, 8)];
const UPGRADES: [&str; 4] = ["Firepower", "Firing speed", "Reload speed", "Capacity"];
const OFFERED: [&str; 7] = ["Weapons", "Throwables", "Attachments", "Ammo", "Healing", "Key items", "Treasures"];
/// Health is kept on two bytes: this leaves room for what the herbs add.
const TOUGH: i64 = 30_000;
/// What only Ada carries, in Separate Ways and Assignment Ada.
const OF_ADA: [u32; 13] = [71, 82, 83, 262, 263, 264, 265, 266, 267, 268, 269, 270, 271];
/// The magazine is kept on thirteen bits.
const ROUNDS_MOST: i64 = 0x1FFF;

const NUMBERS: [Number; 13] = [
    stat("Pesetas", "Pesetas", "Game", 0x4C, Size::Word, 99_999_999, ""),
    stat("PlayTime", "Play time", "Game", 0x38, Size::Time, 0, ""),
    stat("Saves", "Times saved", "Game", 0x40, Size::Short, 999, ""),
    stat("Rounds", "Round", "Game", 0x42, Size::Short, 99, "1 for the first game, 2 for the next one with the same weapons."),
    stat("Health", "Health", "Health", 0x58, Size::Short, TOUGH, ""),
    stat("HealthMax", "Full health", "Health", 0x5A, Size::Short, TOUGH, "2,400 with every yellow herb."),
    stat("AshleyHealth", "Ashley's health", "Health", 0x5C, Size::Short, TOUGH, ""),
    stat("AshleyHealthMax", "Ashley's full health", "Health", 0x5E, Size::Short, TOUGH, "1,200 with every yellow herb."),
    stat("Continues", "Continues", "Records", 0x3506, Size::Short, 9999, ""),
    stat("Kills", "Enemies killed", "Records", 0x350C, Size::Word, 999_999, ""),
    stat("Hits", "Shots that hit", "Records", 0x3514, Size::Word, 999_999, ""),
    stat("Shots", "Shots fired", "Records", 0x351C, Size::Word, 999_999, ""),
    stat("ChapterKills", "Enemies killed in this chapter", "Records", 0x3508, Size::Word, 999_999, ""),
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil-classics/re4.json")))
}

/// CRC-32 from the highest bit, without the usual first and last turn.
fn crc(data: &[u8]) -> u32 {
    data.iter().fold(0u32, |sum, byte| (0..8).fold(sum ^ u32::from(*byte) << 24, |sum, _| if sum >> 31 == 1 { sum << 1 ^ 0x04C1_1DB7 } else { sum << 1 }))
}

fn sums(slot: &[u8]) -> (u32, u32) {
    (crc(&slot[4..0x200]), crc(&slot[..SLOT - 4]))
}

/// The bytes of a slot, when a game is saved in it.
fn slot_of(data: &[u8], number: usize) -> Result<Option<&[u8]>> {
    if data.len() != SIZE { bail!("This is not a save of Resident Evil 4 (2005).") }
    let slot = &data[SLOTS + number * SLOT..][..SLOT];
    if slot.iter().all(|byte| *byte == 0) || slot.u32(4)? != VERSION { return Ok(None) }
    if (slot.u32(0)?, slot.u32(SLOT - 4)?) != sums(slot) { bail!("The checksum of slot {} is wrong: it is damaged, or it was changed by another tool.", number + 1) }
    Ok(Some(slot))
}

// ── Items ──

struct Entry { at: usize, id: u32, count: u16, extra: u16, middle: (i64, i64), turned: bool, placed: bool }

fn entries(slot: &[u8]) -> Result<Vec<Entry>> {
    (0..LINES).map(|line| ITEMS + line * LINE).map(|at| Ok(Entry { at, id: slot.u16(at)?.into(), count: slot.u16(at + 2)?, extra: slot.u16(at + 4)?, middle: (slot.byte(at + 8)?.into(), slot.byte(at + 9)?.into()), turned: slot.byte(at + 10)? % 2 == 1, placed: slot.byte(at + 11)? & 1 == 1 })).filter(|entry| entry.as_ref().map_or(true, |entry| entry.id != 0xFFFF)).collect()
}

fn is_weapon(id: u32) -> bool {
    row_of(table(), id).is_some_and(|(_, row)| row[6] == 1)
}

fn upgradable(id: u32) -> Option<Vec<i64>> {
    // From 1 in the game, from 0 here.
    limits(row_of(table(), id)?.1, 5).map(|limits| limits.into_iter().map(|limit| limit - 1).collect())
}

/// Four levels of four bits.
fn levels(word: u16) -> [i64; 4] {
    std::array::from_fn(|upgrade| i64::from(word >> (upgrade * 4) & 15))
}

fn word_of(levels: [i64; 4]) -> i64 {
    levels.iter().enumerate().map(|(upgrade, level)| level << (upgrade * 4)).sum()
}

/// The cells an item takes, turned or not.
fn size(id: u32, turned: bool) -> (i64, i64) {
    let (width, height) = row_of(table(), id).map_or((1, 1), |(_, row)| (row[2].as_i64().unwrap_or(1).max(1), row[3].as_i64().unwrap_or(1).max(1)));
    if turned { (height, width) } else { (width, height) }
}

fn case_of(entries: &[Entry]) -> Option<usize> {
    CASES.iter().rposition(|case| entries.iter().any(|entry| entry.id == case.0))
}

/// Where an item fits in the case: its middle in half cells, and if it is turned.
fn room_for(entries: &[Entry], id: u32) -> Option<((i64, i64), bool)> {
    let (_, _, width, height) = CASES[case_of(entries).unwrap_or(0)];
    let taken: Vec<(i64, i64, i64, i64)> = entries.iter().filter(|entry| entry.placed).map(|entry| {
        let (w, h) = size(entry.id, entry.turned);
        ((entry.middle.0 - w + 1) / 2, (entry.middle.1 - h + 1) / 2, w, h)
    }).collect();
    [false, true].into_iter().find_map(|turned| {
        let (w, h) = size(id, turned);
        (0..=height - h).flat_map(|y| (0..=width - w).map(move |x| (x, y))).find(|(x, y)| taken.iter().all(|(left, top, wide, high)| x + w <= *left || left + wide <= *x || y + h <= *top || top + high <= *y)).map(|(x, y)| ((x * 2 + w - 1, y * 2 + h - 1), turned))
    })
}

fn items(slot: &[u8]) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    for entry in entries(slot)? {
        let row = row_of(table(), entry.id);
        let category = row.map_or("Other", |(category, _)| category);
        // The case and the vest are in the fields, the files have nothing to change.
        if CASES.iter().any(|case| case.0 == entry.id) || category == "Files" { continue }
        let weapon = is_weapon(entry.id);
        let count = if weapon { i64::from(entry.extra >> 3) } else { i64::from(entry.count) };
        let stack = category == "Ammo" || category == "Treasures";
        let known = row.is_some() && category != "Other";
        let mut item = json!({ "ref": format!("bag:{}", (entry.at - ITEMS) / LINE), "id": entry.id, "name": name_of(table(), entry.id), "category": if category == "Other" && weapon { "Weapons" } else if category == "Other" { "Key items" } else { category },
            "quantity": count, "max": PLENTY.max(count), "editable": weapon || stack, "gun": weapon, "stack": stack, "quantityLabel": if weapon { "Rounds loaded" } else { "Quantity" }, "place": BAG, "removable": known, "replaceable": false, "movable": false, "note": "" });
        if let Some(limits) = upgradable(entry.id) {
            let now = levels(entry.count);
            item["level"] = common_level(&now, &limits).into();
            item["levelMax"] = limits.iter().copied().max().unwrap_or(0).into();
        }
        found.push(item);
    }
    Ok(found)
}

fn upgrades_panel(slot: &[u8]) -> Result<Option<Value>> {
    let mut lines = Vec::new();
    for item in entries(slot)? {
        let Some(limits) = upgradable(item.id) else { continue };
        for (upgrade, (now, most)) in levels(item.count).into_iter().zip(limits).enumerate().filter(|(_, (_, most))| *most > 0) {
            lines.push(entry(format!("{}:{upgrade}", (item.at - ITEMS) / LINE), &format!("{}: {}", name_of(table(), item.id), UPGRADES[upgrade]), now + 1, 1, most.max(now) + 1));
        }
    }
    Ok((!lines.is_empty()).then(|| panel("upgrades", "Weapon tune-ups", lines, "The last level is the exclusive one of the Merchant, when the weapon has one.")))
}

fn sheet(slot: &[u8], number: usize) -> Result<Value> {
    let all = entries(slot)?;
    let mut fields = show_all(&NUMBERS, slot, 0)?;
    let difficulty = slot.byte(DIFFICULTY[0])?;
    fields.insert(1, choice_field("Difficulty", "Difficulty", "Game", &DIFFICULTIES.map(|(name, _)| name), DIFFICULTIES.iter().position(|(_, value)| *value == difficulty), difficulty.into()));
    let case = case_of(&all);
    if let Some(case) = case { fields.insert(2, choice_field("Case", "Attaché case", "Game", &CASES.map(|case| case.1), Some(case), 0)) }
    let items = items(slot)?;
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64()).unwrap_or(0);
    let mut presets = Vec::new();
    let health: Map<String, Value> = ["Health", "HealthMax", "AshleyHealth", "AshleyHealthMax"].into_iter().filter(|key| value(key) < TOUGH).map(|key| (key.to_string(), TOUGH.into())).collect();
    if !health.is_empty() { presets.push(preset("god", "God mode", "heart", "30,000 health for the character and Ashley, when the longest bars are 2,400 and 1,200.", json!({ "fields": health }))) }
    if value("Pesetas") < 99_999_999 { presets.push(preset("money", "All the pesetas", "soul", "99,999,999, the highest number the Merchant takes.", json!({ "fields": { "Pesetas": 99_999_999 } }))) }
    let guns = values(&items, |item| item["gun"] == true, |_| PLENTY);
    if !guns.is_empty() { presets.push(preset("ammo", "999 rounds loaded", "ammo", "In the magazine of every weapon.", json!({ "quantities": guns }))) }
    let stacks = values(&items, |item| item["category"] == "Ammo", |_| PLENTY);
    if !stacks.is_empty() { presets.push(preset("stacks", "Fill every stack", "bag", "999 of each ammunition of the case.", json!({ "quantities": stacks }))) }
    presets.extend(upgrades_preset(&items, "Every tune-up, with the exclusive one of the Merchant."));
    if case.is_some_and(|case| case < 3) { presets.push(preset("case", "Largest attaché case", "bag", "15 x 8 cells.", json!({ "fields": { "Case": 3 } }))) }
    let gifts = |wanted: &[u64]| -> Vec<Value> { table().rows().flat_map(|(category, rows)| rows.iter().map(move |row| (category, row))).filter(|(_, row)| row[0].as_u64().is_some_and(|id| wanted.contains(&id)) && !items.iter().any(|item| item["id"] == row[0])).map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "copies": 1, "quantity": 1 })).collect() };
    let launcher = gifts(&[109]);
    if !launcher.is_empty() && room_for(&all, 109).is_some() { presets.push(preset("launcher", "Infinite rocket launcher", "star", "The one the Merchant sells for 1,000,000 pesetas.", json!({ "add": launcher }))) }
    let treasures: Vec<u64> = crate::js::list(&table().0["Treasures"]).iter().filter_map(|row| row[0].as_u64()).filter(|id| matches!(id, 112 | 143 | 145 | 147 | 150 | 152 | 104 | 159 | 194 | 208 | 219 | 144 | 88 | 89..=93)).collect();
    let (treasures, free) = (gifts(&treasures), LINES - all.len());
    if !treasures.is_empty() && treasures.len() <= free { presets.push(preset("treasures", "Every treasure, complete", "gem", "With all their gems, ready to sell.", json!({ "add": treasures }))) }
    let ada = all.iter().any(|entry| OF_ADA.contains(&entry.id));
    let date = format!("{:04}-{:02}-{:02} {:02}:{:02}", slot.u32(0x1C)?, slot.u32(0x18)?, slot.u32(0x14)?, slot.u32(0x10)?, slot.u32(0xC)?);
    Ok(json!({ "id": number.to_string(), "file": FILE, "name": if ada { "Ada" } else { "Leon" }, "place": format!("Slot {}", number + 1), "slot": number + 1, "fields": fields, "inventory": items, "canAdd": OFFERED, "separateCopies": ["Weapons", "Throwables", "Attachments", "Healing", "Key items"],
        "panels": upgrades_panel(slot)?.map(|panel| vec![panel]).unwrap_or_default(), "panelsName": "Tune-ups", "places": [place(BAG, "Attaché case", 0)], "addNote": "A new item needs free cells in the attaché case. Key items and treasures do not take any.", "groups": [OFFERED], "presets": presets, "warnings": [],
        "about": [["Saved", &date], ["Story", if ada { "Separate Ways" } else { "Main game" }]] }))
}

pub fn inspect(path: &Path) -> Result {
    let data = files::read(&save_file(path, FILE)?)?;
    let mut characters = Vec::new();
    for number in 0..20 { if let Some(slot) = slot_of(&data, number)? { characters.push(sheet(slot, number)?) } }
    if characters.is_empty() { bail!("Every slot of this save is empty.") }
    Ok(json!({ "editor": "resident-evil-4-2005", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(OFFERED.iter().map(|category| ((*category).into(), crate::js::list(&table().0[*category]).iter().map(|row| offer(row[0].clone(), row[1].text(), limits(row, 5).and_then(|limits| limits.into_iter().max()).unwrap_or(1) as u32 - 1, false)).collect())).collect())
}

fn line_of(at: &str) -> Result<usize> {
    match at_ref(at)? { (BAG, line) if line < LINES => Ok(ITEMS + line * LINE), _ => gone() }
}

fn add(slot: &mut [u8], id: u32, category: &str, row: &Value, count: i64, level: i64) -> Result<()> {
    let all = entries(slot)?;
    // Ammunition and treasures join what is there.
    if matches!(category, "Ammo" | "Treasures") {
        if let Some(entry) = all.iter().find(|entry| entry.id == id) {
            let held = i64::from(entry.count);
            return slot.put16(entry.at + 2, (held + count).min(PLENTY.max(held)));
        }
    }
    let at = (0..LINES).map(|line| ITEMS + line * LINE).find(|at| slot.u16(*at).is_ok_and(|id| id == 0xFFFF)).ok_or_else(|| Error::new("The inventory is full."))?;
    let mut line = [0u8; LINE];
    line.put16(0, id.into())?;
    if is_weapon(id) {
        let limits = upgradable(id).unwrap_or(vec![0; 4]);
        line.put16(2, word_of(std::array::from_fn(|upgrade| level.min(limits[upgrade]))))?;
        line.put16(4, row[4].as_i64().unwrap_or(1) << 3)?;
    } else {
        line.put16(2, count)?;
    }
    if !matches!(category, "Key items" | "Treasures") || row[2].as_i64().is_some_and(|width| width > 0) {
        let ((x, y), turned) = room_for(&all, id).ok_or_else(|| Error::new(format!("There is no room for {} in the attaché case.", row[1].text())))?;
        line[8..12].copy_from_slice(&[x as u8, y as u8, turned.into(), 1]);
    }
    slot.set(at, &line)
}

fn change_items(slot: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let shown = items(slot)?;
    let item = |at: &str| shown.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    for (at, level) in each(changes, "levels") {
        let (was, at) = (item(at)?, line_of(at)?);
        let limits = upgradable(was["id"].as_u64().unwrap_or(0) as u32).ok_or_else(|| Error::new(format!("{} has no tune-up.", was["name"].text())))?;
        let level = clamp(level, 0, was["levelMax"].as_i64().unwrap_or(0), "Tune-up")?;
        slot.put16(at + 2, word_of(std::array::from_fn(|upgrade| level.min(limits[upgrade]))))?;
        done.push(upgraded(was["name"].text(), level as u32, ""));
    }
    for (key, value) in each(changes.key("panels"), "upgrades") {
        let (line, upgrade) = key.split_once(':').and_then(|(line, upgrade)| Some((line, upgrade.parse::<usize>().ok().filter(|upgrade| *upgrade < 4)?))).ok_or_else(|| Error::new("Unknown tune-up."))?;
        let reference = format!("bag:{line}");
        let (was, at) = (item(&reference)?, line_of(&reference)?);
        let mut now = levels(slot.u16(at + 2)?);
        let most = upgradable(was["id"].as_u64().unwrap_or(0) as u32).map_or(0, |limits| limits[upgrade]).max(now[upgrade]);
        now[upgrade] = clamp(value, 1, most + 1, UPGRADES[upgrade])? - 1;
        slot.put16(at + 2, word_of(now))?;
        done.push(format!("{}: {} = {}", was["name"].text(), UPGRADES[upgrade], now[upgrade] + 1));
    }
    for (at, quantity) in each(changes, "quantities") {
        let (was, at) = (item(at)?, line_of(at)?);
        let name = was["name"].text();
        if was["editable"] != true { bail!("The quantity of {name} cannot change.") }
        let quantity = clamp(quantity, i64::from(was["gun"] != true), PLENTY.max(was["max"].as_i64().unwrap_or(0)), name)?;
        if was["gun"] == true { slot.put16(at + 4, quantity.min(ROUNDS_MOST) << 3 | i64::from(slot.u16(at + 4)? & 7))? } else { slot.put16(at + 2, quantity)? }
        done.push(format!("{name} x{quantity}"));
    }
    for at in list(changes, "remove") {
        let was = item(at.text())?;
        if was["removable"] != true { bail!("{} cannot be removed.", was["name"].text()) }
        slot.set(line_of(at.text())?, &EMPTY)?;
        done.push(format!("{} removed", was["name"].text()));
    }
    // The largest first: the small ones fit in what is left.
    let mut adding = list(changes, "add").iter().map(|change| wanted(table(), &OFFERED, change).map(|found| (found, change))).collect::<Result<Vec<_>>>()?;
    adding.sort_by_key(|((_, _, row), _)| -(row[2].as_i64().unwrap_or(0) * row[3].as_i64().unwrap_or(0)));
    for ((id, category, row), change) in adding {
        let copies = clamp_or(change.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let stack = matches!(category, "Ammo" | "Treasures");
        let count = if stack { clamp_or(change.key("quantity"), if category == "Ammo" { row[4].as_i64().unwrap_or(1) } else { 1 }, 1, PLENTY, "Quantity")? } else { 1 };
        let level = clamp_or(change.key("level"), 0, 0, 15, "Tune-up")?;
        for _ in 0..copies { add(slot, id, category, row, count, level)? }
        done.push(added(row[1].text(), stack.then_some(count), copies));
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = save_file(path, FILE)?;
    let mut data = files::read(&file)?;
    let number = clamp(changes.key("character"), 0, 19, "Slot")? as usize;
    let mut slot = slot_of(&data, number)?.ok_or_else(|| Error::new("This slot is empty."))?.to_vec();
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        match key {
            "Difficulty" => if let Some(at) = chosen(value, &DIFFICULTIES.map(|(name, _)| name), "Difficulty", &mut done)? { for place in DIFFICULTY { slot.set(place, &[DIFFICULTIES[at].1])? } },
            "Case" => {
                let (all, at) = (entries(&slot)?, clamp(value, 0, 3, "Attaché case")? as usize);
                let held = case_of(&all).ok_or_else(|| Error::new("This save has no attaché case yet."))?;
                if at < held { bail!("The attaché case can only become larger: items could be lost.") }
                let entry = all.iter().find(|entry| entry.id == CASES[held].0).map_or(0, |entry| entry.at);
                slot.put16(entry, CASES[at].0.into())?;
                done.push(format!("Attaché case = {}", CASES[at].1));
            }
            _ => NUMBERS.iter().find(|number| number.key == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?.edit(&mut slot, 0, value, &mut done)?,
        }
    }
    for (now, full, name) in [(0x58, 0x5A, "Health"), (0x5C, 0x5E, "Ashley's health")] {
        if slot.u16(now)? > slot.u16(full)? { bail!("{name} cannot be above the full health: raise both.") }
    }
    change_items(&mut slot, changes, &mut done)?;
    // The first checksum is part of what the second one covers.
    let head = sums(&slot).0;
    slot.put32(0, head.into())?;
    let whole = sums(&slot).1;
    slot.put32(SLOT - 4, whole.into())?;
    data.set(SLOTS + number * SLOT, &slot)?;
    finish(&file, &data, |data| slot_of(data, number)?.map_or_else(gone, |slot| sheet(slot, number).map(|_| ())), done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save made here: no save of a player is kept with the sources.
    fn synthetic() -> Vec<u8> {
        let mut data = vec![0u8; SIZE];
        let mut slot = vec![0u8; SLOT];
        slot.put32(4, VERSION.into()).unwrap();
        for place in DIFFICULTY { slot[place] = 5 }
        for (at, value) in [(0x58, 600), (0x5A, 1200), (0x5C, 600), (0x5E, 600), (0x42, 1)] { slot.put16(at, value).unwrap() }
        for line in 0..384 { slot.set(ITEMS + line * LINE, &EMPTY).unwrap() }
        slot.set(ITEMS, &[35, 0, 0x01, 0x10, 80, 0, 0, 0, 2, 1, 0, 1]).unwrap();
        slot.set(ITEMS + LINE, &[124, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        slot.set(ITEMS + 2 * LINE, &[4, 0, 20, 0, 0, 0, 0, 0, 7, 0, 0, 1]).unwrap();
        let head = sums(&slot).0;
        slot.put32(0, head.into()).unwrap();
        let whole = sums(&slot).1;
        slot.put32(SLOT - 4, whole.into()).unwrap();
        data.set(SLOTS + 3 * SLOT, &slot).unwrap();
        data
    }

    #[test]
    fn the_checksum_is_the_one_of_the_game() {
        assert_eq!(crc(b"123456789"), 0x89A1_897F);
    }

    #[test]
    fn a_slot_changes_and_new_items_find_a_place() {
        let folder = std::env::temp_dir().join(format!("gte-re4og-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILE), synthetic()).unwrap();
        let sheet = || inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((sheet()["name"].text().to_string(), sheet()["place"].text().to_string()), ("Leon".into(), "Slot 4".into()));
        assert!(apply(&folder, &json!({ "character": "3", "fields": { "Health": 5000 } })).is_err(), "above the full health");
        apply(&folder, &json!({ "character": "3", "fields": { "Health": 30000, "HealthMax": 30000, "Pesetas": 5, "Case": 3, "Difficulty": 3 }, "levels": { "bag:0": 6 }, "quantities": { "bag:0": 999, "bag:2": 50 },
            "add": [{ "id": 44, "category": "Weapons", "level": 2 }, { "id": 109, "category": "Weapons" }, { "id": 4, "category": "Ammo", "quantity": 10 }, { "id": 87, "category": "Treasures", "quantity": 3 }] })).unwrap();
        let after = sheet();
        let held: Vec<_> = crate::js::list(&after["inventory"]).iter().map(|item| (item["name"].string(), item["quantity"].as_i64().unwrap(), item["level"].as_i64())).collect();
        assert_eq!(held, [("Handgun".into(), 999, Some(6)), ("Handgun Ammo".into(), 60, None), ("Shotgun".into(), 6, Some(2)), ("Infinite Launcher".into(), 1, None), ("Spinel".into(), 3, None)]);
        // No two items on the same cell.
        let data = std::fs::read(folder.join(FILE)).unwrap();
        let slot = slot_of(&data, 3).unwrap().unwrap();
        let mut cells = std::collections::HashSet::new();
        for entry in entries(slot).unwrap().iter().filter(|entry| entry.placed) {
            let (w, h) = size(entry.id, entry.turned);
            for x in 0..w { for y in 0..h { assert!(cells.insert(((entry.middle.0 - w + 1) / 2 + x, (entry.middle.1 - h + 1) / 2 + y))) } }
        }
        assert_eq!((slot[0x3520], slot[0x3D], slot.u16(ITEMS + 2).unwrap()), (6, 6, 0x5226));
        // Until there is no room left.
        assert!(apply(&folder, &json!({ "character": "3", "add": [{ "id": 46, "category": "Weapons", "copies": 40 }] })).unwrap_err().to_string().contains("no room"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
