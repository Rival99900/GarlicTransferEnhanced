//! Phantom Blade Zero (PS5 saves, ue4savegame.dpx.sav).
//!
//! One file holds every slot of the player, each one a JSON text (see pbzs.rs).
//! The format and what each value is for come from gundamff/SaveSmith and
//! PBZ-Editor (MIT), and were checked again on real PS5 saves.
use super::common::*;
use super::pbzs::{Container, Slot};
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use chrono::Local;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const DIFFICULTIES: [&str; 5] = ["Assisted", "Easy", "Normal", "Hard", "Nightmare"];
const DAYS_MAX: i64 = 66;
const CYCLES_MAX: i64 = 1_000_000;
const PLENTY: i64 = 9999;
const USES: i64 = 999;
/// The skills, by the name of their group in the save. Both forms of Soul have them.
const SKILLS: [(&str, &str, usize); 5] = [("HeiShi", "Blackstone", 8), ("ShaChiHuPo", "Sha-Chi Amber", 8), ("MemoryFlower", "Memory Flower", 8), ("TopRongShuZhiXin", "Banyan's Heart, upper", 4), ("BottomRongShuZhiXin", "Banyan's Heart, lower", 4)];
const SKILL_TREES: [&str; 2] = ["AbilityNode_RenewalHun", "AbilityNode_RenewalHun_Climax"];

/// Where a kind of equipment is in the save, and the name of its level.
struct Kind { category: &'static str, list: &'static str, level: &'static str, tempered: bool }

const KINDS: [Kind; 4] = [
    Kind { category: "Weapons", list: "MainWeaponInfos", level: "WeaponLevel", tempered: true },
    Kind { category: "Phantom Edges", list: "ShaChiWeaponInfo", level: "ShaChiWeaponLevel", tempered: true },
    Kind { category: "Accessories", list: "AccessoryInfos", level: "CurrentLevel", tempered: false },
    Kind { category: "Medicines", list: "MedicineInfos", level: "CurrentLevel", tempered: false },
];
const ITEMS: &str = "InventoryInfos";
const STACKS: [&str; 3] = ["Upgrade materials", "Tempering materials", "Consumables"];
/// The rest belongs to the story.
const ADDED: [&str; 8] = ["Weapons", "Phantom Edges", "Accessories", "Medicines", "Upgrade materials", "Tempering materials", "Consumables", "Treasures"];
const SINGLE: [&str; 5] = ["Weapons", "Phantom Edges", "Accessories", "Medicines", "Treasures"];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/phantom-blade-zero/items.json")))
}

/// [ID, name, region]
fn bells() -> &'static [Value] {
    static WORLD: OnceLock<Table> = OnceLock::new();
    crate::js::list(&WORLD.get_or_init(|| Table::new(crate::data::text("save-editors/phantom-blade-zero/world.json"))).0["bells"])
}

fn row_of(id: &str) -> Option<(&'static str, &'static Value)> {
    table().rows().find_map(|(category, rows)| rows.iter().find(|row| row[0] == id).map(|row| (category, row)))
}

fn name_of(id: &str) -> String {
    row_of(id).map_or_else(|| id.replace('_', " "), |(_, row)| row[1].string())
}

fn kind_of(category: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.category == category)
}

fn now() -> String {
    Local::now().format("%Y.%m.%d-%H.%M.%S").to_string()
}

// ---- The file ----

fn save_file(path: &Path) -> Result<PathBuf> {
    if !path.is_dir() {
        return if files::is_file(path) { Ok(path.into()) } else { bail!("{} does not exist.", path.display()) };
    }
    let mut found: Vec<PathBuf> = files::entries(path)?.into_iter().filter(|entry| entry.file && entry.name.to_lowercase().ends_with(".sav")).map(|entry| entry.path).collect();
    found.sort();
    found.into_iter().next().ok_or_else(|| Error::new("No ue4savegame.dpx.sav here: choose the decrypted save of the game."))
}

