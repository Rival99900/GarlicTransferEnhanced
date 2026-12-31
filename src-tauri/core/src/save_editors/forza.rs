//! Forza Horizon 5 (PS5): "profiledata", in the folder of the profile.
//!
//! GarlicTransfer Enhanced's own editor. The format is the one of the other
//! Forza games, explained by DVS-code's Forza Crypto Tool (GPL-3.0): four
//! parts, each with a number made from its name and its size. The first is a
//! tree of named values, the last a SQLite database with the garage. The PS5
//! save is not packed and has no checksum. The names of the cars come from
//! bluemanos' list (MIT).
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const FILE: &str = "profiledata";
const PARTS: [&str; 4] = ["profile", "savestate", "binary", "database"];
const MONEY: i64 = 999_999_999;
const POINTS: i64 = 999;
/// Enough for level 3,000, the last one (99,999,999 stops at level 689 of the sixth star).
const EXPERIENCE: i64 = 2_000_000_000;
/// The letters of a license plate.
const PLATE: usize = 8;
/// How many free copies of a car the save can hold.
const COPIES: i64 = 99;
const CARS: &str = "Free cars";
const GARAGE: &str = "Garage";

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

pub fn is_save(name: &str) -> bool { name == FILE }

fn cars() -> &'static Table {
    static CARS: OnceLock<Table> = OnceLock::new();
    CARS.get_or_init(|| table("forza-horizon-5"))
}

fn car(id: i64) -> String { name_in(cars(), CARS, id).unwrap_or_else(|| format!("Car {id}")) }

/// The number the game makes from a name.
fn mark(name: &str) -> u32 {
    name.bytes().chain(name.bytes()).fold(0x1505, |sum: u32, byte| sum ^ u32::from(byte).wrapping_add(sum >> 2).wrapping_add(sum.wrapping_mul(32)))
}

struct Profile { file: PathBuf, parts: Vec<Vec<u8>> }

fn parts(data: &[u8]) -> Result<Vec<Vec<u8>>> {
    if data.u32(0).ok() != Some(mark(PARTS[0])) { bail!("This is not a decrypted profile of Forza Horizon 5 (profiledata)."); }
    let mut at = 0;
    let parts = PARTS.iter().map(|name| {
        let size = data.u32(at + 4)? as usize;
        if data.u32(at)? != mark(name) { return Err(odd()) }
        let part = data.get(at + 8..at + 8 + size).ok_or_else(odd)?.to_vec();
        at += 8 + size;
        Ok(part)
    }).collect::<Result<Vec<_>>>()?;
    if at == data.len() { Ok(parts) } else { Err(odd()) }
}

impl Profile {
    fn read(path: &Path) -> Result<Self> {
        let file = file_of(path, &is_save, "No profiledata here: choose the decrypted save of the game, with its folder userprofiledata.")?;
        let parts = parts(&files::read(&file)?)?;
        Ok(Self { file, parts })
    }

    fn write(&self) -> Vec<u8> {
        PARTS.iter().zip(&self.parts).flat_map(|(name, part)| [&mark(name).to_le_bytes()[..], &(part.len() as u32).to_le_bytes(), part].concat()).collect()
    }

    /// The numbers of the tree: "Main/Credits" is at this place.
    fn numbers(&self) -> Result<BTreeMap<String, usize>> {
        let (tree, mut numbers, mut at) = (self.parts[0].as_slice(), BTreeMap::new(), 4);
        for _ in 0..tree.u32(0)? { at = value(tree, at, "", 0, &mut numbers)?; }
        Ok(numbers)
    }

    fn base(&self) -> Result<Connection> {
        let mut base = Connection::open_in_memory()?;
        base.deserialize_read_exact("main", self.parts[3].as_slice(), self.parts[3].len(), false)?;
        Ok(base)
    }
}

