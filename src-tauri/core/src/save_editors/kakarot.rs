//! Dragon Ball Z: Kakarot (ue4savegame.ps4.sav and ue4savegame.dpx.sav).
//!
//! GarlicTransfer Enhanced's own editor, on the Unreal Engine reader of the app.
//! The game encrypts its saves itself (AES-256, one block after the other) with
//! a key kept in its program. The app does not have this key: the player shows
//! the program of the PC version, where dbz-kakarot-save-syncer by Deus
//! Gladiorum (MIT) found it, and the app keeps what it read on this computer.
use super::common::*;
use super::gvas::{Data, Props, Save};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes256;
use serde_json::{json, Map, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MARK: &[u8] = b"GVAS";
const BLOCK: usize = 16;
const KEY: usize = 32;
/// The program of the game has less than this.
const BIGGEST: u64 = 2 << 30;
const PART: usize = 8 << 20;
/// The highest number the known codes of the game use.
const TOP: i64 = 99_999_999;
const LEVEL: i64 = 300;
const EVERY: i64 = 99;

/// The start of the names of its skills, then the fighter.
const FIGHTERS: [(&str, &str); 17] = [
    ("C001A", "Goku"), ("C002A", "Gohan"), ("C003A", "Vegeta"), ("C006A", "Krillin"), ("C007A", "Yamcha"), ("C008A", "Tien"), ("C010A", "Chiaotzu"), ("C011A", "Piccolo"), ("C028A", "Trunks (future)"),
    ("C028B", "Trunks (kid)"), ("C032A", "Goten"), ("C036A", "Android 18"), ("C042A", "Vegito"), ("C043A", "Gotenks"), ("C002E", "Gohan (Trunks's future)"), ("C028C", "Trunks (The Warrior of Hope)"), ("C076A", "Bardock"),
];
/// (name in the save, label, group in the save, highest)
const NUMBERS: [(&str, &str, &str, i64); 10] = [
    ("Level", "Level", "Status", LEVEL), ("Exp", "Experience", "Status", 999_999_999), ("HitPoint", "Health", "Status", TOP), ("MagicPoint", "Ki", "Status", TOP), ("SparkingPoint", "Surge gauge", "Status", TOP),
    ("HitPoint", "Health from meals", "Boost", TOP), ("ShortOffensivePow", "Melee attack from meals", "Boost", TOP), ("ShortDefensivePow", "Melee defense from meals", "Boost", TOP), ("LongOffensivePow", "Ki attack from meals", "Boost", TOP), ("LongDefensivePow", "Ki defense from meals", "Boost", TOP),
];
const ORBS: [(&str, &str, i64); 2] = [("ZOrbNum", "Z Orbs", 9_999_999), ("SubgameZOrbNum", "Z Orbs of the DLC", 9_999_999)];
/// (list in the save, label): the game gives a line to each item, without its name.
const BAGS: [(&str, &str); 12] = [
    ("ItemInvHeal", "Healing items"), ("ItemInvBento", "Meals and lunches"), ("ItemInvMeterial", "Ingredients"), ("ItemInvBait", "Baits"), ("ItemInvDevelop", "Materials and parts"), ("ItemInvPresent", "Gifts"),
    ("DLC3ItemInvHeal", "DLC 3: healing items"), ("DLC3ItemInvBento", "DLC 3: meals and lunches"), ("DLC3ItemInvMeterial", "DLC 3: ingredients"), ("DLC3ItemInvBait", "DLC 3: baits"), ("DLC3ItemInvDevelop", "DLC 3: materials and parts"), ("DLC3ItemInvPresent", "DLC 3: gifts"),
];

// ---- The key ----

static KEPT: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The app says where it keeps the key before each command of the page.
pub fn use_folder(data: &Path) {
    *KEPT.lock().unwrap() = Some(data.join("save-editor").join("kakarot.key"));
}

fn kept() -> Option<PathBuf> {
    KEPT.lock().unwrap().clone().or_else(|| std::env::var_os("GTE_KAKAROT_KEY").map(PathBuf::from))
}

fn opens(key: &[u8], data: &[u8]) -> bool {
    let (Ok(cipher), Some(first)) = (Aes256::new_from_slice(key), data.get(..BLOCK)) else { return false };
    let mut block = *aes::Block::from_slice(first);
    cipher.decrypt_block(&mut block);
    block.starts_with(MARK)
}

/// The first text of the program that opens this save.
fn search(mut program: impl Read, data: &[u8]) -> Result<Option<[u8; KEY]>> {
    let (mut run, mut part) = (Vec::new(), vec![0; PART]);
    loop {
        let size = program.read(&mut part)?;
        if size == 0 { return Ok(None) }
        for byte in &part[..size] {
            if byte.is_ascii_graphic() {
                // A key longer than 32 letters only uses the first ones.
                if run.len() < KEY { run.push(*byte) }
                if run.len() == KEY {
                    if opens(&run, data) { return Ok(run.try_into().ok()) }
                    run.push(0);
                }
            } else { run.clear() }
        }
    }
}

/// Reads the key in the program of the game, and keeps it.
pub fn keep_keys(program: &Path, target: &Path) -> Result {
    let file = save_file(target)?;
    let data = files::read(&file)?;
    if files::stat(program).is_none_or(|stat| stat.len() > BIGGEST) { bail!("This file is not the program of the game."); }
    let Some(key) = search(std::fs::File::open(program)?, &data)? else { bail!("The key in this file does not open this save. Choose AT-Win64-Shipping.exe, in the folder of the PC version of the game."); };
    let place = kept().ok_or_else(|| Error::new("The key cannot be kept."))?;
    if let Some(folder) = place.parent() { files::make_folder(folder)?; }
    std::fs::write(place, key)?;
    Ok(json!({ "kept": true }))
}

fn blocks(data: &mut [u8], key: &[u8], open: bool) {
    let Ok(cipher) = Aes256::new_from_slice(key) else { return };
    for block in data.as_chunks_mut::<BLOCK>().0 {
        let block = aes::Block::from_mut_slice(block);
        if open { cipher.decrypt_block(block) } else { cipher.encrypt_block(block) }
    }
}

// ---- The save ----

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.starts_with("ue4savegame.") && name.ends_with(".sav")
}