/// AutoSave0 is "Autosave 1" and ManualSave2 is "Slot 2".
fn place_of(name: &str) -> Option<String> {
    let number = |start: &str| name.strip_prefix(start)?.parse::<u32>().ok();
    number("AutoSave").map(|number| format!("Autosave {}", number + 1)).or_else(|| number("ManualSave").map(|number| format!("Slot {number}")))
}

fn parse(slot: &Slot) -> Result {
    let save: Value = serde_json::from_slice(&slot.text()?).map_err(|_| Error::new("This slot is not in a known format."))?;
    if !save["Inventory"].is_object() || !save["Player"].is_object() {
        bail!("This slot has no character yet.");
    }
    Ok(save)
}

// ---- What the interface shows ----

fn number_of(value: &Value) -> i64 {
    value.as_i64().or_else(|| value.as_f64().map(|value| value as i64)).unwrap_or(0)
}

fn worn_ids(inventory: &Value) -> Vec<&str> {
    let lists = ["MainWeapons", "ShaqiWeapons", "AccessoryIDs"].iter().flat_map(|name| crate::js::list(&inventory[*name])).map(Js::text);
    lists.chain(["CurrentMainWeaponID", "TopMedicine", "BottomMedicine"].iter().map(|name| inventory[*name].text())).filter(|id| !id.is_empty() && *id != "None").collect()
}

fn inventory(save: &Value) -> Vec<Value> {
    let bag = &save["Inventory"];
    let worn = worn_ids(bag);
    let mut found = Vec::new();
    for kind in &KINDS {
        for (id, entry) in bag[kind.list].as_object().into_iter().flatten() {
            let level = number_of(&entry[kind.level]);
            let highest = row_of(id).map_or(0, |(_, row)| row[2].as_i64().unwrap_or(0));
            let on = worn.contains(&id.as_str());
            let mut item = json!({ "ref": format!("{}:{id}", kind.list), "id": id, "name": name_of(id), "category": kind.category, "quantity": 1, "max": 1, "editable": false, "removable": !on, "level": level, "levelMax": level.max(highest) });
            if kind.category == "Medicines" {
                item["quantity"] = number_of(&entry["CurrentTime"]).into();
                item["max"] = QUANTITY_MAX.into();
                item["editable"] = true.into();
                item["quantityLabel"] = "Uses".into();
            }
            if on {
                item["worn"] = true.into();
                item["note"] = "Worn".into();
            }
            found.push(item);
        }
    }
    for (id, entry) in bag[ITEMS].as_object().into_iter().flatten() {
        let category = row_of(id).map_or("Books and records", |(category, _)| category);
        let (quantity, stack) = (number_of(&entry["CurrentAmount"]), STACKS.contains(&category));
        let counted = category != "Books and records";
        found.push(json!({ "ref": format!("{ITEMS}:{id}"), "id": id, "name": name_of(id), "category": category, "quantity": quantity, "max": if counted { quantity.max(QUANTITY_MAX) } else { quantity.max(1) },
            "editable": counted, "stack": stack, "removable": stack || category == "Treasures" }));
    }
    found
}

fn fields(save: &Value) -> Vec<Value> {
    let (player, game) = (&save["Player"], &save["PBZGameSystem"]);
    let show = |key: &str, label: &str, value: &Value, highest: i64| { let value = number_of(value); labeled(field(key, value, "Character", 0, highest.max(value)), label) };
    let mut found = vec![show("Dust", "Dust", &player["Dust"], MOST)];
    if player["RemainingDays"].is_number() {
        found.push(noted(show("Days", "Days left", &player["RemainingDays"], DAYS_MAX), "The game starts with 66 days."));
    }
    for (key, label, name) in [("Shadows", "Spirit shadows", "SpiritShadow"), ("Ultimates", "Ultimate charges", "UltimateChargeCount")] {
        if player[name].is_number() {
            found.push(show(key, label, &player[name], USES));
        }
    }
    if let Some(difficulty) = game["DifficultModeByte"].as_i64().filter(|difficulty| (0..DIFFICULTIES.len() as i64).contains(difficulty)) {
        let choice = labeled(field("Difficulty", difficulty, "Character", 0, DIFFICULTIES.len() as i64 - 1), "Difficulty");
        found.push(merge(&choice, json!({ "options": DIFFICULTIES })));
    }
    if game["CycleCount"].is_number() {
        found.push(noted(endless(show("Cycle", "Cycle", &game["CycleCount"], CYCLES_MAX), 10), "0 for the first game, 1 for New Game+."));
    }
    if save["PBZDeathMeta"]["DiedTimes"].is_number() {
        found.push(show("Deaths", "Deaths", &save["PBZDeathMeta"]["DiedTimes"], MOST));
    }
    found.push(labeled(time_field("PlayTime", number_of(&game["HasGameTime"]), "Character"), "Play time"));
    found
}

