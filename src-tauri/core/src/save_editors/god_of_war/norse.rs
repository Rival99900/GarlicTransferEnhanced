//! God of War (2018), decrypted PS4 saves: memory.dat holds twenty slots.
//!
//! After the bag of each slot come its runes (the enchantments made for one
//! character), each with its own stats, which this editor changes.
use super::*;
use crate::js::merge;
use crate::files;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const FIRST: usize = 0x1040;
const SLOT: usize = 0x19_98C8;
const SLOTS: usize = 20;
const BAG_AT: usize = 0x1_0409;
/// The kind of a rune, before each one.
const RUNE: [u8; 8] = [0x3B, 0x05, 0x6E, 0x15, 0x55, 0xDA, 0xBD, 0x5D];
const RUNES: &str = "Runes";
const STATS: [(&str, [u8; 8]); 6] = [("Strength", [0x7A, 0, 0xD0, 0xF0, 0x1C, 0xCE, 0xAB, 0x3A]), ("Runic", [0x48, 0xB6, 0xFD, 0x1A, 0xC0, 0xCB, 0x4E, 1]), ("Defense", [0x0B, 0x72, 0xD3, 0x7F, 0x6D, 0xC3, 0xF0, 0xF0]),
    ("Vitality", [0xCB, 0xC5, 0x1F, 0xB7, 0x7C, 0x16, 0xF8, 0xF3]), ("Luck", [0x93, 0xE6, 0x2C, 0x7A, 0x85, 0x4C, 0, 0]), ("Cooldown", [0x57, 0xB8, 0xD1, 0x6A, 0xF1, 0x7D, 0x1E, 1])];
const STAT_MOST: i64 = 9999;
const CATEGORIES: [&str; 13] = ["Resources", "Chest Armour", "Wrist Armour", "Waist Armour", "Talismans", "Axe Pommels", "Blades Pommels", "Runic Attacks", "Enchantments", "Shields", "Atreus", "Skills", "Key Items"];
const SINGLE: [&str; 12] = ["Chest Armour", "Wrist Armour", "Waist Armour", "Talismans", "Axe Pommels", "Blades Pommels", "Runic Attacks", "Enchantments", "Shields", "Atreus", "Skills", "Key Items"];

fn names() -> &'static Names {
    static NAMES: OnceLock<Names> = OnceLock::new();
    NAMES.get_or_init(|| Names::new(include_str!("../../../data/save-editors/god-of-war/items-2018.json")))
}

fn is_spare(id: &str) -> bool {
    crate::js::list(&names().table.0["spare"]).iter().any(|spare| spare == id)
}

/// A rune: where it is worn, and its stats (which one, where its number is).
struct Rune { at: usize, holder: String, slot: u32, stats: Vec<(usize, usize)> }

fn runes(data: &[u8], bag_at: usize) -> Result<Vec<Rune>> {
    let mut at = bag_at + HEAD + data.u32(bag_at + 8)? as usize * LINE + data.u32(bag_at + 12)? as usize * 8;
    let mut found = Vec::new();
    // Another tool can leave a wrong number of runes: they are read until the last one.
    while data.at::<8>(at)? == RUNE {
        let (holder, slot) = (hex(&data.at::<8>(at + 8)?), data.u32(at + 0x38)?);
        // Three lists of numbers, then the stats.
        let mut place = at + 0x3C;
        for size in [8, 4, 4] {
            let count = data.u32(place)? as usize;
            if count > 64 { bail!("The runes of this slot are not in a known format."); }
            place += 4 + count * size;
        }
        let count = data.u32(place)? as usize;
        if count > 64 { bail!("The runes of this slot are not in a known format."); }
        place += 4;
        let mut stats = Vec::new();
        for _ in 0..count {
            let id = data.at::<8>(place)?;
            if let Some(stat) = STATS.iter().position(|stat| stat.1 == id) { stats.push((stat, place)); }
            place += 12;
        }
        found.push(Rune { at, holder, slot, stats });
        at = place;
    }
    Ok(found)
}

