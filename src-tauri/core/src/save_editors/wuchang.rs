//! Wuchang: Fallen Feathers (PS5 saves, maingameN.sav).
//!
//! The file is ten bytes of date, the zlib chunks of Unreal Engine, and the
//! same ten bytes again. Inside is one JSON text, written by the engine with
//! its own line breaks. What each value is for was read in real saves; the
//! names of the items come from mattdavida/give_item_cmd_db (MIT).
use super::common::*;
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::io::{Read, Write as _};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MARK: usize = 10;
const TAG: u64 = 0x2222_2222_9E2A_83C1;
const CHUNK: usize = 0x20000;
const PROPS: &str = "player_number_prop";
const PLENTY: i64 = 999;
const ATTRIBUTE_MAX: i64 = 999;
const GOD: i64 = 999_999;
const WEAPON_LEVEL_MAX: i64 = 10;

/// (key of the interface, name of the save, name in the bonuses of the skill tree)
const ATTRIBUTES: [(&str, &str, &str); 6] = [
    ("Vitality", "playerfloatprop.propertyhp.pointvalue", "prop.vigour"), ("Strength", "playerfloatprop.propertystrength.pointvalue", "prop.str"),
    ("Endurance", "playerfloatprop.propertystanima.pointvalue", "prop.sp"), ("Agility", "playerfloatprop.propertyagile.pointvalue", "prop.agile"),
    ("Magic", "playerfloatprop.propertyinteligence.pointvalue", "prop.int"), ("Feathering", "playerfloatprop.propertyblood.pointvalue", "prop.faith"),
];
/// (key, name of the save, highest)
const NUMBERS: [(&str, &str, i64); 7] = [
    ("Red Mercury", "playerintprop.coin_soul", MOST), ("Skill points", "playerintprop.coin_skillpt", PLENTY), ("Madness", "playerintprop.klesa", 100),
    ("Manna Vase uses", "playerintprop.bottle.hpuselevel", 12), ("Manna Vase strength", "playerintprop.bottle.hprecoverylevel", 10),
    ("Madness vase uses", "playerintprop.bottle.klesalevel", 3), ("Madness vase strength", "playerintprop.bottle.klesaintensifylevel", 5),
];
/// What the skill tree adds to the character: (key, name in the save)
const BONUSES: [(&str, &str); 9] = [
    ("Extra health", "stat.hp"), ("Extra stamina", "stat.sp"), ("Slash defence", "basedef.slash"), ("Blunt defence", "basedef.blow"), ("Pierce defence", "basedef.thrust"),
    ("Magic defence", "basedef.magic"), ("Fire defence", "basedef.fire"), ("Lightning defence", "basedef.thunder"), ("Feathering defence", "basedef.feather"),
];
const WEAPONS: [(&str, &str); 5] = [("Longswords", "playerintprop.swordlevel"), ("Axes", "playerintprop.axelevel"), ("Dual blades", "playerintprop.doubleswordlevel"), ("One-handed swords", "playerintprop.lightswordlevel"), ("Spears", "playerintprop.spearlevel")];
const GEAR: [&str; 7] = ["Longswords", "Axes", "Dual blades", "One-handed swords", "Spears", "Armour", "Pendants"];
const ADDED: [&str; 11] = ["Longswords", "Axes", "Dual blades", "One-handed swords", "Spears", "Armour", "Pendants", "Consumables", "Materials", "Spells", "Temperance needles"];
/// (part of the save, place, what is in it)
const BAGS: [(&str, &str); 7] = [
    ("beibao_tool", BAG), ("beibao_tool_cangku", BOX), ("beibao_materials", BAG), ("beibao_materials_cangku", BOX), ("beibao_specialitem", BAG), ("beibao_spell", BAG), ("beibao_enchantingmaterial", BAG),
];
/// The trophies that count something: (key, trophy, what to do, how many)
const TROPHIES: [(&str, &str, &str, i64); 6] = [
    ("ach_silver_05_f", "Legendary Collector", "pick up one more weapon", 24), ("ach_silver_06_f", "Pendant Gatherer", "pick up one more pendant", 31),
    ("ach_copper_01_f", "Overflowing Manna", "raise the uses of the Manna Vase once more", 12), ("ach_copper_02_f", "Surging Manna", "raise the strength of the Manna Vase once more", 10),
    ("ach_copper_26_f", "Bamboozling Return", "defeat your Inner Demon or its like once more", 20), ("ach_copper_33_f", "Discerning Eye", "do its last action once more", 7),
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/wuchang/items.json")))
}

fn world() -> &'static Value {
    static WORLD: OnceLock<Table> = OnceLock::new();
    &WORLD.get_or_init(|| Table::new(crate::data::text("save-editors/wuchang/world.json"))).0
}

// ---- The file ----

struct Save { mark: Vec<u8>, json: Value }