fn panels(save: &Value) -> Vec<Value> {
    let bag = &save["Inventory"];
    let mut found = Vec::new();
    for (id, title, kind) in [("weapons", "Tempered weapons", &KINDS[0]), ("edges", "Tempered Phantom Edges", &KINDS[1])] {
        let lines: Vec<Value> = bag[kind.list].as_object().into_iter().flatten().map(|(id, entry)| toggle(id, &name_of(id), on(&entry["AlreadySnapSoul"]))).collect();
        if !lines.is_empty() {
            found.push(panel(id, title, lines, "What a tempering does, without its materials."));
        }
    }
    if SKILL_TREES.iter().any(|tree| save[*tree]["AbilityNodes"].is_object()) {
        let known = |node: &str| SKILL_TREES.iter().any(|tree| number_of(&save[*tree]["AbilityNodes"][node]) > 0);
        let lines = SKILLS.iter().flat_map(|(group, name, count)| (1..=*count).map(move |at| (format!("{group}{at}"), format!("{name} {at}")))).map(|(node, name)| toggle(&node, &name, known(&node))).collect();
        found.push(panel("skills", "Skills", lines, "The points of the skill tree, by what opens them."));
    }
    if save["BellManager"]["ActivateBellIDs"].is_array() {
        let rung = crate::js::list(&save["BellManager"]["ActivateBellIDs"]);
        let lines = bells().iter().map(|bell| toggle(bell[0].string(), &format!("{}: {}", bell[2].text(), bell[1].text()), rung.contains(&bell[0]))).collect();
        found.push(panel("bells", "Bells", lines, "A bell that rang can be used for fast travel."));
    }
    found
}

fn presets(items: &[Value], fields: &[Value], panels: &[Value]) -> Vec<Value> {
    let mut found = Vec::new();
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64());
    let below = |key: &str, most: i64| value(key).is_some_and(|value| value < most);
    let quantities = |category: &[&str], most: i64| -> Map<String, Value> {
        items.iter().filter(|item| item["editable"] == true && category.contains(&item["category"].text()) && item["quantity"].as_i64().is_some_and(|now| now < most)).map(|item| (item["ref"].string(), most.into())).collect()
    };
    let uses = quantities(&["Medicines"], USES);
    if !uses.is_empty() || below("Ultimates", 99) {
        let mut wanted = Map::new();
        if below("Ultimates", 99) { wanted.insert("Ultimates".into(), 99.into()); }
        found.push(preset("god", "God mode", "heart", "999 uses of each medicine and 99 ultimates.", json!({ "quantities": uses, "fields": wanted })));
    }
    if below("Dust", MOST) {
        found.push(preset("money", "All the Dust", "soul", "The highest number the save can hold.", json!({ "fields": { "Dust": MOST } })));
    }
    if below("Days", DAYS_MAX) {
        found.push(preset("days", "66 days again", "clock", "All the time the story gives you.", json!({ "fields": { "Days": DAYS_MAX } })));
    }
    let stacks = quantities(&["Upgrade materials", "Tempering materials"], PLENTY);
    if !stacks.is_empty() {
        found.push(preset("stacks", "Fill every material", "bag", "9,999 of each material you carry.", json!({ "quantities": stacks })));
    }
    let levels: Map<String, Value> = items.iter().filter(|item| item["level"].as_i64() < item["levelMax"].as_i64()).map(|item| (item["ref"].string(), item["levelMax"].clone())).collect();
    if !levels.is_empty() {
        found.push(preset("upgrades", "Upgrade everything", "ore", "Every weapon, Phantom Edge, accessory and medicine you own at its highest level.", json!({ "levels": levels })));
    }
    let left = |id: &str| -> Map<String, Value> {
        panels.iter().filter(|panel| panel["id"] == id).flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect()
    };
    for (id, name, icon, note) in [("skills", "Every skill", "star", "The whole skill tree."), ("bells", "The whole map", "map", "Every bell, for fast travel.")] {
        let left = left(id);
        if !left.is_empty() {
            found.push(preset(id, name, icon, note, json!({ "panels": { id: left } })));
        }
    }
    let catalog = catalog();
    for (id, category, panel, name, note) in [
        ("trophy-weapons", "Weapons", "weapons", "Trophies: weapons", "A Tempered Ten and Overwhelming Force: every weapon at level 30 and tempered."),
        ("trophy-edges", "Phantom Edges", "edges", "Trophies: Phantom Edges", "Phantom Arsenal and Skill Over Strength: every Phantom Edge at level 30 and tempered."),
        ("trophy-accessories", "Accessories", "", "Trophy: accessories", "Collector's Notes. Adds the accessories you do not have."),
    ] {
        let add: Vec<Value> = crate::js::list(&catalog[category]).iter().filter(|entry| !items.iter().any(|item| item["id"] == entry["id"]))
            .map(|entry| merge(entry, json!({ "category": category, "copies": 1, "level": entry["levelMax"] }))).collect();
        let temper = left(panel);
        if !add.is_empty() || !temper.is_empty() {
            let panels = if temper.is_empty() { json!({}) } else { json!({ panel: temper }) };
            found.push(preset(id, name, "trophy", note, json!({ "add": add, "panels": panels })));
        }
    }
    found
}

