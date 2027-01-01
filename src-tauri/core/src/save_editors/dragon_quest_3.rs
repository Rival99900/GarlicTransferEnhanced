//! Dragon Quest III HD-2D Remake (ue4savegame.dpx.sav on PS5).
//!
//! GarlicTransfer Enhanced's own editor. The game keeps one list of bytes, "NCIL",
//! in an Unreal Engine save: a SHA-1, then each byte swapped with a table and mixed
//! with this SHA-1. Both were found with the save of a tester: the texts gave most
//! of the table, and the two pictures the save holds gave the rest. The names come
//! from the data tables of the game that KodywithaK published.
use super::common::*;
use super::gvas::{Data, Save};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const BULK: &str = "bulkData";
const MAGIC: &[u8] = b"NCIL";
const SUM: usize = 20;
const SUM_AT: usize = 12;
const HEAD: usize = 0x40;
/// What each byte becomes.
const SWAP: [u8; 256] = [
    0x8e, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb, 0xce, 0xcf, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b,
    0x60, 0x61, 0x45, 0x46, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f, 0x50, 0x51, 0x52, 0xc6,
    0xc7, 0xc8, 0xc9, 0xca, 0x17, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0x3c, 0x3d, 0x3e, 0x5e, 0x5f, 0xa0, 0xa1, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0xe4, 0xe5, 0xe6, 0xe7,
    0xe8, 0xe9, 0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0x53, 0x8f, 0x90, 0x91, 0x92, 0x93,
    0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xcb, 0xcc, 0xcd, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x6b, 0xa2, 0xa3, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xfa, 0xfb, 0xfc,
    0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0,
    0xb1, 0xb2, 0x6c, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x62, 0x63, 0x64, 0x65, 0x78, 0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0xc5, 0xfd, 0xfe, 0xff, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d,
];

const GOLD: i64 = 9_999_999;
const LEVEL: i64 = 99;
const STAT: i64 = 999;
/// The attributes, in the order of the save: real numbers.
const STATS: [(&str, &str); 6] = [("strength", "Strength"), ("resilience", "Resilience"), ("agility", "Agility"), ("stamina", "Stamina"), ("wisdom", "Wisdom"), ("luck", "Luck")];
/// (key, label, its place among the whole numbers of a hero)
const WHOLE: [(&str, &str, usize); 6] = [("level", "Level", 2), ("exp", "Experience", 3), ("hp", "HP", 5), ("maxHp", "Maximum HP", 6), ("mp", "MP", 7), ("maxMp", "Maximum MP", 8)];
const STATS_AT: usize = 9 * 4;
/// The state of a spell.
const LEARNT: i64 = 2;
const UNKNOWN: i64 = 1;
const MOST_COPIES: i64 = 99;
const PARTY: &str = "party";
/// (category, the bag it goes in)
const CATEGORIES: [(&str, &str); 7] = [("Weapons", EQUIPMENT), ("Armour", EQUIPMENT), ("Helmets", EQUIPMENT), ("Shields", EQUIPMENT), ("Accessories", EQUIPMENT), ("Items", THINGS), ("Key items", IMPORTANT)];
const THINGS: &str = "UNIT_MASTER_BAG_ITEM";
const EQUIPMENT: &str = "UNIT_MASTER_BAG_EQUIP";
const IMPORTANT: &str = "UNIT_MASTER_BAG_IMPORTANT";

fn data() -> &'static Value {
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA.get_or_init(|| table("dragon-quest-3")).0
}
fn all(name: &str) -> &'static [Value] { crate::js::list(&data()[name]) }
fn called(name: &str, id: &str) -> String { all(name).iter().find(|one| one[0] == id).map_or_else(|| id.into(), |one| one[1].string()) }
/// (category, name) of an item.
fn item(id: &str) -> Option<(&'static str, &'static str)> {
    data()["items"].as_object()?.iter().find_map(|(category, rows)| crate::js::list(rows).iter().find(|row| row[0] == id).map(|row| (category.as_str(), row[1].text())))
}

// ---- What hides the save ----