/// The text of the engine: its length (negative for two bytes a letter), then a zero.
fn text_of(data: &[u8]) -> Result<String> {
    let (whole, count) = (data.u32(0)? as usize, data.i32(4)?);
    let unknown = || Error::new("This save is not in a known format.");
    let size = count.unsigned_abs() as usize * if count < 0 { 2 } else { 1 };
    let bytes = data.get(8..8 + size).filter(|_| whole + 4 == data.len()).ok_or_else(unknown)?;
    if count < 0 {
        let units: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|unit| u16::from_le_bytes([unit[0], unit[1]])).collect();
        return String::from_utf16(&units).map(|text| text.trim_end_matches('\0').into()).map_err(|_| unknown());
    }
    String::from_utf8(bytes.to_vec()).map(|text| text.trim_end_matches('\0').into()).map_err(|_| unknown())
}

fn read(data: &[u8]) -> Result<Save> {
    let unknown = || Error::new("This save is not in a known format: choose maingame0.sav, decrypted.");
    let mark = data.get(..MARK).ok_or_else(unknown)?.to_vec();
    let (mut at, mut raw) = (MARK, Vec::new());
    while data.u64(at).is_ok_and(|tag| tag == TAG) {
        let (chunk, whole) = (data.u64(at + 8)? as usize, data.u64(at + 25)? as usize);
        if data.byte(at + 16)? != 3 || chunk == 0 || whole > 64 << 20 {
            return Err(unknown());
        }
        let blocks = whole.div_ceil(chunk);
        let mut from = at + 33 + blocks * 16;
        for block in 0..blocks {
            let size = data.u64(at + 33 + block * 16)? as usize;
            let packed = from.checked_add(size).and_then(|end| data.get(from..end)).ok_or_else(unknown)?;
            flate2::read::ZlibDecoder::new(packed).take(chunk as u64).read_to_end(&mut raw).map_err(|_| unknown())?;
            from += size;
        }
        at = from;
    }
    if raw.is_empty() || data.get(at..) != Some(&mark[..]) {
        return Err(unknown());
    }
    let json = serde_json::from_str(&text_of(&raw)?).map_err(|_| unknown())?;
    Ok(Save { mark, json })
}

/// The JSON of Unreal: tabs, an object on the line after its name, the
/// numbers of a list on one line and its texts on one line each.
fn engine_text(value: &Value, depth: usize, out: &mut String) {
    let line = |out: &mut String, depth: usize| { out.push('\n'); out.extend(std::iter::repeat_n('\t', depth)); };
    match value {
        Value::Object(entries) => {
            out.push('{');
            for (index, (key, value)) in entries.iter().enumerate() {
                if index > 0 { out.push(','); }
                line(out, depth + 1);
                out.push_str(&Value::from(key.as_str()).to_string());
                out.push(':');
                if value.is_object() { line(out, depth + 1); } else { out.push(' '); }
                engine_text(value, depth + 1, out);
            }
            line(out, depth);
            out.push('}');
        }
        Value::Array(values) if values.is_empty() => out.push_str("[]"),
        Value::Array(values) if values.iter().all(Value::is_number) => {
            out.push_str("[ ");
            out.push_str(&values.iter().map(Value::to_string).collect::<Vec<_>>().join(", "));
            out.push_str(" ]");
        }
        Value::Array(values) => {
            out.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 { out.push(','); }
                line(out, depth + 1);
                engine_text(value, depth + 1, out);
            }
            line(out, depth);
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

fn packed(save: &Save) -> Result<Vec<u8>> {
    let mut text = String::new();
    engine_text(&save.json, 0, &mut text);
    text.push('\0');
    let (letters, count) = if text.is_ascii() { (text.as_bytes().to_vec(), text.len() as i32) } else { (utf16(&text), -(text.encode_utf16().count() as i32)) };
    let mut raw = (letters.len() as u32 + 4).to_le_bytes().to_vec();
    raw.extend(count.to_le_bytes());
    raw.extend(letters);
    let mut data = save.mark.clone();
    for part in raw.chunks(CHUNK) {
        let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        packer.write_all(part)?;
        let block = packer.finish()?;
        data.extend(TAG.to_le_bytes());
        data.extend((CHUNK as u64).to_le_bytes());
        data.push(3);
        for _ in 0..2 {
            data.extend((block.len() as u64).to_le_bytes());
            data.extend((part.len() as u64).to_le_bytes());
        }
        data.extend(block);
    }
    data.extend(&save.mark);
    Ok(data)
}

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.starts_with("maingame") && name.ends_with(".sav")
}

pub fn save_files(path: &Path) -> Result<Vec<PathBuf>> {
    saves_under(path, &is_save, "No maingame0.sav here: choose the decrypted save of the game.")
}

fn open(path: &Path) -> Result<Save> {
    let save = read(&files::read(path)?)?;
    if !save.json["playerstatu"][PROPS].is_object() {
        bail!("This save has no character yet.");
    }
    Ok(save)
}

// ---- Reading the character ----

fn number_of(value: &Value) -> i64 {
    value.as_i64().or_else(|| value.as_f64().map(|value| value as i64)).or_else(|| value.as_str().and_then(|text| text.trim().parse().ok())).unwrap_or(0)
}

/// A weapon has one number per level: 10023 is 10020 +3.
fn row_of(id: i64) -> Option<(&'static str, &'static Value)> {
    table().rows().find_map(|(category, rows)| rows.iter().find(|row| { let base = row[0].as_i64().unwrap_or(0); base == id || (is_weapon(category) && (base..=base + WEAPON_LEVEL_MAX).contains(&id)) }).map(|row| (category, row)))
}

fn is_weapon(category: &str) -> bool {
    WEAPONS.iter().any(|(kind, _)| *kind == category)
}

fn name_of(id: i64) -> String {
    row_of(id).map_or_else(|| format!("Item {id}"), |(_, row)| row[1].string())
}

/// The most the character carries of one thing (0: only one of it).
fn carried(id: i64, box_: bool) -> i64 {
    match row_of(id) {
        Some(("Consumables", row)) => { let most = row[2].as_i64().unwrap_or(0); if most == 0 { 1 } else if box_ { PLENTY } else { most } }
        Some(("Materials", _)) => if box_ { PLENTY } else { 99 },
        _ => 1,
    }
}

/// `{"TagName":"stat.hp"}/1226`
fn bonus<'a>(save: &'a Value, name: &str) -> Option<(usize, &'a str)> {
    let start = format!("{{\"TagName\":\"{name}\"}}/");
    crate::js::list(&save["stargraph"]["addpropvalue"]).iter().enumerate().find_map(|(at, text)| text.text().strip_prefix(&start).map(|value| (at, value)))
}

