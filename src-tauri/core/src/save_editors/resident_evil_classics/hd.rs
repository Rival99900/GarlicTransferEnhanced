//! Resident Evil HD Remaster (SYSTEM.DAT): eight slots in one file.
//!
//! The slots and their numbers were described by RE HD Save Manager (wwlckr) and
//! UniversalSaveEditor (DanCarrillo11) for the PC version. The PS4 file is the
//! same without the encryption and the checksum of the PC, with a table of eight
//! bytes for each place.
use super::*;
use std::sync::OnceLock;

pub const FILE: &str = "SYSTEM.DAT";
const TABLE: usize = 0x10;
const HEAD: usize = 0x10;
const SLOT: usize = 0xDF20;
/// The block of each slot, in the order of the game.
const BLOCKS: [usize; 8] = [1, 2, 7, 5, 0, 3, 8, 4];

const CHARACTER: usize = 0x18;
const SAVES: usize = 0x1C;
const MODE: usize = 0xC4;
const DIFFICULTY: usize = 0xC8;
const COSTUME: usize = 0xCC;
const HELD: usize = 0x8458;
/// After the eight places: the object each character always has, then the weapon in hand.
const PERSONAL: usize = 8;
const IN_HAND: usize = 9;
const CHEST: usize = 0x84A8;
const CHEST_SLOTS: usize = 256;
/// The places of Chris and Jill, their health, and their name.
const PEOPLE: [(&str, usize, i64); 2] = [("Chris", 6, 1400), ("Jill", 8, 960)];
const MODES: [&str; 3] = ["Standard", "Real Survival", "Invisible Enemy"];
const DIFFICULTIES: [&str; 4] = ["Easy", "Normal", "Hard", "Very Easy"];
const COSTUMES: [&str; 4] = ["Default", "Alternate 1", "Alternate 2", "Alternate 3"];
const OFFERED: [&str; 4] = ["Weapons", "Ammo", "Healing", "Key items"];
/// Health no enemy goes through, far from the highest number the game can count.
const TOUGH: i64 = 30_000;
const ENDLESS: u32 = u32::MAX;
const SAMURAI_EDGE: u32 = 5;
const ROCKET: u32 = 14;
const RIBBON: u32 = 68;

const NUMBERS: [Number; 5] = [
    stat("Health", "Health", "Health", 0x144, Size::Word, TOUGH, ""),
    stat("Daggers", "Daggers", "Defense items", 0xD4C0, Size::Word, 99, ""),
    stat("Flash", "Flash grenades", "Defense items", 0xD4C4, Size::Word, 99, "Chris uses them."),
    stat("Saves", "Times saved", "Game", SAVES, Size::Word, 9999, "The game counts it for the rank and the trophies."),
    stat("PlayTime", "Play time", "Game", 0xE0, Size::Seconds, 0, "Under three hours for the infinite rocket launcher."),
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil-classics/hd.json")))
}

/// Where each slot starts, in the order of the game.
fn slots(data: &[u8]) -> Result<Vec<usize>> {
    let other = || Error::new("This is not a save of Resident Evil HD Remaster (PS4).");
    let places = BLOCKS.iter().map(|block| Ok(data.u64(TABLE + block * 8)? as usize)).collect::<Result<Vec<_>>>().map_err(|_| other())?;
    let good = |at: &usize| *at < data.len() && data.u32(at + 4).is_ok_and(|size| size == 12) && data.u32(at + 8).is_ok_and(|size| size as usize == SLOT) && at + HEAD + SLOT <= data.len();
    if places.iter().all(good) { Ok(places) } else { Err(other()) }
}

/// A slot without a game has no time and no save.
fn used(data: &[u8], base: usize) -> bool {
    data.f32(base + 0xE0).is_ok_and(|time| time > 0.0) || data.u32(base + SAVES).is_ok_and(|saves| saves > 0)
}

