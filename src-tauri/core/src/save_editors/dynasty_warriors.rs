//! Dynasty Warriors 9 Empires (PS5): SLOT0000.dat and the next ones.
//!
//! GarlicTransfer Enhanced's own editor. Nobody had published this format: it
//! was found in real saves. Every four bytes of the file are mixed with the
//! next number of a series whose start is in the file, beside the sum of what
//! it hides. The same weapons were seen in two saves to know what a skill is
//! worth at its best.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const SIZE: usize = 2_561_636;
const STEP: (u32, u32) = (0x5B1A_7851, 0xCE4E);
/// What the realm owns, one number after the other.
const RICH: [(&str, &str, usize); 2] = [("gold", "Gold or supplies 1", 0x1347), ("supplies", "Gold or supplies 2", 0x134B)];
const MOST: i64 = 999_999;
const OFFICER: usize = 0x604;
const NAME: usize = 32;

/// The weapons: a number, a kind, a grade, six skills, what each one is worth.
const WEAPONS: usize = 0x162D;
const WEAPON: usize = 27;
const KIND: usize = 6;
const SKILLS: usize = 9;
const VALUES: usize = 21;
const SLOTS: usize = 6;
const NONE: u16 = 0xFFFF;
/// The most weapons a save was seen with room for.
const ROOM: usize = 1000;
/// The best value of each skill, by its number.
const BEST: [u8; 34] = [5, 10, 5, 10, 10, 20, 5, 10, 5, 10, 10, 20, 10, 10, 10, 30, 10, 10, 15, 33, 33, 10, 30, 10, 3, 8, 1, 1, 10, 10, 50, 30, 1, 20];
/// The skills with the highest values, for the empty places.
const GOOD: [u16; SLOTS] = [30, 19, 20, 22, 31, 15];
const BEYOND: u8 = 99;

fn odd() -> Error { Error::new("This is not a decrypted save of Dynasty Warriors 9 Empires (SLOT0000.dat).") }