fn set_bonus(save: &mut Value, name: &str, value: i64) {
    let text = json!(format!("{{\"TagName\":\"{name}\"}}/{value}"));
    let at = bonus(save, name).map(|(at, _)| at);
    match (at, save["stargraph"]["addpropvalue"].as_array_mut()) {
        (Some(at), Some(values)) => values[at] = text,
        (None, Some(values)) => values.push(text),
        _ => {}
    }
}

fn fields(save: &Value) -> Vec<Value> {
    let props = &save["playerstatu"][PROPS];
    let mut found = Vec::new();
    for (key, name, most) in NUMBERS {
        if props[name].is_number() {
            let value = number_of(&props[name]);
            found.push(field(key, value, "Character", 0, most.max(value)));
        }
    }
    found.push(noted(field("New game+", number_of(&save["newgameplus"]["count"]), "Character", 0, 99), "0 for the first game."));
    let level = number_of(&props["playerfloatprop.level.pointvalue"]) / 1000;
    found.push(noted(field("Level", level, "Attributes", 1, ATTRIBUTE_MAX.max(level)), "The game does not count it again: it sets the price of the next level."));
    for (key, name, _) in ATTRIBUTES {
        let value = number_of(&props[name]) / 1000;
        found.push(field(key, value, "Attributes", 0, ATTRIBUTE_MAX.max(value)));
    }
    for (key, name) in BONUSES {
        if let Some((_, value)) = bonus(save, name) {
            let value = value.parse::<f64>().unwrap_or(0.0) as i64;
            found.push(noted(field(key, value, "Bonuses", 0, GOD.max(value)), "What the skill tree adds. The game can count it again when you open a new skill."));
        }
    }
    for (kind, name) in WEAPONS {
        let value = number_of(&props[name]);
        found.push(noted(field(&format!("{kind} level"), value, "Weapons", 0, WEAPON_LEVEL_MAX), "One level for every weapon of this kind."));
    }
    found
}

fn worn_guids(save: &Value) -> Vec<String> {
    save["equipment"]["equipment_combinedindex"].as_object().into_iter().flatten().map(|(guid, _)| guid.to_lowercase()).collect()
}

