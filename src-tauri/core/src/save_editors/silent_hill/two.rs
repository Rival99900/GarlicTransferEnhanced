//! Silent Hill 2: SaveGameData_N.sav (a header, then the save of the engine
//! packed with zlib) and PersistentData.sav (what a new game keeps).
//!
//! James is an object of the game with nine parts, each with its size: only
//! the parts that change are written again.
use super::super::common::*;
use super::super::gvas::{Data, Extra, Props, Save};
use super::super::simple::*;
use super::WHOLE;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const PACKED: &[u8] = b"VASb";
const START: &[u8] = b"YDBx";
const CLASS: &[u8] = b"/Script/SHProto.SHSaveGame\0";
const LASTING: &str = "persistentdata.sav";
const BIGGEST: u64 = 256 << 20;
/// After the class: sixteen bytes, then James with the size of his first part.
const HERO: usize = 16;
/// In that part: where he looks (four numbers), then where he is (three).
const PLACE: usize = 32;
/// A part starts with its place, its state and its speed.
const BODY: usize = 92;
/// The parts whose values are all together.
const PLAIN: [&str; 2] = ["Items", "Health"];
const FULL: i64 = 999;
const TOUGH: i64 = 99_999;
const FARTHEST: i64 = 1_000_000;

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name == LASTING || name.strip_prefix("savegamedata_").and_then(|rest| rest.strip_suffix(".sav")).is_some_and(|number| number.parse::<u32>().is_ok())
}

fn items() -> &'static Table {
    static ITEMS: OnceLock<Table> = OnceLock::new();
    ITEMS.get_or_init(|| table("silent-hill-2"))
}

const SUPPLIES: &str = "Supplies";
const KEYS: &str = "Keys and puzzles";
const ADDED: [&str; 6] = [SUPPLIES, "Weapons and tools", "Endings", "Strange Photos", "Maps", "Notes and letters"];

/// (number, name, category) of a name of the game.
fn known(code: &str) -> Option<(i64, &'static str, &'static str)> {
    items().rows().find_map(|(category, rows)| rows.iter().find(|row| row[2] == code).map(|row| (row[0].as_i64().unwrap_or(0), row[1].text(), category)))
}

/// A name of the game that is not in the list, in words: "End_Bliss_Nathan_Note".
fn plain(code: &str) -> String {
    let mut out = String::new();
    for letter in code.trim_end_matches("_NG+").chars() {
        if letter == '_' { out.push(' ') } else {
            if letter.is_uppercase() && out.chars().last().is_some_and(char::is_lowercase) { out.push(' ') }
            out.push(letter);
        }
    }
    out
}

// ---- A save ----

struct Part { name: String, data: Vec<u8> }

struct Game { head: Vec<u8>, before: Vec<u8>, parts: Vec<Part>, after: Vec<u8> }

fn label(name: &str) -> Vec<u8> { [&(name.len() as u32 + 1).to_le_bytes()[..], name.as_bytes(), &[0]].concat() }

impl Game {
    fn read(data: &[u8]) -> Result<Self> {
        let start = find(data, START, 0).filter(|_| data.starts_with(PACKED)).ok_or_else(|| Error::new("This is not a decrypted save of Silent Hill 2."))?;
        let (size, whole) = (data.u32(start + 4)? as usize, data.u32(start + 8)? as usize);
        let packed = data.get(start + 12..start + 12 + size).filter(|_| start + 12 + size == data.len()).ok_or_else(odd)?;
        let mut save = Vec::new();
        flate2::read::ZlibDecoder::new(packed).take(BIGGEST).read_to_end(&mut save).map_err(|_| Error::new("This save is damaged: it cannot be unpacked."))?;
        if save.len() != whole { return Err(odd()) }
        let hero = find(&save, CLASS, 0).ok_or_else(odd)? + CLASS.len() + HERO;
        let mut at = hero + 4 + save.u32(hero)? as usize;
        let count = save.u32(at)?;
        at += 4;
        let before = save.get(..at).ok_or_else(odd)?.to_vec();
        const MOST: u32 = 64;
        if count > MOST { return Err(odd()) }
        let mut parts = Vec::new();
        for _ in 0..count {
            let length = save.u32(at)? as usize;
            let name = save.get(at + 4..at + 4 + length).and_then(|name| name.strip_suffix(&[0])).and_then(|name| std::str::from_utf8(name).ok()).ok_or_else(odd)?;
            at += 4 + length;
            let size = save.u32(at)? as usize;
            parts.push(Part { name: name.into(), data: save.get(at + 4..at + 4 + size).ok_or_else(odd)?.to_vec() });
            at += 4 + size;
        }
        let game = Self { head: data[..start].to_vec(), before, parts, after: save[at..].to_vec() };
        if game.unpacked() != save { return Err(odd()) }
        Ok(game)
    }