fn open(bulk: &[u8]) -> Result<Vec<u8>> {
    let wrong = || Error::new("This is not a save of Dragon Quest III HD-2D Remake.");
    if !bulk.starts_with(MAGIC) || bulk.len() < HEAD + SUM * 2 { return Err(wrong()) }
    let sum: [u8; SUM] = bulk.at(SUM_AT)?;
    let mut back = [0u8; 256];
    for (from, to) in SWAP.iter().enumerate() { back[usize::from(*to)] = from as u8 }
    let clear: Vec<u8> = bulk[HEAD..].iter().zip(sum.iter().cycle()).map(|(byte, mix)| back[usize::from(byte ^ mix)]).collect();
    // The SHA-1 is there a second time, after what it is the sum of.
    let (clear, end) = clear.split_at(clear.len() - SUM);
    if end != sum || Sha1::digest(clear)[..] != sum { bail!("This save is damaged: its sum is wrong.") }
    Ok(clear.to_vec())
}

fn close(head: &[u8], clear: &[u8]) -> Vec<u8> {
    let sum = Sha1::digest(clear);
    let mut out = head[..HEAD].to_vec();
    out[SUM_AT..SUM_AT + SUM].copy_from_slice(&sum);
    out.extend(clear.iter().chain(&sum).zip(sum.iter().cycle()).map(|(byte, mix)| SWAP[usize::from(*byte)] ^ mix));
    out
}

fn text_at(data: &[u8], at: usize) -> Option<(String, usize)> {
    let size = data.i32(at).ok()?;
    if size < 0 {
        let size = size.checked_neg()? as usize * 2;
        let units: Vec<u16> = data.get(at + 4..at + 4 + size.min(4096))?.as_chunks::<2>().0.iter().map(|unit| u16::from_le_bytes(*unit)).collect();
        return (units.last() == Some(&0)).then(|| (String::from_utf16_lossy(&units[..units.len() - 1]), at + 4 + size));
    }
    let text = data.get(at + 4..)?.get(..size as usize)?;
    (text.last() == Some(&0) && text[..text.len() - 1].iter().all(|byte| (32..127).contains(byte))).then(|| (String::from_utf8_lossy(&text[..text.len() - 1]).into_owned(), at + 4 + size as usize))
}

fn text(name: &str) -> Vec<u8> { [&(name.len() as u32 + 1).to_le_bytes()[..], name.as_bytes(), &[0]].concat() }

// ---- What is inside ----

/// A hero, or one of the three bags: what it is, its name, and where its parts are.
struct Unit { id: String, name: String, job: String, numbers: Option<usize>, spells: Vec<(String, usize)>, count_at: usize, items: Vec<(String, usize)>, items_end: usize, mind: Option<(usize, usize, String)> }

struct Game { whole: Save, head: Vec<u8>, data: Vec<u8>, units: Vec<Unit> }

/// The texts that start with this, each with where it is and where it ends.
fn texts<'a>(data: &'a [u8], start: &'a str, from: usize, to: usize) -> impl Iterator<Item = (usize, usize, String)> + 'a {
    let mut at = from;
    std::iter::from_fn(move || loop {
        let found = find(&data[..to], start.as_bytes(), at)?;
        at = found + 1;
        if let Some((text, end)) = found.checked_sub(4).and_then(|place| text_at(data, place)) { if text.starts_with(start) { return Some((found - 4, end, text)) } }
    })
}