fn save_file(path: &Path) -> Result<PathBuf> {
    let file = if path.is_dir() { path.join("memory.dat") } else { path.into() };
    if files::is_file(&file) { Ok(file) } else { bail!("No memory.dat here: choose the decrypted save of the game.") }
}

fn bag_of(data: &[u8], slot: usize) -> Result<Bag> {
    let at = FIRST + slot * SLOT + BAG_AT;
    if data.at::<8>(at)? != BAG_OF_KRATOS { bail!("This slot is empty."); }
    bag(data, at, 0)
}

fn text_at(data: &[u8], at: usize) -> String {
    let end = data[at..].iter().take(160).position(|byte| *byte == 0).unwrap_or(0);
    String::from_utf8_lossy(&data[at..at + end]).into_owned()
}

fn show(data: &[u8], slot: usize) -> Result {
    let bag = bag_of(data, slot)?;
    let names = names();
    let lines: Vec<&Line> = bag.lines.iter().collect();
    let mut fields: Vec<Value> = [("Hacksilver", "Hacksilver", HACKSILVER), ("Experience", "Experience", EXPERIENCE)].iter().filter_map(|(key, label, id)| counted(&lines, key, label, id, "Kratos", "")).collect();
    fields.extend(stats(&lines));
    let mut items: Vec<Value> = bag.lines.iter().filter(|line| line.quantity > 0 && line.id != HACKSILVER && line.id != EXPERIENCE && !DEWS.iter().any(|dew| dew.2 == line.id)).filter_map(|line| {
        let (category, name, _) = names.index.get(&line.id)?;
        let category = CATEGORIES.iter().find(|known| *known == category)?;
        let stack = *category == "Resources";
        Some(json!({ "ref": line.at.to_string(), "id": line.id, "category": category, "name": name, "quantity": line.quantity, "max": if stack { PLENTY.max(line.quantity) } else { line.quantity }, "editable": stack, "stack": stack, "removable": true, "replaceable": true, "place": BAG }))
    }).collect();
    for rune in runes(data, FIRST + slot * SLOT + BAG_AT)? {
        let mut effects = Vec::new();
        let mut about = Vec::new();
        for (index, (stat, at)) in rune.stats.iter().enumerate() {
            let value = f64::from(data.f32(at + 8)?).round() as i64;
            about.push(format!("{} {value}", STATS[*stat].0));
            effects.push(json!({ "key": format!("stat{index}"), "label": format!("Stat {}", index + 1), "value": stat + 1, "pool": "stats" }));
            effects.push(json!({ "key": format!("value{index}"), "label": "Value", "value": value, "number": true, "min": 0, "max": STAT_MOST.max(value) }));
        }
        if effects.is_empty() { continue; }
        let holder = names.index.get(&rune.holder).map(|holder| format!("On {}, slot {}", holder.1, rune.slot + 1));
        let mut item = json!({ "ref": format!("rune{}", rune.at), "id": rune.at, "category": RUNES, "name": about.join(", "), "quantity": 1, "max": 1, "editable": false, "removable": false, "place": BAG, "effects": effects });
        if let Some(holder) = holder { item["note"] = holder.into(); }
        items.push(item);
    }
    let own = |id: &str| bag.lines.iter().find(|line| line.id == id);
    let (runes_written, runes_there) = (data.u32(FIRST + slot * SLOT + BAG_AT + 16)?, runes(data, FIRST + slot * SLOT + BAG_AT)?.len());
    let damaged = runes_written as usize != runes_there;
    let beasts: Vec<Value> = crate::js::list(&names.table.0["bestiary"]).iter().filter_map(|row| own(row[0].text()).map(|line| toggle(row[0].text(), row[1].text(), line.quantity > 0))).collect();
    let spare = bag.lines.iter().filter(|line| is_spare(&line.id)).count();
    let mut panels = Vec::new();
    if damaged { panels.push(panel("repair", "Repair", vec![toggle("runes", "Write the right number of runes", false)], "Another tool wrote a wrong number in this slot.")); }
    if !beasts.is_empty() { panels.push(panel("bestiary", "Bestiary", beasts.clone(), "The enemies whose page is open.")); }
    let warnings = if damaged { vec![format!("This slot says {runes_written} runes but holds {runes_there}: another tool changed it, and the game can fail to load it. World, Repair writes the right number.")] } else { vec![] };
    let presets = presets(&bag, &fields, &items, &beasts, spare);
    let at = FIRST + slot * SLOT;
    let place = text_at(data, at + 16);
    let saved = chrono::DateTime::from_timestamp(data.u32(at)?.into(), 0).map_or_else(String::new, |time| time.format("%Y-%m-%d %H:%M").to_string());
    Ok(json!({ "id": slot.to_string(), "file": "memory.dat", "slot": slot + 1, "name": "Kratos", "place": format!("Slot {}", slot + 1), "fields": fields, "inventory": items, "canAdd": if spare > 0 { &CATEGORIES[..] } else { &[] }, "separateCopies": SINGLE,
        "panels": panels, "panelsName": "World", "places": [place_of()], "groups": [], "presets": presets,
        "about": [["Where", place.strip_prefix("Midgard - ").unwrap_or(&place)], ["Saved", &saved], ["Room for new items", &spare.to_string()]], "warnings": warnings }))
}