fn inventory(save: &Value) -> Vec<Value> {
    let worn = worn_guids(save);
    let mut found = Vec::new();
    for (guid, id) in save["beibao_equipment"]["sortid"].as_object().into_iter().flatten() {
        let id = number_of(id);
        let Some((category, row)) = row_of(id) else { continue };
        let on = worn.contains(&guid.to_lowercase());
        let mut item = json!({ "ref": format!("beibao_equipment:{guid}"), "id": row[0], "name": row[1], "category": category, "quantity": 1, "max": 1, "editable": false, "removable": !on });
        if on {
            item["worn"] = true.into();
            item["note"] = "Worn".into();
        }
        if is_weapon(category) {
            item["note"] = format!("+{}{}", id - row[0].as_i64().unwrap_or(id), if on { ", worn" } else { "" }).into();
        }
        found.push(item);
    }
    for (part, place) in BAGS {
        for (id, quantity) in save[part]["number"].as_object().into_iter().flatten() {
            let (id, quantity) = (id.parse::<i64>().unwrap_or(0), number_of(quantity));
            let category = row_of(id).map_or("Key items", |(category, _)| category);
            let (most, movable) = (carried(id, place == BOX), matches!(category, "Consumables" | "Materials"));
            let mut item = json!({ "ref": format!("{part}:{id}"), "id": id, "name": name_of(id), "category": category, "quantity": quantity, "max": most.max(quantity), "editable": most > 1, "stack": most > 1,
                "removable": movable && most > 1, "place": place });
            if movable && most > 1 {
                item["movable"] = true.into();
            }
            found.push(item);
        }
    }
    found
}

/// "temple02" as it is in the save: "Temple 02".
fn shrine_name(id: &str) -> String {
    let at = id.find(|letter: char| letter.is_ascii_digit()).unwrap_or(id.len());
    let (name, number) = id.split_at(at);
    let mut letters = name.chars();
    let name: String = letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default();
    format!("{name} {number}").trim().into()
}

fn panels(save: &Value) -> Vec<Value> {
    let mut found = Vec::new();
    if save["lockqueue"]["unlocked_firepoints"].is_array() {
        let open = crate::js::list(&save["lockqueue"]["unlocked_firepoints"]);
        let lines = crate::js::list(&world()["shrines"]).iter().map(|id| toggle(id.text(), &shrine_name(id.text()), open.contains(id))).collect();
        found.push(panel("shrines", "Shrines", lines, "An open shrine can be used for fast travel. The names are the ones of the game files."));
    }
    if save["achievement"]["achivenums"].is_object() {
        let done = &save["achievement"]["achivefinished"];
        let lines: Vec<Value> = TROPHIES.iter().filter(|(key, ..)| number_of(&done[*key]) == 0).map(|(key, name, how, goal)| {
            let now = number_of(&save["achievement"]["achivenums"][*key]);
            noted(entry(key, name, now, 0, (goal - 1).max(now)), &format!("{goal} needed: put {} and {how} in the game.", goal - 1))
        }).collect();
        if !lines.is_empty() {
            found.push(panel("trophies", "Trophy counters", lines, "The trophy comes with the last action, done in the game."));
        }
    }
    found
}

fn every_skill(save: &Value) -> bool {
    let known = &save["starnode"]["level"];
    world()["skills"]["starnode"]["level"].as_object().into_iter().flatten().all(|(node, _)| !known[node.as_str()].is_null())
}

