//! Onimusha 2: Samurai's Destiny, the remaster (data001Slot.bin on PS4 and PS5).
//!
//! GarlicTransfer Enhanced's own editor. The file is one of the RE Engine: the
//! twenty slots of the game are together in it. The names of its values were
//! found again from their checksums, and the numbers of the items in the tables
//! of the PS2 game (codes of CodeMasters and Datel), then checked in a real save.
use super::common::*;
use super::resident_evil::engine::{Cipher, Class, Data, Save};
use super::resident_evil::{data_files, slot_number};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const GAMES: &str = "Game_work";
const HEADERS: u32 = 0x4448_06c8;
/// The red souls to spend; the save counts the ones that were gathered beside them.
const SOULS: &str = "exp_stock";
const GATHERED: &str = "exp_accumulater";
/// The most the game shows: a higher number is not one of its own.
const RICHEST: i64 = 999_999;
const MOST_SOULS: i64 = 99_999;
const PEOPLE: [&str; 5] = ["Jubei", "Ekei", "Magoichi", "Kotaro", "Oyu"];
/// The game counts in 60ths of a second.
const TICKS: i64 = 60;
/// The longest bar a value of 16 bits can hold, with room for the game to add to it.
const BAR: i64 = 30_000;
const EVERY: i64 = 99;
/// The game counts its items on a signed byte.
const PLENTY: i64 = 127;
const ONE: [&str; 7] = ["Weapons", "Equipment", "Techniques", "Films", "Key items", "Maps", "Books"];
const ADDED: [&str; 11] = ["Healing", "Upgrades", "Ammunition", "Weapons", "Equipment", "Techniques", "Gifts", "Films", "Key items", "Maps", "Books"];

fn names() -> Table { table("onimusha-2") }

fn read(path: &Path) -> Result<(PathBuf, Save)> {
    let file = data_files(path)?.into_iter().find(|file| slot_number(&files::name_of(file)) == Some(1)).ok_or_else(|| Error::new("No data001Slot.bin here: choose the decrypted save folder of the game."))?;
    let save = Save::read(&files::read(&file)?, Cipher::Plain)?;
    if root(&save).is_none() { bail!("This is not a save of Onimusha 2."); }
    Ok((file, save))
}

fn root(save: &Save) -> Option<&Class> {
    save.roots.iter().filter_map(|root| root.data.class()).find(|class| !class.list(GAMES).is_empty())
}

fn root_mut(save: &mut Save) -> Option<&mut Class> {
    save.roots.iter_mut().filter_map(|root| root.data.class_mut()).find(|class| !class.list(GAMES).is_empty())
}

fn header(root: &Class, slot: usize) -> Option<&Class> {
    match root.at(HEADERS) { Some(Data::List(list)) => list.items.get(slot)?.class(), _ => None }
}

fn header_mut(root: &mut Class, slot: usize) -> Option<&mut Class> {
    match root.at_mut(HEADERS) { Some(Data::List(list)) => list.items.get_mut(slot)?.class_mut(), _ => None }
}