fn place_of() -> Value {
    place(BAG, "Kratos", 0)
}

fn presets(bag: &Bag, fields: &[Value], items: &[Value], beasts: &[Value], spare: usize) -> Vec<Value> {
    let mut found = Vec::new();
    let stats = stronger(fields);
    if !stats.is_empty() { found.push(preset("god", "God mode", "heart", "Stats far above every enemy, with Yggdrasil's Dew.", json!({ "fields": stats }))); }
    let rich: Map<String, Value> = fields.iter().filter(|field| ["Hacksilver", "Experience"].contains(&field["key"].text()) && field["value"].as_i64().is_some_and(|now| now < 99_999_999)).map(|field| (field["key"].string(), 99_999_999.into())).collect();
    if !rich.is_empty() { found.push(preset("money", "All the Hacksilver and XP", "soul", "99,999,999 of each.", json!({ "fields": rich }))); }
    let stacks: Map<String, Value> = items.iter().filter(|item| item["stack"] == true && item["quantity"].as_i64().is_some_and(|now| now > 20 && now < 9999)).map(|item| (item["ref"].string(), 9999.into())).collect();
    if !stacks.is_empty() { found.push(preset("stacks", "Fill every resource", "bag", "9,999 of each resource you carry.", json!({ "quantities": stacks }))); }
    let runes: Map<String, Value> = items.iter().filter(|item| item["category"] == RUNES).filter_map(|item| {
        let low: Map<String, Value> = crate::js::list(&item["effects"]).iter().filter(|line| line["number"] == true && line["value"].as_i64().is_some_and(|now| now < 999)).map(|line| (line["key"].string(), 999.into())).collect();
        (!low.is_empty()).then(|| (item["ref"].string(), low.into()))
    }).collect();
    if !runes.is_empty() { found.push(preset("runes", "Every rune at 999", "gem", "The stats of all your runes, worn or not.", json!({ "effects": runes }))); }
    let catalog = catalog();
    let mut room = spare;
    for (id, name, icon, note, category) in [("runic", "Every runic attack", "star", "Light, heavy and summons.", "Runic Attacks"), ("talismans", "Every talisman", "amulet", "With all their levels.", "Talismans"), ("shields", "Every shield", "shield", "The looks of the Guardian Shield.", "Shields")] {
        let add: Vec<Value> = crate::js::list(&catalog[category]).iter().filter(|entry| !bag.lines.iter().any(|line| entry["id"] == line.id && line.quantity > 0)).map(|entry| merge(entry, json!({ "category": category, "copies": 1 }))).collect();
        let new = add.iter().filter(|entry| !bag.lines.iter().any(|line| entry["id"] == line.id)).count();
        if !add.is_empty() && new <= room {
            room -= new;
            found.push(preset(id, name, icon, note, json!({ "add": add })));
        }
    }
    let left: Map<String, Value> = beasts.iter().filter(|beast| beast["value"] == 0).map(|beast| (beast["key"].string(), 1.into())).collect();
    if !left.is_empty() { found.push(preset("explore", "The whole bestiary", "map", "The page of every enemy.", json!({ "panels": { "bestiary": left } }))); }
    found
}