/// Reads one named value and gives the place of the next one.
fn value(tree: &[u8], at: usize, above: &str, depth: usize, numbers: &mut BTreeMap<String, usize>) -> Result<usize> {
    const DEEPEST: usize = 32;
    let size = tree.u32(at + 5)? as usize;
    let name = tree.get(at + 9..at + 9 + size).and_then(|name| std::str::from_utf8(name).ok()).ok_or_else(odd)?;
    let (kind, at) = (tree.u32(at + 9 + size)?, at + 13 + size);
    let path = if above.is_empty() { name.to_string() } else { format!("{above}/{name}") };
    Ok(at + match kind {
        0 | 1 | 5 => 1,
        2 | 6 => 2,
        3 | 7 | 17 => { numbers.insert(path, at); 4 }
        9 => 4,
        4 | 8 | 10 => 8,
        11 => { numbers.insert(path, at); 4 + tree.u32(at)? as usize }
        12 => 4 + 2 * tree.u32(at)? as usize,
        13 => 64,
        14 => 16,
        15 | 16 if depth < DEEPEST => {
            let mut next = at + 4;
            for _ in 0..tree.u32(at)? { next = value(tree, next, &path, depth + 1, numbers)?; }
            next - at
        }
        _ => return Err(odd()),
    })
}

/// (path in the tree, label, highest)
const FIELDS: [(&str, &str, i64); 3] = [("Main/Credits", "Credits", MONEY), ("Main/NumSkillTokens", "Skill points", POINTS), ("Main/XP", "Experience", EXPERIENCE)];
/// (path in the tree, label): written in letters
const PLATES: [(&str, &str); 2] = [("Main/PublicLicensePlate", "License plate"), ("Main/PrivateLicensePlate", "License plate (alone)")];
/// The same experience, written again for the wristband.
const SAME: [(&str, &str); 1] = [("Main/XP", "CompareStats/WristbandLevel")];

fn plate(tree: &[u8], at: usize) -> Result<String> {
    let size = tree.u32(at)? as usize;
    Ok(String::from_utf8_lossy(tree.get(at + 4..at + 4 + size).ok_or_else(odd)?).into_owned())
}