fn units(data: &[u8]) -> Result<Vec<Unit>> {
    const FURTHEST_NAME: usize = 160;
    let starts: Vec<_> = texts(data, "UNIT_MASTER_", 0, data.len()).collect();
    let mut found = Vec::new();
    for (index, (at, end, id)) in starts.iter().enumerate() {
        let to = starts.get(index + 1).map_or(data.len(), |next| next.0);
        // The name comes twice, just before.
        let name = (at.saturating_sub(FURTHEST_NAME)..*at).find_map(|place| { let (one, next) = text_at(data, place)?; let (two, stop) = text_at(data, next)?; (stop == *at && one == two && !one.is_empty()).then_some(one) }).unwrap_or_default();
        let Some((_, mut place, _)) = texts(data, "UNIT_ITEMBAG_", *end, to).next() else { continue };
        place += 12;
        let count_at = place;
        place += 4;
        let mut items = Vec::new();
        for _ in 0..data.u32(count_at)? {
            let (thing, next) = text_at(data, place + 12).filter(|thing| thing.0.starts_with("ITEM_")).ok_or_else(|| Error::new("The items of this save cannot be read."))?;
            items.push((thing, place));
            place = next;
        }
        let mut unit = Unit { id: id.clone(), name, job: String::new(), numbers: None, spells: Vec::new(), count_at, items, items_end: place, mind: None };
        if let Some((_, numbers, looks)) = texts(data, "UNIT_LOOKS_PC_", *end, to).next() {
            unit.job = looks.split('_').nth(3).unwrap_or("").into();
            unit.numbers = Some(numbers);
            unit.spells = texts(data, "MAGIC_", numbers, count_at).map(|(_, end, spell)| (spell, end)).collect();
            unit.mind = texts(data, "PERSONALITY_", place, to).next();
        }
        found.push(unit);
    }
    if !found.iter().any(|unit| unit.numbers.is_some()) { bail!("No hero in this save.") }
    Ok(found)
}

/// The gold comes after the last texts of the help: four empty names, eight empty bytes.
fn gold_at(data: &[u8]) -> Option<usize> {
    const EMPTY: usize = 8;
    let none = text("None").repeat(4);
    let from = texts(data, "INFORMATION_BENRI_BUTTON", 0, data.len()).last()?.1;
    let at = find(data, &none, from).filter(|at| at - from < 200)? + none.len();
    data.get(at..at + EMPTY)?.iter().all(|byte| *byte == 0).then_some(at + EMPTY)
}

impl Game {
    fn read(raw: &[u8]) -> Result<Self> {
        let whole = Save::read(raw)?;
        let Some(Data::Bytes(bulk)) = whole.props.get(BULK) else { bail!("This is not a save of Dragon Quest III HD-2D Remake.") };
        let (head, data) = (bulk[..HEAD.min(bulk.len())].to_vec(), open(bulk)?);
        let units = units(&data)?;
        Ok(Self { whole, head, data, units })
    }

    fn write(mut self) -> Vec<u8> {
        self.whole.props.set(BULK, Data::Bytes(close(&self.head, &self.data)));
        self.whole.write()
    }

    /// Puts bytes in the place of others. The second part of the file says how long it is.
    fn replace(&mut self, from: usize, to: usize, bytes: &[u8]) -> Result<()> {
        let size_at = self.data.u32(0)? as usize + 4;
        let size = i64::from(self.data.u32(size_at)?) + bytes.len() as i64 - (to - from) as i64;
        self.data.put32(size_at, size)?;
        self.data.splice(from..to, bytes.iter().copied());
        self.units = units(&self.data)?;
        Ok(())
    }

    fn bag(&self, id: &str) -> Result<&Unit> { self.units.iter().find(|unit| unit.id == id).ok_or_else(|| Error::new("This save has no such bag.")) }
}

fn read(path: &Path) -> Result<(PathBuf, Game)> {
    let is_save = |name: &str| { let name = name.to_lowercase(); name.starts_with("ue4savegame.") && name.ends_with(".sav") };
    let file = file_of(path, &is_save, "No ue4savegame.dpx.sav here: choose the save of the game.")?;
    let game = Game::read(&files::read(&file)?)?;
    Ok((file, game))
}

fn number(data: &[u8], at: usize) -> i64 { data.at(at).map(f64::from_le_bytes).unwrap_or(0.0) as i64 }

fn job(unit: &Unit) -> String { let mut job = unit.job.to_lowercase(); if let Some(first) = job.get_mut(..1) { first.make_ascii_uppercase() } job }

/// The experience a job needs for a level.
fn experience(job: &str, level: i64) -> i64 { if level < 2 { 0 } else { data()["experience"][job][level as usize - 2].as_i64().unwrap_or(0) } }