fn presets(save: &Value, items: &[Value], fields: &[Value], panels: &[Value]) -> Vec<Value> {
    let mut found = Vec::new();
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64());
    let wanted = |keys: &mut dyn Iterator<Item = (String, i64)>| -> Map<String, Value> { keys.filter(|(key, most)| value(key).is_some_and(|now| now < *most)).map(|(key, most)| (key, most.into())).collect() };
    let mut add = |id: &str, name: &str, icon: &str, note: &str, fields: Map<String, Value>| if !fields.is_empty() { found.push(preset(id, name, icon, note, json!({ "fields": fields }))); };
    add("god", "God mode", "shield", "999,999 extra health, stamina and defence of every kind.", wanted(&mut BONUSES.iter().map(|(key, _)| (key.to_string(), GOD))));
    add("money", "All the Red Mercury", "soul", "999,999,999 of it.", wanted(&mut std::iter::once(("Red Mercury".into(), MOST))));
    add("attributes", "Every attribute at 99", "star", "Vitality, Strength, Endurance, Agility, Magic and Feathering.", wanted(&mut ATTRIBUTES.iter().map(|(key, ..)| (key.to_string(), 99))));
    add("vase", "Best Manna Vase", "heart", "12 uses at full strength, and the vase of Madness too.", wanted(&mut NUMBERS[3..].iter().map(|(key, _, most)| (key.to_string(), *most))));
    add("weapons", "Every weapon +10", "sword", "The five kinds of weapon at their highest level.", wanted(&mut WEAPONS.iter().map(|(kind, _)| (format!("{kind} level"), WEAPON_LEVEL_MAX))));
    if !every_skill(save) && save["stargraph"].is_object() {
        found.push(preset("skills", "Every skill", "star", "The whole skill tree, as after a complete game.", json!({ "panels": { "skills": { "all": 1 } } })));
    }
    let left = |id: &str| -> Map<String, Value> { panels.iter().filter(|panel| panel["id"] == id).flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect() };
    let shrines = left("shrines");
    if !shrines.is_empty() {
        found.push(preset("shrines", "Every shrine", "map", "Fast travel to the whole world. Some places can spoil the story.", json!({ "panels": { "shrines": shrines } })));
    }
    let quantities: Map<String, Value> = items.iter().filter(|item| item["editable"] == true && item["quantity"].as_i64() < item["max"].as_i64()).map(|item| (item["ref"].string(), item["max"].clone())).collect();
    if !quantities.is_empty() {
        found.push(preset("stacks", "Fill every item", "bag", "The most the game lets you carry of each item, and 999 in the storage.", json!({ "quantities": quantities })));
    }
    let catalog = catalog();
    let missing = |categories: &[&str]| -> Vec<Value> {
        categories.iter().flat_map(|category| crate::js::list(&catalog[*category]).iter().filter(|entry| !items.iter().any(|item| item["id"] == entry["id"])).map(move |entry| merge(entry, json!({ "category": category, "copies": 1 })))).collect()
    };
    for (id, name, icon, note, categories) in [
        ("arsenal", "Every weapon", "sword", "Adds the weapons you do not have.", &GEAR[..5]), ("outfits", "Every outfit", "shield", "Adds every piece of armour you do not have, for the fights and for their look.", &GEAR[5..6]),
        ("pendants", "Every pendant", "star", "Adds the pendants you do not have.", &GEAR[6..]), ("spells", "Every spell", "soul", "Adds the spells you do not have.", &ADDED[9..10]),
    ] {
        let add = missing(categories);
        if !add.is_empty() {
            found.push(preset(id, name, icon, note, json!({ "add": add })));
        }
    }
    let done = &save["achievement"]["achivefinished"];
    for (key, name, how, goal) in TROPHIES {
        if number_of(&done[key]) == 0 && number_of(&save["achievement"]["achivenums"][key]) < goal - 1 {
            found.push(preset(&format!("trophy-{key}"), name, "trophy", &format!("{} of {goal} counted: {how} in the game and the trophy comes.", goal - 1), json!({ "panels": { "trophies": { key: goal - 1 } } })));
        }
    }
    found
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in save_files(path)? {
        let save = match open(&file) { Ok(save) => save.json, Err(error) => { failed.get_or_insert(error); continue } };
        let (fields, items, panels) = (fields(&save), inventory(&save), panels(&save));
        let presets = presets(&save, &items, &fields, &panels);
        let name = files::name_of(&file);
        let slot = name.to_lowercase().trim_start_matches("maingame").trim_end_matches(".sav").parse::<u32>().map_or(name.clone(), |slot| format!("Slot {}", slot + 1));
        characters.push(json!({ "id": name, "file": name, "name": "Wuchang", "place": slot, "fields": fields, "inventory": items, "canAdd": ADDED, "separateCopies": GEAR, "panels": panels, "panelsName": "World and trophies",
            "places": [place(BAG, "Inventory", 0), place(BOX, "Storage", 0)], "groups": [], "presets": presets,
            "about": [["Level", (number_of(&save["playerstatu"][PROPS]["playerfloatprop.level.pointvalue"]) / 1000).to_string()], ["Shrines", crate::js::list(&save["achievement"]["firepoints"]).len().to_string()]], "warnings": [] }));
    }
    if characters.is_empty() {
        return Err(failed.unwrap_or_else(|| Error::new("This save has no character yet.")));
    }
    Ok(json!({ "editor": "wuchang", "characters": characters }))
}

// ---- Changes ----

/// A bag is a list of numbers and how many there are of each.
fn put(save: &mut Value, part: &str, id: i64, quantity: i64) {
    let bag = &mut save[part];
    if !bag["targetarray"].is_array() { bag["targetarray"] = json!([]); }
    if !bag["number"].is_object() { bag["number"] = json!({}); }
    let (key, known) = (id.to_string(), json!(id));
    let ids = bag["targetarray"].as_array_mut().unwrap();
    ids.retain(|one| *one != known || quantity > 0);
    if quantity > 0 && !ids.contains(&known) { ids.push(known); }
    let numbers = bag["number"].as_object_mut().unwrap();
    if quantity > 0 { numbers.insert(key, quantity.into()); } else { numbers.shift_remove(&key); }
}

fn bag_ref(save: &Value, at: &str) -> Result<(&'static str, &'static str, i64, i64)> {
    let (part, id) = at.split_once(':').ok_or_else(|| Error::new("Unknown item."))?;
    let (part, place) = *BAGS.iter().find(|(known, _)| *known == part).ok_or_else(|| Error::new("This item is counted one by one."))?;
    let quantity = &save[part]["number"][id];
    if quantity.is_null() { return gone(); }
    Ok((part, place, id.parse().map_err(|_| Error::new("Unknown item."))?, number_of(quantity)))
}