fn sheet(slot: usize, game: &Class, header: &Class, file: &str) -> Sheet {
    let mut sheet = Sheet { id: slot.to_string(), file: file.into(), name: "Jubei Yagyu".into(), place: format!("Slot {}", slot + 1), add: ADDED.to_vec(), apart: Vec::new(), ..Sheet::default() };
    sheet.fields.push(labeled(field("money", game.int("money"), "Money and souls", 0, RICHEST.max(game.int("money"))), "Money"));
    let people: Vec<&Class> = game.classes("pl_param").collect();
    if let Some(souls) = people.first().and_then(|one| one.get(SOULS)).map(Data::int) {
        sheet.fields.push(labeled(field("souls", souls, "Money and souls", 0, MOST_SOULS.max(souls)), "Red souls"));
    }
    for (at, (one, name)) in people.iter().zip(PEOPLE).enumerate() {
        for (key, label, value) in [("max_life", "Highest health", one.int("max_life")), ("max_magic", "Highest magic", one.int("max_magic"))] {
            sheet.fields.push(labeled(field(&format!("{key}{at}"), value, name, 1.min(value), BAR.max(value)), label));
        }
    }
    for (key, label) in [("em_kill_num", "Enemies defeated"), ("critical_kill_num", "Issen (critical) kills"), ("chain_critical_max", "Longest chain of Issen")] {
        sheet.fields.push(labeled(field(key, game.int(key), "Records", 0, 99_999.max(game.int(key))), label));
    }
    let table = names();
    for (id, item) in game.classes("Item_work").enumerate() {
        let quantity = item.int("num");
        if quantity < 1 { continue }
        let (category, name) = named(&table, id as i64).unwrap_or(("Other items", format!("Item {id}")));
        sheet.items.push(if ONE.contains(&category) || category == "Other items" { single(id, id, &name, category) } else { stack(id, id, &name, category, quantity, if category == "Ammunition" { PLENTY } else { EVERY }) });
    }
    let shop = game.list("shop_item_work");
    if !shop.is_empty() {
        sheet.panels.push(panel("shop", "Shop", vec![toggle("all", "Everything for sale again", shop.iter().all(|line| line.int() != 0))], "The shops of Imasho sell again what you already bought."));
    }
    let bars: Vec<(String, i64)> = (0..people.len().min(PEOPLE.len())).flat_map(|at| [(format!("max_life{at}"), BAR), (format!("max_magic{at}"), BAR)]).collect();
    let bars = sheet.below(&bars.iter().map(|(key, value)| (key.as_str(), *value)).collect::<Vec<_>>());
    sheet.button("god", "God mode", "shield", "Health and magic at 30,000 for the five heroes, about twenty times the bar of the start.", json!({ "fields": bars }));
    let rich = sheet.below(&[("money", RICHEST), ("souls", MOST_SOULS)]);
    sheet.button("money", "Money and souls", "coin", "999,999 of money and 99,999 red souls, the most the game shows, for the shops and the weapons.", json!({ "fields": rich }));
    let full = sheet.stacks();
    sheet.button("stacks", "Fill every stack", "bag", "127 bullets and arrows, 99 of everything else you carry.", json!({ "quantities": full }));
    for (id, name, icon, note, categories) in [
        ("weapons", "Every weapon and technique", "sword", "The four elemental weapons, the guns, the bows, and every technique book.", &["Weapons", "Techniques"][..]),
        ("equipment", "Every armor and accessory", "head", "The armors at their highest level, the necklaces, the bracelets, and the hat and sunglasses.", &["Equipment"]),
        ("gifts", "Every gift", "bag", "One of each gift, to please Ekei, Magoichi, Kotaro and Oyu.", &["Gifts"]),
        ("films", "Every film", "trophy", "The twenty films of the gallery.", &["Films"]),
    ] {
        let add = missing(&table, game, categories);
        sheet.button(id, name, icon, note, json!({ "add": add }));
    }
    let time = header.int("play_time") / TICKS;
    sheet.about = vec![json!(["Play time", hours(time)]), json!(["Times saved", header.int("save_cnt")])];
    sheet
}

/// A weapon or an armor that grows: ("Buraitou", its level).
fn grown(name: &str) -> Option<(&str, u32)> {
    let (name, level) = name.rsplit_once(" Lv")?;
    Some((name, level.parse().ok()?))
}

/// The other levels of the same weapon: a slot only has one of them.
fn others(table: &Table, category: &str, name: &str) -> Vec<usize> {
    let Some((family, level)) = grown(name) else { return Vec::new() };
    crate::js::list(&table.0[category]).iter().filter(|row| grown(row[1].text()).is_some_and(|(other, at)| other == family && at != level)).map(|row| number(row, 0) as usize).collect()
}

/// The items of some categories that this slot does not have, at their highest level.
fn missing(table: &Table, game: &Class, categories: &[&str]) -> Vec<Value> {
    let bag = game.list("Item_work");
    table.rows().filter(|(category, _)| categories.contains(category)).flat_map(|(category, rows)| rows.iter().map(move |row| (category, row)))
        .filter(|(category, row)| grown(row[1].text()).is_none_or(|(family, level)| !crate::js::list(&table.0[*category]).iter().any(|other| grown(other[1].text()).is_some_and(|(name, more)| name == family && more > level))))
        .filter(|(_, row)| bag.get(number(row, 0) as usize).and_then(Data::class).is_some_and(|item| item.int("num") < 1))
        .map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": 1, "copies": 1 })).collect()
}

