//! Rise of the Ronin (PS5): APP.BIN.
//!
//! Plain numbers, and two games of the same size in one file. Everything carried is a record of 200
//! bytes; a piece of gear has eight more, for the place it is worn at. The layout was read in a save.
//! The names of the weapons and of the effects come from the players of the FearLess forum: the
//! others keep their number until the list of the game is known.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const MAGIC: &[u8] = &[5, 0x20, 0x10, 0x23];
const HEAD: usize = 0x18;
const GAME: usize = 0x82_7018;
const LENGTH: usize = 0x104_E060;
const GOLD: usize = 0x9_62D8;
const GEAR: usize = 0x9_6700;
const GEAR_COUNT: usize = 2320;
const GEAR_SIZE: usize = 208;
/// What you carry; the places after it belong to the story and to the others.
const MINE: usize = 2000;
const THINGS: usize = GEAR + GEAR_COUNT * GEAR_SIZE;
const THING_COUNT: usize = 5500;
const THING_SIZE: usize = 200;
/// From here on, the things are materials and the game keeps 9,999 of them.
const MATERIALS: usize = 4490;
// The numbers of a record.
const NUMBER: usize = 0;
const GRADE: usize = 2;
const QUANTITY: usize = 4;
const INDEX: usize = 8;
const FLAGS: usize = 12;
const ORDER: usize = 16;
const OWN: usize = 24;
const EFFECTS: usize = 48;
const EFFECT_SIZE: usize = 20;
const COUNTS: usize = 172;
const LIST: usize = 180;
const WORN: usize = 200;
const NOT_WORN: u32 = 17;
/// Seven places, but the list of their numbers holds six.
const MOST_EFFECTS: usize = 6;
const STRONGEST: i64 = 10_000;
const MOST_GOLD: i64 = 999_999_999;
const SILVER: i64 = 0xCC46;
const MOST_SILVER: i64 = 99_999;
const BEST_GRADE: i64 = 8;
const NO_EFFECT: i64 = 0xFFFF_FFFF;
const MISSING: &str = "No save of Rise of the Ronin here (APP.BIN).";
/// Attack, damage taken, health, Ki recovery, Ki attack, health on a Counterspark.
const BEST: [i64; MOST_EFFECTS] = [0x3E82, 0xC7F1, 0x040D, 0x2901, 0xC537, 0x00A5];

fn names() -> Table { table("rise-of-the-ronin") }

pub fn is_save(name: &str) -> bool { name.eq_ignore_ascii_case("app.bin") }

fn read(path: &Path) -> Result<(PathBuf, Vec<u8>)> {
    let file = file_of(path, &is_save, MISSING)?;
    let data = files::read(&file)?;
    if data.len() != LENGTH || !data.starts_with(MAGIC) { bail!("This is not a decrypted save of Rise of the Ronin, or another version of the game wrote it.") }
    Ok((file, data))
}

fn starts() -> impl Iterator<Item = (usize, usize)> {
    (0..GEAR_COUNT).map(|index| (index, GEAR + index * GEAR_SIZE)).chain((0..THING_COUNT).map(|index| (GEAR_COUNT + index, THINGS + index * THING_SIZE)))
}

fn half(data: &[u8], at: usize) -> i64 { i64::from(data.u32(at).unwrap_or(0) & 0xFFFF) }
fn whole(data: &[u8], at: usize) -> i64 { i64::from(data.u32(at).unwrap_or(0)) }

/// The effects of a piece: (number, strength)
fn effects(data: &[u8], at: usize) -> Vec<(i64, i64)> {
    (0..=MOST_EFFECTS).map(|index| (half(data, at + EFFECTS + index * EFFECT_SIZE + 2), half(data, at + EFFECTS + index * EFFECT_SIZE))).filter(|(number, _)| *number != 0).collect()
}

fn category(index: usize, names: &Table, id: i64) -> (&'static str, String) {
    let found = named(names, id).map(|(_, name)| name);
    if index < GEAR_COUNT {
        return match name_in(names, "Weapons", id) { Some(name) => ("Weapons", name), None => ("Gear", found.unwrap_or_else(|| format!("Gear {id:04X}"))) };
    }
    let category = if index >= GEAR_COUNT + MATERIALS { "Materials" } else { "Items" };
    (category, found.unwrap_or_else(|| format!("{} {id:04X}", if category == "Items" { "Item" } else { "Material" })))
}