pub fn is_save(name: &str) -> bool {
    name.to_lowercase().strip_prefix("slot").and_then(|rest| rest.strip_suffix(".dat")).is_some_and(|number| number.len() == 4 && number.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Shows or hides what follows the first four bytes.
fn mixed(data: &mut [u8], start: u16) {
    let mut key = u32::from(start);
    for four in data[4..].as_chunks_mut::<4>().0 {
        key = key.wrapping_mul(STEP.0).wrapping_add(STEP.1);
        for (byte, mix) in four.iter_mut().zip(key.to_le_bytes()) { *byte ^= mix; }
    }
}

fn sum(data: &[u8]) -> u16 { data[4..].as_chunks::<2>().0.iter().fold(0, |sum: u16, two| sum.wrapping_add(u16::from_le_bytes([two[0], two[1]]))) }

/// The save, once its sum is right.
fn open(data: &[u8]) -> Result<Vec<u8>> {
    if data.len() != SIZE { return Err(odd()) }
    let mut save = data.to_vec();
    mixed(&mut save, data.u16(2)?);
    if sum(&save) != data.u16(0)? { return Err(odd()) }
    Ok(save)
}

fn close(save: &[u8]) -> Result<Vec<u8>> {
    let mut data = save.to_vec();
    data.set(0, &sum(save).to_le_bytes())?;
    mixed(&mut data, save.u16(2)?);
    Ok(data)
}

/// Where each weapon is; the empty places are left out.
fn weapons(save: &[u8]) -> Vec<usize> {
    let skill = |at: usize, slot: usize| save.u16(at + SKILLS + slot * 2).unwrap_or(0);
    let known = |at: &usize| (0..SLOTS).all(|slot| skill(*at, slot) == NONE || usize::from(skill(*at, slot)) < BEST.len());
    (0..ROOM).map(|index| WEAPONS + index * WEAPON).take_while(known).filter(|at| save.u16(at + KIND).is_ok_and(|kind| kind != NONE) && skill(*at, 0) != NONE).collect()
}

/// What can be done to every weapon: (id, title, note)
const FORGE: [(&str, &str, &str); 3] = [
    ("best", "Every skill at its best", "The highest value seen for each skill in real saves."),
    ("full", "Six skills on every weapon", "The empty places get the skills with the highest values."),
    ("beyond", "Every skill at 99 (to try)", "More than the game ever gives: it may bring it back to normal."),
];

/// Changes one weapon; says if something moved.
fn forge(save: &mut [u8], at: usize, how: &str) -> Result<bool> {
    let before: [u8; WEAPON] = save.at(at)?;
    let mut held: Vec<u16> = (0..SLOTS).map(|slot| save.u16(at + SKILLS + slot * 2)).collect::<Result<_>>()?;
    if how == "full" {
        for slot in 0..SLOTS {
            if held[slot] != NONE { continue }
            let Some(skill) = GOOD.into_iter().find(|skill| !held.contains(skill)) else { break };
            held[slot] = skill;
            save.put16(at + SKILLS + slot * 2, skill.into())?;
            save.set(at + VALUES + slot, &[BEST[usize::from(skill)]])?;
        }
    } else {
        for slot in (0..SLOTS).filter(|slot| held[*slot] != NONE) {
            let best = if how == "beyond" { BEYOND } else { BEST[usize::from(held[slot])].max(save.byte(at + VALUES + slot)?) };
            save.set(at + VALUES + slot, &[best])?;
        }
    }
    Ok(save.at::<WEAPON>(at)? != before)
}

fn left(save: &[u8], how: &str) -> usize {
    let mut copy = save.to_vec();
    weapons(save).into_iter().filter(|at| forge(&mut copy, *at, how).unwrap_or(false)).count()
}

fn files_of(path: &Path) -> Result<Vec<PathBuf>> { saves_under(path, &is_save, "No SLOT0000.dat here: choose the decrypted save of the game.") }

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in files_of(path)? {
        let save = match files::read(&file).and_then(|data| open(&data)) { Ok(save) => save, Err(error) => { failed.get_or_insert(error); continue } };
        let id = files::name_of(&file);
        let name: String = save[OFFICER..OFFICER + NAME].iter().take_while(|byte| byte.is_ascii_graphic() || **byte == b' ').map(|byte| char::from(*byte)).collect();
        let number = id[4..8].parse::<u32>().unwrap_or(0) + 1;
        let mut sheet = Sheet { id: id.clone(), file: id, name: if name.is_empty() { "Officer".into() } else { name }, place: format!("Slot {number}"), panels_name: "Weapons", ..Sheet::default() };
        for (key, label, at) in RICH {
            let value = i64::from(save.u32(at)?);
            sheet.fields.push(noted(labeled(field(key, value, "Realm", 0, MOST.max(value)), label), "The gold and the supplies of the realm: the save does not say which is which."));
        }
        let owned = weapons(&save).len();
        sheet.about.push(json!(["Weapons", owned.to_string()]));
        let lines: Vec<Value> = FORGE.iter().map(|(key, title, note)| { let left = left(&save, key); noted(toggle(key, title, left == 0), &format!("{} of {owned} weapons. {note}", owned - left)) }).collect();
        if owned > 0 { sheet.panels.push(panel("forge", "Every weapon at once", lines, "")) }
        let rich = sheet.below(&RICH.map(|one| (one.0, MOST)));
        sheet.button("money", "Gold and supplies", "coin", "999,999 of each.", json!({ "fields": rich }));
        let mut best = sheet.unticked(&["forge"]);
        if let Some(Value::Object(lines)) = best.get_mut("forge") { lines.remove("beyond"); }
        if best.get("forge").and_then(Value::as_object).is_some_and(Map::is_empty) { best.clear(); }
        sheet.button("weapons", "Weapons at their best", "sword", "Six skills on every weapon, each at its highest value.", json!({ "panels": best }));
        sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. The game keeps no health in its saves, so there is no god mode: strong weapons and the easiest difficulty are the nearest.".into());
        characters.push(sheet.json());
    }
    if characters.is_empty() { return Err(failed.unwrap_or_else(odd)) }
    Ok(json!({ "editor": "dynasty-warriors-9-empires", "characters": characters }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(files_of(path)?, changes)?;
    let (mut save, mut done) = (open(&files::read(&file)?)?, Vec::new());
    for (key, value) in each(changes, "fields") {
        let Some((_, label, at)) = RICH.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
        let value = clamp(value, 0, MOST.max(save.u32(*at)?.into()), label)?;
        save.put32(*at, value)?;
        done.push(format!("{label} = {value}"));
    }
    // The empty places first: they get their best value too.
    for (key, title, _) in [FORGE[1], FORGE[0], FORGE[2]] {
        let Some((_, value)) = each(changes.key("panels"), "forge").find(|one| one.0 == key) else { continue };
        if !on(value) { bail!("The weapons keep what they have."); }
        let mut changed = 0;
        for at in weapons(&save) { changed += usize::from(forge(&mut save, at, key)?); }
        done.push(format!("{title}: {changed} weapons changed"));
    }
    let written = keep(&file, &close(&save)?, |data| if open(data)?[4..] == save[4..] { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_and_weapons_change() {
        let folder = tests_folder("dynasty-warriors");
        let mut save = vec![0; SIZE];
        save.put16(2, 0xD5C3).unwrap();
        save.set(OFFICER, b"Garlic").unwrap();
        save.put32(RICH[0].2, 500).unwrap();
        let weapon = |save: &mut Vec<u8>, index: usize, kind: u16, skills: [u16; SLOTS], values: [u8; SLOTS]| {
            let at = WEAPONS + index * WEAPON;
            save.put16(at + KIND, kind.into()).unwrap();
            for (slot, skill) in skills.into_iter().enumerate() { save.put16(at + SKILLS + slot * 2, skill.into()).unwrap() }
            save.set(at + VALUES, &values).unwrap();
        };
        weapon(&mut save, 0, 0xEC, [1, 30, NONE, NONE, NONE, NONE], [7, 50, 0, 0, 0, 0]);
        weapon(&mut save, 1, NONE, [NONE; SLOTS], [0; SLOTS]);
        weapon(&mut save, 2, 0x24, [0, 3, 4, 5, 6, 7], [3, 7, 7, 12, 3, 7]);
        weapon(&mut save, 3, 0x24, [900; SLOTS], [0; SLOTS]);
        std::fs::write(folder.join("SLOT0001.dat"), close(&save).unwrap()).unwrap();
        let sheet = || inspect(&folder).unwrap()["characters"][0].clone();
        let first = sheet();
        assert_eq!((first["name"].as_str(), first["place"].as_str(), first["fields"][0]["value"].as_i64(), first["about"][0][1].as_str()), (Some("Garlic"), Some("Slot 2"), Some(500), Some("2")));
        for preset in first["presets"].as_array().unwrap() {
            let mut changes = preset["changes"].clone();
            changes["character"] = "SLOT0001.dat".into();
            apply(&folder, &changes).unwrap();
        }
        assert!(sheet()["presets"].as_array().unwrap().is_empty());
        let save = open(&files::read(folder.join("SLOT0001.dat")).unwrap()).unwrap();
        assert_eq!(save[WEAPONS + VALUES..WEAPONS + WEAPON], [10, 50, 33, 33, 30, 30]);
        assert_eq!(save[WEAPONS + 2 * WEAPON + VALUES..WEAPONS + 3 * WEAPON], [5, 10, 10, 20, 5, 10]);
        assert!(open(&[0; 10]).is_err());
    }
}