fn save_file(path: &Path) -> Result<PathBuf> {
    // The system save next to it only holds the settings.
    let found = saves_under(path, &is_save, "No ue4savegame file here: choose the decrypted save folder of the game.")?;
    Ok(found.iter().max_by_key(|file| files::stat(file).map_or(0, |stat| stat.len())).cloned().unwrap_or_else(|| found[0].clone()))
}

/// An open save, and the key it goes back under.
struct Opened { file: PathBuf, save: Save, key: Option<Vec<u8>>, rest: Vec<u8> }

/// Nothing when the key of the game is needed.
fn read(path: &Path) -> Result<Option<Opened>> {
    let file = save_file(path)?;
    let mut data = files::read(&file)?;
    let mut key = None;
    if !data.starts_with(MARK) {
        let found = kept().and_then(|place| std::fs::read(place).ok()).filter(|key| opens(key, &data));
        let Some(found) = found else { return Ok(None) };
        blocks(&mut data, &found, true);
        key = Some(found);
    }
    let save = Save::read(&data)?;
    if save.props.props("Character").is_none_or(|part| part.props("Character").is_none()) { bail!("This file holds no game of Dragon Ball Z: Kakarot: open the save of a slot (ManualSave or AutoSave)."); }
    let rest = data.get(save.write().len()..).map(<[u8]>::to_vec).unwrap_or_default();
    Ok(Some(Opened { file, save, key, rest }))
}

fn part<'a>(save: &'a Save, name: &str) -> Option<&'a Props> { save.props.props(name) }

/// The fighters of a save, by their code.
fn fighters(part: &Props) -> impl Iterator<Item = (usize, &Props)> {
    part.0.iter().enumerate().filter(|(_, prop)| prop.name.value == "Character").filter_map(|(at, prop)| match &prop.data { Data::Props(props) => Some((at, props)), _ => None })
}

fn code(fighter: &Props) -> Option<&'static (&'static str, &'static str)> {
    let skills = fighter.props("SkillInfo")?;
    skills.0.iter().find_map(|prop| match &prop.data { Data::Text(text) => FIGHTERS.iter().find(|fighter| text.value.starts_with(fighter.0)), _ => None })
}

/// The lines of a list the game writes one after the other.
fn lines<'a>(part: &'a Props, name: &'a str) -> impl Iterator<Item = &'a Data> {
    part.0.iter().filter(move |prop| prop.name.value == name).map(|prop| &prop.data)
}

fn whole(data: &Data) -> i64 {
    match data { Data::Number(raw) if raw.len() == 4 => raw.i32(0).unwrap_or(0).into(), Data::Number(raw) if raw.len() == 8 => raw.u64(0).unwrap_or(0) as i64, _ => 0 }
}

