//! Resident Evil 6 (savedata.bin): one profile, and what each of the eight
//! characters carries.
//!
//! The PC format was described by lightningdotnet's editor (MIT), RE6CabbyCodes
//! (SirCabby) and UniversalSaveEditor (DanCarrillo11); the checksum of the PS4 by
//! hzhreal. The PS4 file has fewer bytes and other places, found by comparing.
use super::*;
use std::sync::OnceLock;

const FILE: &str = super::five::FILE;
const SIZE: usize = 28_712;
const VERSION: [u8; 8] = [0x00, 0x18, 0x07, 0x12, 0x00, 0x70, 0, 0];
const VERSION_AT: usize = 0x28;
const SUM: usize = 0x30;
const FROM: usize = 0x34;

const SKILLS: usize = 0x728;
const LOCKED: [&str; 3] = ["Locked", "For sale", "Owned"];
const OWNED: u8 = 3;
/// Eight sets of three skills.
const SETS: usize = 0x794;
/// The skills of the campaign. The others are for the extra modes.
const CAMPAIGN_SKILLS: usize = 60;
const EMBLEMS: usize = 0x7F4;
const STORIES: [&str; 4] = ["Leon", "Chris", "Jake", "Ada"];
const CHARACTERS: [&str; 8] = ["Leon", "Helena", "Chris", "Piers", "Jake", "Sherry", "Ada", "Agent"];
/// What a character carries: 14 places the game fills by itself, then ten of the bag.
const CARRIED: usize = 0x5B2C;
const CHARACTER: usize = 112;
const QUICK: usize = 14;
const PLACES: usize = 24;
/// The number an empty place counts.
const NOTHING: i64 = -2;
const OFFERED: [&str; 2] = ["Ammo", "Healing"];

const NUMBERS: [Number; 2] = [
    stat("Points", "Skill points", "Game", 0x720, Size::Word, 9_999_999, "To buy the skills."),
    stat("PlayTime", "Play time", "Game", 0x9B4, Size::Time, 0, ""),
];
const PANELS: [Bits; 2] = [
    Bits { id: "stages", title: "The Mercenaries", note: "The second ten are for The Mercenaries No Mercy.", at: 0x99C, names: &["Urban Chaos", "Steel Beast", "Mining the Depths", "Rail Yard", "High Seas Fortress", "The Catacombs", "Requiem for War", "Liquid Fire", "Rooftop Mission", "Creature Workshop",
        "No Mercy: Urban Chaos", "No Mercy: Steel Beast", "No Mercy: Mining the Depths", "No Mercy: Rail Yard", "No Mercy: High Seas Fortress", "No Mercy: The Catacombs", "No Mercy: Requiem for War", "No Mercy: Liquid Fire", "No Mercy: Rooftop Mission", "No Mercy: Creature Workshop"] },
    Bits { id: "costumes", title: "Characters and costumes", note: "For the extra modes.", at: 0x9A0, names: &["Leon", "Leon, costume 1", "Leon, costume 2", "Leon, costume 3", "Helena", "Helena, costume 1", "Helena, costume 2", "Helena, costume 3", "Chris", "Chris, costume 1", "Chris, costume 2", "Chris, costume 3",
        "Piers", "Piers, costume 1", "Piers, costume 2", "Piers, costume 3", "Jake", "Jake, costume 1", "Jake, costume 2", "Jake, costume 3", "Sherry", "Sherry, costume 1", "Sherry, costume 2", "Sherry, costume 3", "Ada", "Ada, costume 1", "Ada, costume 2", "Ada, costume 3", "Carla", "Agent"] },
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil-classics/re6.json")))
}

fn skill_names() -> Vec<&'static str> {
    crate::js::list(&table().0["Skills"]).iter().map(|row| row[1].text()).collect()
}

fn row_of_item(id: u32) -> Option<(&'static str, &'static Value)> {
    row_of(table(), id).filter(|(category, _)| *category != "Skills")
}

