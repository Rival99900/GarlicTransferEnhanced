//! Resident Evil 0 HD Remaster (DATA0.DAT): twenty slots in one file, with
//! Wesker mode.
//!
//! The items, the two bags and what an infinite weapon is come from RE0CabbyCodes
//! (SirCabby), made for the PC. The file is built like the one of HD Remaster.
use super::*;
use std::sync::OnceLock;

pub const FILE: &str = "DATA0.DAT";
const TABLE: usize = 0x10;
const BLOCKS: usize = 22;
const HEAD: usize = 0x10;
const SLOT: usize = 0x1C850;
/// The first number of the block of each slot: the name GAMEDATA0 to GAMEDATA19.
const NAMES: [u32; 20] = [0x16AE_C1DF, 0x61A9_F149, 0xF8A0_A0F3, 0x8FA7_9065, 0x11C3_05C6, 0x66C4_3550, 0xFFCD_64EA, 0x88CA_547C, 0x1875_49ED, 0x6F72_797B, 0x29B8_6069, 0x5EBF_50FF, 0xC7B6_0145, 0xB0B1_31D3, 0x2ED5_A470, 0x59D2_94E6, 0xC0DB_C55C, 0xB7DC_F5CA, 0x2763_E85B, 0x5064_D8CD];
/// Where the game was saved: nothing for an empty slot, 12 after the end.
const POINT: usize = 0x14;
const FINISHED: u8 = 12;
const DIFFICULTY: usize = 0x17;
const WESKER: usize = 0x18;
const SAVES: usize = 0x28;
/// Thirtieths of a second.
const TIME: usize = 0x2C;
const TICKS: f32 = 30.0;
/// Everyone alive in each room, one line each. Rebecca comes first, Billy three lines later.
const PEOPLE: usize = 0x1000;
const PEOPLE_END: usize = 0x1500;
const PERSON: usize = 0x5C;
/// (key, name, full health, the place of the bag). A bag has six places, the
/// personal item, then which place is in hand.
const BAGS: [(&str, &str, u8, usize); 2] = [("Rebecca", "Rebecca", 150, 0x1C79C), ("Billy", "Billy", 250, 0x1C7D8)];
const PLACES: usize = 6;
const IN_HAND: usize = 0x38;
/// The second place of a large weapon.
const FILLER: u32 = 180;
/// The game never takes a round from this number.
const ENDLESS: u32 = 0xFFFF;
const TOUGH: i64 = 30_000;
const RIBBON: u32 = 55;
const OFFERED: [&str; 5] = ["Weapons", "Ammo", "Healing", "Supplies", "Key items"];
const DIFFICULTIES: [&str; 3] = ["Easy", "Normal", "Hard"];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil-classics/re0.json")))
}

/// Where each slot starts, in the order of the game.
fn slots(data: &[u8]) -> Result<Vec<usize>> {
    let other = || Error::new("This is not a save of Resident Evil 0 HD Remaster (PS4).");
    let blocks = (0..BLOCKS).map(|block| Ok(data.u64(TABLE + block * 8)? as usize)).collect::<Result<Vec<_>>>().map_err(|_| other())?;
    let good = |at: usize| at < data.len() && at + HEAD + SLOT <= data.len() && data.u32(at + 8).is_ok_and(|size| size as usize == SLOT);
    NAMES.iter().map(|name| blocks.iter().copied().find(|at| good(*at) && data.u32(*at).is_ok_and(|found| found == *name))).collect::<Option<Vec<_>>>().ok_or_else(other)
}

fn used(data: &[u8], base: usize) -> bool {
    data.byte(base + POINT).is_ok_and(|point| point != 0)
}

/// Where the health of Rebecca and Billy is, when both are found.
fn health_places(data: &[u8], base: usize) -> Option<[usize; 2]> {
    let is = |at: usize, full: u8| data.byte(base + at + 4).is_ok_and(|most| most == full) && data.u32(base + at - 0x24).is_ok_and(|start| start == u32::from(full)) && data.u16(base + at + 6).is_ok_and(|mark| mark == 0xEEEF);
    let rebecca = (PEOPLE..PEOPLE_END).step_by(4).find(|at| is(*at, BAGS[0].2))?;
    let billy = rebecca + 3 * PERSON;
    is(billy, BAGS[1].2).then_some([base + rebecca, base + billy])
}

fn row_flag(id: u32, column: usize) -> bool {
    row_of(table(), id).is_some_and(|(_, row)| row[column] == 1)
}

fn large(id: u32) -> bool { row_flag(id, 3) }
fn stacks(id: u32) -> bool { row_flag(id, 4) }

fn gun(id: u32) -> bool {
    row_of(table(), id).is_some_and(|(category, _)| category == "Weapons") && !matches!(id, 2 | 14)
}