pub fn inspect(path: &Path) -> Result {
    let path = save_file(path)?;
    let container = Container::read(&files::read(&path)?)?;
    let catalog = catalog();
    let (mut characters, mut failed) = (Vec::new(), None);
    for slot in &container.slots {
        let Some(place_name) = place_of(&slot.name) else { continue };
        let save = match parse(slot) { Ok(save) => save, Err(error) => { failed.get_or_insert(error); continue } };
        let (fields, items, panels) = (fields(&save), inventory(&save), panels(&save));
        let presets = presets(&items, &fields, &panels);
        let bosses = save["BossRecord"].as_object().map_or(0, |bosses| bosses.values().filter(|boss| boss["Records"].as_object().is_some_and(|records| records.values().any(|record| number_of(&record["KillCount"]) > 0))).count());
        characters.push(json!({ "id": slot.name, "file": files::name_of(&path), "name": "Soul", "place": place_name, "fields": fields, "inventory": items, "canAdd": ADDED, "separateCopies": SINGLE,
            "panels": panels, "panelsName": "World and skills", "places": [place(BAG, "Inventory", 0)], "groups": [], "presets": presets,
            "about": [["Play time", hours(number_of(&save["PBZGameSystem"]["HasGameTime"]))], ["Bosses defeated", bosses.to_string()]], "warnings": [] }));
    }
    characters.sort_by_key(|character| character["id"].string());
    if characters.is_empty() {
        return Err(failed.unwrap_or_else(|| Error::new("This save has no slot yet: save once in the game first.")));
    }
    debug_assert!(ADDED.iter().all(|category| catalog[*category].is_array()));
    Ok(json!({ "editor": "phantom-blade-zero", "characters": characters }))
}

// ---- Changes ----

/// "MainWeaponInfos:Tang" is the entry of a list of the inventory.
fn entry_of<'a>(save: &'a mut Value, at: &str) -> Result<(&'static str, String, &'a mut Value)> {
    let gone = || Error::new("This item is no longer in the inventory.");
    let (list, id) = at.split_once(':').ok_or_else(gone)?;
    let list = KINDS.iter().map(|kind| kind.list).chain([ITEMS]).find(|known| *known == list).ok_or_else(gone)?;
    let entry = save["Inventory"][list].get_mut(id).ok_or_else(gone)?;
    Ok((list, id.into(), entry))
}