fn sum(data: &[u8]) -> Result<u32> {
    (FROM..data.len() / 4 * 4).step_by(4).try_fold(0u32, |sum, at| Ok(sum.wrapping_add(data.u32(at)?)))
}

fn check(data: &[u8]) -> Result<()> {
    if data.len() != SIZE || data[VERSION_AT..VERSION_AT + 8] != VERSION { bail!("This is not a save of Resident Evil 6 (PS4).") }
    if data.u32(SUM)? != sum(data)? { bail!("The checksum of this save is wrong: it is damaged, or it was changed by another tool.") }
    Ok(())
}

// ── The profile ──

fn profile_panels(data: &[u8]) -> Result<Vec<Value>> {
    let names = skill_names();
    let state = |skill: usize| -> Result<usize> { Ok(match data.byte(SKILLS + skill)? { 0 => 0, OWNED => 2, _ => 1 }) };
    let skills = |from: usize, to: usize| (from..to).map(|skill| Ok(choice(skill, names[skill], Some(state(skill)?), &LOCKED))).collect::<Result<Vec<_>>>();
    let mut found = vec![panel("skills", "Skills of the campaign", skills(1, CAMPAIGN_SKILLS + 1)?, "The infinite ammo of each weapon is a skill."), panel("extra-skills", "Skills of the extra modes", skills(CAMPAIGN_SKILLS + 1, names.len())?, "")];
    let sets = (0..24).map(|place| Ok(choice(place, &format!("Set {}, skill {}", place / 3 + 1, place % 3 + 1), Some(data.u32(SETS + place * 4)? as usize).filter(|skill| *skill <= CAMPAIGN_SKILLS), &names[..=CAMPAIGN_SKILLS]))).collect::<Result<_>>()?;
    found.push(panel("sets", "Skill sets", sets, "What you equip in the campaign. The skill has to be owned."));
    let emblems = (0..80).map(|emblem| Ok(toggle(emblem, &format!("{}, emblem {}", STORIES[emblem / 20], emblem % 20 + 1), data.byte(EMBLEMS + emblem)? != 0))).collect::<Result<_>>()?;
    found.push(panel("emblems", "Serpent emblems", emblems, "Four in each chapter. They unlock the files of the collection."));
    for bits in &PANELS { found.push(bits.show(data)?) }
    Ok(found)
}

fn profile(data: &[u8]) -> Result<Value> {
    let (fields, panels) = (show_all(&NUMBERS, data, 0)?, profile_panels(data)?);
    let mut presets = Vec::new();
    if fields[0]["value"].as_i64().is_some_and(|now| now < 9_999_999) { presets.push(preset("money", "All the skill points", "soul", "9,999,999 points.", json!({ "fields": { "Points": 9_999_999 } }))) }
    let missing = |id: &str, wanted: &dyn Fn(&str) -> bool| -> Map<String, Value> { panels.iter().find(|panel| panel["id"] == id).map(|panel| crate::js::list(&panel["entries"]).iter().filter(|entry| entry["value"] != 2 && wanted(entry["label"].text())).map(|entry| (entry["key"].string(), 2.into())).collect()).unwrap_or_default() };
    let endless = missing("skills", &|name| name.starts_with("Infinite"));
    if !endless.is_empty() { presets.push(preset("ammo", "Infinite ammo skills", "ammo", "One for each kind of weapon: equip the ones you want.", json!({ "panels": { "skills": endless } }))) }
    let (campaign, extra) = (missing("skills", &|_| true), missing("extra-skills", &|_| true));
    let mut skills = Map::new();
    if !campaign.is_empty() { skills.insert("skills".into(), campaign.into()); }
    if !extra.is_empty() { skills.insert("extra-skills".into(), extra.into()); }
    if !skills.is_empty() { presets.push(preset("skills", "Every skill", "level", "At their last level, for the campaign and the extra modes.", json!({ "panels": skills }))) }
    presets.extend(tick_all("emblems", "Every serpent emblem", "trophy", "The 80 emblems.", &panels, &["emblems"]));
    presets.extend(tick_all("mercenaries", "The Mercenaries, complete", "star", "Every stage, character and costume.", &panels, &["stages", "costumes"]));
    Ok(json!({ "id": "profile", "opensFirst": true, "file": FILE, "name": "Profile", "place": "Skills and bonuses", "tabName": "Overview", "fields": fields, "inventory": [], "canAdd": [], "panels": panels, "panelsName": "Skills and bonuses", "groups": [], "presets": presets, "warnings": [], "about": [] }))
}