/// "bag:3" is Rebecca's fourth place, "box:3" Billy's.
fn place_at(base: usize, at: &str) -> Result<(usize, usize)> {
    match at_ref(at)? { (BAG, line) if line < PLACES => Ok((0, base + BAGS[0].3 + line * 8)), (BOX, line) if line < PLACES => Ok((1, base + BAGS[1].3 + line * 8)), _ => gone() }
}

fn items(data: &[u8], base: usize) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    for (person, (_, _, _, bag)) in BAGS.iter().enumerate() {
        let hand = data.u32(base + bag + IN_HAND)?;
        for line in 0..=PLACES {
            let at = base + bag + line * 8;
            let (id, count) = (data.u32(at)?, data.u32(at + 4)?);
            if id == 0 || id == FILLER { continue }
            let row = row_of(table(), id);
            let own = line == PLACES;
            let (gun, stack, equipped) = (gun(id), stacks(id), !own && hand as usize == line);
            let endless = count == ENDLESS;
            let free = !own && !equipped && row.is_some();
            let place = if person == 0 { BAG } else { BOX };
            found.push(json!({ "ref": format!("{place}:{line}"), "id": id, "name": name_of(table(), id), "category": row.map_or("Key items", |(category, _)| category), "quantity": count, "max": if gun || id == RIBBON { i64::from(ENDLESS) } else { PLENTY.max(count.into()) },
                "editable": (gun || stack) && !own, "gun": gun, "stack": stack, "quantityLabel": if gun { "Rounds loaded" } else { "Quantity" }, "place": place, "worn": own || equipped, "removable": free, "movable": free, "replaceable": false,
                "note": if own { "Always carried" } else if endless { "Infinite" } else if equipped { "In hand" } else if large(id) { "Takes two places" } else { "" } }));
        }
    }
    Ok(found)
}

fn sheet(data: &[u8], base: usize, slot: usize) -> Result<Value> {
    let mut fields = Vec::new();
    let point = data.byte(base + POINT)?;
    let people = health_places(data, base);
    if let Some(places) = people {
        for ((key, name, full, _), at) in BAGS.iter().zip(places) {
            let value = i64::from(data.u32(at)?);
            fields.push(noted(labeled(field(key, value, "Health", 1, TOUGH.max(value)), &format!("Health of {name}")), &format!("{full} is the full bar.")));
        }
    }
    let saves = i64::from(data.u32(base + SAVES)?);
    fields.push(noted(labeled(field("Saves", saves, "Game", 0, 9999.max(saves)), "Times saved"), "The game counts it for the rank."));
    fields.push(noted(labeled(time_field("PlayTime", (data.f32(base + TIME)? / TICKS) as i64, "Game"), "Play time"), "Under three hours and a half for the best rank."));
    let items = items(data, base)?;
    let mut presets = Vec::new();
    let weak: Map<String, Value> = fields.iter().filter(|field| field["group"] == "Health" && field["value"].as_i64().is_some_and(|now| now < TOUGH)).map(|field| (field["key"].string(), TOUGH.into())).collect();
    if !weak.is_empty() && point != FINISHED { presets.push(preset("god", "God mode", "heart", "30,000 health for Rebecca and Billy, when the full bars are 150 and 250.", json!({ "fields": weak }))) }
    let endless = values(&items, |item| item["gun"] == true || item["id"] == RIBBON, |_| ENDLESS.into());
    if !endless.is_empty() { presets.push(preset("ammo", "Infinite ammo and ribbons", "ammo", "The number the game itself uses for its infinite weapons.", json!({ "quantities": endless }))) }
    let stacked = values(&items, |item| item["stack"] == true && item["id"] != RIBBON, |_| 255);
    if !stacked.is_empty() { presets.push(preset("stacks", "Fill every stack", "bag", "255 of each, the most a place holds in the game.", json!({ "quantities": stacked }))) }
    let run: Map<String, Value> = [("PlayTime", 7200), ("Saves", 0)].into_iter().filter(|(key, most)| fields.iter().any(|field| field["key"] == *key && field["value"].as_i64().is_some_and(|now| now > *most))).map(|(key, most)| (key.into(), most.into())).collect();
    if !run.is_empty() && point != FINISHED { presets.push(preset("trophies", "Trophies: a perfect run", "trophy", "Two hours and no save: what the rank S and \"Save Your Prayers\" look at when the game ends.", json!({ "fields": run }))) }
    let mode = if data.byte(base + WESKER)? == 1 { "Wesker mode" } else { "Main game" };
    let warnings: Vec<&str> = if point == FINISHED { vec!["This slot is a finished game: \"Once Again\" starts a new one from it. Health and items only matter in a game in progress."] } else { vec![] };
    Ok(json!({ "id": slot.to_string(), "file": FILE, "name": if mode == "Main game" { "Rebecca and Billy" } else { "Wesker and Rebecca" }, "place": format!("Slot {}", slot + 1), "slot": slot + 1, "fields": fields, "inventory": items, "canAdd": OFFERED,
        "separateCopies": ["Weapons", "Healing", "Key items"], "panels": [], "places": [place(BAG, "Rebecca's bag", PLACES), place(BOX, "Billy's bag", PLACES)], "groups": [], "presets": presets, "warnings": warnings,
        "about": [["Mode", mode], ["Difficulty", DIFFICULTIES.get(usize::from(data.byte(base + DIFFICULTY)?)).copied().unwrap_or("Unknown")], ["State", if point == FINISHED { "Game completed" } else { "In progress" }]] }))
}