fn hero(file: &str, index: usize, unit: &Unit, data: &[u8]) -> Value {
    let from = unit.numbers.unwrap_or(0);
    let mut sheet = Sheet { id: index.to_string(), file: file.into(), name: if unit.name.is_empty() { job(unit) } else { unit.name.clone() }, panels_name: "Spells and personality", ..Sheet::default() };
    for (key, label, at) in WHOLE {
        let now = data.i32(from + at * 4).map_or(0, i64::from);
        let high = match key { "level" => LEVEL, "exp" => 99_999_999, _ => STAT };
        sheet.fields.push(labeled(field(key, now, "Hero", i64::from(key == "level"), high.max(now)), label));
    }
    for (index, (key, label)) in STATS.iter().enumerate() { let now = number(data, from + STATS_AT + index * 8); sheet.fields.push(labeled(field(key, now, "Attributes", 0, STAT.max(now)), label)); }
    sheet.place = format!("{}, level {}", job(unit), sheet.fields[0]["value"]);
    for (at, (id, _)) in unit.items.iter().enumerate() {
        let (category, name) = item(id).unwrap_or(("Key items", id));
        sheet.items.push(single(at, id.as_str(), name, category));
    }
    let spells: Vec<Value> = unit.spells.iter().map(|(id, at)| toggle(id, &called("magic", id), data.i32(*at).map_or(0, i64::from) == LEARNT)).collect();
    if !spells.is_empty() { sheet.panels.push(panel("spells", "Spells and abilities", spells, "The ones of the job. A hero who changed jobs also shows the old ones.")) }
    if let Some((_, _, now)) = &unit.mind {
        let names: Vec<&str> = all("personalities").iter().map(|one| one[1].text()).collect();
        sheet.panels.push(panel("mind", "Personality", vec![choice("personality", "Personality", all("personalities").iter().position(|one| one[0] == now.as_str()), &names)], "It changes how the attributes grow. Vamp is only for women."));
    }
    let top = sheet.below(&[("level", LEVEL), ("exp", experience(&unit.job, LEVEL)), ("hp", STAT), ("maxHp", STAT), ("mp", STAT), ("maxMp", STAT)]);
    sheet.button("level", "Level 99, 999 HP and MP", "star", "With the experience this level asks.", json!({ "fields": top }));
    let god = sheet.below(&[("hp", STAT), ("maxHp", STAT), ("mp", STAT), ("maxMp", STAT), ("strength", STAT), ("resilience", STAT), ("agility", STAT), ("stamina", STAT), ("wisdom", STAT), ("luck", STAT)]);
    sheet.button("god", "God mode", "shield", "999 HP, MP and in every attribute: the most the game shows. Not tried in the game yet.", json!({ "fields": god }));
    let learnt = sheet.unticked(&["spells"]);
    sheet.button("skills", "Every spell and ability", "book", "All the job can learn.", json!({ "panels": learnt }));
    sheet.json()
}

