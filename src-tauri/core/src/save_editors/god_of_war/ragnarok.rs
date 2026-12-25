//! God of War Ragnarök and Valhalla, decrypted PS4 and PS5 saves
//! (GOWRSAVE0 to 19 for the story, GOWRSAVE70 and 71 for Valhalla).
//!
//! The bags follow each other in a part whose size is written before it. The
//! chest of the blacksmith keeps the line of what it gave: a new item goes
//! there, and Kratos takes it at the next forge.
use super::*;
use crate::files;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const CHEST: [u8; 8] = [0xB0, 0xBD, 0xD5, 0xE2, 0x37, 0x2D, 0xB6, 0x72];
const COMPANIONS: [u8; 8] = [0x9B, 0xC4, 0x16, 0x8F, 0xFF, 0xB7, 0x7B, 0xE9];
/// The two bags of Valhalla: what is kept, then the run.
const VALHALLA: [[u8; 8]; 2] = [[0xFA, 0x40, 0x76, 0x4A, 0x30, 0xA4, 0x28, 0xC3], [0xCC, 0xB2, 0xBA, 0x36, 0, 0x62, 0xFD, 0xDF]];
const CATEGORIES: [&str; 10] = ["Resources", "Weapon Upgrades", "Hero Upgrades", "Key Items", "Artifacts", "Armour", "Valhalla", "Valhalla Armour", "Stats", "Experience"];
const ADDED: [&str; 4] = ["Resources", "Weapon Upgrades", "Hero Upgrades", "Stats"];
const STACKS: [&str; 4] = ["Resources", "Weapon Upgrades", "Valhalla", "Experience"];
/// What opens the gates and buys everything in Valhalla.
const CURRENCIES: [&str; 6] = ["AC284417EB53989C", "C72D3884CDCD71E3", "FC3109608971D048", "BF6CA471D73D0B11", "43638B838E5D35F5", "27D402DDDEBD7993"];

fn names() -> &'static Names {
    static NAMES: OnceLock<Names> = OnceLock::new();
    NAMES.get_or_init(|| Names::new(include_str!("../../../data/save-editors/god-of-war/items-ragnarok.json")))
}

/// 0 to 19 are the slots of the story, 70 and 71 the ones of Valhalla.
fn number_of(name: &str) -> Option<u32> {
    let name = name.to_uppercase();
    name.strip_prefix("GOWRSAVE")?.parse().ok()
}

pub fn is_save(name: &str) -> bool {
    number_of(name).is_some()
}

fn place_name(number: u32) -> String {
    match number { 0..=9 => format!("Autosave {}", number + 1), 10..=69 => format!("Slot {}", number - 9), 70 => "Valhalla, the shore".into(), _ => "Valhalla, the run".into() }
}