fn count(line: &Data) -> i64 {
    match line { Data::Props(props) => props.number("ItemNumSlot") as i64, _ => 0 }
}

fn sheet(opened: &Opened) -> Result<Sheet> {
    let missing = || Error::new("This save has no fighter.");
    let part_of = part(&opened.save, "Character").ok_or_else(missing)?;
    let file = files::name_of(&opened.file);
    let mut sheet = Sheet { id: file.clone(), file, name: "Z fighters".into(), place: "One save".into(), panels_name: "Items", ..Sheet::default() };
    for (key, label) in [("Money", "Zeni"), ("MoneyDlc3", "Zeni of DLC 3")] {
        if part_of.get(key).is_some() { sheet.fields.push(labeled(field(key, part_of.number(key) as i64, "Money and Z Orbs", 0, TOP.max(part_of.number(key) as i64)), label)) }
    }
    for (name, label, high) in ORBS {
        for (at, orbs) in lines(part_of, name).enumerate() { sheet.fields.push(labeled(field(&format!("{name}:{at}"), whole(orbs), "Money and Z Orbs", 0, high.max(whole(orbs))), &format!("{label}, color {}", at + 1))) }
    }
    let (mut god, mut best) = (Map::new(), Map::new());
    for (number, (at, fighter)) in fighters(part_of).enumerate() {
        let name = code(fighter).map_or_else(|| format!("Fighter {}", number + 1), |code| code.1.into());
        for (key, label, group, high) in NUMBERS {
            let Some(values) = fighter.props(group).filter(|values| values.get(key).is_some()) else { continue };
            let value = values.number(key) as i64;
            let id = format!("{at}:{group}:{key}");
            if value < high && ["HitPoint", "MagicPoint", "SparkingPoint"].contains(&key) && group == "Status" { god.insert(id.clone(), high.into()); }
            if value < high && group == "Boost" { best.insert(id.clone(), high.into()); }
            sheet.fields.push(labeled(field(&id, value, &name, 0, high.max(value)), label));
        }
    }
    sheet.button("god", "God mode", "shield", "99,999,999 of health and Ki for every fighter: the value of the known codes of the game.", json!({ "fields": god }));
    sheet.button("strong", "The strongest attacks and defenses", "sword", "The lasting bonus of the meals at its highest value, for every fighter who has eaten one.", json!({ "fields": best }));
    // The experience goes with the level, or the next fight brings the old one back.
    let levels: Map<String, Value> = sheet.fields.iter().filter(|field| ["Level", "Experience"].contains(&field["label"].text()) && field["group"] != "Money and Z Orbs").filter_map(|field| {
        let most = if field["label"] == "Level" { LEVEL } else { 999_999_999 };
        (field["value"].as_i64() < Some(most)).then(|| (field["key"].string(), most.into()))
    }).collect();
    sheet.button("levels", "Every fighter at level 300", "star", "The highest level of the last updates. Without the DLC, the game stops at 250.", json!({ "fields": levels }));
    let rich: Map<String, Value> = sheet.fields.iter().filter(|field| field["group"] == "Money and Z Orbs" && field["value"].as_i64() < field["max"].as_i64()).map(|field| (field["key"].string(), field["max"].clone())).collect();
    sheet.button("money", "Zeni and Z Orbs", "coin", "99,999,999 Zeni and 9,999,999 Z Orbs of each color, to learn every skill.", json!({ "fields": rich }));
    if let Some(items) = part(&opened.save, "Item") {
        let entries: Vec<Value> = BAGS.iter().filter_map(|(name, label)| {
            let counts: Vec<i64> = lines(items, name).map(count).filter(|count| *count > 0).collect();
            let low = counts.iter().filter(|count| **count < EVERY).count();
            (!counts.is_empty()).then(|| noted(toggle(name, label, low == 0), &format!("{} kinds in your bag, {low} with less than {EVERY}.", counts.len())))
        }).collect();
        if !entries.is_empty() { sheet.panels.push(panel("items", "99 of each item you have", entries, "The save does not name the items: the ones you already own are filled by kind.")) }
    }
    let items = sheet.unticked(&["items"]);
    sheet.button("items", "99 of each item you have", "bag", "Healing items, meals, ingredients, baits, parts and gifts.", json!({ "panels": items }));
    let time = opened.save.props.props("System").and_then(|part| part.props("GamePlayedTime")).map(|time| time.number("Hour") as i64 * 3600 + time.number("Minute") as i64 * 60 + time.number("Second") as i64);
    if let Some(time) = time { sheet.about.push(json!(["Play time", hours(time)])) }
    Ok(sheet)
}