fn bags(file: &str, game: &Game) -> Value {
    let mut sheet = Sheet { id: PARTY.into(), file: file.into(), name: "Bag and gold".into(), place: "The whole party".into(), add: CATEGORIES.iter().map(|one| one.0).collect(), apart: CATEGORIES.iter().map(|one| one.0).collect(), ..Sheet::default() };
    if let Some(gold) = gold_at(&game.data).and_then(|at| game.data.i32(at).ok()) { sheet.fields.push(labeled(field("gold", gold, "Wallet", 0, GOLD.max(gold.into())), "Gold")) }
    let mut held = std::collections::HashSet::new();
    for unit in game.units.iter().filter(|unit| unit.numbers.is_none()) {
        for (at, (id, _)) in unit.items.iter().enumerate() {
            held.insert(id.as_str());
            let (category, name) = item(id).unwrap_or(("Key items", id));
            sheet.items.push(single(format!("{}:{at}", unit.id), id.as_str(), name, category));
        }
    }
    let rich = sheet.below(&[("gold", GOLD)]);
    sheet.button("money", "Gold", "coin", "9,999,999 gold coins.", json!({ "fields": rich }));
    let lacking = |categories: &[&str], copies: i64| -> Vec<Value> {
        CATEGORIES.iter().filter(|one| categories.contains(&one.0)).flat_map(|(category, _)| crate::js::list(&data()["items"][*category]).iter().map(move |row| (category, row)))
            .filter(|(_, row)| !held.contains(row[0].text())).map(|(category, row)| json!({ "id": row[0], "category": category, "copies": copies })).collect()
    };
    let (arms, things) = (lacking(&["Weapons", "Armour", "Helmets", "Shields", "Accessories"], 1), lacking(&["Items"], 5));
    sheet.button("weapons", "Every weapon, armour and accessory", "sword", "One of each you do not have, in the bag.", json!({ "add": arms }));
    sheet.button("items", "Every item to use", "flask", "Five of each, with the seeds and the small medals.", json!({ "add": things }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet.json()
}

pub fn inspect(path: &Path) -> Result {
    let (file, game) = read(path)?;
    let file = files::name_of(&file);
    let heroes = game.units.iter().enumerate().filter(|(_, unit)| unit.numbers.is_some());
    // The hero of the story is the last one of the save.
    let mut heroes: Vec<Value> = heroes.map(|(index, unit)| hero(&file, index, unit, &game.data)).collect();
    heroes.rotate_right(1);
    Ok(json!({ "editor": "dragon-quest-3", "characters": std::iter::once(bags(&file, &game)).chain(heroes).collect::<Vec<_>>() }))
}

pub fn catalog() -> Value {
    let whole = Table(data()["items"].clone());
    offers(&whole, &whole.categories())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut game) = read(path)?;
    let wanted = changes.key("character").text();
    let mut done = Vec::new();
    let mut lines = Vec::new();
    if wanted == PARTY || wanted.is_empty() {
        for (key, value) in each(changes, "fields") {
            let (Some(at), "gold") = (gold_at(&game.data), key) else { bail!("Unknown value {key}.") };
            let value = clamp(value, 0, GOLD.max(game.data.i32(at)?.into()), "Gold")?;
            game.data.put32(at, value)?;
            done.push(format!("Gold = {value}"));
        }
        let mut gone: Vec<(String, usize)> = list(changes, "remove").iter().filter_map(|one| { let (bag, at) = one.text().split_once(':')?; Some((bag.to_string(), at.parse().ok()?)) }).collect();
        gone.sort();
        // From the end of each bag: the others keep their place.
        for (bag, at) in gone.into_iter().rev() { let (name, index) = (item(&game.bag(&bag)?.items.get(at).ok_or_else(|| Error::new("This item is no longer in the bag."))?.0).map_or("Item", |one| one.1), game.units.iter().position(|unit| unit.id == bag).unwrap_or(0)); remove(&mut game, index, at)?; lines.push(format!("{name} removed")); }
        for (category, bag) in CATEGORIES {
            for one in list(changes, "add").iter().filter(|one| one.key("category").text() == category) {
                let id = one.key("id").text();
                let Some((_, name)) = item(id).filter(|found| found.0 == category) else { bail!("Unknown item {id}.") };
                let copies = clamp_or(one.key("copies"), 1, 1, MOST_COPIES, name)?;
                let unit = game.bag(bag)?;
                let (end, count_at) = (unit.items_end, unit.count_at);
                let entry = [&1u32.to_le_bytes()[..], &1u32.to_le_bytes(), &[0; 4], &text(id)].concat();
                let count = i64::from(game.data.u32(count_at)?) + copies;
                game.data.put32(count_at, count)?;
                game.replace(end, end, &entry.repeat(copies as usize))?;
                lines.push(added(name, None, copies));
            }
        }
    } else {
        let index = wanted.parse::<usize>().ok().filter(|index| game.units.get(*index).is_some_and(|unit| unit.numbers.is_some())).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))?;
        let from = game.units[index].numbers.unwrap_or(0);
        for (key, value) in each(changes, "fields") {
            if let Some((_, label, at)) = WHOLE.iter().find(|one| one.0 == key) {
                let now = i64::from(game.data.i32(from + at * 4)?);
                let value = clamp(value, i64::from(key == "level"), match key { "level" => LEVEL, "exp" => 99_999_999, _ => STAT }.max(now), label)?;
                game.data.put32(from + at * 4, value)?;
                if key == "level" && changes.key("fields").key("exp").is_null() { game.data.put32(from + 3 * 4, experience(&game.units[index].job, value))?; }
                done.push(format!("{label} = {value}"));
            } else if let Some(place) = STATS.iter().position(|one| one.0 == key) {
                let at = from + STATS_AT + place * 8;
                let value = clamp(value, 0, STAT.max(number(&game.data, at)), STATS[place].1)?;
                game.data.set(at, &(value as f64).to_le_bytes())?;
                done.push(format!("{} = {value}", STATS[place].1));
            } else { bail!("Unknown value {key}.") }
        }
        let panels = changes.key("panels");
        for (key, value) in each(panels, "spells") {
            let Some((id, at)) = game.units[index].spells.iter().find(|spell| spell.0 == key) else { bail!("Unknown spell {key}.") };
            game.data.put32(*at, if on(value) { LEARNT } else { UNKNOWN })?;
            lines.push(format!("{}: {}", called("magic", id), yes(on(value))));
        }
        let mut gone: Vec<usize> = list(changes, "remove").iter().filter_map(|one| one.string().parse().ok()).collect();
        gone.sort_unstable();
        for at in gone.into_iter().rev() { remove(&mut game, index, at)?; lines.push("An item removed".into()); }
        if let Some((_, value)) = each(panels, "mind").next() {
            let one = &all("personalities")[clamp(value, 0, all("personalities").len() as i64 - 1, "Personality")? as usize];
            let Some((from, to, _)) = game.units[index].mind.clone() else { bail!("This hero has no personality.") };
            game.replace(from, to, &text(one[0].text()))?;
            done.push(format!("Personality: {}", one[1].text()));
        }
    }
    counted(&mut done, "Items and spells", lines);
    if done.is_empty() { bail!("There is nothing to change.") }
    let count = game.units.len();
    let written = keep(&file, &game.write(), |data| if Game::read(data)?.units.len() == count { Ok(()) } else { bail!("A hero is missing.") })?;
    Ok(json!({ "written": written, "changes": done }))
}