pub fn inspect(path: &Path) -> Result {
    let data = files::read(&save_file(path)?)?;
    let characters: Vec<Value> = (0..SLOTS).filter_map(|slot| show(&data, slot).ok()).collect();
    if characters.is_empty() { bail!("No God of War slot found in this memory.dat."); }
    let stats: Map<String, Value> = STATS.iter().enumerate().map(|(index, stat)| ((index + 1).to_string(), stat.0.into())).collect();
    Ok(json!({ "editor": "god-of-war-2018", "characters": characters, "effectNames": stats, "effectPools": { "stats": [1, 2, 3, 4, 5, 6] } }))
}

pub fn catalog() -> Value {
    names().catalog(&CATEGORIES)
}

fn change_runes(data: &mut [u8], bag_at: usize, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let runes = runes(data, bag_at)?;
    let mut count = 0;
    for (reference, chosen) in each(changes, "effects") {
        let rune = runes.iter().find(|rune| reference == format!("rune{}", rune.at)).ok_or_else(|| Error::new("This rune is no longer in the save."))?;
        for (key, value) in chosen.as_object().into_iter().flatten() {
            let part = |name: &str| key.strip_prefix(name).and_then(|index| index.parse::<usize>().ok()).and_then(|index| rune.stats.get(index));
            if let Some((_, at)) = part("stat") {
                let stat = clamp(value, 1, STATS.len() as i64, "Stat")? as usize - 1;
                data.set(*at, &STATS[stat].1)?;
            } else if let Some((_, at)) = part("value") {
                let value = clamp(value, 0, STAT_MOST, "Value")?;
                data.set(at + 8, &(value as f32).to_le_bytes())?;
            } else { bail!("Unknown entry {key}.") }
        }
        count += 1;
    }
    if count > 0 { done.push(format!("{count} rune{} changed", if count > 1 { "s" } else { "" })); }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = save_file(path)?;
    let mut data = files::read(&file)?;
    let slot = clamp(changes.key("character"), 0, SLOTS as i64 - 1, "Slot")? as usize;
    let bag = bag_of(&data, slot)?;
    let mut done = Vec::new();
    change_lines(&mut data, names(), &bag.lines, changes, &mut done)?;
    change_runes(&mut data, FIRST + slot * SLOT + BAG_AT, changes, &mut done)?;
    for item in list(changes, "add") {
        let id = item.key("id").text();
        let Some((category, name, _)) = names().index.get(id).filter(|(category, _, _)| CATEGORIES.contains(&category.as_str())) else { bail!("Unknown item {id}.") };
        let stack = category == "Resources";
        let quantity = if stack { clamp_or(item.key("quantity"), 1, 1, PLENTY, "Quantity")? } else { 1 };
        // Read again: the item before took a line.
        let bag = bag_of(&data, slot)?;
        if let Some(line) = bag.lines.iter().find(|line| line.id == id) {
            let quantity = if stack { more(line.quantity, quantity) } else { line.quantity.max(1) };
            put_quantity(&mut data, line, quantity)?;
        } else {
            let line = bag.lines.iter().find(|line| is_spare(&line.id)).ok_or_else(|| Error::new("There is no room left for a new item: replace one that you have."))?;
            put_item(&mut data, line, id, quantity)?;
        }
        done.push(added(name, stack.then_some(quantity), 1));
    }
    if on(changes.key("panels").key("repair").key("runes")) {
        let bag_at = FIRST + slot * SLOT + BAG_AT;
        let count = runes(&data, bag_at)?.len();
        data.put32(bag_at + 16, count as i64)?;
        done.push(format!("{count} runes written"));
    }
    for (beast, value) in each(changes.key("panels"), "bestiary") {
        let line = bag.lines.iter().find(|line| line.id == beast).ok_or_else(|| Error::new(format!("Unknown entry {beast}.")))?;
        put_quantity(&mut data, line, on(value).into())?;
        let name = crate::js::list(&names().table.0["bestiary"]).iter().find(|row| row[0] == beast).map_or(beast, |row| row[1].text());
        done.push(format!("{name}: {}", yes(on(value))));
    }
    write(&file, &data)?;
    Ok(json!({ "written": [files::name_of(&file)], "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct File(PathBuf);
    impl File {
        /// A save made here: no save of a player is kept with the sources.
        fn new() -> Self {
            let mut data = vec![0u8; FIRST + SLOT * 2];
            let at = FIRST + BAG_AT;
            data.set(FIRST + 16, b"Midgard - The Mountain").unwrap();
            data.set(at, &BAG_OF_KRATOS).unwrap();
            let spare = names().table.0["spare"][0].string();
            let lines = [(EXPERIENCE, 10), (HACKSILVER, 20), (DEWS[0].2, 1), (spare.as_str(), 1), ("645AF4F1BD48FCEA", 1)];
            data.put_all(at + 8, &[lines.len() as u32, 1, 1]).unwrap();
            for (index, (id, quantity)) in lines.iter().enumerate() {
                data.set(at + HEAD + index * LINE, &unhex(id).unwrap()).unwrap();
                data.put_all(at + HEAD + index * LINE + 8, &[*quantity, 900 + index as u32]).unwrap();
            }
            let rune = at + HEAD + lines.len() * LINE + 8;
            data.set(rune, &RUNE).unwrap();
            data.set(rune + 8, &unhex("645AF4F1BD48FCEA").unwrap()).unwrap();
            data.put_all(rune + 0x3C, &[1, 0, 0, 1, 7, 0, 2]).unwrap();
            data.set(rune + 0x58, &STATS[0].1).unwrap();
            data.set(rune + 0x60, &12f32.to_le_bytes()).unwrap();
            data.set(rune + 0x64, &STATS[4].1).unwrap();
            data.set(rune + 0x6C, &7f32.to_le_bytes()).unwrap();
            let path = std::env::temp_dir().join(format!("gte-gow-{}.dat", std::process::id()));
            std::fs::write(&path, data).unwrap();
            Self(path)
        }
        fn change(&self, mut changes: Value) -> Result { changes["character"] = "0".into(); apply(&self.0, &changes) }
        fn sheet(&self) -> Value { inspect(&self.0).unwrap()["characters"][0].clone() }
        fn item(&self, category: &str) -> Value { crate::js::list(&self.sheet()["inventory"]).iter().find(|item| item["category"] == category).cloned().unwrap_or(Value::Null) }
    }
    impl Drop for File { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }

    #[test]
    fn numbers_runes_and_new_items() {
        let save = File::new();
        let rune = save.item(RUNES);
        assert_eq!((&rune["name"], &rune["note"]), (&json!("Strength 12, Luck 7"), &json!("On Waist Guard of the Valkyrie, slot 1")));
        let runic = catalog()["Runic Attacks"][0].clone();
        save.change(json!({ "fields": { "Strength": 1000, "Hacksilver": 5000 }, "effects": { rune["ref"].text(): { "stat0": 2, "value0": 999, "value1": 250 } }, "add": [{ "id": runic["id"], "category": "Runic Attacks" }] })).unwrap();
        let sheet = save.sheet();
        assert_eq!(crate::js::list(&sheet["fields"]).iter().map(|field| field["value"].as_i64().unwrap()).collect::<Vec<_>>(), [5000, 10, 1000]);
        assert_eq!((save.item(RUNES)["name"].clone(), save.item("Runic Attacks")["name"].clone()), (json!("Runic 999, Luck 250"), runic["name"].clone()));
        // The spare line is taken: there is no room for another item.
        assert_eq!(sheet["canAdd"], json!([]));
        assert!(save.change(json!({ "add": [{ "id": catalog()["Talismans"][0]["id"], "category": "Talismans" }] })).is_err());
        save.change(json!({ "remove": [save.item("Waist Armour")["ref"]] })).unwrap();
        assert_eq!(save.item("Waist Armour"), Value::Null);
    }
}