pub fn inspect(path: &Path) -> Result {
    let data = files::read(&save_file(path, FILE)?)?;
    let characters = slots(&data)?.into_iter().enumerate().filter(|(_, base)| used(&data, *base)).map(|(slot, base)| sheet(&data, base, slot)).collect::<Result<Vec<_>>>()?;
    if characters.is_empty() { bail!("Every slot of this save is empty.") }
    Ok(json!({ "editor": "resident-evil-0", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(OFFERED.iter().map(|category| ((*category).into(), crate::js::list(&table().0[*category]).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

fn put(data: &mut [u8], at: usize, id: u32, count: u32) -> Result<()> {
    data.set(at, &[id.to_le_bytes(), count.to_le_bytes()].concat())
}

/// A free place of a bag. A large weapon starts on the left of a row.
fn put_in(data: &mut [u8], base: usize, person: usize, id: u32, count: u32) -> Result<()> {
    let start = base + BAGS[person].3;
    let free = |line: usize| data.u32(start + line * 8).is_ok_and(|id| id == 0);
    let line = (0..PLACES).step_by(if large(id) { 2 } else { 1 }).find(|line| free(*line) && (!large(id) || free(line + 1)));
    let line = line.ok_or_else(|| Error::new(format!("{} has no room for {}{}.", BAGS[person].1, name_of(table(), id), if large(id) { ", which takes two places side by side" } else { "" })))?;
    put(data, start + line * 8, id, count)?;
    if large(id) { put(data, start + line * 8 + 8, FILLER, 1)? }
    Ok(())
}

fn take_out(data: &mut [u8], at: usize) -> Result<(u32, u32)> {
    let (id, count) = (data.u32(at)?, data.u32(at + 4)?);
    put(data, at, 0, 0)?;
    if large(id) && data.u32(at + 8)? == FILLER { put(data, at + 8, 0, 0)? }
    Ok((id, count))
}

fn change_items(data: &mut [u8], base: usize, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let shown = items(data, base)?;
    let item = |at: &str| shown.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    for (at, quantity) in each(changes, "quantities") {
        let was = item(at)?;
        let name = was["name"].text();
        if was["editable"] != true { bail!("The quantity of {name} cannot change.") }
        let quantity = clamp(quantity, 0, was["max"].as_i64().unwrap_or(PLENTY), name)?;
        data.put32(place_at(base, at)?.1 + 4, quantity)?;
        done.push(if quantity == i64::from(ENDLESS) { format!("{name}: infinite") } else { format!("{name} x{quantity}") });
    }
    for at in list(changes, "remove") {
        let was = item(at.text())?;
        if was["removable"] != true { return worn(was["name"].text()) }
        take_out(data, place_at(base, at.text())?.1)?;
        done.push(format!("{} removed", was["name"].text()));
    }
    // Everything leaves its place first: two bags can exchange their items.
    let mut moving = Vec::new();
    for (at, to_billy) in moves(changes)? {
        let was = item(at)?;
        if was["movable"] != true { return worn(was["name"].text()) }
        let (person, place) = place_at(base, at)?;
        if (person == 1) == to_billy || data.u32(place)? == 0 { continue }
        moving.push((take_out(data, place)?, usize::from(to_billy), was["name"].text()));
    }
    moving.sort_by_key(|((id, _), ..)| !large(*id));
    for ((id, count), person, name) in moving {
        put_in(data, base, person, id, count)?;
        done.push(format!("{name} given to {}", BAGS[person].1));
    }
    let mut adding = list(changes, "add").iter().map(|change| wanted(table(), &OFFERED, change).map(|found| (found, change))).collect::<Result<Vec<_>>>()?;
    adding.sort_by_key(|((id, ..), _)| !large(*id));
    for ((id, _, row), change) in adding {
        let copies = clamp_or(change.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let usual = row[2].as_i64().unwrap_or(1);
        let count = if stacks(id) { clamp_or(change.key("quantity"), usual, 1, PLENTY, "Quantity")? } else { usual };
        for _ in 0..copies { put_in(data, base, usize::from(change.key("to") == BOX), id, count as u32)? }
        done.push(added(row[1].text(), stacks(id).then_some(count), copies));
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = save_file(path, FILE)?;
    let mut data = files::read(&file)?;
    let slot = clamp(changes.key("character"), 0, 19, "Slot")? as usize;
    let base = slots(&data)?[slot];
    if !used(&data, base) { bail!("This slot is empty.") }
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        match key {
            "Saves" => { let value = clamp(value, 0, 9999, "Times saved")?; data.put32(base + SAVES, value)?; done.push(format!("Times saved = {value}")) }
            "PlayTime" => { let value = clamp(value, 0, LONGEST, "Play time")?; data.set(base + TIME, &(value as f32 * TICKS).to_le_bytes())?; done.push(format!("Play time = {}", hours(value))) }
            _ => {
                let person = BAGS.iter().position(|bag| bag.0 == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
                let at = health_places(&data, base).ok_or_else(|| Error::new("The health of the characters was not found in this save."))?[person];
                let value = clamp(value, 1, TOUGH.max(data.u32(at)?.into()), "Health")?;
                data.put32(at, value)?;
                done.push(format!("Health of {key} = {value}"));
            }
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
        let mut data = vec![0u8; 0xC0 + 20 * (HEAD + SLOT) + 0x100];
        for (slot, name) in NAMES.iter().enumerate() {
            let at = 0xC0 + slot * (HEAD + SLOT);
            data.set(TABLE + slot * 8, &(at as u64).to_le_bytes()).unwrap();
            data.put32(at, (*name).into()).unwrap();
            data.put32(at + 8, SLOT as i64).unwrap();
        }
        let base = 0xC0 + 2 * (HEAD + SLOT);
        data[base + POINT] = 3;
        data.set(base + TIME, &3000f32.to_le_bytes()).unwrap();
        for (at, full) in [(0x111C, 150u8), (0x1230, 250)] {
            data.put32(base + at, 80).unwrap();
            data.put32(base + at - 0x24, full.into()).unwrap();
            data.set(base + at + 4, &[full, 1, 0xEF, 0xEE]).unwrap();
        }
        for (person, line, id, count) in [(0, 0, 4, 15), (0, 1, 32, 30), (0, 2, 6, 7), (0, 3, FILLER, 1), (0, 6, 123, 1), (1, 0, 3, 15), (1, 6, 106, 1)] { put(&mut data, base + BAGS[person].3 + line * 8, id, count).unwrap() }
        data.put32(base + BAGS[1].3 + IN_HAND, u32::MAX.into()).unwrap();
        data
    }

    #[test]
    fn the_two_bags_change() {
        let folder = std::env::temp_dir().join(format!("gte-re0-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILE), synthetic()).unwrap();
        assert!(apply(&folder, &json!({ "character": "2", "remove": ["bag:0"] })).is_err(), "the weapon in hand stays");
        apply(&folder, &json!({ "character": "2", "fields": { "Rebecca": 30000, "Billy": 200, "PlayTime": 60 }, "quantities": { "bag:0": 65535, "bag:1": 255 }, "move": { "bag:2": "box" },
            "add": [{ "id": 23, "category": "Weapons" }, { "id": 53, "category": "Healing", "to": "box" }] })).unwrap();
        let sheet = inspect(&folder).unwrap()["characters"][0].clone();
        let held: Vec<_> = crate::js::list(&sheet["inventory"]).iter().map(|item| (item["ref"].string(), item["name"].string(), item["quantity"].as_i64().unwrap())).collect();
        assert_eq!(held, [("bag:0".into(), "Handgun (Rebecca)".into(), 65535), ("bag:1".into(), "Handgun Ammo".into(), 255), ("bag:2".into(), "Rocket Launcher".into(), 2), ("bag:6".into(), "Mixing Set".into(), 1),
            ("box:0".into(), "Handgun (Billy)".into(), 15), ("box:1".into(), "First Aid Spray".into(), 1), ("box:2".into(), "Shotgun".into(), 7), ("box:6".into(), "Lighter".into(), 1)]);
        assert_eq!(crate::js::list(&sheet["fields"]).iter().map(|field| field["value"].as_i64().unwrap()).collect::<Vec<_>>(), [30000, 200, 0, 60]);
        let error = apply(&folder, &json!({ "character": "2", "add": [{ "id": 5, "category": "Weapons", "copies": 2 }] })).unwrap_err().to_string();
        assert!(error.contains("two places side by side"), "{error}");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
