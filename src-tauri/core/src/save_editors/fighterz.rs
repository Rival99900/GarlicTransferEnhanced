//! Dragon Ball FighterZ (SYSTEM.DAT, PS4 save): the fighters of the story.
//!
//! GarlicTransfer Enhanced's own editor. Nobody had published this format: it
//! was read in a real save. The story keeps its eighteen fighters once for the
//! game in progress, then once for each chapter, with their level, their
//! experience and their health, and a checksum (CRC-32) covers the file.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const MAGIC: &[u8] = b"SYST";
/// The checksum, and the first byte it covers.
const SUM: (usize, usize) = (4, 16);
/// (three letters in the save, name)
const FIGHTERS: [(&str, &str); 18] = [
    ("GKS", "Goku (Super Saiyan)"), ("VGS", "Vegeta (Super Saiyan)"), ("PCN", "Piccolo"), ("GHU", "Gohan (Adult)"), ("KRN", "Krillin"), ("YMN", "Yamcha"), ("TNN", "Tien"), ("BUN", "Majin Buu"), ("GKB", "Goku (SSGSS)"),
    ("GTL", "Gotenks"), ("FRN", "Frieza"), ("CEN", "Cell"), ("GNN", "Captain Ginyu"), ("NPN", "Nappa"), ("AEN", "Android 18"), ("ASN", "Android 16"), ("TOZ", "Android 21"), ("VGB", "Vegeta (SSGSS)"),
];
const SIZE: usize = 52;
/// From the start of a fighter.
const LEVEL: usize = 32;
const EXPERIENCE: usize = 36;
const NOW: usize = 40;
const HEALTH: usize = 44;
const HERE: usize = 48;
/// Before the fighters of a chapter: its number, then its arc.
const CHAPTER: usize = 16;
const ARC: usize = 12;
const ARCS: [&str; 3] = ["Super Warrior Arc", "Enemy Warrior Arc", "Android 21 Arc"];
/// From the fighters of the game in progress to its skills: (number, level).
const SKILLS: usize = 0x55C;
const SKILL_LINES: usize = 300;
const BEST_SKILL: u32 = 3;
const TOP: i64 = 100;
const MOST_HEALTH: i64 = 999_999;

/// 5,000 at the first level, 400 more at each one.
const fn health(level: i64) -> i64 { 4_600 + 400 * level }

pub fn is_save(name: &str) -> bool { name.eq_ignore_ascii_case("system.dat") }

fn sum(data: &[u8]) -> u32 {
    let mut crc = flate2::Crc::new();
    crc.update(&data[SUM.1..]);
    crc.sum()
}

fn letters(code: &str) -> Vec<u8> { let mut bytes = utf16(code); bytes.extend([0, 0]); bytes }

/// The parties of the save: the first one is the game in progress.
fn parties(data: &[u8]) -> Vec<usize> {
    let codes: Vec<Vec<u8>> = FIGHTERS.iter().map(|fighter| letters(fighter.0)).collect();
    let (mut found, mut from) = (Vec::new(), 0x20);
    while let Some(at) = find(data, &codes[0], from) {
        from = at + 2;
        if codes.iter().enumerate().all(|(index, code)| data.get(at + index * SIZE..at + index * SIZE + code.len()) == Some(&code[..])) { found.push(at) }
    }
    found
}

fn check(data: &[u8]) -> Result<Vec<usize>> {
    if !data.starts_with(MAGIC) || data.len() < 0x1000 { bail!("This is not a save of Dragon Ball FighterZ (SYSTEM.DAT)."); }
    if data.u32(SUM.0)? != sum(data) { bail!("This save does not pass the check of the game: it was damaged, or changed by another tool."); }
    let found = parties(data);
    if found.is_empty() { bail!("This save has no story yet: play the first chapter in the game first."); }
    Ok(found)
}

fn read(path: &Path) -> Result<(PathBuf, Vec<u8>, Vec<usize>)> {
    let file = file_of(path, &is_save, "No SYSTEM.DAT here: choose the decrypted save of the game.")?;
    let data = files::read(&file)?;
    let found = check(&data)?;
    Ok((file, data, found))
}