    fn unpacked(&self) -> Vec<u8> {
        let mut out = self.before.clone();
        for part in &self.parts {
            out.extend(label(&part.name));
            out.extend((part.data.len() as u32).to_le_bytes());
            out.extend(&part.data);
        }
        out.extend(&self.after);
        out
    }

    fn write(&self) -> Result<Vec<u8>> {
        let save = self.unpacked();
        let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        packer.write_all(&save)?;
        let packed = packer.finish()?;
        Ok([&self.head[..], START, &(packed.len() as u32).to_le_bytes(), &(save.len() as u32).to_le_bytes(), &packed].concat())
    }

    /// The values of a part, from the one with this name.
    fn values(&self, part: &str, first: &str) -> Option<(usize, Props, Vec<u8>)> {
        let data = &self.parts.iter().find(|one| one.name == part)?.data;
        // A list that is empty, or a number that did not change, is not written: a New Game+ starts
        // without things. The values of a part are then right after its place.
        let at = find(data, &label(first), 0).or_else(|| (PLAIN.contains(&part) && data.get(BODY..)?.starts_with(&label("None"))).then_some(BODY))?;
        let (props, rest) = Save::inside(&data[at..]).ok()?;
        Some((at, props, rest))
    }

    fn put(&mut self, part: &str, at: usize, props: &Props, rest: &[u8]) -> Result<()> {
        let data = &mut self.parts.iter_mut().find(|one| one.name == part).ok_or_else(odd)?.data;
        data.truncate(at);
        data.extend(Save::pack(props, rest));
        Ok(())
    }

    /// Where the three numbers of the place of James are.
    fn place(&self) -> Option<usize> {
        let at = find(&self.before, CLASS, 0)? + CLASS.len() + HERO + 4 + PLACE;
        let size = |index: usize| self.before.u64(at + 24 + index * 8).map(f64::from_bits);
        (0..3).all(|index| size(index).is_ok_and(|size| (size - 1.0).abs() < 0.001)).then_some(at)
    }
}

const HEALTH: (&str, &str) = ("Health", "HealthValue");
const ITEMS: (&str, &str) = ("Items", "CollectedItems");
const LOADED: (&str, &str) = ("Combat", "WeaponsAmmoCounts");
/// (name in the save, label)
const COUNTERS: [(&str, &str); 5] = [("MeleeWeaponKillcount", "Enemies beaten with a melee weapon"), ("RangedWeaponKillcount", "Enemies beaten with a firearm"), ("RangedShootsFired", "Shots fired"), ("PerformedDodges", "Dodges"), ("BrokenGlass", "Broken windows")];
const AXES: [&str; 3] = ["Position X", "Position Y", "Position Z (height)"];

/// (name of the weapon in the save, what is in it)
fn loaded(props: &Props) -> Vec<(String, i64)> {
    let Some(Data::Map(list)) = props.get(LOADED.1) else { return Vec::new() };
    list.iter().filter_map(|(key, count)| match (key, count) { (Data::Text(key), Data::Number(count)) => Some((key.value.clone(), i64::from(count.as_slice().i32(0).ok()?))), _ => None }).collect()
}