fn person(data: &[u8], base: usize) -> Result<(&'static str, usize, i64)> {
    Ok(PEOPLE[usize::from(data.u32(base + CHARACTER)? != 0)])
}

fn line(base: usize, at: &str, room: usize) -> Result<usize> {
    match at_ref(at)? {
        (BAG, line) if line < room => Ok(base + HELD + line * 8),
        (BOX, line) if line < CHEST_SLOTS => Ok(base + CHEST + line * 8),
        _ => gone(),
    }
}

/// The kind of what an item counts: rounds, a stack, or nothing.
fn kind(category: &str, id: u32) -> (bool, bool) {
    (category == "Weapons" && !matches!(id, 1 | 2 | 66), category == "Ammo" || id == RIBBON || id == 27)
}

fn items(data: &[u8], base: usize) -> Result<Vec<Value>> {
    let (_, room, _) = person(data, base)?;
    let hand = data.u32(base + HELD + IN_HAND * 8)?;
    let mut found = Vec::new();
    let all = (0..PERSONAL + 1).map(|line| (BAG, line, base + HELD + line * 8)).chain((0..CHEST_SLOTS).map(|line| (BOX, line, base + CHEST + line * 8)));
    let mut worn = false;
    for (place, line, at) in all {
        let (id, count) = (data.u32(at)?, data.u32(at + 4)?);
        if id == 0 { continue }
        let row = row_of(table(), id);
        let category = row.map_or("Key items", |(category, _)| category);
        let (gun, stack) = kind(category, id);
        let own = place == BAG && line == PERSONAL;
        let equipped = place == BAG && !own && !worn && id == hand;
        worn |= equipped;
        let free = !own && !equipped && row.is_some();
        found.push(json!({ "ref": format!("{place}:{line}"), "id": id, "name": name_of(table(), id), "category": category, "quantity": if count == ENDLESS { 1 } else { count }, "max": PLENTY.max(i64::from(if count == ENDLESS { 1 } else { count })),
            "editable": (gun || stack) && count != ENDLESS && !own && (place == BOX || line < room), "gun": gun, "stack": stack, "quantityLabel": if gun { "Rounds loaded" } else { "Quantity" }, "place": place, "worn": equipped || own,
            "removable": free, "movable": free, "replaceable": free, "note": if own { "Always carried" } else if equipped { "In hand" } else if count == ENDLESS { "Infinite" } else { "" } }));
    }
    Ok(found)
}