fn change_items(save: &mut Value, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (at, quantity) in each(changes, "quantities") {
        let (part, place, id, held) = bag_ref(save, at)?;
        let most = carried(id, place == BOX).max(held);
        let quantity = clamp(quantity, 1, most, &name_of(id))?;
        put(save, part, id, quantity);
        done.push(format!("{} x{quantity}", name_of(id)));
    }
    for (at, to_box) in moves(changes)? {
        let (part, place, id, held) = bag_ref(save, at)?;
        if (place == BOX) == to_box { continue; }
        let other = if to_box { format!("{part}_cangku") } else { part.trim_end_matches("_cangku").into() };
        let there = number_of(&save[&other]["number"][id.to_string()]);
        let Some(moving) = fitting(&name_of(id), held, there, carried(id, to_box), done) else { continue };
        put(save, part, id, held - moving);
        put(save, &other, id, there + moving);
        done.push(moved(&name_of(id), to_box, "storage"));
    }
    let worn_now = worn_guids(save);
    for at in list(changes, "remove") {
        let at = at.text();
        if let Some(guid) = at.strip_prefix("beibao_equipment:") {
            let id = number_of(&save["beibao_equipment"]["sortid"][guid]);
            if id == 0 { return gone(); }
            if worn_now.contains(&guid.to_lowercase()) { return worn(&name_of(id)); }
            save["beibao_equipment"]["sortid"].as_object_mut().unwrap().shift_remove(guid);
            if let Some(list) = save["beibao_equipment"]["targetarray"].as_array_mut() { list.retain(|one| !one.text().eq_ignore_ascii_case(guid)); }
            if let Some(map) = save["equipskill"]["weaponstyleskillmap"].as_object_mut() { map.shift_remove(guid); }
            done.push(format!("{} removed", name_of(id)));
            continue;
        }
        let (part, _, id, _) = bag_ref(save, at)?;
        if carried(id, false) < 2 { bail!("{} cannot be removed.", name_of(id)); }
        put(save, part, id, 0);
        done.push(format!("{} removed", name_of(id)));
    }
    for item in list(changes, "add") {
        let id = i64::from(id(item.key("id"))?);
        let Some((category, row)) = row_of(id).filter(|(category, row)| row[0] == id && ADDED.contains(category)) else { bail!("Unknown item {id}.") };
        if GEAR.contains(&category) {
            let copies = clamp_or(item.key("copies"), 1, 1, 99, "Copies")?;
            let level = WEAPONS.iter().find(|(kind, _)| *kind == category).map_or(0, |(_, name)| number_of(&save["playerstatu"][PROPS][*name]).clamp(0, WEAPON_LEVEL_MAX));
            for _ in 0..copies { add_gear(save, id + level)?; }
            if category == "Armour" { remember(&mut save["equipment"]["equipment_skinbank"], id.into()); }
            done.push(added(row[1].text(), None, copies));
        } else {
            let to_box = item.key("to").text() == BOX && matches!(category, "Consumables" | "Materials");
            let part = match (category, to_box) { ("Consumables", false) => "beibao_tool", ("Consumables", true) => "beibao_tool_cangku", ("Materials", false) => "beibao_materials", ("Materials", true) => "beibao_materials_cangku", ("Spells", _) => "beibao_spell", _ => "beibao_enchantingmaterial" };
            let most = carried(id, to_box);
            let held = number_of(&save[part]["number"][id.to_string()]);
            let quantity = held.max((held + clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?).min(most));
            put(save, part, id, quantity);
            done.push(added(row[1].text(), Some(quantity), 1));
        }
        remember(&mut save["achievement"]["allgetitem"], id.to_string().into());
    }
    Ok(())
}

fn remember(list: &mut Value, id: Value) {
    if let Some(list) = list.as_array_mut() {
        if !list.contains(&id) { list.push(id); }
    }
}

/// A piece of equipment has a number of its own, in two forms.
fn add_gear(save: &mut Value, id: i64) -> Result<()> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| Error::new("This computer gave no random number."))?;
    let guid: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let Some(list) = save["beibao_equipment"]["targetarray"].as_array_mut() else { bail!("Pick up one weapon in the game first.") };
    list.push(guid.to_uppercase().into());
    save["beibao_equipment"]["sortid"][&guid] = id.into();
    save["equipskill"]["weaponstyleskillmap"][&guid] = 30000.into();
    Ok(())
}

fn set_weapon_level(save: &mut Value, kind: &str, name: &str, level: i64) {
    save["playerstatu"][PROPS][name] = level.into();
    if save["beibao_equipment"]["weaponlevel"].is_object() || level > 0 { save["beibao_equipment"]["weaponlevel"][name] = level.into(); }
    let of_kind = |id: i64| row_of(id).filter(|(category, _)| *category == kind).and_then(|(_, row)| row[0].as_i64());
    for list in ["beibao_equipment/sortid", "equipment/item_sortid"] {
        let (part, name) = list.split_once('/').unwrap();
        for (_, id) in save[part][name].as_object_mut().into_iter().flatten() {
            if let Some(base) = of_kind(number_of(id)) { *id = (base + level).into(); }
        }
    }
}