fn list_mut<'a>(save: &'a mut Value, list: &str) -> &'a mut Map<String, Value> {
    let list = &mut save["Inventory"][list];
    if !list.is_object() {
        *list = json!({});
    }
    list.as_object_mut().unwrap()
}

fn set_amount(list: &str, entry: &mut Value, quantity: i64) {
    let (now, most) = if list == ITEMS { ("CurrentAmount", "MaxAmount") } else { ("CurrentTime", "MaxTime") };
    entry[now] = quantity.into();
    entry[most] = number_of(&entry[most]).max(quantity).into();
}

fn change_items(save: &mut Value, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let cycle = number_of(&save["PBZGameSystem"]["CycleCount"]);
    for (at, quantity) in each(changes, "quantities") {
        let (list, id, entry) = entry_of(save, at)?;
        if list != "MedicineInfos" && (list != ITEMS || row_of(&id).is_none_or(|(category, _)| category == "Books and records")) {
            bail!("The quantity of {} cannot change.", name_of(&id));
        }
        let quantity = clamp(quantity, 0, QUANTITY_MAX, "Quantity")?;
        set_amount(list, entry, quantity);
        done.push(format!("{} x{quantity}", name_of(&id)));
    }
    for (at, level) in each(changes, "levels") {
        let (list, id, entry) = entry_of(save, at)?;
        let Some(kind) = KINDS.iter().find(|kind| kind.list == list) else { bail!("{} cannot be upgraded.", name_of(&id)) };
        let highest = row_of(&id).map_or(0, |(_, row)| row[2].as_i64().unwrap_or(0)).max(number_of(&entry[kind.level]));
        let level = clamp(level, 0, highest, &format!("Upgrade of {}", name_of(&id)))?;
        entry[kind.level] = level.into();
        done.push(format!("{} +{level}", name_of(&id)));
    }
    let held: Vec<String> = worn_ids(&save["Inventory"]).into_iter().map(String::from).collect();
    for at in list(changes, "remove") {
        let (list, id, _) = entry_of(save, at.text())?;
        if held.contains(&id) {
            return worn(&name_of(&id));
        }
        if list == ITEMS && !row_of(&id).is_some_and(|(category, _)| ADDED.contains(&category)) {
            bail!("{} cannot be removed.", name_of(&id));
        }
        list_mut(save, list).shift_remove(&id);
        done.push(format!("{} removed", name_of(&id)));
    }
    for item in list(changes, "add") {
        let (id, category) = (item.key("id").text(), item.key("category").text());
        let Some((_, row)) = row_of(id).filter(|(known, row)| *known == category && ADDED.contains(&category) && row[3].is_null()) else { bail!("Unknown item {id}.") };
        let name = name_of(id);
        let Some(kind) = kind_of(category) else {
            let quantity = if category == "Treasures" { 1 } else { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")? };
            let entry = list_mut(save, ITEMS).entry(id).or_insert_with(|| json!({ "CurrentAmount": 0, "MaxAmount": 1, "FirstAddTime": now(), "DirtyTime": now(), "AcquiredCycle": cycle }));
            let quantity = if category == "Treasures" { 1 } else { more(number_of(&entry["CurrentAmount"]), quantity) };
            set_amount(ITEMS, entry, quantity);
            done.push(format!("{name} x{quantity}"));
            continue;
        };
        let highest = row[2].as_i64().unwrap_or(0);
        let level = clamp_or(item.key("level"), highest.min(1), 0, highest, &format!("Upgrade of {name}"))?.max(i64::from(kind.tempered));
        let entry = list_mut(save, kind.list).entry(id).or_insert_with(|| match kind.category {
            "Weapons" => json!({ "DateTime": now(), "WeaponLevel": 1, "AlreadySnapSoul": 0, "HasUIRedPoint": true, "AcquiredCycle": cycle, "FirstAcquiredCycle": cycle }),
            "Phantom Edges" => json!({ "ShaChiWeaponLevel": 1, "AcquiredCycle": cycle, "FirstAcquiredCycle": cycle, "DirtyTime": now(), "AlreadySnapSoul": false, "HasUIRedPoint": true }),
            "Medicines" => json!({ "CurrentLevel": 1, "AlreadyHasUIRedPoint": false, "CurrentTime": 1, "MaxTime": 1, "BuffRemainTime": 0, "DirtyTime": now(), "AcquiredCycle": cycle }),
            _ => json!({ "CurrentLevel": 1, "HasUIRedPoint": true, "DirtyTime": now(), "AcquiredCycle": cycle }),
        });
        let level = level.max(number_of(&entry[kind.level]));
        entry[kind.level] = level.into();
        // At its highest level, a weapon comes tempered too.
        if kind.tempered && level >= highest {
            entry["AlreadySnapSoul"] = if entry["AlreadySnapSoul"].is_boolean() { true.into() } else { 1.into() };
        }
        done.push(format!("{name} added +{level}"));
    }
    Ok(())
}

fn change_fields(save: &mut Value, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        let (part, name, label, highest) = match key {
            "Dust" => ("Player", "Dust", "Dust", MOST),
            "Days" => ("Player", "RemainingDays", "Days left", DAYS_MAX),
            "Shadows" => ("Player", "SpiritShadow", "Spirit shadows", USES),
            "Ultimates" => ("Player", "UltimateChargeCount", "Ultimate charges", USES),
            "Cycle" => ("PBZGameSystem", "CycleCount", "Cycle", CYCLES_MAX),
            "Deaths" => ("PBZDeathMeta", "DiedTimes", "Deaths", MOST),
            "Difficulty" => ("PBZGameSystem", "DifficultModeByte", "Difficulty", DIFFICULTIES.len() as i64 - 1),
            "PlayTime" => {
                let seconds = clamp(value, 0, LONGEST, "Play time")?;
                for name in ["HasGameTime", "CurrentCycleGameTime"] {
                    if save["PBZGameSystem"][name].is_number() { save["PBZGameSystem"][name] = seconds.into(); }
                }
                done.push(format!("Play time = {}", hours(seconds)));
                continue;
            }
            _ => bail!("Unknown value {key}."),
        };
        if !save[part][name].is_number() {
            bail!("{label} is not in this save.");
        }
        let value = clamp(value, 0, highest.max(number_of(&save[part][name])), label)?;
        save[part][name] = value.into();
        done.push(if key == "Difficulty" { format!("{label} = {}", DIFFICULTIES[value as usize]) } else { format!("{label} = {value}") });
    }
    Ok(())
}