fn sheet(data: &[u8], base: usize, slot: usize) -> Result<Value> {
    let (name, room, full) = person(data, base)?;
    let mode = data.u32(base + MODE)?;
    let mut fields = show_all(&NUMBERS, data, base)?;
    let (difficulty, costume) = (data.u32(base + DIFFICULTY)?, data.u32(base + COSTUME)?);
    if mode != 1 { fields.push(choice_field("Difficulty", "Difficulty", "Game", &DIFFICULTIES, Some(difficulty as usize).filter(|at| *at < DIFFICULTIES.len()), difficulty)) }
    fields.push(choice_field("Costume", "Costume", "Game", &COSTUMES, Some(costume as usize).filter(|at| *at < COSTUMES.len()), costume));
    let items = items(data, base)?;
    let count = |place: &str| items.iter().filter(|item| item["place"] == place && item["note"] != "Always carried").count();
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64()).unwrap_or(0);
    let mut presets = Vec::new();
    if value("Health") < TOUGH { presets.push(preset("god", "God mode", "heart", "30,000 health, when the full bar is 960 or 1,400. Attacks that kill at once still do.", json!({ "fields": { "Health": TOUGH } }))) }
    let rounds = values(&items, |item| item["gun"] == true || item["stack"] == true, |_| PLENTY);
    if !rounds.is_empty() { presets.push(preset("ammo", "999 rounds everywhere", "ammo", "In every weapon, and for every ammunition, ink ribbon and fuel you have.", json!({ "quantities": rounds }))) }
    let has = |id: u64| items.iter().any(|item| item["id"] == id);
    let gifts = |wanted: &dyn Fn(&str, u64) -> bool| -> Vec<Value> {
        table().rows().filter(|(category, _)| OFFERED.contains(category)).flat_map(|(category, rows)| rows.iter().map(move |row| (category, row))).filter(|(category, row)| row[0].as_u64().is_some_and(|id| wanted(category, id) && !has(id)))
            .map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "copies": 1, "to": BOX })).collect()
    };
    let free = CHEST_SLOTS - count(BOX).min(CHEST_SLOTS);
    for (id, name, icon, note, add) in [
        ("endless", "Infinite weapons", "star", "The infinite rocket launcher and the Samurai Edge, in the item box.", gifts(&|_, id| id == u64::from(ROCKET) || id == u64::from(SAMURAI_EDGE))),
        ("weapons", "Every weapon", "pistol", "The ones you do not have yet, in the item box.", gifts(&|category, id| category == "Weapons" && !matches!(id, 1 | 2 | 66))),
        ("healing", "Healing items", "med", "Sprays and mixed herbs you do not have, in the item box.", gifts(&|category, id| category == "Healing" && matches!(id, 33 | 38 | 40 | 42))),
    ] {
        if !add.is_empty() && add.len() <= free { presets.push(preset(id, name, icon, note, json!({ "add": add }))) }
    }
    if value("Daggers") < 99 { presets.push(preset("defense", "99 daggers and flash grenades", "dagger", "To break free each time.", json!({ "fields": { "Daggers": 99, "Flash": 99 } }))) }
    let run: Map<String, Value> = [("PlayTime", 7200), ("Saves", 0)].into_iter().filter(|(key, most)| value(key) > *most).map(|(key, most)| (key.into(), most.into())).collect();
    if !run.is_empty() { presets.push(preset("trophies", "Trophies: a perfect run", "trophy", "Two hours and no save: what \"Don't Stop Running\" and \"Ink is for Squids\" look at when the game ends.", json!({ "fields": run }))) }
    let warnings: Vec<&str> = if mode == 1 { vec!["In Real Survival, each item box holds its own items: this save can keep the ones of the other boxes elsewhere."] } else { vec![] };
    let saves = data.u32(base + SAVES)?;
    Ok(json!({ "id": slot.to_string(), "file": FILE, "name": name, "place": format!("Slot {}", slot + 1), "slot": slot + 1, "fields": fields, "inventory": items, "canAdd": OFFERED, "separateCopies": ["Weapons", "Healing", "Key items"],
        "panels": [], "places": [place(BAG, "Inventory", room), place(BOX, "Item box", CHEST_SLOTS)], "groups": [OFFERED], "presets": presets, "warnings": warnings,
        "about": [["Mode", MODES.get(mode as usize).copied().unwrap_or("Unknown")], ["Full health", &full.to_string()], ["State", if saves == 0 { "Game completed" } else { "In progress" }]] }))
}