fn change_fields(save: &mut Value, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        let known = fields(save);
        let Some(shown) = known.iter().find(|field| field["key"] == key) else { bail!("Unknown value {key}.") };
        let value = clamp(value, shown["min"].as_i64().unwrap_or(0), shown["max"].as_i64().unwrap_or(MOST), key)?;
        if let Some((_, name, _)) = NUMBERS.iter().find(|(known, ..)| *known == key) {
            save["playerstatu"][PROPS][*name] = value.into();
            match key {
                "Madness" if save["levelsave_projectmain"].is_object() => save["levelsave_projectmain"]["gamemode.xinmonum"] = value.to_string().into(),
                _ => {}
            }
        } else if let Some((_, name, short)) = ATTRIBUTES.iter().find(|(known, ..)| *known == key) {
            save["playerstatu"][PROPS][*name] = (value * 1000).into();
            set_bonus(save, short, value);
        } else if let Some((_, name)) = BONUSES.iter().find(|(known, _)| *known == key) {
            set_bonus(save, name, value);
        } else if let Some((kind, name)) = WEAPONS.iter().find(|(kind, _)| key.strip_suffix(" level") == Some(*kind)) {
            set_weapon_level(save, kind, name, value);
        } else if key == "Level" {
            for name in ["level", "lastrebornlevel"] { save["playerstatu"][PROPS][format!("playerfloatprop.{name}.pointvalue")] = (value * 1000).into(); }
        } else {
            save["newgameplus"]["count"] = value.to_string().into();
        }
        done.push(format!("{key} = {value}"));
    }
    Ok(())
}

/// The whole skill tree, as a complete game leaves it.
fn learn_all(save: &mut Value) {
    let skills = &world()["skills"];
    for (node, level) in skills["starnode"]["level"].as_object().into_iter().flatten() {
        if number_of(&save["starnode"]["level"][node]) < number_of(level) { save["starnode"]["level"][node] = level.clone(); }
    }
    for (name, value) in skills["stargraph"].as_object().into_iter().flatten() {
        save["stargraph"][name] = value.clone();
    }
    for (name, value) in skills["xt"].as_object().into_iter().flatten() {
        save["playerstatu"][PROPS][name] = value.clone();
    }
}