fn remove(game: &mut Game, index: usize, at: usize) -> Result<()> {
    let unit = &game.units[index];
    let Some((_, from)) = unit.items.get(at) else { return gone() };
    let (from, to, count_at) = (*from, unit.items.get(at + 1).map_or(unit.items_end, |next| next.1), unit.count_at);
    let count = i64::from(game.data.u32(count_at)?) - 1;
    game.data.put32(count_at, count)?;
    game.replace(from, to, &[])
}

#[cfg(test)]
mod tests {
    use super::super::gvas::made;
    use super::*;

    fn numbers(list: &[u32]) -> Vec<u8> { list.iter().flat_map(|one| one.to_le_bytes()).collect() }

    fn unit(name: &[u8], id: &str, body: Vec<u8>, items: &[&str]) -> Vec<u8> {
        let items: Vec<u8> = items.iter().flat_map(|id| [numbers(&[1, 1, 0]), text(id)].concat()).collect::<Vec<u8>>();
        [name.repeat(2), text(id), body, text("UNIT_ITEMBAG_BAG_NORMAL"), numbers(&[1, 0, 0]), items].concat()
    }

    fn made_save() -> Vec<u8> {
        let count = |mut unit: Vec<u8>, count: u32| { let at = find(&unit, b"UNIT_ITEMBAG_BAG_NORMAL\0", 0).unwrap() + 24 + 12; unit.splice(at..at, count.to_le_bytes()); unit };
        let wide = [&(-3i32).to_le_bytes()[..], &utf16("そう"), &[0, 0]].concat();
        let body = [text("UNIT_LOOKS_PC_MAGE_05"), numbers(&[1, 0, 1, 0, 0, 16, 16, 28, 28]), [6.0f64, 9.0, 9.0, 8.0, 14.0, 9.0].iter().flat_map(|one| one.to_le_bytes()).collect(), numbers(&[0, 2]), text("MAGIC_ATTACK_MAGIC_MERA"), numbers(&[2]), text("MAGIC_ATTACK_MAGIC_GIRA"), numbers(&[1])].concat();
        let mind = [text("UNIT_RESIDENT_MAGE_F"), vec![1, 0], text("PERSONALITY_ACROBAT"), vec![5, 0]].concat();
        let second = [
            vec![9; 7], count(unit(&text("Dorothy"), "UNIT_MASTER_MAGE_F", body, &["ITEM_USE_ITEM_MEDICAL_HERB"]), 1), mind, count(unit(&wide, THINGS, vec![], &["ITEM_USE_ITEM_HOLY_WATER", "ITEM_USE_ITEM_CHIMERA_WING"]), 2), vec![3; 5],
            count(unit(&wide, EQUIPMENT, vec![], &[]), 0), count(unit(&wide, IMPORTANT, vec![], &[]), 0), text("INFORMATION_BENRI_BUTTON"), text("INFORMATION_BENRI_BUTTON"), vec![0, 0, 0, 0, 1, 0, 0, 0, 3, 3, 3], text("None").repeat(4), vec![0; 8], numbers(&[50, 1, 1]),
        ].concat();
        let clear = [numbers(&[6]), vec![7; 6], numbers(&[second.len() as u32]), second, numbers(&[4]), vec![8; 4]].concat();
        let head = [MAGIC, &[0x15, 0, 1, 0, 1, 0, 2, 1], &[0; 52]].concat();
        made::save(&made::props(&[made::bytes(BULK, close(&head, &clear))]))
    }

