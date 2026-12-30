//! Devil May Cry 4 Special Edition (DevilMayCry4.DAT on PS4): one file for the
//! three stories (Nero and Dante, Vergil, Lady and Trish).
//!
//! GarlicTransfer Enhanced's own editor. The layout of the characters comes from
//! DDMK by serpentiem (zlib): the save keeps that structure of the game as it is
//! in memory. The orbs and the items come from the PS3 codes of the first game.
//! Both were found again in two real saves of the PS4 version.
use super::common::*;
use super::resident_evil_classics::{finish, tick_all};
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const NAME: &str = "devilmaycry4.dat";
const SIZE: usize = 12_360;
/// The length of what follows the header, written in the header.
const LENGTH: (usize, u32) = (0x20, 0x3020);

pub fn is_save(name: &str) -> bool { name.eq_ignore_ascii_case(NAME) }

struct Number { key: &'static str, label: &'static str, group: &'static str, at: usize, high: i64, float: bool, note: &'static str }

const fn number(key: &'static str, label: &'static str, group: &'static str, at: usize, high: i64, note: &'static str) -> Number {
    Number { key, label, group, at, high, float: false, note }
}

/// The game brings a longer bar back to this one, in the missions and in the Bloody Palace.
const FULL_BAR: i64 = 20_000;
const VITALITY: usize = 0x78;
/// The costume without a bottom to its Devil Trigger, which also heals: the only thing in the
/// save that comes near a god mode. Lady and Trish have none.
const SUPER: i64 = 3;
const SUPER_HEROES: [&str; 3] = ["dante", "nero", "vergil"];

const NUMBERS: [Number; 19] = [
    number("RedOrbs", "Red Orbs", "Orbs", 0x28, 9_999_999, ""),
    number("ProudSouls", "Proud Souls earned", "Orbs", 0x4C, 999_999, "All of them come back when a character forgets its skills."),
    number("GoldOrbs", "Gold Orbs", "Items", 0x30, 3, ""),
    number("VitalS", "Vital Star S", "Items", 0x34, 30, ""),
    number("VitalM", "Vital Star M", "Items", 0x38, 30, ""),
    number("VitalL", "Vital Star L", "Items", 0x3C, 30, ""),
    number("DevilS", "Devil Star S", "Items", 0x40, 10, ""),
    number("DevilL", "Devil Star L", "Items", 0x44, 10, ""),
    number("Holy", "Holy Water", "Items", 0x48, 30, ""),
    Number { key: "Vitality", label: "Vitality", group: "Bars", at: VITALITY, high: FULL_BAR, float: true, note: "20,000 is the full bar. The game brings anything longer back to it." },
    Number { key: "DevilTrigger", label: "Devil Trigger", group: "Bars", at: 0x7C, high: 10_000, float: true, note: "10,000 is the full bar." },
    number("BlueOrbs", "Blue Orbs bought", "Shop", 0x74, 6, "At 6, the shop says that you need no more. At 0, all six can be bought again."),
    number("PurpleOrbs", "Purple Orbs bought", "Shop", 0x70, 7, "At 7, the shop says that you need no more. At 0, all seven can be bought again."),
    number("SoulsDante", "Dante", "Proud Souls to spend", 0x17C, 999_999, ""),
    number("SoulsNero", "Nero", "Proud Souls to spend", 0x218, 999_999, ""),
    number("SoulsVergil", "Vergil", "Proud Souls to spend", 0x29C, 999_999, ""),
    number("SoulsTrish", "Trish", "Proud Souls to spend", 0x32C, 999_999, ""),
    number("SoulsLady", "Lady", "Proud Souls to spend", 0x3C8, 999_999, ""),
    number("AllOrbs", "Red Orbs earned in all", "Game", 0x50, 99_999_999, ""),
];

impl Number {
    fn read(&self, data: &[u8]) -> Result<i64> { Ok(if self.float {
        // Version 0.7.1 could write "not a number" here: the game reads it as a full bar.
        let value = data.f32(self.at)?;
        if value.is_nan() { self.high } else { value as i64 }
    } else { data.u32(self.at)?.into() }) }