fn change_panels(save: &mut Value, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let panels = changes.key("panels");
    if each(panels, "skills").any(|(_, value)| on(value)) {
        learn_all(save);
        done.push("Every skill learnt".into());
    }
    for (id, value) in each(panels, "shrines") {
        if !crate::js::list(&world()["shrines"]).iter().any(|known| known == id) { bail!("Unknown shrine {id}."); }
        for (part, name) in [("lockqueue", "unlocked_firepoints"), ("lockqueue", "ever_unlocked_firepoints"), ("achievement", "firepoints")] {
            let Some(list) = save[part][name].as_array_mut() else { continue };
            list.retain(|one| one != id);
            if on(value) { list.push(id.into()); }
        }
        done.push(format!("{}: {}", shrine_name(id), if on(value) { "open" } else { "closed" }));
    }
    for (key, value) in each(panels, "trophies") {
        let Some((_, name, _, goal)) = TROPHIES.iter().find(|(known, ..)| *known == key) else { bail!("Unknown trophy {key}.") };
        let value = clamp(value, 0, goal - 1, name)?;
        save["achievement"]["achivenums"][key] = value.into();
        done.push(format!("{name}: {value} of {goal}"));
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(save_files(path)?, changes)?;
    let mut save = open(&file)?;
    let mut done = Vec::new();
    change_panels(&mut save.json, changes, &mut done)?;
    change_fields(&mut save.json, changes, &mut done)?;
    change_items(&mut save.json, changes, &mut done)?;
    let data = packed(&save)?;
    if read(&data)?.json != save.json {
        bail!("The edited save could not be checked: nothing was written.");
    }
    write(&file, &data)?;
    Ok(json!({ "written": [files::name_of(&file)], "changes": done }))
}

pub fn catalog() -> Value {
    Value::Object(ADDED.iter().map(|category| (category.to_string(), crate::js::list(&table().0[*category]).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUID: &str = "00112233445566778899aabbccddeeff";

    struct File(PathBuf);
    impl File {
        /// A save made here: no save of a player is kept with the sources.
        fn new(name: &str) -> Self {
            let json = json!({
                "newgameplus": { "count": "0" }, "starnode": { "level": { "100001": 1 } },
                "stargraph": { "addpropvalue": ["{\"TagName\":\"prop.str\"}/3", "{\"TagName\":\"stat.hp\"}/20"], "starnodeclasstypevalue": ["活力/1"] },
                "playerstatu": { "player_number_prop": { "playerfloatprop.level.pointvalue": 5000, "playerintprop.coin_soul": 12, "playerintprop.klesa": 4, "playerfloatprop.propertystrength.pointvalue": 3000, "playerintprop.swordlevel": 1 } },
                "equipment": { "equipment_combinedindex": { GUID: 40000 }, "equipment_skinbank": [18051] },
                "beibao_equipment": { "targetarray": [GUID.to_uppercase()], "sortid": { GUID: 10001 } }, "equipskill": { "weaponstyleskillmap": { GUID: 30000 } },
                "beibao_tool": { "targetarray": [20020], "number": { "20020": 2 } }, "beibao_materials": { "targetarray": [], "number": {} },
                "achievement": { "achivenums": { "ach_silver_06_f": 8 }, "achivefinished": {}, "firepoints": ["temple02"], "allgetitem": ["18051"] },
                "lockqueue": { "unlocked_firepoints": ["temple02"], "ever_unlocked_firepoints": ["temple02"] } });
            let folder = std::env::temp_dir().join(format!("gte-wuchang-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("maingame0.sav"), packed(&Save { mark: vec![7; MARK], json }).unwrap()).unwrap();
            Self(folder)
        }
        fn change(&self, mut changes: Value) -> Result { changes["character"] = "maingame0.sav".into(); apply(&self.0, &changes) }
        fn save(&self) -> Value { open(&self.0.join("maingame0.sav")).unwrap().json }
    }
    impl Drop for File { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn the_text_is_laid_out_like_the_engine() {
        let mut text = String::new();
        engine_text(&json!({ "a": { "b": 1, "c": [] }, "n": [1, 2], "t": ["x"] }), 0, &mut text);
        assert_eq!(text, "{\n\t\"a\":\n\t{\n\t\t\"b\": 1,\n\t\t\"c\": []\n\t},\n\t\"n\": [ 1, 2 ],\n\t\"t\": [\n\t\t\"x\"\n\t]\n}");
    }

    #[test]
    fn a_character_changes() {
        let file = File::new("change");
        file.change(json!({ "fields": { "Red Mercury": 999_999_999, "Strength": 99, "Extra health": 999_999, "Longswords level": 10, "New game+": 1 }, "quantities": { "beibao_tool:20020": 5 },
            "add": [{ "id": 18021, "category": "Armour" }, { "id": 11200, "category": "One-handed swords" }, { "id": 20020, "category": "Consumables", "quantity": 500, "to": "box" }],
            "panels": { "shrines": { "digong01": 1 }, "trophies": { "ach_silver_06_f": 30 } } })).unwrap();
        let save = file.save();
        let props = &save["playerstatu"][PROPS];
        assert_eq!((&props["playerintprop.coin_soul"], &props["playerfloatprop.propertystrength.pointvalue"], &props["playerintprop.swordlevel"]), (&json!(999_999_999), &json!(99_000), &json!(10)));
        assert_eq!(save["stargraph"]["addpropvalue"], json!(["{\"TagName\":\"prop.str\"}/99", "{\"TagName\":\"stat.hp\"}/999999"]));
        assert_eq!((&save["beibao_equipment"]["sortid"][GUID], save["beibao_equipment"]["targetarray"].as_array().unwrap().len()), (&json!(10010), 3));
        assert_eq!((&save["beibao_tool"]["number"]["20020"], &save["beibao_tool_cangku"]["number"]["20020"]), (&json!(5), &json!(500)));
        assert_eq!((&save["equipment"]["equipment_skinbank"], &save["newgameplus"]["count"]), (&json!([18051, 18021]), &json!("1")));
        assert_eq!((&save["lockqueue"]["unlocked_firepoints"], &save["achievement"]["achivenums"]["ach_silver_06_f"]), (&json!(["temple02", "digong01"]), &json!(30)));
    }

    #[test]
    fn a_stack_stops_at_what_the_character_carries() {
        let file = File::new("limits");
        assert!(file.change(json!({ "quantities": { "beibao_tool:20020": 999 } })).unwrap_err().to_string().contains("between 1 and 5"));
        assert!(file.change(json!({ "remove": [format!("beibao_equipment:{GUID}")] })).unwrap_err().to_string().contains("worn"));
        file.change(json!({ "move": { "beibao_tool:20020": "box" } })).unwrap();
        assert_eq!((&file.save()["beibao_tool"]["number"], &file.save()["beibao_tool_cangku"]["number"]["20020"]), (&json!({}), &json!(2)));
    }

    #[test]
    fn every_skill_is_learnt_at_once() {
        let file = File::new("skills");
        file.change(json!({ "panels": { "skills": { "all": 1 } } })).unwrap();
        assert!(every_skill(&file.save()));
    }
}