fn save_files(path: &Path) -> Result<Vec<PathBuf>> {
    if files::is_file(path) { return Ok(vec![path.into()]); }
    let mut found: Vec<(u32, PathBuf)> = files::entries(path)?.into_iter().filter(|entry| entry.file).filter_map(|entry| number_of(&entry.name).map(|number| (number, entry.path))).collect();
    found.sort();
    if found.is_empty() { bail!("No GOWRSAVE file here: choose the decrypted save of the game."); }
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

/// Every bag of the save, in its order.
fn bags(data: &[u8]) -> Result<Vec<Bag>> {
    let mut from = 0;
    while let Some(at) = find(data, &BAG_OF_KRATOS, from) {
        from = at + 1;
        let Some(size) = at.checked_sub(4).and_then(|place| data.u32(place).ok()) else { continue };
        let end = at + size as usize;
        let (mut place, mut found) = (at, Vec::new());
        while place < end {
            let Ok(next) = bag(data, place, 4) else { break };
            place = next.end;
            found.push(next);
        }
        // The bags must fill their part, to the byte.
        if place == end && !found.is_empty() { return Ok(found); }
    }
    bail!("This save is not in a known format.")
}

fn show(path: &Path) -> Result {
    let data = files::read(path)?;
    let (bags, names) = (bags(&data)?, names());
    let file = files::name_of(path);
    let number = number_of(&file).unwrap_or(10);
    let valhalla = number >= 70;
    let mine = |bag: &Bag| if valhalla { VALHALLA.contains(&bag.id) } else { bag.id == BAG_OF_KRATOS || bag.id == COMPANIONS };
    let own: Vec<&Line> = bags.iter().filter(|bag| mine(bag)).flat_map(|bag| &bag.lines).collect();
    let mut fields: Vec<Value> = [("Hacksilver", "Hacksilver", HACKSILVER), ("Experience", "Kratos XP", EXPERIENCE)].iter().filter_map(|(key, label, id)| counted(&own, key, label, id, "Kratos", "")).collect();
    fields.extend(stats(&own));
    let shown_apart = |line: &Line| line.id == HACKSILVER || line.id == EXPERIENCE || DEWS.iter().any(|dew| dew.2 == line.id);
    let entry = |line: &Line, chest: bool| -> Option<Value> {
        let (category, name, _) = names.index.get(&line.id)?;
        let stack = STACKS.contains(&category.as_str());
        Some(json!({ "ref": line.at.to_string(), "id": line.id, "category": category, "name": name, "quantity": line.quantity, "max": PLENTY.max(line.quantity), "editable": true, "stack": stack, "removable": true, "replaceable": !chest || ADDED.contains(&category.as_str()), "place": if chest { BOX } else { BAG } }))
    };
    let mut items: Vec<Value> = own.iter().filter(|line| line.quantity > 0 && !shown_apart(line)).filter_map(|line| entry(line, false)).collect();
    let chest: Vec<&Line> = bags.iter().filter(|bag| bag.id == CHEST).flat_map(|bag| &bag.lines).collect();
    items.extend(chest.iter().filter(|line| line.quantity > 0).filter_map(|line| entry(line, true)));
    let room = chest.iter().filter(|line| line.quantity <= 0).count();
    let presets = presets(&fields, &items, valhalla);
    let text = String::from_utf8_lossy(data.get(0x50..0x150).unwrap_or(&[]).split(|byte| *byte == 0).next().unwrap_or(&[])).into_owned();
    let saved = chrono::DateTime::from_timestamp(data.u32(0)?.into(), 0).map_or_else(String::new, |time| time.format("%Y-%m-%d %H:%M").to_string());
    let mut about = vec![json!(["Where", text]), json!(["Saved", saved])];
    if !valhalla { about.push(json!(["Free lines in the chest", room.to_string()])); }
    let places = if valhalla { vec![place(BAG, "Valhalla", 0)] } else { vec![place(BAG, "Kratos", 0), place(BOX, "Blacksmith's chest", chest.len())] };
    Ok(json!({ "id": file, "file": file, "name": "Kratos", "place": place_name(number), "fields": fields, "inventory": items, "canAdd": if room > 0 { &ADDED[..] } else { &[] }, "separateCopies": [], "panels": [], "places": places, "groups": [ADDED], "presets": presets, "about": about, "warnings": [] }))
}

fn presets(fields: &[Value], items: &[Value], valhalla: bool) -> Vec<Value> {
    let mut found = Vec::new();
    let stats = stronger(fields);
    if !stats.is_empty() { found.push(preset("god", "God mode", "heart", "Stats far above every enemy, with Yggdrasil's Dew.", json!({ "fields": stats }))); }
    let rich: Map<String, Value> = fields.iter().filter(|field| ["Hacksilver", "Experience"].contains(&field["key"].text()) && field["value"].as_i64().is_some_and(|now| now < PLENTY)).map(|field| (field["key"].string(), PLENTY.into())).collect();
    if !rich.is_empty() { found.push(preset("money", "All the Hacksilver and XP", "soul", "The highest number the editor puts.", json!({ "fields": rich }))); }
    let low = |wanted: &dyn Fn(&Value) -> bool, most: i64| -> Map<String, Value> { items.iter().filter(|item| wanted(item) && item["place"] == BAG && item["quantity"].as_i64().is_some_and(|now| now < most)).map(|item| (item["ref"].string(), most.into())).collect() };
    if valhalla {
        let seals = low(&|item| CURRENCIES.contains(&item["id"].text()), 999_999);
        if !seals.is_empty() { found.push(preset("seals", "Every seal and crest", "relic", "999,999 of each currency of Valhalla you already earned once.", json!({ "quantities": seals }))); }
    } else {
        // The shards can stop the game when there are too many.
        let stacks = low(&|item| item["category"] == "Resources" && !item["name"].text().starts_with("Crystalline") && item["quantity"].as_i64() > Some(20), 99_999);
        if !stacks.is_empty() { found.push(preset("stacks", "Fill every resource", "bag", "99,999 of each resource you carry.", json!({ "quantities": stacks }))); }
        let others = low(&|item| item["name"] == "Atreus XP" || item["name"] == "Guest XP", PLENTY);
        if !others.is_empty() { found.push(preset("companions", "XP of the companions", "star", "Atreus and Freya can learn everything.", json!({ "quantities": others }))); }
    }
    found
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failure) = (Vec::new(), None);
    for file in save_files(path)? {
        match show(&file) {
            Ok(character) => characters.push(character),
            Err(error) => { failure.get_or_insert(error); }
        }
    }
    if characters.is_empty() { return Err(failure.unwrap_or_else(|| Error::new("No Ragnarök save in this folder."))); }
    Ok(json!({ "editor": "god-of-war-ragnarok", "characters": characters }))
}