pub fn inspect(path: &Path) -> Result {
    let (file, save) = read(path)?;
    let root = root(&save).ok_or_else(|| Error::new("This is not a save of Onimusha 2."))?;
    let name = files::name_of(&file);
    let characters: Vec<Value> = root.classes(GAMES).enumerate().filter_map(|(slot, game)| header(root, slot).filter(|header| header.int("play_time") > 0).map(|header| sheet(slot, game, header, &name).json())).collect();
    if characters.is_empty() { bail!("This save has no game yet: save once in the game first."); }
    Ok(json!({ "editor": "onimusha-2", "characters": characters }))
}

pub fn catalog() -> Value { offers(&names(), &ADDED) }

fn change_field(root: &mut Class, slot: usize, key: &str, value: &Value, done: &mut Vec<String>) -> Result<()> {
    let game = game_mut(root, slot)?;
    match key {
        "money" => {
            let value = clamp(value, 0, RICHEST.max(game.int("money")), "Money")?;
            game.set("money", value);
            done.push(format!("Money = {value}"));
        }
        "souls" => {
            let souls = game.classes_mut("pl_param").next().filter(|one| one.get(SOULS).is_some()).ok_or_else(|| Error::new("Unknown value souls."))?;
            let value = clamp(value, 0, MOST_SOULS.max(souls.int(SOULS)), "Red souls")?;
            let more = value - souls.int(SOULS);
            souls.set(SOULS, value);
            if more > 0 { souls.set(GATHERED, souls.int(GATHERED) + more) }
            done.push(format!("Red souls = {value}"));
        }
        "em_kill_num" | "critical_kill_num" | "chain_critical_max" => {
            let value = clamp(value, 0, 99_999.max(game.int(key)), "Records")?;
            game.set(key, value);
            done.push(format!("{} = {value}", match key { "em_kill_num" => "Enemies defeated", "critical_kill_num" => "Issen (critical) kills", _ => "Longest chain of Issen" }));
        }
        _ => {
            let (bar, at) = key.split_at_checked(key.len().saturating_sub(1)).unwrap_or(("", ""));
            let (true, Ok(at)) = (matches!(bar, "max_life" | "max_magic"), at.parse::<usize>()) else { bail!("Unknown value {key}.") };
            let (one, who) = game.classes_mut("pl_param").nth(at).zip(PEOPLE.get(at)).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
            let value = clamp(value, 0, BAR.max(one.int(bar)), "Health and magic")?;
            one.set(bar, value);
            if bar == "max_life" { one.set("life", value) } else if let Some(magic) = one.list_mut("magic") {
                // One gauge for each weapon; the empty ones belong to weapons the hero does not have.
                magic.iter_mut().filter(|gauge| gauge.int() > 0).for_each(|gauge| gauge.set_int(value));
            }
            done.push(format!("{who}: {} = {value}", if bar == "max_life" { "highest health" } else { "highest magic" }));
            // The list of the slots shows the bar of Jubei.
            if at == 0 { if let Some(header) = header_mut(root, slot) {
                header.set(bar, value);
                header.set(if bar == "max_life" { "life" } else { "magic" }, value);
            } }
        }
    }
    Ok(())
}