fn change_profile(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        NUMBERS.iter().find(|number| number.key == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?.edit(data, 0, value, done)?;
    }
    let (panels, names) = (changes.key("panels"), skill_names());
    let line = |key: &str, lines: std::ops::Range<usize>| key.parse::<usize>().ok().filter(|line| lines.contains(line)).ok_or_else(|| Error::new(format!("Unknown entry {key}.")));
    let mut count = 0;
    for (key, value) in each(panels, "skills").chain(each(panels, "extra-skills")) {
        let skill = line(key, 1..names.len())?;
        data.set(SKILLS + skill, &[[0, 1, OWNED][clamp(value, 0, 2, names[skill])? as usize]])?;
        count += 1;
    }
    if count > 0 { done.push(format!("Skills: {count} changed")) }
    for (key, value) in each(panels, "sets") {
        let place = line(key, 0..24)?;
        let skill = clamp(value, 0, CAMPAIGN_SKILLS as i64, "Skill")?;
        data.put32(SETS + place * 4, skill)?;
        done.push(format!("Set {}, skill {} = {}", place / 3 + 1, place % 3 + 1, names[skill as usize]));
    }
    let mut count = 0;
    for (key, value) in each(panels, "emblems") {
        data.set(EMBLEMS + line(key, 0..80)?, &[on(value).into()])?;
        count += 1;
    }
    if count > 0 { done.push(format!("Serpent emblems: {count} changed")) }
    PANELS.iter().try_for_each(|bits| bits.edit(data, panels, done))
}

// ── What a character carries ──

fn place_at(character: usize, line: usize) -> usize {
    CARRIED + character * CHARACTER + line * 4
}

/// The number of an item, and how many: a signed number.
fn held(data: &[u8], at: usize) -> Result<(u32, i64)> {
    Ok((u32::from(data.u16(at)? & 0xFFF), i64::from(data.u16(at + 2)? as i16)))
}

fn items(data: &[u8], character: usize) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    for line in 0..PLACES {
        let (id, count) = held(data, place_at(character, line))?;
        let Some((category, row)) = row_of_item(id) else { continue };
        // The grenades and sprays of the first places are shown in the bag.
        if count == NOTHING || line < QUICK && category != "Weapons" || line >= QUICK && category == "Weapons" { continue }
        let gun = category == "Weapons" && !matches!(id, 0x100 | 0x118..=0x11A | 0x11F);
        if category == "Weapons" && !gun { continue }
        // Some weapons count the rounds of two magazines, one byte each.
        let count = if gun { count & 0xFF } else { count };
        found.push(json!({ "ref": format!("bag:{line}"), "id": id, "name": row[1], "category": category, "quantity": count, "max": if gun { 255 } else { PLENTY.max(count) }, "editable": true, "gun": gun, "stack": !gun, "quantityLabel": if gun { "Rounds loaded" } else { "Quantity" }, "place": BAG,
            "removable": category == "Ammo" || category == "Healing" && id >= 0x300, "movable": false, "replaceable": false, "note": "" }));
    }
    Ok(found)
}