    #[test]
    fn a_new_party_gets_everything() {
        let mut sorted = SWAP;
        sorted.sort_unstable();
        assert!(sorted.iter().enumerate().all(|(at, byte)| at == usize::from(*byte)), "each byte has its own");
        let folder = tests_folder("dq3");
        let file = folder.join("ue4savegame.dpx.sav");
        std::fs::write(&file, made_save()).unwrap();
        let read = || inspect(&folder).unwrap()["characters"].clone();
        let one = read();
        assert_eq!(one[1]["fields"].as_array().unwrap().iter().skip(6).map(|one| one["value"].as_i64().unwrap()).collect::<Vec<_>>(), [6, 9, 9, 8, 14, 9]);
        assert_eq!((one[0]["fields"][0]["value"].as_i64(), one[0]["inventory"][1]["name"].text(), one[1]["name"].text(), one[1]["place"].text()), (Some(50), "Chimaera Wing", "Dorothy", "Mage, level 1"));
        for who in [0, 1] {
            let character = one[who].clone();
            for preset in crate::js::list(&character["presets"]) { apply(&folder, &crate::js::merge(&preset["changes"], json!({ "character": character["id"] }))).unwrap(); }
        }
        apply(&folder, &json!({ "character": one[1]["id"], "remove": ["0"], "panels": { "mind": { "personality": 0 } } })).unwrap();
        apply(&folder, &json!({ "character": PARTY, "remove": [format!("{THINGS}:0")] })).unwrap();
        let after = read();
        assert!(crate::js::list(&after).iter().all(|one| crate::js::list(&one["presets"]).iter().all(|preset| preset["id"] == "items")), "{after}");
        assert_eq!((after[1]["inventory"].as_array().unwrap().len(), after[1]["panels"][1]["entries"][0]["value"].as_i64(), after[1]["fields"][1]["value"].as_i64()), (0, Some(0), data()["experience"]["MAGE"][97].as_i64()));
        let game = Game::read(&std::fs::read(&file).unwrap()).unwrap();
        let at = 10 + game.data.u32(10).unwrap() as usize;
        assert_eq!(game.data[at + 4..], [numbers(&[4]), vec![8; 4]].concat(), "the three parts keep their sizes");
    }
}