pub fn inspect(path: &Path) -> Result {
    let data = files::read(&save_file(path, FILE)?)?;
    let characters = slots(&data)?.into_iter().enumerate().filter(|(_, base)| used(&data, *base)).map(|(slot, base)| sheet(&data, base, slot)).collect::<Result<Vec<_>>>()?;
    if characters.is_empty() { bail!("Every slot of this save is empty.") }
    Ok(json!({ "editor": "resident-evil-hd", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(OFFERED.iter().map(|category| ((*category).into(), crate::js::list(&table().0[*category]).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

/// How many a new item comes with.
fn start(row: &Value, category: &str, change: &Value) -> Result<u32> {
    let usual = row[2].as_i64().unwrap_or(1);
    if usual < 0 { return Ok(ENDLESS) }
    let id = row[0].as_u64().unwrap_or(0) as u32;
    Ok(if kind(category, id).1 { clamp_or(change.key("quantity"), usual, 1, PLENTY, "Quantity")? } else { usual } as u32)
}

fn free_line(data: &[u8], base: usize, room: usize, place: &str) -> Result<usize> {
    let mut lines: Vec<usize> = if place == BAG { (0..room).map(|line| base + HELD + line * 8).collect() } else { (0..CHEST_SLOTS).rev().map(|line| base + CHEST + line * 8).collect() };
    lines.retain(|at| data.u32(*at).is_ok_and(|id| id == 0));
    lines.first().copied().ok_or_else(|| Error::new(if place == BAG { "The inventory is full." } else { "The item box is full." }))
}

fn put(data: &mut [u8], at: usize, id: u32, count: u32) -> Result<()> {
    data.set(at, &[id.to_le_bytes(), count.to_le_bytes()].concat())
}

fn change_items(data: &mut [u8], base: usize, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let (_, room, _) = person(data, base)?;
    let hand = base + HELD + IN_HAND * 8;
    let shown = items(data, base)?;
    let item = |at: &str| shown.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    for (at, quantity) in each(changes, "quantities") {
        let was = item(at)?;
        let name = was["name"].text();
        if was["editable"] != true { bail!("The quantity of {name} cannot change.") }
        let quantity = clamp(quantity, 0, PLENTY.max(was["max"].as_i64().unwrap_or(0)), name)?;
        data.put32(line(base, at, room)? + 4, quantity)?;
        // The weapon in hand is written twice.
        if was["worn"] == true { data.put32(hand + 4, quantity)? }
        done.push(format!("{name} x{quantity}"));
    }
    for (at, change) in each(changes, "replace") {
        let was = item(at)?;
        if was["replaceable"] != true { return worn(was["name"].text()) }
        let (id, category, row) = wanted(table(), &OFFERED, change)?;
        put(data, line(base, at, room)?, id, start(row, category, change)?)?;
        done.push(replaced(was["name"].text(), row[1].text()));
    }
    for at in list(changes, "remove") {
        let was = item(at.text())?;
        if was["removable"] != true { return worn(was["name"].text()) }
        put(data, line(base, at.text(), room)?, 0, 0)?;
        done.push(format!("{} removed", was["name"].text()));
    }
    // What goes to the box first: it leaves room in the inventory.
    let mut moving = moves(changes)?;
    moving.sort_by_key(|(_, to_box)| !to_box);
    for (at, to_box) in moving {
        let was = item(at)?;
        if was["movable"] != true { return worn(was["name"].text()) }
        let from = line(base, at, room)?;
        let (id, count) = (data.u32(from)?, data.u32(from + 4)?);
        if id == 0 { continue }
        let to = free_line(data, base, room, if to_box { BOX } else { BAG })?;
        put(data, to, id, count)?;
        put(data, from, 0, 0)?;
        done.push(moved(was["name"].text(), to_box, "item box"));
    }
    for change in list(changes, "add") {
        let (id, category, row) = wanted(table(), &OFFERED, change)?;
        let copies = clamp_or(change.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let count = start(row, category, change)?;
        for _ in 0..copies {
            let at = free_line(data, base, room, if change.key("to") == BOX { BOX } else { BAG })?;
            put(data, at, id, count)?;
        }
        done.push(added(row[1].text(), kind(category, id).1.then_some(count.into()), copies));
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = save_file(path, FILE)?;
    let mut data = files::read(&file)?;
    let slot = clamp(changes.key("character"), 0, 7, "Slot")? as usize;
    let base = slots(&data)?[slot];
    if !used(&data, base) { bail!("This slot is empty.") }
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        match key {
            "Difficulty" => if let Some(at) = chosen(value, &DIFFICULTIES, "Difficulty", &mut done)? { data.put32(base + DIFFICULTY, at as i64)? },
            "Costume" => if let Some(at) = chosen(value, &COSTUMES, "Costume", &mut done)? { data.put32(base + COSTUME, at as i64)? },
            _ => NUMBERS.iter().find(|number| number.key == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?.edit(&mut data, base, value, &mut done)?,
        }
    }
    change_items(&mut data, base, changes, &mut done)?;
    finish(&file, &data, |data| sheet(data, slots(data)?[slot], slot).map(|_| ()), done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save made here: no save of a player is kept with the sources.
    fn synthetic() -> Vec<u8> {
        let mut data = vec![0u8; 0x58 + 8 * (SLOT + HEAD) + 0xB0 + 40];
        let mut at = 0x58;
        for block in 0..9 {
            data.set(TABLE + block * 8, &(at as u64).to_le_bytes()).unwrap();
            let size = if block == 6 { 0xA0 } else { SLOT };
            data.put32(at + 4, 12).unwrap();
            data.put32(at + 8, size as i64).unwrap();
            at += HEAD + size;
        }
        let base = slots(&data).unwrap()[0];
        for (place, value) in [(CHARACTER, 1), (SAVES, 4), (DIFFICULTY, 1), (0x144, 500), (0xD4C0, 2)] { data.put32(base + place, value).unwrap() }
        data.set(base + 0xE0, &3600f32.to_le_bytes()).unwrap();
        for (line, id, count) in [(0, 3, 15), (1, 68, 2), (PERSONAL, 43, 0), (IN_HAND, 3, 15)] { put(&mut data, base + HELD + line * 8, id, count).unwrap() }
        put(&mut data, base + CHEST + 255 * 8, 17, 30).unwrap();
        data
    }

    #[test]
    fn a_slot_changes_and_the_others_do_not() {
        let folder = std::env::temp_dir().join(format!("gte-rehd-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let before = synthetic();
        std::fs::write(folder.join(FILE), &before).unwrap();
        let read = || inspect(&folder).unwrap()["characters"].clone();
        assert_eq!((crate::js::list(&read()).len(), read()[0]["name"].text().to_string()), (1, "Jill".into()));
        assert!(apply(&folder, &json!({ "character": "0", "remove": ["bag:0"] })).is_err(), "the weapon in hand stays");
        apply(&folder, &json!({ "character": "0", "fields": { "Health": 30000, "Difficulty": 2, "PlayTime": 7200, "Daggers": 9 }, "quantities": { "bag:0": 99 }, "move": { "bag:1": "box", "box:255": "bag" },
            "add": [{ "id": 14, "category": "Weapons" }, { "id": 6, "category": "Weapons", "to": "box" }, { "id": 18, "category": "Ammo", "quantity": 50 }] })).unwrap();
        let sheet = read()[0].clone();
        let field = |key: &str| crate::js::list(&sheet["fields"]).iter().find(|field| field["key"] == key).unwrap()["value"].clone();
        assert_eq!((field("Health"), field("Difficulty"), field("PlayTime"), field("Daggers")), (json!(30000), json!(2), json!(7200), json!(9)));
        let held = |place: &str| crate::js::list(&sheet["inventory"]).iter().filter(|item| item["place"] == place).map(|item| (item["name"].string(), item["quantity"].as_i64().unwrap())).collect::<Vec<_>>();
        assert_eq!(held(BAG), [("Handgun".into(), 99), ("Handgun Ammo".into(), 30), ("Rocket Launcher (∞ Ammo)".into(), 1), ("Shotgun Shells".into(), 50), ("Lockpick".into(), 0)]);
        assert_eq!(held(BOX), [("Ink Ribbon".into(), 2), ("Shotgun".into(), 6)]);
        let after = std::fs::read(folder.join(FILE)).unwrap();
        let places = slots(&after).unwrap();
        assert_eq!(after.u32(places[0] + HELD + IN_HAND * 8 + 4).unwrap(), 99, "the copy of the weapon in hand follows");
        assert!(places[1..].iter().all(|at| after[*at..at + SLOT] == before[*at..at + SLOT]));
        assert!(inspect(&{ let other = folder.join("other"); std::fs::write(&other, [0u8; 64]).unwrap(); other }).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