fn bag(data: &[u8], character: usize) -> Result<Value> {
    let items = items(data, character)?;
    let mut presets = Vec::new();
    let guns = values(&items, |item| item["gun"] == true, |_| 255);
    if !guns.is_empty() { presets.push(preset("ammo", "255 rounds loaded", "ammo", "The most a magazine can hold in the save. The infinite ammo skills never run out.", json!({ "quantities": guns }))) }
    let stacks = values(&items, |item| item["stack"] == true, |item| if item["category"] == "Healing" && item["id"].as_i64() >= Some(0x300) { item["quantity"].as_i64().unwrap_or(0) } else { PLENTY });
    if !stacks.is_empty() { presets.push(preset("stacks", "Fill every stack", "bag", "999 of each ammunition, grenade and spray.", json!({ "quantities": stacks }))) }
    let room = (QUICK..PLACES).map(|line| held(data, place_at(character, line))).filter(|held| held.as_ref().is_ok_and(|(id, _)| *id == 0)).count();
    Ok(json!({ "id": CHARACTERS[character].to_lowercase(), "file": FILE, "name": CHARACTERS[character], "place": "Inventory", "tabName": "Overview", "fields": [], "inventory": items, "canAdd": if room > 0 { &OFFERED[..] } else { &[] }, "separateCopies": ["Healing"], "panels": [], "groups": [], "presets": presets, "warnings": [],
        "places": [place(BAG, "Carried", 0)], "about": [["Free places", &room.to_string()]] }))
}