fn piece(data: &[u8], index: usize, at: usize, names: &Table) -> Option<Value> {
    let (id, quantity) = (half(data, at + NUMBER), whole(data, at + QUANTITY));
    if id == 0 { return None }
    let (category, name) = category(index, names, id);
    if index >= GEAR_COUNT {
        let most = if id == SILVER { MOST_SILVER } else if category == "Materials" { 9_999 } else { 99 };
        let mut thing = stack(index, id, &name, category, quantity, if quantity == 1 && category == "Items" { 1 } else { most });
        thing["removable"] = false.into();
        if quantity == 1 && category == "Items" { thing["editable"] = false.into() }
        return Some(thing);
    }
    let worn = data.u32(at + WORN).unwrap_or(NOT_WORN) != NOT_WORN && index < MINE;
    let own = effects(data, at);
    let mut lines = vec![json!({ "key": "grade", "label": "Grade", "value": half(data, at + GRADE), "number": true, "min": 0, "max": BEST_GRADE.max(half(data, at + GRADE)) })];
    for slot in 0..MOST_EFFECTS {
        let (number, strength) = own.get(slot).copied().unwrap_or((NO_EFFECT, 0));
        lines.push(json!({ "key": format!("effect{slot}"), "label": format!("Effect {}", slot + 1), "value": number, "pool": "effects", "optional": true }));
        lines.push(json!({ "key": format!("strength{slot}"), "label": "Strength", "value": strength, "number": true, "min": 0, "max": STRONGEST.max(strength) }));
    }
    let mut thing = single(index, id, &name, category);
    thing["worn"] = worn.into();
    thing["note"] = if worn { "Equipped".into() } else if index >= MINE { "Of the story".into() } else { Value::Null };
    thing["removable"] = (!worn && index < MINE).into();
    thing["replaceable"] = (index < MINE).into();
    thing["effects"] = lines.into();
    Some(thing)
}

fn game(data: &[u8], number: usize, file: &str) -> Option<Value> {
    let names = names();
    let mut sheet = Sheet { id: format!("game{number}"), file: file.into(), name: format!("Game {}", number + 1), add: vec!["Weapons"], apart: vec!["Weapons"], ..Sheet::default() };
    sheet.items = starts().filter_map(|(index, at)| piece(data, index, at, &names)).collect();
    if sheet.items.is_empty() { return None }
    sheet.fields.push(field("Gold", whole(data, GOLD), "Money", 0, MOST_GOLD.max(whole(data, GOLD))));
    let worn: Map<String, Value> = sheet.items.iter().filter(|item| item["worn"] == true && !(0..MOST_EFFECTS).all(|slot| item["effects"][1 + slot * 2]["value"] == BEST[slot] && item["effects"][2 + slot * 2]["value"] == STRONGEST)).map(|item| {
        let chosen: Map<String, Value> = BEST.iter().enumerate().flat_map(|(slot, id)| [(format!("effect{slot}"), json!(id)), (format!("strength{slot}"), json!(STRONGEST))]).collect();
        (item["ref"].string(), chosen.into())
    }).collect();
    let rich = sheet.below(&[("Gold", MOST_GOLD)]);
    let silver: Map<String, Value> = sheet.stacks().into_iter().filter(|(at, _)| sheet.items.iter().any(|item| item["ref"] == *at && item["id"] == SILVER)).collect();
    sheet.button("money", "All the money", "coin", "999,999,999 gold and 99,999 silver.", json!({ "fields": rich, "quantities": silver }));
    sheet.button("god", "God mode: the strongest effects on what you wear", "heart", "Attack, damage taken, health, Ki recovery, Ki attack and health on a Counterspark, each at 10,000, on every piece you have equipped. They take the place of its effects.", json!({ "effects": worn }));
    let stacks = sheet.stacks();
    sheet.button("items", "Fill every stack", "bag", "99 of each item and 9,999 of each material you have.", json!({ "quantities": stacks }));
    let plain: Map<String, Value> = sheet.items.iter().filter(|item| item["effects"].is_array() && item["note"] != "Of the story").filter(|item| item["effects"][0]["value"].as_i64().is_some_and(|now| now < BEST_GRADE)).map(|item| (item["ref"].string(), json!({ "grade": BEST_GRADE }))).collect();
    sheet.button("grade", "Every weapon and piece of gear at grade 8", "star", "The highest one seen in a save.", json!({ "effects": plain }));
    sheet.warnings.push("Not tried in the game yet: keep the backup. A piece or a material without a name keeps its number, until the list of the game is known. What was found: money, items, materials, weapons, accessories and their effects.".into());
    Some(sheet.json())
}

fn slot_of(data: &[u8], number: usize) -> &[u8] { &data[HEAD + number * GAME..][..GAME] }