fn game_sheet(file: &Path, game: &Game) -> Sheet {
    let id = files::name_of(file);
    let number: String = id.chars().filter(char::is_ascii_digit).collect();
    let mut sheet = Sheet { id: id.clone(), file: id, name: "James Sunderland".into(), place: format!("Save {number}"), panels_name: "Weapons and counters", add: ADDED.to_vec(), ..Sheet::default() };
    if let Some((_, health, _)) = game.values(HEALTH.0, HEALTH.1) {
        let value = if health.get(HEALTH.1).is_some() { health.number(HEALTH.1) as i64 } else { WHOLE };
        sheet.fields.push(noted(labeled(field("health", value, "James", 1, TOUGH.max(value)), "Health"), "100 is full. More makes James tougher, if the game keeps it."));
    }
    if let Some(at) = game.place() {
        for (axis, label) in AXES.iter().enumerate() {
            let value = game.before.u64(at + axis * 8).map_or(0.0, f64::from_bits).round() as i64;
            sheet.fields.push(labeled(field(&format!("place{axis}"), value, "Position", -FARTHEST, FARTHEST), label));
        }
    }
    let mut held = Vec::new();
    if let Some((_, props, _)) = game.values(ITEMS.0, ITEMS.1) {
        for (at, item) in props.structs(ITEMS.1).enumerate() {
            let (code, count) = (item.text("ItemRowName").to_string(), item.number("Quantity") as i64);
            let (id, name, category) = known(&code).map_or_else(|| (0, plain(&code), KEYS), |(id, name, category)| (id, name.to_string(), category));
            sheet.items.push(if category == SUPPLIES { stack(at, id, &name, category, count, FULL) } else { single(at, id, &name, category) });
            held.push(id);
        }
    }
    let missing = |category: &str, count: i64| -> Vec<Value> { crate::js::list(&items().0[category]).iter().filter(|row| !held.contains(&row[0].as_i64().unwrap_or(0))).map(|row| json!({ "id": row[0], "category": category, "quantity": count })).collect() };
    if let Some((_, props, _)) = game.values(LOADED.0, LOADED.1) {
        let lines: Vec<Value> = loaded(&props).iter().map(|(code, count)| entry(code, known(code).map_or(code.as_str(), |one| one.1), *count, 0, FULL.max(*count))).collect();
        if !lines.is_empty() { sheet.panels.push(panel("loaded", "Loaded in the weapon", lines, "Shoot without reloading, as long as the game keeps it.")) }
    }
    let counters: Vec<Value> = COUNTERS.iter().filter_map(|(key, label)| { let count = game.values("StatisticsComponent", key)?.1.number(key) as i64; Some(entry(key, label, count, 0, FULL.max(count))) }).collect();
    if !counters.is_empty() { sheet.panels.push(panel("counters", "Counters", counters, "What the end of the game shows; some trophies look at them.")) }

    let mut god = json!({ "fields": sheet.below(&[("health", TOUGH)]) });
    let loads: Map<String, Value> = sheet.panels.iter().filter(|one| one["id"] == "loaded").flat_map(|one| crate::js::list(&one["entries"])).filter(|line| line["value"].as_i64() < Some(FULL)).map(|line| (line["key"].string(), FULL.into())).collect();
    if !loads.is_empty() { god["panels"] = json!({ "loaded": loads }) }
    sheet.button("god", "God mode (to try)", "shield", "99,999 health and 999 rounds in each weapon: the game may bring them back to normal.", god);
    let (stacks, more) = (sheet.stacks(), missing(SUPPLIES, FULL));
    sheet.button("stacks", "999 of each supply", "potion", "Health drinks, syringes and the three kinds of ammo.", json!({ "quantities": stacks, "add": more }));
    sheet.button("weapons", "Every weapon and tool", "sword", "Steel pipe, chainsaw, handgun, shotgun, rifle, flashlight and radio.", json!({ "add": missing("Weapons and tools", 1) }));
    let papers = ["Strange Photos", "Notes and letters", "Maps"].map(|one| missing(one, 1)).concat();
    sheet.button("trophies", "Trophies: photos, notes and maps", "trophy", "The 26 Strange Photos and the notes and maps this editor knows. Pick up one more for the trophies to come.", json!({ "add": papers }));
    sheet.button("endings", "Objects of the endings", "star", "What the Rebirth, Dog, UFO, Bliss and Stillness endings ask for.", json!({ "add": missing("Endings", 1) }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet
}

/// (name in the save, label)
const SEEN: [(&str, &str); 6] = [("bHasEverFinishedGame", "Game finished once (New Game+)"), ("bHasSeenLeaveEnding", "Leave"), ("bHasSeenMariaEnding", "Maria"), ("bHasSeenInWaterEnding", "In Water"), ("bHasSeenTrueInWaterEnding", "Stillness"), ("bUserSawNewGameInfo", "New Game+ message read")];
const LASTING_CLASS: &str = "/Script/SHProto.SHPersistentSaveData";

fn lasting(data: &[u8]) -> Result<Save> {
    let save = Save::read(data)?;
    if save.class.value != LASTING_CLASS { return Err(odd()) }
    Ok(save)
}

fn lasting_sheet(file: &Path, save: &Save) -> Sheet {
    let id = files::name_of(file);
    let mut sheet = Sheet { id: id.clone(), file: id, name: "What a new game keeps".into(), place: "Every save".into(), panels_name: "Endings", ..Sheet::default() };
    sheet.panels.push(panel("seen", "Endings seen", SEEN.iter().map(|(key, label)| toggle(key, label, save.props.flag(key))).collect(), "The chainsaw and the other endings come after one finished game."));
    let left = sheet.unticked(&["seen"]);
    sheet.button("endings", "Game finished, four endings seen", "star", "Opens New Game+ and what comes with it.", json!({ "panels": left }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet
}

// ---- The page ----

fn files_of(path: &Path) -> Result<Vec<PathBuf>> {
    saves_under(path, &is_save, "No SaveGameData_1.sav here: choose the decrypted save of Silent Hill 2.")
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in files_of(path)? {
        let data = files::read(&file)?;
        let sheet = if data.starts_with(PACKED) { Game::read(&data).map(|game| game_sheet(&file, &game)) } else { lasting(&data).map(|save| lasting_sheet(&file, &save)) };
        match sheet { Ok(sheet) => characters.push(sheet.json()), Err(error) => { failed.get_or_insert(error); } }
    }
    if characters.is_empty() { return Err(failed.unwrap_or_else(odd)) }
    Ok(json!({ "editor": "silent-hill-2", "characters": characters }))
}

pub fn catalog() -> Value { offers(items(), &ADDED) }

fn change_items(game: &mut Game, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    if !touches(changes, &["quantities", "remove", "add"]) { return Ok(()) }
    let (at, mut props, rest) = game.values(ITEMS.0, ITEMS.1).ok_or_else(odd)?;
    if props.list_mut(ITEMS.1).is_none() { props.put_structs(ITEMS.1, "SHCollectedItemData", Vec::new()) }
    let list = props.list_mut(ITEMS.1).ok_or_else(odd)?;
    let line = |one: &mut Data| match one { Data::Props(props) => Ok(std::mem::take(props)), _ => Err(odd()) };
    let mut all = list.iter_mut().map(line).collect::<Result<Vec<_>>>()?;
    let model = all.first().cloned().unwrap_or_else(|| {
        let mut first = Props::default();
        first.put("ItemRowName", "NameProperty", Extra::None, Data::Text("None".into()));
        first.put("Quantity", "IntProperty", Extra::None, Data::Number(1_i32.to_le_bytes().to_vec()));
        first
    });
    let name = |item: &Props| known(item.text("ItemRowName")).map_or_else(|| item.text("ItemRowName").to_string(), |one| one.1.to_string());
    let mut lines = Vec::new();
    for (key, value) in each(changes, "quantities") {
        let Some(item) = key.parse::<usize>().ok().and_then(|at| all.get_mut(at)) else { return gone() };
        let count = clamp(value, 1, FULL.max(item.number("Quantity") as i64), &name(item))?;
        item.set("Quantity", count.into());
        lines.push(format!("{}: {count}", name(item)));
    }
    counted(done, "Quantities", lines);
    let mut gone_lines = Vec::new();
    let removed = list_of(changes, all.len())?;
    let mut index = 0;
    all.retain(|item| { index += 1; let out = removed.contains(&(index - 1)); if out { gone_lines.push(format!("{} removed", name(item))) } !out });
    counted(done, "Removed", gone_lines);
    let mut added_lines = Vec::new();
    for one in crate::save_editors::common::list(changes, "add") {
        let (id, category, title) = wanted(items(), one)?;
        let code = crate::js::list(&items().0[category]).iter().find(|row| row[0] == id).map_or("", |row| row[2].text());
        let count = if category == SUPPLIES { clamp_or(one.key("quantity"), 1, 1, FULL, &title)? } else { 1 };
        if let Some(held) = all.iter_mut().find(|item| item.text("ItemRowName") == code) {
            if category != SUPPLIES { continue }
            let count = more(held.number("Quantity") as i64, count).min(FULL);
            held.set("Quantity", count.into());
        } else {
            let mut item = model.clone();
            item.set("ItemRowName", Data::Text(code.into()));
            item.set("Quantity", count.into());
            all.push(item);
        }
        added_lines.push(added(&title, (category == SUPPLIES).then_some(count), 1));
    }
    counted(done, "Added", added_lines);
    if all.is_empty() { props.remove(ITEMS.1); } else { props.put_structs(ITEMS.1, "SHCollectedItemData", all) }
    game.put(ITEMS.0, at, &props, &rest)
}

/// The places of the things to remove.
fn list_of(changes: &Value, count: usize) -> Result<Vec<usize>> {
    crate::save_editors::common::list(changes, "remove").iter().map(|key| key.string().parse::<usize>().ok().filter(|at| *at < count).map_or_else(gone, Ok)).collect()
}

fn change_game(game: &mut Game, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        if key == "health" {
            let (at, mut props, rest) = game.values(HEALTH.0, HEALTH.1).ok_or_else(odd)?;
            let health = clamp(value, 1, TOUGH.max(props.number(HEALTH.1) as i64), "Health")?;
            props.put(HEALTH.1, "FloatProperty", Extra::None, Data::Number((health as f32).to_le_bytes().to_vec()));
            game.put(HEALTH.0, at, &props, &rest)?;
            done.push(format!("Health = {health}{}", if health == WHOLE { " (full)" } else { "" }));
        } else if let Some(axis) = key.strip_prefix("place").and_then(|axis| axis.parse::<usize>().ok()).filter(|axis| *axis < 3) {
            let at = game.place().ok_or_else(odd)?;
            let place = clamp(value, -FARTHEST, FARTHEST, AXES[axis])?;
            game.before.set(at + axis * 8, &(place as f64).to_le_bytes())?;
            done.push(format!("{} = {place}", AXES[axis]));
        } else { bail!("Unknown value {key}.") }
    }
    let panels = changes.key("panels");
    let mut lines = Vec::new();
    if let Some((at, mut props, rest)) = game.values(LOADED.0, LOADED.1).filter(|_| each(panels, "loaded").next().is_some()) {
        for (key, value) in each(panels, "loaded") {
            let Some(Data::Map(list)) = props.get_mut(LOADED.1) else { return Err(odd()) };
            let Some((_, Data::Number(raw))) = list.iter_mut().find(|(name, _)| matches!(name, Data::Text(name) if name.value == key)) else { bail!("Unknown weapon {key}.") };
            let count = clamp(value, 0, FULL.max(raw.as_slice().i32(0)?.into()), "Ammo")?;
            *raw = (count as i32).to_le_bytes().to_vec();
            lines.push(format!("{}: {count} loaded", known(key).map_or(key, |one| one.1)));
        }
        game.put(LOADED.0, at, &props, &rest)?;
    }
    done.append(&mut lines);
    for (key, value) in each(panels, "counters") {
        let Some((_, label)) = COUNTERS.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
        let (at, mut props, rest) = game.values("StatisticsComponent", key).ok_or_else(odd)?;
        let count = clamp(value, 0, FULL.max(props.number(key) as i64), label)?;
        props.set(key, count.into());
        game.put("StatisticsComponent", at, &props, &rest)?;
        done.push(format!("{label} = {count}"));
    }
    change_items(game, changes, done)
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(files_of(path)?, changes)?;
    let data = files::read(&file)?;
    let mut done = Vec::new();
    let written = if data.starts_with(PACKED) {
        let mut game = Game::read(&data)?;
        change_game(&mut game, changes, &mut done)?;
        keep(&file, &game.write()?, |data| if Game::read(data)?.unpacked() == game.unpacked() { Ok(()) } else { bail!("different") })?
    } else {
        let mut save = lasting(&data)?;
        for (key, value) in each(changes.key("panels"), "seen") {
            let Some((_, label)) = SEEN.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
            save.props.put(key, "BoolProperty", Extra::None, Data::Bool(on(value)));
            done.push(format!("{label}: {}", yes(on(value))));
        }
        keep(&file, &save.write(), |data| lasting(data).map(|_| ()))?
    };
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::super::gvas::made;
    use super::*;

    fn part(out: &mut Vec<u8>, name: &str, props: &[super::super::super::gvas::Prop]) {
        let body = [&[7; 30][..], &Save::pack(&made::props(props), &[0; 4])].concat();
        out.extend(label(name));
        out.extend((body.len() as u32).to_le_bytes());
        out.extend(body);
    }

    #[test]
    fn supplies_weapons_and_health_change() {
        let folder = tests_folder("silent-hill-2");
        let mut save = [b"GVAS", CLASS, &[0; HERO]].concat();
        let place: Vec<u8> = [0.0, 0.0, 0.0, 1.0, 10.0, -20.0, 30.0, 1.0, 1.0, 1.0f64].iter().flat_map(|value| value.to_le_bytes()).collect();
        save.extend((place.len() as u32).to_le_bytes());
        save.extend(place);
        save.extend(2u32.to_le_bytes());
        part(&mut save, "Health", &[made::number("HealthValue", "FloatProperty", 50f32.to_le_bytes().to_vec())]);
        let item = |code: &str, count: i32| made::props(&[made::text("ItemRowName", code), made::number("Quantity", "IntProperty", count.to_le_bytes().to_vec())]);
        part(&mut save, "Items", &[made::list("CollectedItems", "SHCollectedItemData", vec![item("HealthDrink", 4), item("Pistol", 1), item("Unknown_Key", 1)])]);
        save.extend([9; 50]);
        let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        packer.write_all(&save).unwrap();
        let packed = packer.finish().unwrap();
        std::fs::write(folder.join("SaveGameData_3.sav"), [PACKED, &[1; 20], START, &(packed.len() as u32).to_le_bytes(), &(save.len() as u32).to_le_bytes(), &packed].concat()).unwrap();
        let mut last = made::save(&made::props(&[made::flag("bHasSeenLeaveEnding", true)]));
        let at = find(&last, b"/Script/Test.Save", 0).unwrap();
        last.splice(at - 4..at + 18, label(LASTING_CLASS));
        std::fs::write(folder.join("PersistentData.sav"), last).unwrap();
        let sheets = || inspect(&folder).unwrap()["characters"].clone();
        for sheet in sheets().as_array().unwrap() {
            for preset in sheet["presets"].as_array().unwrap() {
                let mut changes = preset["changes"].clone();
                changes["character"] = sheet["id"].clone();
                apply(&folder, &changes).unwrap();
            }
        }
        for sheet in sheets().as_array().unwrap() { assert!(sheet["presets"].as_array().unwrap().is_empty(), "{}", sheet["presets"]) }
        let game = sheets()[1].clone();
        assert_eq!((game["fields"][0]["value"].as_i64(), game["fields"][2]["value"].as_i64(), game["inventory"][0]["quantity"].as_i64(), game["inventory"][2]["category"].as_str()), (Some(TOUGH), Some(-20), Some(FULL), Some(KEYS)));
        apply(&folder, &json!({ "character": "SaveGameData_3.sav", "remove": ["1"], "fields": { "health": 100, "place0": 77 } })).unwrap();
        let game = sheets()[1].clone();
        assert!(!game["inventory"].as_array().unwrap().iter().any(|item| item["name"] == "Handgun"));
        assert_eq!(game["fields"][1]["value"], 77);
        assert!(Game::read(&files::read(folder.join("SaveGameData_3.sav")).unwrap()).unwrap().after == [9; 50]);
    }

    /// A New Game+ has neither the list of the things nor the health: both are added.
    #[test]
    fn a_new_game_plus_starts_without_things() {
        let folder = tests_folder("silent-hill-2-plus");
        let mut save = [b"GVAS", CLASS, &[0; HERO]].concat();
        save.extend([&80u32.to_le_bytes()[..], &[0; 80], &2u32.to_le_bytes()].concat());
        for name in PLAIN {
            let body = [&[0; BODY][..], &Save::pack(&Props::default(), &[0; 4])].concat();
            save.extend([&label(name)[..], &(body.len() as u32).to_le_bytes(), &body].concat());
        }
        let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        packer.write_all(&save).unwrap();
        let packed = packer.finish().unwrap();
        std::fs::write(folder.join("SaveGameData_0.sav"), [PACKED, START, &(packed.len() as u32).to_le_bytes(), &(save.len() as u32).to_le_bytes(), &packed].concat()).unwrap();
        let sheet = || inspect(&folder).unwrap()["characters"][0].clone();
        for preset in crate::js::list(&sheet()["presets"]) {
            let mut changes = preset["changes"].clone();
            changes["character"] = "SaveGameData_0.sav".into();
            apply(&folder, &changes).unwrap();
        }
        let after = sheet();
        assert_eq!(after["fields"][0]["value"].as_i64(), Some(TOUGH));
        let all: usize = ADDED.iter().map(|name| crate::js::list(&items().0[*name]).len()).sum();
        assert_eq!(crate::js::list(&after["inventory"]).len(), all);
    }
}