fn rows(base: &Connection, sql: &str) -> Result<Vec<(i64, i64)>> {
    let mut found = base.prepare(sql)?;
    let rows = found.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn free(base: &Connection) -> Result<Vec<(i64, i64)>> { rows(base, "SELECT CarId, FreeCount FROM FreeCars ORDER BY CarId") }

pub fn inspect(path: &Path) -> Result {
    let profile = Profile::read(path)?;
    let (numbers, base) = (profile.numbers()?, profile.base()?);
    let file = files::name_of(&profile.file);
    let garage = rows(&base, "SELECT Id, CarId FROM Career_Garage ORDER BY Id")?;
    let mut sheet = Sheet { id: file.clone(), file, name: "Horizon profile".into(), place: format!("{} cars", garage.len()), add: vec![CARS], ..Sheet::default() };
    for (path, label, high) in FIELDS {
        if let Some(at) = numbers.get(path) { let value = i64::from(profile.parts[0].u32(*at)?); sheet.fields.push(labeled(field(path, value, "Profile", 0, high.max(value)), label)) }
    }
    for (path, label) in PLATES {
        if let Some(at) = numbers.get(path) { sheet.fields.push(json!({ "key": path, "label": label, "value": plate(&profile.parts[0], *at)?, "group": "Profile", "editable": true, "note": "8 letters or digits at most." })) }
    }
    let gifts = free(&base)?;
    for (id, count) in &gifts { sheet.items.push(crate::js::merge(&stack(id, *id, &car(*id), CARS, *count, COPIES), json!({ "removable": false }))) }
    for (id, one) in &garage { sheet.items.push(crate::js::merge(&single(format!("garage{id}"), *one, &car(*one), GARAGE), json!({ "removable": false }))) }
    let rich = sheet.below(&FIELDS.map(|one| (one.0, if one.0 == "Main/XP" { 0 } else { one.2 })));
    let high = sheet.below(&[("Main/XP", EXPERIENCE)]);
    sheet.button("money", "Credits and skill points", "coin", "999,999,999 credits and 999 skill points.", json!({ "fields": rich }));
    sheet.button("level", "Highest level", "level", "2 billion of experience: enough for level 3,000, the last one.", json!({ "fields": high }));
    let (add, more): (Vec<Value>, serde_json::Map<String, Value>) = (
        crate::js::list(&cars().0[CARS]).iter().filter(|row| !gifts.iter().any(|gift| gift.0 == row[0])).map(|row| json!({ "id": row[0], "category": CARS, "quantity": 1 })).collect(),
        gifts.iter().filter(|gift| gift.1 == 0).map(|gift| (gift.0.to_string(), 1.into())).collect(),
    );
    sheet.button("cars", "Every car this editor knows, free", "car", "One free copy of each in the Autoshow.", json!({ "quantities": more, "add": add }));
    sheet.warnings.push("Forza Horizon 5 checks its players online: a profile with too much money or too many cars can be banned from the online parts. Keep small numbers, or play offline.".into());
    sheet.warnings.push("The credits, the skill points and the experience were tried in the game. The free cars are given for nothing in the Autoshow. A profile only opens for the player it belongs to: re-sign it for your account.".into());
    Ok(json!({ "editor": "forza-horizon-5", "characters": [sheet.json()] }))
}

pub fn catalog() -> Value { offers(cars(), &[CARS]) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let mut profile = Profile::read(path)?;
    let (numbers, mut done) = (profile.numbers()?, Vec::new());
    let mut plates = Vec::new();
    for (key, value) in each(changes, "fields") {
        if let Some(((_, label), at)) = PLATES.iter().find(|one| one.0 == key).zip(numbers.get(key)) {
            let text = value.text().trim().to_uppercase();
            if text.is_empty() || text.len() > PLATE || !text.bytes().all(|letter| letter.is_ascii_graphic() || letter == b' ') { bail!("{label}: 1 to 8 letters or digits."); }
            done.push(format!("{label} = {text}"));
            plates.push((*at, text));
            continue;
        }
        let (Some((_, label, high)), Some(at)) = (FIELDS.iter().find(|one| one.0 == key), numbers.get(key)) else { bail!("Unknown value {key}.") };
        let value = clamp(value, 0, (*high).max(profile.parts[0].u32(*at)?.into()), label)?;
        profile.parts[0].put32(*at, value)?;
        for (_, other) in SAME.iter().filter(|one| one.0 == key) { if let Some(at) = numbers.get(*other) { profile.parts[0].put32(*at, value)?; } }
        done.push(format!("{label} = {value}"));
    }
    // A plate can be longer or shorter than before: the last one first, so that the places before it stay true.
    plates.sort();
    for (at, text) in plates.into_iter().rev() {
        let size = profile.parts[0].u32(at)? as usize;
        profile.parts[0].splice(at..at + 4 + size, [&(text.len() as u32).to_le_bytes()[..], text.as_bytes()].concat());
    }
    if touches(changes, &["quantities", "add"]) {
        let base = profile.base()?;
        let mut lines = Vec::new();
        let gifts = free(&base)?;
        for (key, value) in each(changes, "quantities") {
            let Some((id, held)) = gifts.iter().find(|gift| gift.0.to_string() == key) else { return gone() };
            let count = clamp(value, 0, COPIES.max(*held), &car(*id))?;
            base.execute("UPDATE FreeCars SET FreeCount = ?1 WHERE CarId = ?2", (count, id))?;
            lines.push(format!("{}: {count} free", car(*id)));
        }
        for one in list(changes, "add") {
            let (id, _, name) = wanted(cars(), one)?;
            let count = clamp_or(one.key("quantity"), 1, 1, COPIES, &name)?;
            base.execute("INSERT INTO FreeCars (CarId, FreeCount) VALUES (?1, ?2) ON CONFLICT (CarId) DO UPDATE SET FreeCount = MIN(FreeCount + ?2, ?3)", (id, count, COPIES))?;
            lines.push(format!("{name}: {count} free"));
        }
        counted(&mut done, "Free cars", lines);
        profile.parts[3] = base.serialize("main")?.to_vec();
    }
    let data = profile.write();
    let written = keep(&profile.file, &data, |data| {
        let again = Profile { file: PathBuf::new(), parts: parts(data)? };
        again.numbers()?;
        free(&again.base()?).map(|_| ())
    })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str, kind: u32, value: &[u8]) -> Vec<u8> { [&[0, 32, 0, 0, 0][..], &(name.len() as u32).to_le_bytes(), name.as_bytes(), &kind.to_le_bytes(), value].concat() }

    #[test]
    fn money_and_free_cars_change() {
        assert_eq!((mark("profile"), mark("database")), (0x4A8B_F2B6, 0xA9F1_F729));
        let folder = tests_folder("forza");
        let main = [&5u32.to_le_bytes()[..], &named("Weather", 9, &[0; 4]), &named("PublicLicensePlate", 11, &[3, 0, 0, 0, b'a', b'b', b'c']), &named("Credits", 17, &[10, 0, 0, 0]), &named("NumSkillTokens", 3, &[1, 0, 0, 0]), &named("XP", 17, &[2, 0, 0, 0])].concat();
        let tree = [&1u32.to_le_bytes()[..], &named("Main", 15, &main), &[7; 6]].concat();
        let base = Connection::open_in_memory().unwrap();
        base.execute_batch("CREATE TABLE FreeCars (CarId INTEGER PRIMARY KEY, FreeCount INT); CREATE TABLE Career_Garage (Id INTEGER PRIMARY KEY, CarId INT); INSERT INTO FreeCars VALUES (3541, 0); INSERT INTO Career_Garage VALUES (1, 249);").unwrap();
        let profile = Profile { file: PathBuf::new(), parts: vec![tree, vec![1, 2], Vec::new(), base.serialize("main").unwrap().to_vec()] };
        std::fs::write(folder.join(FILE), profile.write()).unwrap();
        let sheet = || inspect(&folder).unwrap()["characters"][0].clone();
        let first = sheet();
        assert_eq!((first["fields"][0]["value"].as_i64(), first["place"].as_str()), (Some(10), Some("1 cars")));
        for preset in first["presets"].as_array().unwrap() { apply(&folder, &preset["changes"]).unwrap(); }
        let last = sheet();
        assert!(last["presets"].as_array().unwrap().is_empty(), "{}", last["presets"]);
        assert_eq!((last["fields"][0]["value"].as_i64(), last["inventory"].as_array().unwrap().len() > 400), (Some(MONEY), true));
        apply(&folder, &json!({ "fields": { "Main/XP": 50 }, "quantities": { "3541": 5 } })).unwrap();
        assert!(sheet()["inventory"].as_array().unwrap().iter().any(|item| item["ref"] == "3541" && item["quantity"] == 5));
        apply(&folder, &json!({ "fields": { "Main/PublicLicensePlate": "garlic", "Main/XP": 60 } })).unwrap();
        let now = sheet();
        let read = |key: &str| now["fields"].as_array().unwrap().iter().find(|one| one["key"] == key).unwrap()["value"].clone();
        assert_eq!((read("Main/PublicLicensePlate"), read("Main/XP")), ("GARLIC".into(), 60.into()));
        assert!(apply(&folder, &json!({ "fields": { "Main/PublicLicensePlate": "NINE LONG" } })).is_err());
        assert!(apply(&folder, &json!({ "fields": { "Main/XP": -1 } })).is_err());
    }
}