pub fn inspect(path: &Path) -> Result {
    let (file, data) = read(path)?;
    let name = files::name_of(&file);
    let games: Vec<Value> = (0..2).filter_map(|number| game(slot_of(&data, number), number, &name)).collect();
    if games.is_empty() { bail!("There is no game in this save yet.") }
    let names = names();
    let rows = crate::js::list(&names.0["Effects"]);
    // An effect whose name is not known can stay, and can be copied from a piece to another.
    let mut pool: Vec<i64> = rows.iter().filter_map(|row| row[0].as_i64()).collect();
    let mut called: Map<String, Value> = rows.iter().map(|row| (format!("effects:{}", row[0]), row[1].clone())).collect();
    for number in 0..2 {
        for (_, at) in starts().take(GEAR_COUNT) {
            for (id, _) in effects(slot_of(&data, number), at) { if !pool.contains(&id) { pool.push(id); called.insert(format!("effects:{id}"), format!("Effect {id:04X}").into()); } }
        }
    }
    Ok(json!({ "editor": "rise-of-the-ronin", "characters": games, "effectPools": { "effects": pool }, "effectNames": called }))
}

pub fn catalog() -> Value { offers(&names(), &["Weapons"]) }

fn write_effects(data: &mut [u8], at: usize, chosen: &[(i64, i64)]) -> Result<()> {
    for index in 0..=MOST_EFFECTS {
        let (number, strength) = chosen.get(index).copied().unwrap_or((0, 0));
        data.put32(at + EFFECTS + index * EFFECT_SIZE, number << 16 | strength)?;
    }
    let most = whole(data, at + COUNTS).max(chosen.len() as i64);
    data.put32(at + COUNTS, most)?;
    data.put32(at + COUNTS + 4, chosen.len() as i64)?;
    for index in 0..MOST_EFFECTS { data.put16(at + LIST + index * 2, chosen.get(index).map_or(0, |effect| effect.0))? }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut all) = read(path)?;
    let number = changes.key("character").text().strip_prefix("game").and_then(|number| number.parse::<usize>().ok()).filter(|number| *number < 2).ok_or_else(|| Error::new("Unknown game."))?;
    let data = &mut all[HEAD + number * GAME..][..GAME];
    let names = names();
    let mut done = Vec::new();
    let place = |at: &str| at.parse::<usize>().ok().and_then(|index| starts().nth(index)).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    let what = |data: &[u8], index: usize, at: usize| category(index, &names, half(data, at + NUMBER)).1;
    for (key, value) in each(changes, "fields") {
        if key != "Gold" { bail!("Unknown value {key}.") }
        let value = clamp(value, 0, MOST_GOLD.max(whole(data, GOLD)), "Gold")?;
        data.put32(GOLD, value)?;
        done.push(format!("Gold = {value}"));
    }
    for (at, value) in each(changes, "quantities") {
        let (index, at) = place(at)?;
        let shown = piece(data, index, at, &names).ok_or_else(|| Error::new("This item is no longer in the inventory."))?;
        let value = clamp(value, 1, shown["max"].as_i64().unwrap_or(1), shown["name"].text())?;
        data.put32(at + QUANTITY, value)?;
        done.push(format!("{} x{value}", shown["name"].text()));
    }
    let mut changed = Vec::new();
    for (at, chosen) in each(changes, "effects") {
        let (index, at) = place(at)?;
        if index >= GEAR_COUNT || half(data, at + NUMBER) == 0 { return gone() }
        if !chosen["grade"].is_null() { data.put16(at + GRADE, clamp(&chosen["grade"], 0, BEST_GRADE.max(half(data, at + GRADE)), "Grade")?)? }
        let mut own = effects(data, at);
        own.truncate(MOST_EFFECTS);
        own.resize(MOST_EFFECTS, (NO_EFFECT, 0));
        for (slot, effect) in own.iter_mut().enumerate() {
            if let Some(id) = chosen[format!("effect{slot}")].as_i64() { effect.0 = id }
            if !chosen[format!("strength{slot}")].is_null() { effect.1 = clamp(&chosen[format!("strength{slot}")], 0, STRONGEST.max(effect.1), "Strength")? }
        }
        own.retain(|(id, _)| (1..=0xFFFF).contains(id));
        write_effects(data, at, &own)?;
        changed.push(what(data, index, at));
    }
    counted(&mut done, "Gear", changed);
    for (at, new) in each(changes, "replace") {
        let (index, at) = place(at)?;
        let (id, _, name) = wanted(&names, new)?;
        if index >= MINE || half(data, at + NUMBER) == 0 { return gone() }
        let old = what(data, index, at);
        data.put16(at + NUMBER, id.into())?;
        done.push(replaced(&old, &name));
    }
    for at in list(changes, "remove") {
        let (index, at) = place(at.text())?;
        let name = what(data, index, at);
        if index >= MINE || data.u32(at + WORN)? != NOT_WORN { return worn(&name) }
        write_effects(data, at, &[])?;
        for (field, value) in [(NUMBER, 0), (QUANTITY, 0), (INDEX, NO_EFFECT), (FLAGS, 2), (ORDER, NO_EFFECT), (ORDER + 4, NO_EFFECT), (OWN, 0), (COUNTS, 0)] { data.put32(at + field, value)? }
        done.push(format!("{name} removed"));
    }
    for new in list(changes, "add") {
        let (id, _, name) = wanted(&names, new)?;
        for _ in 0..clamp_or(new.key("copies"), 1, 1, 50, "Copies")? {
            let (_, at) = starts().take(MINE).find(|(_, at)| half(data, at + NUMBER) == 0).ok_or_else(|| Error::new("There is no free place left for a weapon."))?;
            let highest = |data: &[u8], field: usize| starts().map(|(_, at)| whole(data, at + field)).filter(|value| *value != NO_EFFECT).max().unwrap_or(0) + 1;
            let (own, order) = (highest(data, OWN), highest(data, ORDER));
            for (field, value) in [(NUMBER, i64::from(id) | 1 << 16), (QUANTITY, 1), (INDEX, 0), (FLAGS, 0x1800), (ORDER, order), (ORDER + 4, 0), (OWN, own), (WORN, NOT_WORN.into())] { data.put32(at + field, value)? }
        }
        done.push(added(&name, None, 1));
    }
    let written = keep(&file, &all, |data| if data.len() == LENGTH { Ok(()) } else { Err(Error::new("The save changed size.")) })?;
    Ok(json!({ "written": written["written"], "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One game with a worn sword, a stack and a material.
    fn made() -> Vec<u8> {
        let mut all = vec![0u8; LENGTH];
        all[..4].copy_from_slice(MAGIC);
        let data = &mut all[HEAD..][..GAME];
        for (_, at) in starts().take(GEAR_COUNT) { data.put32(at + WORN, NOT_WORN.into()).unwrap() }
        for (at, id, quantity) in [(GEAR, 0xFA7F | 3 << 16, 1), (THINGS + THING_SIZE * 2, SILVER, 5), (THINGS + THING_SIZE * MATERIALS, 0x3E3B, 7)] {
            for (field, value) in [(NUMBER, id), (QUANTITY, quantity), (OWN, 40)] { data.put32(at + field, value).unwrap() }
        }
        data.put32(GEAR + WORN, 3).unwrap();
        write_effects(data, GEAR, &[(0x6D08, 400), (0x1234, 50)]).unwrap();
        all
    }

    #[test]
    fn the_money_the_stacks_and_the_effects_change() {
        let folder = tests_folder("ronin");
        let file = folder.join("APP.BIN");
        std::fs::write(&file, made()).unwrap();
        let first = || inspect(&file).unwrap()["characters"][0].clone();
        let sheet = first();
        assert_eq!(sheet["inventory"].as_array().unwrap().iter().map(|item| item["name"].text()).collect::<Vec<_>>(), ["Uchigatana", "Silver", "Material 3E3B"]);
        assert_eq!(inspect(&file).unwrap()["effectNames"]["effects:4660"], "Effect 1234");
        for id in ["money", "items", "god"] {
            let preset = sheet["presets"].as_array().unwrap().iter().find(|preset| preset["id"] == id).unwrap_or_else(|| panic!("{id}"));
            let mut changes = preset["changes"].clone();
            changes["character"] = "game0".into();
            apply(&file, &changes).unwrap();
        }
        let data = std::fs::read(&file).unwrap();
        let data = slot_of(&data, 0);
        assert_eq!((whole(data, GOLD), whole(data, THINGS + THING_SIZE * 2 + QUANTITY), whole(data, THINGS + THING_SIZE * MATERIALS + QUANTITY)), (MOST_GOLD, MOST_SILVER, 9_999));
        assert_eq!(effects(data, GEAR), BEST.map(|id| (id, STRONGEST)));
        assert_eq!((whole(data, GEAR + COUNTS + 4), half(data, GEAR + LIST + 2)), (6, BEST[1]));
    }

    #[test]
    fn a_weapon_comes_and_goes() {
        let folder = tests_folder("ronin-add");
        let file = folder.join("APP.BIN");
        std::fs::write(&file, made()).unwrap();
        apply(&file, &json!({ "character": "game0", "add": [{ "id": 0x3F51, "category": "Weapons", "copies": 2 }] })).unwrap();
        let items = || inspect(&file).unwrap()["characters"][0]["inventory"].clone();
        assert_eq!((items()[1]["name"].text(), items()[2]["name"].text()), ("Dragon Spear", "Dragon Spear"));
        assert!(apply(&file, &json!({ "character": "game0", "remove": ["0"] })).is_err(), "it is worn");
        apply(&file, &json!({ "character": "game0", "remove": ["1", "2"], "effects": { "0": { "effect0": NO_EFFECT, "grade": 8 } } })).unwrap();
        let data = std::fs::read(&file).unwrap();
        assert_eq!(effects(slot_of(&data, 0), GEAR), [(0x1234, 50)]);
        assert_eq!(items().as_array().unwrap().len(), 3);
    }
}