fn change_bag(data: &mut [u8], character: usize, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let shown = items(data, character)?;
    let item = |at: &str| -> Result<(&Value, usize)> { let line = at_ref(at)?.1; Ok((shown.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the inventory."))?, place_at(character, line))) };
    for (at, quantity) in each(changes, "quantities") {
        let (was, at) = item(at)?;
        let name = was["name"].text();
        let quantity = clamp(quantity, 0, was["max"].as_i64().unwrap_or(PLENTY), name)?;
        let (id, now) = held(data, at)?;
        if was["gun"] == true { data.set(at + 2, &[quantity as u8])? } else {
            data.put16(at + 2, quantity)?;
            // A grenade is also counted in the place it is thrown from.
            for line in 0..QUICK { let quick = place_at(character, line); if held(data, quick)? == (id, now) { data.put16(quick + 2, quantity)? } }
        }
        done.push(format!("{}: {name} x{quantity}", CHARACTERS[character]));
    }
    for at in list(changes, "remove") {
        let (was, at) = item(at.text())?;
        if was["removable"] != true { bail!("{} cannot be removed.", was["name"].text()) }
        data.put32(at, NOTHING << 16)?;
        done.push(format!("{}: {} removed", CHARACTERS[character], was["name"].text()));
    }
    for change in list(changes, "add") {
        let (id, category, row) = wanted(table(), &OFFERED, change)?;
        if category == "Healing" && id < 0x300 { bail!("Unknown item {id}.") }
        let copies = clamp_or(change.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let count = if category == "Ammo" { clamp_or(change.key("quantity"), row[2].as_i64().unwrap_or(1), 1, PLENTY, "Quantity")? } else { 1 };
        for _ in 0..copies {
            let lines = || (QUICK..PLACES).map(|line| place_at(character, line));
            if let Some(at) = lines().find(|at| category == "Ammo" && held(data, *at).is_ok_and(|held| held.0 == id)) {
                let now = held(data, at)?.1;
                data.put16(at + 2, (now + count).min(PLENTY.max(now)))?;
                continue;
            }
            let at = lines().find(|at| held(data, *at).is_ok_and(|held| held.0 == 0)).ok_or_else(|| Error::new(format!("{} has no free place.", CHARACTERS[character])))?;
            data.put16(at, id.into())?;
            data.put16(at + 2, count)?;
        }
        done.push(format!("{}: {}", CHARACTERS[character], added(row[1].text(), (category == "Ammo").then_some(count), copies)));
    }
    Ok(())
}

fn sheets(data: &[u8]) -> Result<Vec<Value>> {
    check(data)?;
    let mut found = vec![profile(data)?];
    for character in 0..CHARACTERS.len() {
        let sheet = bag(data, character)?;
        if !crate::js::list(&sheet["inventory"]).is_empty() { found.push(sheet) }
    }
    Ok(found)
}

pub fn inspect(path: &Path) -> Result {
    Ok(json!({ "editor": "resident-evil-6", "characters": sheets(&files::read(&save_file(path, FILE)?)?)? }))
}

pub fn catalog() -> Value {
    Value::Object(OFFERED.iter().map(|category| ((*category).into(), crate::js::list(&table().0[*category]).iter().filter(|row| row[0].as_i64() > Some(0x200)).map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = save_file(path, FILE)?;
    let mut data = files::read(&file)?;
    check(&data)?;
    let mut done = Vec::new();
    match changes.key("character").text() {
        "profile" => change_profile(&mut data, changes, &mut done)?,
        name => {
            let character = CHARACTERS.iter().position(|character| character.eq_ignore_ascii_case(name)).ok_or_else(|| Error::new(format!("{name} is not in this save.")))?;
            change_bag(&mut data, character, changes, &mut done)?;
        }
    }
    let sum = sum(&data)?;
    data.put32(SUM, sum.into())?;
    finish(&file, &data, |data| sheets(data).map(|_| ()), done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save made here: no save of a player is kept with the sources.
    fn synthetic() -> Vec<u8> {
        let mut data = vec![0u8; SIZE];
        data.set(VERSION_AT, &VERSION).unwrap();
        for character in 0..CHARACTERS.len() { for line in 0..PLACES { data.put32(place_at(character, line), NOTHING << 16).unwrap() } }
        // Leon: a handgun with two magazines, two grenades, and rounds.
        for (line, id, count) in [(0, 0x103, 0x1212), (9, 0x114, 2), (14, 0x201, 90), (15, 0x114, 2)] { data.put16(place_at(0, line), id).unwrap(); data.put16(place_at(0, line) + 2, count).unwrap() }
        let sum = sum(&data).unwrap();
        data.put32(SUM, sum.into()).unwrap();
        data
    }

    #[test]
    fn the_profile_and_a_character_change() {
        let folder = std::env::temp_dir().join(format!("gte-re6-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILE), synthetic()).unwrap();
        apply(&folder, &json!({ "character": "profile", "fields": { "Points": 9_999_999 }, "panels": { "skills": { "29": 2 }, "sets": { "0": 29 }, "emblems": { "79": 1 }, "stages": { "19": 1 } } })).unwrap();
        apply(&folder, &json!({ "character": "leon", "quantities": { "bag:0": 200, "bag:15": 50 }, "add": [{ "id": 0x202, "category": "Ammo" }, { "id": 0x201, "category": "Ammo", "quantity": 10 }, { "id": 0x306, "category": "Healing", "copies": 2 }] })).unwrap();
        let read = inspect(&folder).unwrap()["characters"].clone();
        assert_eq!(crate::js::list(&read).len(), 2, "the characters without anything are left out");
        let held: Vec<_> = crate::js::list(&read[1]["inventory"]).iter().map(|item| (item["name"].string(), item["quantity"].as_i64().unwrap())).collect();
        assert_eq!(held, [("Wing Shooter".into(), 200), ("9mm Ammo".into(), 100), ("Incendiary Grenade".into(), 50), ("12-Gauge Shells".into(), 40), ("Herb (G+R)".into(), 1), ("Herb (G+R)".into(), 1)]);
        let data = std::fs::read(folder.join(FILE)).unwrap();
        assert_eq!((data.u16(place_at(0, 0) + 2).unwrap(), data.u16(place_at(0, 9) + 2).unwrap(), data[SKILLS + 29], data.u32(SETS).unwrap(), data[EMBLEMS + 79], data.u32(0x99C).unwrap()), (0x12C8, 50, OWNED, 29, 1, 1 << 19));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
