//! God of War III Remastered, decrypted PS4 saves (SAVEDATA).
//!
//! The state of Kratos is one block, found by its first bytes. The levels of
//! the weapons were found by the codes of the PS3 game; the rest was read by
//! comparing real saves.
use super::super::common::*;
use crate::error::Result;
use crate::js::{merge, Js};
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const START: [u8; 12] = [1, 0, 0, 0, 0, 0, 0, 0x10, 0, 0, 0, 0];
const MOST: i64 = 999_999;
/// (key, name, place, highest, group): numbers with a decimal point.
const NUMBERS: [(&str, &str, usize, &str); 5] = [("Orbs", "Red orbs", 0x30, "Kratos"), ("Health", "Health", 0x14, "Kratos"), ("Magic", "Magic", 0x18, "Kratos"), ("Item", "Item energy", 0x1C, "Kratos"), ("Rage", "Rage of Sparta", 0x20, "Kratos")];
/// One byte each. The bars go from 0 or 1 to four upgrades.
const LEVELS: [(&str, &str, usize, i64, &str); 13] = [
    ("HealthLevel", "Health bar", 0x46, 4, "Bars"), ("MagicLevel", "Magic bar", 0x47, 5, "Bars"), ("ItemLevel", "Item bar", 0x48, 5, "Bars"),
    ("Exile", "Blades of Exile", 0x4E, 4, "Weapons"), ("Hades", "Claws of Hades", 0x4F, 4, "Weapons"), ("Whip", "Nemesis Whip", 0x4D, 4, "Weapons"), ("Cestus", "Nemean Cestus", 0x4C, 4, "Weapons"),
    ("Bow", "Bow of Apollo", 0x49, 2, "Items"), ("Boots", "Boots of Hermes", 0x4A, 2, "Items"), ("Head", "Head of Helios", 0x4B, 2, "Items"),
    ("Eyes", "Gorgon Eyes", 0x55, 12, "Found"), ("Feathers", "Phoenix Feathers", 0x56, 12, "Found"), ("Horns", "Minotaur Horns", 0x57, 12, "Found"),
];
/// Ten objects of the gods, one bit each.
const POSSESSIONS: usize = 0x60;
const ALL_POSSESSIONS: u16 = 0x3FF;

pub fn is_save(name: &str) -> bool {
    name.eq_ignore_ascii_case("SAVEDATA")
}

fn save_file(path: &Path) -> Result<PathBuf> {
    let file = if path.is_dir() { path.join("SAVEDATA") } else { path.into() };
    if files::is_file(&file) { Ok(file) } else { bail!("No SAVEDATA here: choose the decrypted save of the game.") }
}

fn block(data: &[u8]) -> Result<usize> {
    if data.len() < 0x1000 { bail!("This is the file of the settings: open the folder of a save instead."); }
    let mut from = 0;
    while let Some(at) = find(data, &START, from) {
        // The three bars are never empty, and the levels stay small.
        let bars = [0x14, 0x18, 0x1C].iter().all(|place| data.f32(at + place).is_ok_and(|value| (1.0..=10_000_000.0).contains(&value)));
        if bars && LEVELS.iter().all(|level| data.byte(at + level.2).is_ok_and(|value| value < 32)) { return Ok(at); }
        from = at + 1;
    }
    bail!("This save has no Kratos yet: play a little further, then save again.")
}

fn text(data: &[u8], at: usize) -> String {
    let end = data[at..].iter().take(32).position(|byte| *byte == 0).unwrap_or(0);
    String::from_utf8_lossy(&data[at..at + end]).into_owned()
}