pub fn catalog() -> Value {
    names().catalog(&CATEGORIES)
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let wanted = changes.key("character").text();
    let file = save_files(path)?.into_iter().find(|file| files::name_of(file) == wanted).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))?;
    let mut data = files::read(&file)?;
    let valhalla = number_of(wanted).is_some_and(|number| number >= 70);
    let bags = bags(&data)?;
    // The numbers of the character are the ones of its own bags.
    let first = |bag: &&Bag| if valhalla { VALHALLA.contains(&bag.id) } else { bag.id == BAG_OF_KRATOS };
    let all: Vec<Line> = bags.iter().filter(first).chain(bags.iter().filter(|bag| !first(bag))).flat_map(|bag| bag.lines.clone()).collect();
    let mut done = Vec::new();
    change_lines(&mut data, names(), &all, changes, &mut done)?;
    for item in list(changes, "add") {
        let id = item.key("id").text();
        let Some((_, name, most)) = names().index.get(id).filter(|(category, _, _)| ADDED.contains(&category.as_str())) else { bail!("Unknown item {id}.") };
        let quantity = clamp_or(item.key("quantity"), 1, 1, if *most > 0 { PLENTY.min(*most) } else { PLENTY }, "Quantity")?;
        let bags = self::bags(&data)?;
        let chest: Vec<&Line> = bags.iter().filter(|bag| bag.id == CHEST).flat_map(|bag| &bag.lines).collect();
        let line = chest.iter().find(|line| line.id == id).or_else(|| chest.iter().find(|line| line.quantity <= 0)).ok_or_else(|| Error::new("The chest of the blacksmith has no free line: replace an item that you have."))?;
        put_item(&mut data, line, id, quantity)?;
        done.push(format!("{name} x{quantity} in the chest of the blacksmith"));
    }
    write(&file, &data)?;
    Ok(json!({ "written": [files::name_of(&file)], "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(bags: &[(&[u8; 8], &[(&str, u32)])]) -> Vec<u8> {
        let mut data = Vec::new();
        for (id, lines) in bags {
            data.extend(*id);
            for number in [lines.len() as u32, 1, 1] { data.extend(number.to_le_bytes()); }
            for (index, (id, quantity)) in lines.iter().enumerate() {
                data.extend(unhex(id).unwrap());
                data.extend(quantity.to_le_bytes());
                data.extend((index as u32).to_le_bytes());
            }
            data.extend([9; 12]);
        }
        data
    }

    #[test]
    fn numbers_chest_and_valhalla() {
        let folder = std::env::temp_dir().join(format!("gte-ragnarok-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // A save made here: no save of a player is kept with the sources.
        let file = |name: &str, body: Vec<u8>| {
            let mut data = vec![0u8; 0x200];
            data[0x50..0x57].copy_from_slice(b"Midgard");
            data.extend((body.len() as u32).to_le_bytes());
            data.extend(body);
            data.extend([0; 64]);
            std::fs::write(folder.join(name), data).unwrap();
        };
        file("GOWRSAVE10", part(&[(&BAG_OF_KRATOS, &[(EXPERIENCE, 5), (HACKSILVER, 6), ("B3CAAF0786CD1280", 7)]), (&CHEST, &[(HACKSILVER, 0), ("7E3FBE3EB167B14F", 3)])]));
        file("GOWRSAVE70", part(&[(&BAG_OF_KRATOS, &[]), (&VALHALLA[0], &[("AC284417EB53989C", 4)]), (&VALHALLA[1], &[(DEWS[0].2, 2)])]));
        let sheets = || inspect(&folder).unwrap()["characters"].clone();
        let first = sheets()[0].clone();
        assert_eq!((&first["place"], &first["inventory"][0]["name"], &first["inventory"][1]["place"]), (&json!("Slot 1"), &json!("Forged Iron"), &json!(BOX)));
        apply(&folder, &json!({ "character": "GOWRSAVE10", "fields": { "Hacksilver": 999 }, "quantities": { first["inventory"][0]["ref"].text(): 50 }, "add": [{ "id": "888DE11A0DA6CFDC", "category": "Weapon Upgrades", "quantity": 8 }] })).unwrap();
        let first = sheets()[0].clone();
        assert_eq!((&first["fields"][0]["value"], &first["inventory"][0]["quantity"], &first["inventory"][1]["name"], &first["canAdd"]), (&json!(999), &json!(50), &json!("Chaos Flame"), &json!([])));
        let run = sheets()[1].clone();
        apply(&folder, &json!({ "character": "GOWRSAVE70", "fields": { "Strength": 1000 }, "quantities": { run["inventory"][0]["ref"].text(): 999_999 } })).unwrap();
        let run = sheets()[1].clone();
        assert_eq!((&run["place"], &run["fields"][0]["value"], &run["inventory"][0]["quantity"]), (&json!("Valhalla, the shore"), &json!(1000), &json!(999_999)));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