fn game_mut(root: &mut Class, slot: usize) -> Result<&mut Class> {
    root.classes_mut(GAMES).nth(slot).ok_or_else(|| Error::new("Unknown slot."))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut save) = read(path)?;
    let slot = changes.key("character").text().parse::<usize>().map_err(|_| Error::new("Unknown slot."))?;
    let table = names();
    let mut done = Vec::new();
    let root = root_mut(&mut save).ok_or_else(|| Error::new("This is not a save of Onimusha 2."))?;
    for (key, value) in each(changes, "fields") { change_field(root, slot, key, value, &mut done)?; }
    let game = game_mut(root, slot)?;
    if each(changes.key("panels"), "shop").any(|(_, value)| on(value)) {
        for line in game.list_mut("shop_item_work").into_iter().flatten() { line.set_int(1); }
        done.push("Shop: everything for sale again".into());
    }
    let mut wanted_numbers: Map<String, Value> = changes.key("quantities").as_object().cloned().unwrap_or_default();
    for at in list(changes, "remove") { wanted_numbers.insert(at.string(), 0.into()); }
    let (mut lines, mut added_lines) = (Vec::new(), Vec::new());
    let bag = game.list_mut("Item_work").ok_or_else(|| Error::new("This slot has no items."))?;
    for (at, value) in &wanted_numbers {
        let id = at.parse::<usize>().map_err(|_| Error::new("Unknown item."))?;
        let Some(item) = bag.get_mut(id).and_then(Data::class_mut) else { return gone() };
        let value = clamp(value, 0, PLENTY.max(item.int("num")), "Quantity")?;
        item.set("num", value);
        let name = named(&table, id as i64).map_or(format!("Item {id}"), |(_, name)| name);
        lines.push(if value == 0 { format!("{name} removed") } else { format!("{name} x{value}") });
    }
    for one in list(changes, "add") {
        let (id, category, name) = wanted(&table, one)?;
        let quantity = if ONE.contains(&category) { 1 } else { clamp_or(one.key("quantity"), 1, 1, PLENTY, "Quantity")? };
        let Some(item) = bag.get_mut(id as usize).and_then(Data::class_mut) else { return gone() };
        let total = if ONE.contains(&category) { 1 } else { (item.int("num").max(0) + quantity).min(PLENTY) };
        item.set("num", total);
        for other in others(&table, category, &name) { if let Some(item) = bag.get_mut(other).and_then(Data::class_mut) { if item.int("num") > 0 { item.set("num", 0) } } }
        added_lines.push(added(&name, (total > 1).then_some(total), 1));
    }
    counted(&mut done, "Items", lines);
    counted(&mut done, "New items", added_lines);
    let data = save.write()?;
    let written = keep(&file, &data, |data| if Save::read(data, Cipher::Plain)?.roots == save.roots { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::resident_evil::engine::{list as classes, murmur3, name, signed, Field};
    use super::*;
    

    /// A small save made from nothing, in the layout of the game.
    fn made() -> Vec<u8> {
        let byte = |value: i64| Data::Number(3, 1, value as u8 as u64);
        let hero = || {
            Class::new("hero", vec![("life", Data::Number(5, 2, 800)), ("max_life", Data::Number(5, 2, 1600)), ("max_magic", Data::Number(5, 2, 1600)), (SOULS, signed(12)), (GATHERED, signed(40))])
        };
        let game = Class::new("game", vec![("money", signed(100)), ("em_kill_num", signed(3)), ("pl_param", classes(vec![hero(), hero()])), ("Item_work", classes((0..410).map(|id| Class::new("item", vec![("num", byte(match id { 1 => 5, 192 => 1, _ => 0 }))])).collect()))]);
        let header = Class::new("header", vec![("play_time", signed(3600 * TICKS)), ("max_life", signed(1600)), ("life", signed(900)), ("save_cnt", signed(2))]);
        let mut root = Class::new("root", vec![("Game_work", classes(vec![game]))]);
        root.fields.push(Field { name: HEADERS, data: classes(vec![header]) });
        Save::new(Cipher::Plain, vec![Field { name: name("root"), data: Data::Class(root) }]).write().unwrap()
    }

    #[test]
    fn a_slot_is_read_and_changed() {
        let folder = tests_folder("onimusha-2");
        let file = folder.join("data001Slot.bin");
        std::fs::write(&file, made()).unwrap();
        let read = inspect(&folder).unwrap();
        let slot = &read["characters"][0];
        assert_eq!((slot["fields"][0]["value"].as_i64(), slot["inventory"][0]["name"].as_str()), (Some(100), Some("Herb")));
        let god = crate::js::list(&slot["presets"]).iter().find(|one| one["id"] == "god").unwrap()["changes"]["fields"].clone();
        apply(&folder, &json!({ "character": "0", "fields": god, "quantities": { "1": 99 }, "add": [{ "id": 193, "category": "Weapons" }] })).unwrap();
        let slot = inspect(&folder).unwrap()["characters"][0].clone();
        let bag: Vec<(&str, i64)> = crate::js::list(&slot["inventory"]).iter().map(|item| (item["name"].as_str().unwrap(), item["quantity"].as_i64().unwrap())).collect();
        assert_eq!(bag, [("Herb", 99), ("Buraitou Lv3", 1)], "a weapon has one level at a time");
        assert_eq!(crate::js::list(&slot["fields"]).iter().find(|field| field["key"] == "max_life0").unwrap()["value"], BAR);
        // The game refuses a file whose last four bytes are not the checksum of the others.
        let raw = std::fs::read(&file).unwrap();
        let (data, sum) = raw.split_at(raw.len() - 4);
        assert_eq!(murmur3(data).to_le_bytes(), sum);
        assert!(apply(&folder, &json!({ "character": "0", "fields": { "money": -1 } })).is_err());
    }
}