pub fn inspect(path: &Path) -> Result {
    let file = save_file(path)?;
    let data = files::read(&file)?;
    let at = block(&data)?;
    let mut fields = Vec::new();
    for (key, label, place, group) in NUMBERS {
        let value = f64::from(data.f32(at + place)?).round() as i64;
        fields.push(labeled(field(key, value, group, 0, MOST.max(value)), label));
    }
    for (key, label, place, most, group) in LEVELS {
        let value = i64::from(data.byte(at + place)?);
        let shown = labeled(field(key, value, group, 0, most.max(value)), label);
        fields.push(if group == "Items" { noted(shown, "1 is the highest seen in a real save.") } else { shown });
    }
    let found = data.u16(at + POSSESSIONS)?;
    let objects = panel("possessions", "Godly Possessions", vec![toggle("all", "All ten Godly Possessions", found & ALL_POSSESSIONS == ALL_POSSESSIONS)], "Their powers can be used from a finished game, as in the game.");
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64()).unwrap_or(0);
    let mut presets = Vec::new();
    let raise = |wanted: &[(&str, i64)]| -> Map<String, Value> { wanted.iter().filter(|(key, most)| value(key) < *most).map(|(key, most)| ((*key).into(), (*most).into())).collect() };
    for (id, name, icon, note, wanted) in [
        ("god", "God mode", "heart", "Health, magic and item energy that do not run out.", &[("Health", MOST), ("Magic", MOST), ("Item", MOST), ("Rage", 100)][..]),
        ("money", "All the red orbs", "soul", "999,999 orbs: enough to upgrade everything.", &[("Orbs", MOST)][..]),
        ("bars", "Every bar at its longest", "level", "The twelve eyes, feathers and horns.", &[("HealthLevel", 4), ("MagicLevel", 5), ("ItemLevel", 5), ("Eyes", 12), ("Feathers", 12), ("Horns", 12)][..]),
        ("weapons", "Every weapon at its highest level", "sword", "Only counts for the weapons you already have.", &[("Exile", 4), ("Hades", 4), ("Whip", 4), ("Cestus", 4), ("Bow", 1), ("Boots", 1), ("Head", 1)][..]),
    ] {
        let changes = raise(wanted);
        if !changes.is_empty() { presets.push(preset(id, name, icon, note, json!({ "fields": changes }))); }
    }
    if found & ALL_POSSESSIONS != ALL_POSSESSIONS { presets.push(preset("trophy-possessions", "Trophy: Priceless", "trophy", "All the Godly Possessions.", json!({ "panels": { "possessions": { "all": 1 } } }))); }
    let level = text(&data, 0x90);
    let folder = files::name_of(file.parent().unwrap_or(&file));
    let name = folder.strip_prefix("dec_").unwrap_or(&folder).split("_CUSA").next().unwrap_or("").to_string();
    Ok(json!({ "editor": "god-of-war-3", "characters": [merge(&json!({ "id": "0", "file": files::name_of(&file), "name": "Kratos", "place": if name.is_empty() { "SAVEDATA".into() } else { name }, "fields": fields, "inventory": [], "canAdd": [], "panels": [objects], "panelsName": "Objects", "groups": [], "warnings": [] }),
        json!({ "presets": presets, "about": [["Level", level.trim_start_matches("WAD_")]] }))] }))
}

pub fn catalog() -> Value {
    json!({})
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = save_file(path)?;
    let mut data = files::read(&file)?;
    let at = block(&data)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        if let Some((_, label, place, _)) = NUMBERS.iter().find(|number| number.0 == key) {
            let value = clamp(value, 0, MOST, label)?;
            data.set(at + place, &(value as f32).to_le_bytes())?;
            done.push(format!("{label} = {value}"));
        } else if let Some((_, label, place, most, _)) = LEVELS.iter().find(|level| level.0 == key) {
            let value = clamp(value, 0, *most, label)?;
            data.set(at + place, &[value as u8])?;
            done.push(format!("{label} = {value}"));
        } else { bail!("Unknown value {key}.") }
    }
    if let Some(value) = changes.key("panels").key("possessions").get("all") {
        let found = data.u16(at + POSSESSIONS)?;
        data.put16(at + POSSESSIONS, i64::from(if on(value) { found | ALL_POSSESSIONS } else { found & !ALL_POSSESSIONS }))?;
        done.push(format!("All ten Godly Possessions: {}", yes(on(value))));
    }
    write(&file, &data)?;
    Ok(json!({ "written": [files::name_of(&file)], "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kratos_changes() {
        let folder = std::env::temp_dir().join(format!("gte-gow3-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // A save made here: no save of a player is kept with the sources.
        let mut data = vec![0u8; 0x2000];
        data.set(0x90, b"WAD_Gaz100").unwrap();
        data.set(0x1B4, &START).unwrap();
        for place in [0x14, 0x18, 0x1C] { data.set(0x1B4 + place, &100f32.to_le_bytes()).unwrap(); }
        std::fs::write(folder.join("SAVEDATA"), data).unwrap();
        apply(&folder, &json!({ "character": "0", "fields": { "Orbs": 5000, "Exile": 4, "Eyes": 12 }, "panels": { "possessions": { "all": 1 } } })).unwrap();
        let sheet = inspect(&folder).unwrap()["characters"][0].clone();
        let value = |key: &str| crate::js::list(&sheet["fields"]).iter().find(|field| field["key"] == key).unwrap()["value"].clone();
        assert_eq!((value("Orbs"), value("Exile"), value("Eyes"), &sheet["panels"][0]["entries"][0]["value"], &sheet["about"][0][1]), (json!(5000), json!(4), json!(12), &json!(1), &json!("Gaz100")));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