/// (place, name) of a party that was played.
fn title(data: &[u8], index: usize, at: usize) -> Result<Option<(String, String)>> {
    if index == 0 { return Ok(Some(("Story in progress".into(), "Current party".into()))) }
    let chapter = data.u32(at - CHAPTER)?;
    let arc = usize::from(data.byte(at - ARC)?);
    // An arc has six chapters, one after the other.
    let arc = (index - 1) / 6 + usize::from(arc == 0);
    Ok((1..=6).contains(&chapter).then(|| (ARCS.get(arc).copied().unwrap_or("Story").to_string(), format!("Chapter {chapter}"))))
}

fn skills(data: &[u8], party: usize) -> Vec<(usize, u32, u32)> {
    // The group of each skill grows, and so does its number in the group.
    let (mut found, mut last) = (Vec::new(), 100);
    for line in 0..SKILL_LINES {
        let at = party + SKILLS + line * 8;
        let (Ok(id), Ok(level)) = (data.u32(at), data.u32(at + 4)) else { break };
        if id == 0 && level == 0 { continue }
        if id <= last || id > 1_699 || id % 100 > 20 || level > 9 { break }
        last = id;
        found.push((at + 4, id, level));
    }
    found
}

fn sheet(data: &[u8], index: usize, at: usize, name: (String, String), file: &str) -> Result<Sheet> {
    let mut sheet = Sheet { id: index.to_string(), file: file.into(), name: name.1, place: name.0, panels_name: "Party and skills", ..Sheet::default() };
    let (mut levels, mut god, mut here, mut everyone) = (Map::new(), Map::new(), Vec::new(), Map::new());
    for (which, (code, fighter)) in FIGHTERS.iter().enumerate() {
        let one = at + which * SIZE;
        for (key, label, place, high) in [("level", "Level", LEVEL, TOP), ("experience", "Experience", EXPERIENCE, 99_999_999), ("health", "Health", HEALTH, MOST_HEALTH)] {
            let value = i64::from(data.u32(one + place)?);
            sheet.fields.push(labeled(field(&format!("{code}_{key}"), value, fighter, if key == "experience" { 0 } else { 1.min(value) }, high.max(value)), label));
        }
        let (level, bar) = (i64::from(data.u32(one + LEVEL)?), i64::from(data.u32(one + HEALTH)?));
        if level < TOP { levels.insert(format!("{code}_level"), TOP.into()); }
        if bar < health(TOP) { levels.insert(format!("{code}_health"), health(TOP).into()); }
        if bar < MOST_HEALTH { god.insert(format!("{code}_health"), MOST_HEALTH.into()); }
        let on = data.byte(one + HERE)? == 1;
        if !on { everyone.insert(code.to_string(), 1.into()); }
        here.push(toggle(code, fighter, on));
    }
    sheet.panels.push(panel("party", "Fighters who joined you", here, "A fighter can also join later in the story, as usual."));
    sheet.button("levels", "Every fighter at level 100", "star", "Level 100, and the health that goes with it.", json!({ "fields": levels }));
    // After the levels, whose health is lower.
    sheet.button("god", "God mode for the story", "shield", "999,999 of health for the eighteen fighters, about twenty times a full bar. The fights of the other modes do not change.", json!({ "fields": god }));
    sheet.button("party", "The whole party", "helmet", "The eighteen fighters can be chosen in the story.", json!({ "panels": { "party": everyone } }));
    if index == 0 {
        let skills = skills(data, at);
        if !skills.is_empty() {
            let low = skills.iter().filter(|skill| skill.2 < BEST_SKILL).count();
            sheet.panels.push(panel("skills", "Skills of the story", vec![noted(toggle("best", "Every skill you found at its highest level", low == 0), &format!("{} of {} are at level {BEST_SKILL}.", skills.len() - low, skills.len()))], ""));
            let wanted = sheet.unticked(&["skills"]);
            sheet.button("skills", "Skills at their highest level", "sword", "Attack, defense, Ki and combo skills of the story, at level 3.", json!({ "panels": wanted }));
        }
    }
    Ok(sheet)
}