    fn show(&self, data: &[u8]) -> Result<Value> {
        let value = self.read(data)?;
        let shown = labeled(field(self.key, value, self.group, 0, self.high.max(value)), self.label);
        Ok(if self.note.is_empty() { shown } else { noted(shown, self.note) })
    }
}

/// A character: where its part starts, then the skills as the game writes them
/// when everything is learned (the same bits in every complete save), and the
/// bytes that hold its weapons and the levels of its moves: (place, value).
struct Hero { id: &'static str, name: &'static str, at: usize, skills: [u8; 16], more: &'static [(usize, u8)] }

const UNLOCKS: [(usize, u8); 6] = [(0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (5, 1)];
const HEROES: [Hero; 5] = [
    Hero { id: "dante", name: "Dante", at: 0x168, skills: [0xFE, 0xDF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x1F, 0, 0], more: &[(0x4C, 3), (0x50, 3), (0x54, 3), (0x58, 3)] },
    Hero { id: "nero", name: "Nero", at: 0x204, skills: [0x7E, 0xFE, 0xFF, 0xFF, 0xFF, 0xFB, 0x0F, 0, 0, 0, 0, 0, 0, 0, 0, 0], more: &[(0x44, 2), (0x45, 2), (0x46, 2)] },
    Hero { id: "vergil", name: "Vergil", at: 0x288, skills: [0xFE, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xEF, 0xFF, 0xBF, 0xFB, 0xFF, 0x03, 0, 0, 0, 0], more: &[(0x42, 2)] },
    Hero { id: "trish", name: "Trish", at: 0x318, skills: [0xFE, 0xFF, 0xFF, 0xFF, 0xDF, 0xFF, 0xFF, 0x3F, 0, 0, 0, 0, 0, 0, 0, 0], more: &[] },
    Hero { id: "lady", name: "Lady", at: 0x3B4, skills: [0xFE, 0xFF, 0xFF, 0xFF, 0xDF, 0x07, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], more: &[(0x40, 3)] },
];
const SKILLS: usize = 0x18;
const COSTUME: usize = 0x38;
const COSTUMES: i64 = 3;

/// The levels of Dante's styles and of a few moves, one by one.
const LEVELS: [(&str, &str, usize, i64); 9] = [
    ("Style0", "Trickster level", 0x1B4, 3), ("Style1", "Swordmaster level", 0x1B8, 3), ("Style2", "Gunslinger level", 0x1BC, 3), ("Style3", "Royal Guard level", 0x1C0, 3),
    ("Snatch", "Nero: Snatch level", 0x248, 2), ("Exceed", "Nero: more Exceed gauges", 0x249, 2), ("Hopper", "Nero: more Table Hoppers", 0x24A, 2),
    ("Swords", "Vergil: Summoned Swords level", 0x2CA, 2), ("Kalina", "Lady: Kalina Ann charges", 0x3F4, 3),
];

const MODES: [&str; 5] = ["Human", "Devil Hunter", "Son of Sparda", "Dante Must Die", "Legendary Dark Knight"];
const MISSIONS: usize = 20;
/// The next mission of each mode; 21 when all twenty are done.
const NEXT: usize = 0x84;
const ALL_MODES: usize = 7;
/// (story, first rank, modes): 0 is S, then 1 to 4.
const RANKS: [(&str, usize, usize); 2] = [("Nero and Dante", 0xF38, 5), ("Vergil", 0x1F8C, 3)];
/// The time of the same missions, to know which ones were played.
const TIMES: [usize; 2] = [0x5D8, 0x162C];
/// The pictures, the models and the texts of the gallery that are open.
const GALLERY: [(usize, &[u8]); 2] = [
    (0x4D4, &[0xFF, 0, 0, 0, 0x7F, 0, 0, 0, 0x7F, 0, 0, 0, 0x3F, 0, 0, 0, 0x3F, 0, 0, 0, 0xFF, 0, 0, 0, 0xFF, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0x0F, 0, 0, 0xFF, 0x0F, 0, 0, 0x07, 0, 0, 0, 0x07, 0, 0, 0, 0x7F, 0, 0, 0, 0x7F, 0, 0, 0,
        0x07, 0, 0, 0, 0x07, 0, 0, 0, 0x07, 0, 0, 0, 0x07, 0, 0, 0, 0x07, 0, 0, 0, 0x07, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x67, 0, 0, 0, 0x67, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0x02, 0xFF, 0xFF, 0xFF, 0x02]),
    (0x548, &[0xFF, 0xFF, 0xFF, 0x37, 0xFF, 0xFF, 0xFF, 0x37, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01, 0, 0xFF, 0xFF, 0x01, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x1F, 0, 0xFF, 0xFF, 0x1F, 0,
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x07, 0, 0xFF, 0xFF, 0x07, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x1F, 0, 0, 0, 0x1F, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0x07, 0, 0xFF, 0xFF, 0x07, 0]),
];

fn check(data: &[u8]) -> Result<()> {
    if data.len() == SIZE && data.u32(LENGTH.0)? == LENGTH.1 { return Ok(()) }
    bail!("This is not a save of Devil May Cry 4 Special Edition, or it is still encrypted.")
}

fn read(path: &Path) -> Result<(PathBuf, Vec<u8>)> {
    let file = if files::is_file(path) { path.to_path_buf() } else {
        files::entries(path)?.into_iter().find(|entry| entry.file && is_save(&entry.name)).map(|entry| entry.path)
            .ok_or_else(|| Error::new("No DevilMayCry4.DAT here: choose the decrypted save of the game."))?
    };
    let data = files::read(&file)?;
    check(&data)?;
    Ok((file, data))
}

fn has(data: &[u8], at: usize, wanted: &[u8]) -> Result<bool> {
    for (index, bits) in wanted.iter().enumerate() {
        if data.byte(at + index)? & bits != *bits { return Ok(false) }
    }
    Ok(true)
}

fn open(data: &mut [u8], at: usize, wanted: &[u8]) -> Result<()> {
    for (index, bits) in wanted.iter().enumerate() {
        let byte = data.byte(at + index)?;
        data.set(at + index, &[byte | bits])?;
    }
    Ok(())
}

impl Hero {
    fn complete(&self, data: &[u8]) -> Result<bool> {
        if !has(data, self.at + SKILLS, &self.skills)? { return Ok(false) }
        for (at, value) in self.more {
            if data.byte(self.at + at)? < *value { return Ok(false) }
        }
        Ok(true)
    }

    fn learn(&self, data: &mut [u8]) -> Result<()> {
        open(data, self.at + SKILLS, &self.skills)?;
        for (at, value) in UNLOCKS.iter().chain(self.more) {
            if data.byte(self.at + at)? < *value { data.set(self.at + at, &[*value])? }
        }
        Ok(())
    }
}

/// The missions of a mode that were played, and those with less than an S.
fn ranks(data: &[u8], story: usize, mode: usize) -> Result<(usize, Vec<usize>)> {
    let (mut played, mut low) = (0, Vec::new());
    for mission in 0..MISSIONS {
        let line = (mode * MISSIONS + mission) * 4;
        let at = RANKS[story].1 + line;
        let better = (1..=5).contains(&data.u32(at)?);
        if better || data.u32(TIMES[story] + line)? != 0 { played += 1 }
        if better { low.push(at) }
    }
    Ok((played, low))
}

fn sheet(data: &[u8]) -> Result<Value> {
    let mut fields = NUMBERS.iter().map(|number| number.show(data)).collect::<Result<Vec<_>>>()?;
    for (key, label, at, high) in LEVELS {
        let value = i64::from(data.byte(at)?);
        fields.push(labeled(field(key, value, "Levels", 0, high.max(value)), label));
    }
    for hero in &HEROES {
        let value = i64::from(data.u32(hero.at + COSTUME)?);
        fields.push(noted(labeled(field(&format!("Costume_{}", hero.id), value, "Costumes", 0, COSTUMES.max(value)), hero.name), if SUPER_HEROES.contains(&hero.id) { "0 is the first costume. 3 is the Super costume: its Devil Trigger never runs out, and it heals." } else { "0 is the first costume of the list." }));
    }
    let skills = HEROES.iter().map(|hero| Ok(toggle(hero.id, hero.name, hero.complete(data)?))).collect::<Result<Vec<_>>>()?;
    let mut best = Vec::new();
    for (story, (name, _, modes)) in RANKS.iter().enumerate() {
        for (mode, shown) in MODES.iter().enumerate().take(*modes) {
            let (played, low) = ranks(data, story, mode)?;
            if played > 0 { best.push(noted(toggle(format!("{story}-{mode}"), &format!("{name}: {shown}"), low.is_empty()), &format!("{played} missions done, {} at the best rank.", played - low.len()))) }
        }
    }
    let all = (0..ALL_MODES).map(|mode| data.u32(NEXT + mode * 4)).collect::<Result<Vec<_>>>()?.iter().all(|next| *next > MISSIONS as u32);
    let mut gallery = true;
    for (at, wanted) in &GALLERY { gallery &= has(data, *at, wanted)? }
    let mut panels = vec![panel("skills", "Every skill learned", skills, "Weapons, moves and their highest levels. The Proud Souls are not spent.")];
    if !best.is_empty() { panels.push(panel("ranks", "S rank on every mission done", best, "Only the missions you already played.")) }
    panels.push(panel("unlocks", "Unlocks", vec![toggle("missions", "Every mission in every mode (Nero and Dante)", all), toggle("gallery", "The whole gallery", gallery)], ""));
    let mut presets = Vec::new();
    let mut fill = |id: &str, name: &str, icon: &str, note: &str, wanted: &dyn Fn(&Number) -> bool| {
        let low: Map<String, Value> = NUMBERS.iter().filter(|number| wanted(number)).filter(|number| number.read(data).is_ok_and(|now| now < number.high)).map(|number| (number.key.into(), number.high.into())).collect();
        if !low.is_empty() { presets.push(preset(id, name, icon, note, json!({ "fields": low }))) }
    };
    fill("orbs", "All the orbs and souls", "soul", "9,999,999 Red Orbs, and 999,999 Proud Souls to spend for each character.", &|number| number.group != "Items" && !["Bars", "Game", "Shop"].contains(&number.group));
    fill("items", "Every star, orb and Holy Water", "bag", "As many as the game lets you carry.", &|number| number.group == "Items");
    let (vitality, trigger) = (data.f32(VITALITY)?, data.f32(0x7C)? as i64);
    let mut ready = Map::new();
    for id in SUPER_HEROES { ready.insert(format!("Costume_{id}"), SUPER.into()); }
    ready.extend([("Vitality".into(), FULL_BAR.into()), ("DevilTrigger".into(), 10_000.into())]);
    let every: Map<String, Value> = HEROES.iter().map(|hero| (hero.id.into(), 1.into())).collect();
    presets.push(preset("palace", "Ready for the Bloody Palace", "trophy", "The Super costumes, the longest bars and every skill. The 101 stages are played in a row, and the game gives the trophy at the end.",
        json!({ "fields": ready.clone(), "panels": { "skills": every } })));
    for (key, value) in [("GoldOrbs", 3), ("VitalS", 30), ("VitalM", 30), ("VitalL", 30), ("DevilS", 10), ("DevilL", 10), ("Holy", 30)] { ready.insert(key.into(), value.into()); }
    presets.push(preset("god", "Endless Devil Trigger that heals", "shield", "The nearest thing to a god mode: the Super costumes of Dante, Nero and Vergil, the longest bars and every star and orb. Nothing in this save stops the damage itself.", json!({ "fields": ready })));
    if data.u32(0x74)? + data.u32(0x70)? > 0 {
        presets.push(preset("shop", "Buy the Blue and Purple Orbs again", "coin", "The shop forgets the six Blue Orbs and the seven Purple Orbs you bought. The bars you have stay.", json!({ "fields": { "BlueOrbs": 0, "PurpleOrbs": 0 } })));
    }
    if vitality != FULL_BAR as f32 || trigger < 10_000 {
        presets.push(preset("bars", "Full bars", "heart", "The longest vitality and Devil Trigger bars of the game.", json!({ "fields": { "Vitality": FULL_BAR, "DevilTrigger": 10_000 } })));
    }
    presets.extend(tick_all("skills", "Every skill", "star", "The five characters, at the highest levels.", &panels, &["skills"]));
    presets.extend(tick_all("trophies", "Trophies: skills, missions and S ranks", "trophy", "Every skill, every mission, the gallery, and the S rank on the missions you did.", &panels, &["skills", "ranks", "unlocks"]));
    Ok(json!({ "id": "0", "file": "DevilMayCry4.DAT", "panelsName": "Skills and unlocks", "name": "Nero, Dante and the others", "place": "One save", "slot": 1, "fields": fields, "inventory": [], "canAdd": [], "separateCopies": [], "panels": panels, "places": [], "groups": [], "presets": presets, "warnings": [], "about": [] }))
}

pub fn inspect(path: &Path) -> Result {
    let (_, data) = read(path)?;
    Ok(json!({ "editor": "devil-may-cry-4", "characters": [sheet(&data)?] }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut data) = read(path)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        if let Some(number) = NUMBERS.iter().find(|number| number.key == key) {
            let label = if number.group.starts_with("Proud") { format!("Proud Souls of {}", number.label) } else { number.label.into() };
            let value = clamp(value, 0, number.high.max(number.read(&data)?), &label)?;
            if number.float { data.set(number.at, &(value as f32).to_le_bytes())? } else { data.put32(number.at, value)? }
            done.push(format!("{label} = {value}"));
        } else if let Some((_, label, at, high)) = LEVELS.iter().find(|level| level.0 == key) {
            let value = clamp(value, 0, (*high).max(data.byte(*at)?.into()), label)?;
            data.set(*at, &[value as u8])?;
            done.push(format!("{label} = {value}"));
        } else if let Some(hero) = key.strip_prefix("Costume_").and_then(|id| HEROES.iter().find(|hero| hero.id == id)) {
            let at = hero.at + COSTUME;
            let value = clamp(value, 0, COSTUMES.max(data.u32(at)?.into()), "Costume")?;
            data.put32(at, value)?;
            done.push(format!("Costume of {} = {value}", hero.name));
        } else {
            bail!("Unknown value {key}.");
        }
    }
    let panels = changes.key("panels");
    for (key, value) in each(panels, "skills") {
        let hero = HEROES.iter().find(|hero| hero.id == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        if on(value) { hero.learn(&mut data)?; done.push(format!("Every skill of {}", hero.name)) }
    }
    for (key, value) in each(panels, "ranks") {
        let (story, mode) = key.split_once('-').and_then(|(story, mode)| Some((story.parse::<usize>().ok()?, mode.parse::<usize>().ok()?)))
            .filter(|(story, mode)| RANKS.get(*story).is_some_and(|known| *mode < known.2)).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        if on(value) {
            for at in ranks(&data, story, mode)?.1 { data.put32(at, 0)? }
            done.push(format!("S rank on every mission done: {}, {}", RANKS[story].0, MODES[mode]));
        }
    }
    let unlocks = panels.key("unlocks");
    if on(unlocks.key("missions")) {
        for mode in 0..ALL_MODES { data.put32(NEXT + mode * 4, MISSIONS as i64 + 1)? }
        done.push("Every mission in every mode".into());
    }
    if on(unlocks.key("gallery")) {
        for (at, wanted) in &GALLERY { open(&mut data, *at, wanted)? }
        done.push("The whole gallery".into());
    }
    finish(&file, &data, |data| { check(data)?; sheet(data).map(|_| ()) }, done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbs_skills_and_ranks_change_and_the_rest_stays() {
        let mut data = vec![0; SIZE];
        data.put32(LENGTH.0, LENGTH.1.into()).unwrap();
        data.set(0x78, &10_000f32.to_le_bytes()).unwrap();
        // Two missions done in Son of Sparda: a B, then an S.
        let (time, rank) = (TIMES[0] + 2 * MISSIONS * 4, RANKS[0].1 + 2 * MISSIONS * 4);
        for (mission, value) in [2, 0].into_iter().enumerate() {
            data.set(time + mission * 4, &700f32.to_le_bytes()).unwrap();
            data.put32(rank + mission * 4, value).unwrap();
        }
        let folder = files::temporary_folder(&std::env::temp_dir(), "gte-dmc4-").unwrap();
        let file = folder.join("DevilMayCry4.DAT");
        std::fs::write(&file, &data).unwrap();
        let shown = inspect(&folder).unwrap();
        let ranks = shown["characters"][0]["panels"].as_array().unwrap().iter().find(|panel| panel["id"] == "ranks").unwrap()["entries"].as_array().unwrap().clone();
        assert_eq!((ranks.len(), ranks[0]["key"].text(), ranks[0]["note"].text()), (1, "0-2", "2 missions done, 1 at the best rank."));
        apply(&file, &json!({ "character": "0", "fields": { "RedOrbs": 777, "Vitality": 20_000, "Style0": 2, "Costume_lady": 1 }, "panels": { "skills": { "nero": 1 }, "ranks": { "0-2": 1 }, "unlocks": { "missions": 1 } } })).unwrap();
        let after = files::read(&file).unwrap();
        assert_eq!((after.u32(0x28).unwrap(), after.f32(0x78).unwrap(), after[0x1B4], after[0x3EC], after.u32(rank).unwrap()), (777, 20_000.0, 2, 1, 0));
        assert_eq!((&after[0x21C..0x223], &after[0x248..0x24B], after.u32(0x9C).unwrap()), (&HEROES[1].skills[..7], &[2, 2, 2][..], 21));
        let changed: Vec<usize> = (0..SIZE).filter(|at| data[*at] != after[*at]).collect();
        assert!(changed.iter().all(|at| [0x28..0x2C, 0x78..0x7C, 0x84..0xA0, 0x1B4..0x1B8, 0x204..0x24B, 0x3EC..0x3F0, rank..rank + 4].iter().any(|range| range.contains(at))));
        // The shop sells the orbs again. The "not a number" of 0.7.1 is shown as the full bar it is, and repaired.
        let preset = |id: &str| inspect(&file).unwrap()["characters"][0]["presets"].as_array().unwrap().iter().find(|preset| preset["id"] == id).cloned();
        assert!(preset("shop").is_none());
        apply(&file, &json!({ "character": "0", "fields": { "BlueOrbs": 6, "PurpleOrbs": 7 } })).unwrap();
        let mut old = files::read(&file).unwrap();
        old.set(VITALITY, &f32::NAN.to_le_bytes()).unwrap();
        std::fs::write(&file, old).unwrap();
        let shown = inspect(&file).unwrap()["characters"][0]["fields"].as_array().unwrap().iter().find(|field| field["key"] == "Vitality").unwrap()["value"].clone();
        assert_eq!((shown, preset("bars").unwrap()["changes"]["fields"]["Vitality"].clone(), preset("god").unwrap()["changes"]["fields"]["Costume_nero"].clone()), (json!(20_000), json!(20_000), json!(3)));
        assert!(preset("shop").is_some());
        apply(&file, &json!({ "character": "0", "fields": { "BlueOrbs": 0, "PurpleOrbs": 0, "Vitality": 20_000 } })).unwrap();
        let after = files::read(&file).unwrap();
        assert_eq!((after.f32(VITALITY).unwrap(), after.u32(0x74).unwrap(), after.u32(0x70).unwrap()), (20_000.0, 0, 0));
        data[LENGTH.0] = 0;
        std::fs::write(&file, &data).unwrap();
        assert!(inspect(&file).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