pub fn inspect(path: &Path) -> Result {
    let Some(opened) = read(path)? else { return Ok(json!({ "editor": "dragon-ball-kakarot", "needsKeys": true, "characters": [] })) };
    Ok(json!({ "editor": "dragon-ball-kakarot", "characters": [sheet(&opened)?.json()] }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let Some(mut opened) = read(path)? else { bail!("This save is still encrypted by the game.") };
    let mut done = Vec::new();
    let part = opened.save.props.props_mut("Character").ok_or_else(|| Error::new("This save has no fighter."))?;
    for (key, value) in each(changes, "fields") {
        let pieces: Vec<&str> = key.split(':').collect();
        match pieces[..] {
            ["Money" | "MoneyDlc3"] => {
                let value = clamp(value, 0, TOP.max(part.number(key) as i64), "Zeni")?;
                if !part.set(key, value.into()) { bail!("Unknown value {key}."); }
                done.push(format!("Zeni = {value}"));
            }
            [name, at] => {
                let Some((_, label, high)) = ORBS.into_iter().find(|orbs| orbs.0 == name) else { bail!("Unknown value {key}.") };
                let place = at.parse::<usize>().ok().and_then(|at| part.0.iter_mut().filter(|prop| prop.name.value == name).nth(at)).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
                let value = clamp(value, 0, high.max(whole(&place.data)), label)?;
                place.data = Data::Number((value as i32).to_le_bytes().to_vec());
                done.push(format!("{label} = {value}"));
            }
            [at, group, name] => {
                let Some((_, label, _, high)) = NUMBERS.into_iter().find(|number| number.0 == name && number.2 == group) else { bail!("Unknown value {key}.") };
                let fighter = at.parse::<usize>().ok().and_then(|at| part.0.get_mut(at)).filter(|prop| prop.name.value == "Character");
                let Some(Data::Props(fighter)) = fighter.map(|prop| &mut prop.data) else { bail!("Unknown value {key}.") };
                let who = code(fighter).map_or("Fighter", |code| code.1);
                let values = fighter.props_mut(group).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
                let value = clamp(value, 0, high.max(values.number(name) as i64), label)?;
                values.set(name, value.into());
                done.push(format!("{who}: {label} = {value}"));
            }
            _ => bail!("Unknown value {key}."),
        }
    }
    for (name, _) in each(changes.key("panels"), "items").filter(|(_, value)| on(value)) {
        let Some((_, label)) = BAGS.iter().find(|bag| bag.0 == name) else { bail!("Unknown kind of item {name}.") };
        let items = opened.save.props.props_mut("Item").ok_or_else(|| Error::new("This save has no items."))?;
        let mut filled = 0;
        for prop in items.0.iter_mut().filter(|prop| prop.name.value == name) {
            if !(1..EVERY).contains(&count(&prop.data)) { continue }
            if let Data::Props(line) = &mut prop.data { line.set("ItemNumSlot", EVERY.into()); filled += 1 }
        }
        done.push(format!("{label}: {filled} kinds at {EVERY}"));
    }
    let mut data = opened.save.write();
    let check = Save::read(&data).map(|save| save.write() == data).unwrap_or(false);
    if !check { bail!("The edited save could not be checked: nothing was written."); }
    data.extend(&opened.rest);
    if let Some(key) = &opened.key { blocks(&mut data, key, false) }
    write(&opened.file, &data)?;
    Ok(json!({ "written": [files::name_of(&opened.file)], "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_found_in_the_program_of_the_game() {
        let key = b"abcdefghijklmnopqrstuvwxyz012345";
        let mut save = [MARK, &[2, 0, 0, 0, 5, 2, 0, 0, 4, 0, 21, 0]].concat();
        let plain = save.clone();
        blocks(&mut save, key, false);
        assert_ne!(save, plain);
        let program = [&b"MZ\0\x01 some text of the program that is long enough to look like it\0"[..], b"ThisOneIsNotTheKeyOfTheGameButItLooksLikeIt\0", key, b"and the rest is not used by the game\0"].concat();
        assert_eq!(search(&program[..], &save).unwrap().as_ref(), Some(key));
        assert_eq!(search(&program[..40], &save).unwrap(), None);
        blocks(&mut save, key, true);
        assert_eq!(save, plain);
    }
}