pub fn inspect(path: &Path) -> Result {
    let (file, data, found) = read(path)?;
    let name = files::name_of(&file);
    let mut characters = Vec::new();
    for (index, at) in found.iter().enumerate() {
        if let Some(title) = title(&data, index, *at)? { characters.push(sheet(&data, index, *at, title, &name)?.json()) }
    }
    Ok(json!({ "editor": "dragon-ball-fighterz", "characters": characters }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut data, found) = read(path)?;
    let at = changes.key("character").text().parse::<usize>().ok().and_then(|index| found.get(index)).copied().ok_or_else(|| Error::new("Unknown chapter."))?;
    let mut done = Vec::new();
    let who = |code: &str| FIGHTERS.iter().position(|fighter| fighter.0 == code).ok_or_else(|| Error::new(format!("Unknown fighter {code}.")));
    for (key, value) in each(changes, "fields") {
        let (code, what) = key.split_once('_').unwrap_or((key, ""));
        let index = who(code)?;
        let one = at + index * SIZE;
        let (place, label, low, high) = match what { "level" => (LEVEL, "level", 1, TOP), "experience" => (EXPERIENCE, "experience", 0, 99_999_999), "health" => (HEALTH, "health", 1, MOST_HEALTH), _ => bail!("Unknown value {key}.") };
        let now = i64::from(data.u32(one + place)?);
        let value = clamp(value, low.min(now), high.max(now), label)?;
        data.put32(one + place, value)?;
        if what == "health" { data.put32(one + NOW, value)?; }
        done.push(format!("{}: {label} = {value}", FIGHTERS[index].1));
    }
    let panels = changes.key("panels");
    for (code, value) in each(panels, "party") {
        let index = who(code)?;
        data.set(at + index * SIZE + HERE, &[u8::from(on(value))])?;
        done.push(format!("{} {}", FIGHTERS[index].1, if on(value) { "joined the party" } else { "left the party" }));
    }
    if each(panels, "skills").any(|(_, value)| on(value)) {
        let low: Vec<usize> = skills(&data, found[0]).into_iter().filter(|skill| skill.2 < BEST_SKILL).map(|skill| skill.0).collect();
        for at in &low { data.put32(*at, BEST_SKILL.into())?; }
        done.push(format!("{} skills at level {BEST_SKILL}", low.len()));
    }
    let sum = sum(&data);
    data.set(SUM.0, &sum.to_le_bytes())?;
    let written = keep(&file, &data, |data| if check(data)? == found { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made() -> Vec<u8> {
        let mut data = vec![0u8; 0x4000];
        data[..4].copy_from_slice(MAGIC);
        for (party, at) in [0x100usize, 0x1000, 0x2000].into_iter().enumerate() {
            for (index, (code, _)) in FIGHTERS.iter().enumerate() {
                let one = at + index * SIZE;
                data.set(one, &letters(code)).unwrap();
                for (place, value) in [(LEVEL, 2), (NOW, 0), (HEALTH, health(2)), (HERE, i64::from(index < 3))] { data.put32(one + place, value).unwrap(); }
            }
            // The second chapter was not played.
            if party == 1 { data.put32(at - CHAPTER, 1).unwrap(); data.put32(at - ARC, 1).unwrap(); }
        }
        for (line, (id, level)) in [(101, 1), (102, 3), (0, 0), (201, 2)].into_iter().enumerate() {
            data.put32(0x100 + SKILLS + line * 8, id).unwrap();
            data.put32(0x104 + SKILLS + line * 8, level).unwrap();
        }
        let sum = sum(&data);
        data.set(SUM.0, &sum.to_le_bytes()).unwrap();
        data
    }

    #[test]
    fn the_party_of_the_story_changes() {
        let folder = tests_folder("fighterz");
        std::fs::write(folder.join("SYSTEM.DAT"), made()).unwrap();
        let read = inspect(&folder).unwrap();
        let names: Vec<&str> = crate::js::list(&read["characters"]).iter().map(|one| one["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Current party", "Chapter 1"]);
        let presets = crate::js::list(&read["characters"][0]["presets"]).to_vec();
        for preset in &presets { apply(&folder, &crate::js::merge(&preset["changes"], json!({ "character": "0" }))).unwrap(); }
        let party = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((party["fields"][0]["value"].as_i64(), party["fields"][2]["value"].as_i64()), (Some(100), Some(MOST_HEALTH)), "god mode is after the levels");
        assert!(crate::js::list(&party["panels"]).iter().flat_map(|panel| crate::js::list(&panel["entries"])).all(|entry| entry["value"] == 1));
        let mut broken = made();
        broken[0x900] ^= 1;
        std::fs::write(folder.join("SYSTEM.DAT"), broken).unwrap();
        assert!(inspect(&folder).is_err());
    }
}