fn change_panels(save: &mut Value, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let panels = changes.key("panels");
    for (panel, kind) in [("weapons", &KINDS[0]), ("edges", &KINDS[1])] {
        for (id, value) in each(panels, panel) {
            let Some(entry) = save["Inventory"][kind.list].get_mut(id) else { bail!("Unknown entry {id}.") };
            // One list keeps a number, the other a yes or no.
            entry["AlreadySnapSoul"] = if entry["AlreadySnapSoul"].is_boolean() { on(value).into() } else { i64::from(on(value)).into() };
            done.push(format!("{}: tempered {}", name_of(id), yes(on(value))));
        }
    }
    for (node, value) in each(panels, "skills") {
        if !SKILLS.iter().any(|(group, _, count)| node.strip_prefix(group).and_then(|at| at.parse::<usize>().ok()).is_some_and(|at| (1..=*count).contains(&at))) {
            bail!("Unknown entry {node}.");
        }
        for tree in SKILL_TREES {
            let Some(nodes) = save[tree]["AbilityNodes"].as_object_mut() else { continue };
            if on(value) { nodes.insert(node.into(), 1.into()); } else { nodes.shift_remove(node); }
        }
        done.push(format!("{node}: {}", yes(on(value))));
    }
    for (bell, value) in each(panels, "bells") {
        let Some(known) = bells().iter().find(|row| row[0] == bell) else { bail!("Unknown entry {bell}.") };
        let Some(rung) = save["BellManager"]["ActivateBellIDs"].as_array_mut() else { bail!("Ring one bell in the game first.") };
        rung.retain(|id| id != bell);
        if on(value) {
            rung.push(bell.into());
        }
        done.push(format!("{}: {}", known[1].text(), yes(on(value))));
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let path = save_file(path)?;
    let mut container = Container::read(&files::read(&path)?)?;
    let wanted = changes.key("character").text();
    let Some(slot) = container.slots.iter_mut().find(|slot| slot.name == wanted && place_of(&slot.name).is_some()) else { bail!("{wanted} is not in this save.") };
    let mut save = parse(slot)?;
    let mut done = Vec::new();
    change_fields(&mut save, changes, &mut done)?;
    change_items(&mut save, changes, &mut done)?;
    change_panels(&mut save, changes, &mut done)?;
    slot.set_text(save.to_string().as_bytes())?;
    let data = container.write()?;
    // The edited save must open again, with the same values in every slot.
    let again = Container::read(&data)?;
    for (old, new) in container.slots.iter().zip(&again.slots) {
        if old.name != new.name || (new.name == wanted && parse(new)? != save) || old.text()? != new.text()? {
            bail!("The edited save could not be checked: nothing was written.");
        }
    }
    write(&path, &data)?;
    Ok(json!({ "written": [files::name_of(&path)], "changes": done }))
}

pub fn catalog() -> Value {
    Value::Object(ADDED.iter().map(|category| {
        let rows = crate::js::list(&table().0[*category]).iter().filter(|row| row[3].is_null());
        (category.to_string(), rows.map(|row| offer(row[0].clone(), row[1].text(), number(row, 2), false)).collect())
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct File(PathBuf);
    impl File {
        /// A save made here: no save of a player is kept with the sources.
        fn new(name: &str) -> Self {
            let save = json!({
                "PBZGameSystem": { "DifficultModeByte": 2, "CycleCount": 0, "HasGameTime": 100, "CurrentCycleGameTime": 100, "Rotation": 1.75249409e-8, "Yaw": -149.313085 },
                "PBZDeathMeta": { "_v": 1, "DiedTimes": 4 }, "BellManager": { "ActivateBellIDs": ["Bell_NLES_001", "Bell_Other"] },
                "Inventory": { "InventoryInfos": { "Weapon_Material_01": { "CurrentAmount": 3, "MaxAmount": 3 }, "K_01001": { "CurrentAmount": 1, "MaxAmount": 1 } },
                    "MainWeaponInfos": { "Tang": { "WeaponLevel": 2, "AlreadySnapSoul": 0 }, "Long": { "WeaponLevel": 1, "AlreadySnapSoul": 0 } },
                    "ShaChiWeaponInfo": { "BrutalAxe": { "ShaChiWeaponLevel": 1, "AlreadySnapSoul": false } }, "AccessoryInfos": {}, "MedicineInfos": { "Hulu": { "CurrentLevel": 1, "CurrentTime": 2, "MaxTime": 4 } },
                    "MainWeapons": ["Tang"], "CurrentMainWeaponID": "Tang", "ShaqiWeapons": ["BrutalAxe"], "AccessoryIDs": ["None"], "TopMedicine": "None", "BottomMedicine": "Hulu" },
                "Player": { "RemainingDays": 12, "Dust": 50, "UltimateCharge": 44.4013786315918, "UltimateChargeCount": 1, "SpiritShadow": 4 },
                "AbilityNode_RenewalHun": { "AbilityNodes": { "HeiShi1": 1 } }, "AbilityNode_RenewalHun_Climax": { "AbilityNodes": {} } });
            let slots = vec![Slot::new("__Advanced__", 2, b"{}"), Slot::new("AutoSave0", 2, save.to_string().as_bytes()), Slot::new("ManualSave1", 2, save.to_string().as_bytes())];
            let path = std::env::temp_dir().join(format!("gte-phantom-{}-{name}.sav", std::process::id()));
            std::fs::write(&path, Container::new(slots).write().unwrap()).unwrap();
            Self(path)
        }
        fn change(&self, mut changes: Value) -> Result { changes["character"] = "AutoSave0".into(); apply(&self.0, &changes) }
        fn save(&self, name: &str) -> Value { parse(Container::read(&std::fs::read(&self.0).unwrap()).unwrap().slots.iter().find(|slot| slot.name == name).unwrap()).unwrap() }
        fn sheet(&self) -> Value { inspect(&self.0).unwrap()["characters"][0].clone() }
    }
    impl Drop for File { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }

    #[test]
    fn a_slot_changes_and_the_others_stay() {
        let file = File::new("change");
        let before = file.save("ManualSave1");
        assert_eq!(inspect(&file.0).unwrap()["characters"].as_array().unwrap().iter().map(|one| one["place"].text()).collect::<Vec<_>>(), ["Autosave 1", "Slot 1"]);
        file.change(json!({ "fields": { "Dust": 999_999_999, "Days": 66, "Difficulty": 1, "PlayTime": 7200, "Deaths": 0 },
            "quantities": { "InventoryInfos:Weapon_Material_01": 9999, "MedicineInfos:Hulu": 999 }, "levels": { "MainWeaponInfos:Tang": 30 }, "remove": ["MainWeaponInfos:Long"],
            "add": [{ "id": "PoJun", "category": "Weapons", "level": 30 }, { "id": "AC_Loot", "category": "Accessories" }, { "id": "TU_01001", "category": "Tempering materials", "quantity": 5 }],
            "panels": { "weapons": { "Tang": 1 }, "edges": { "BrutalAxe": 1 }, "skills": { "HeiShi2": 1 }, "bells": { "Bell_NLES_002": 1, "Bell_NLES_001": 0 } } })).unwrap();
        let save = file.save("AutoSave0");
        let bag = &save["Inventory"];
        assert_eq!((&save["Player"]["Dust"], &save["Player"]["RemainingDays"], &save["PBZGameSystem"]["CurrentCycleGameTime"]), (&json!(999_999_999), &json!(66), &json!(7200)));
        assert_eq!((&bag["InventoryInfos"]["Weapon_Material_01"]["MaxAmount"], &bag["MedicineInfos"]["Hulu"]["MaxTime"]), (&json!(9999), &json!(999)));
        assert_eq!((&bag["MainWeaponInfos"]["Tang"], &bag["ShaChiWeaponInfo"]["BrutalAxe"]["AlreadySnapSoul"]), (&json!({ "WeaponLevel": 30, "AlreadySnapSoul": 1 }), &json!(true)));
        assert_eq!((bag["MainWeaponInfos"].get("Long"), &bag["MainWeaponInfos"]["PoJun"]["WeaponLevel"], &bag["AccessoryInfos"]["AC_Loot"]["CurrentLevel"]), (None, &json!(30), &json!(1)));
        assert_eq!(save["BellManager"]["ActivateBellIDs"], json!(["Bell_Other", "Bell_NLES_002"]));
        assert_eq!(save["AbilityNode_RenewalHun_Climax"]["AbilityNodes"], json!({ "HeiShi2": 1 }));
        // What was not asked for is the same, to the last digit.
        assert_eq!((&save["PBZGameSystem"]["Rotation"], &save["Player"]["UltimateCharge"]), (&json!(1.75249409e-8), &json!(44.4013786315918)));
        assert_eq!(file.save("ManualSave1"), before);
    }

    #[test]
    fn worn_and_story_items_stay() {
        let file = File::new("kept");
        assert!(file.change(json!({ "remove": ["MainWeaponInfos:Tang"] })).is_err());
        assert!(file.change(json!({ "remove": ["InventoryInfos:K_01001"] })).is_err());
        assert!(file.change(json!({ "add": [{ "id": "K_01002", "category": "Keys" }] })).is_err());
        // Its number can change: only its place is kept.
        file.change(json!({ "quantities": { "InventoryInfos:K_01001": 5 } })).unwrap();
    }

    #[test]
    fn every_preset_does_what_it_says() {
        let file = File::new("presets");
        for _ in 0..12 {
            let presets = file.sheet()["presets"].clone();
            let Some(next) = crate::js::list(&presets).first() else { break };
            file.change(next["changes"].clone()).unwrap();
        }
        assert_eq!(file.sheet()["presets"], json!([]));
    }
}
