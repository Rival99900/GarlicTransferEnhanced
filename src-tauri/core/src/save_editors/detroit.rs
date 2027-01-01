//! Detroit: Become Human (.qdsav): the extras, the flowcharts, the chapters and the checkpoint.
//!
//! GarlicTransfer Enhanced's own editor. A file is the size of its content, then a zlib
//! stream. Inside, each value of the story has its name in front of it; nothing moves, a
//! value is written over the old one. The places of the values are facts first written
//! down by BouncingElf10 and pancaje for the PC version; the extras, the points and the
//! flowcharts come from the saves of a tester.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const ID: &str = "detroit-become-human";
/// What stands right before a value, after one byte for its type.
const TAG: [u8; 4] = [0x2B, 0x09, 0x22, 0x90];
const FLAG: u8 = 0x2F;
const WHOLE: u8 = 0x5F;
const REAL: u8 = 0x7F;
/// From the end of the name to the tag.
const GAP: usize = 16;
const LONGEST_NAME: usize = 120;
const MOST_POINTS: i64 = 999_999;
const POINTS: &str = "iCurrency";
const BEST: i64 = 100;
const WIDEST: i64 = 300;
/// A node somebody saw, in a game before this one.
const SEEN: i64 = 1;
/// The files: the options hold the extras too.
const OPTIONS: &str = "Options.qdsav";
const CHARTS: &str = "Flowcharts.qdsav";
const CHECKPOINT: &str = "Checkpoint.qdsav";
/// What the game can hold, in the order of the save: (start of the names, title, one of them, the value of an open one)
const EXTRAS: [(&str, &str, &str, i64); 5] = [
    ("bMAGAZINE_", "Magazines", "Magazine", 1), ("GALLERY_", "Gallery", "Model", 2), ("ARTWORKS_", "Artworks", "Artwork", 2), ("MAKINGOF_", "Videos", "Video", 2), ("SOUNDTRACK_", "Soundtrack", "Track", 2),
];
/// (start of the names, chapter)
const CHAPTERS: [(&str, &str); 32] = [
    ("01C", "The Hostage"), ("01MA", "Shades of Color"), ("01KA", "A New Home"), ("01KB", "A New Home, upstairs"), ("01MB", "The Painter"), ("02C", "Partners"), ("02K", "Stormy Night"), ("02M", "Broken"),
    ("03C", "The Interrogation"), ("03K", "Fugitives"), ("03M", "From the Dead"), ("04C", "Waiting for Hank"), ("04K", "On the Run"), ("05M", "Jericho"), ("05C", "The Nest"), ("06MA", "Time to Decide"),
    ("05K", "Zlatko"), ("06CA", "Russian Roulette"), ("06MB", "Spare Parts"), ("06CB", "The Eden Club"), ("07K", "The Pirates' Cove"), ("08C", "The Bridge"), ("07M", "The Stratford Tower"), ("09C", "Public Enemy"),
    ("08K", "Midnight Train"), ("08M", "Capitol Park"), ("11C", "Meet Kamski"), ("10M", "Freedom March"), ("12C", "Last Chance, Connor"), ("02A", "Crossroads"), ("09M", "Night of the Soul"), ("04A", "Battle for Detroit"),
];
const LAST_CHAPTER: &str = "04A_";
/// The feelings between two people, as the story counts them: (name, label)
const BONDS: [(&str, &str); 10] = [
    ("GM 0000XRelationHankConnor", "Connor and Hank"), ("GM 0000XJaugeConnorAmanda", "Connor and Amanda"), ("GM 0000XJaugeConnorDeviance", "Connor: software instability"), ("GM 0000XJaugeKaraAliceRelation", "Kara and Alice"),
    ("GM 0000XJaugeKaraLutherRelation", "Kara and Luther"), ("GM 0000XJaugeMarkusNorthRelation", "Markus and North"), ("GM 0000XJaugeMarkusJoshRelation", "Markus and Josh"), ("GM 0000XJaugeMarkusSimonRelation", "Markus and Simon"),
    ("GM 0000XJaugeMarkusLeadership", "Markus: leadership"), ("GM 0000XPublicOpinion", "Public opinion"),
];
const DEVIANCE: &str = "GM 0000XJaugeConnorDeviance";
const AMANDA: &str = "GM 0000XJaugeConnorAmanda";
const PEOPLE: [&str; 16] = ["Kara", "Alice", "Luther", "Markus", "North", "Josh", "Simon", "Connor", "Hank", "John", "Jerry", "Mary", "Rose", "Carl", "FunFairKara", "FunFairAlice"];
const FATES: [&str; 4] = ["Dead", "Killed", "Arrested", "Reinitialized"];

#[derive(Clone, Copy)]
struct Scalar { kind: u8, at: usize }

struct Save { data: Vec<u8>, all: Vec<(String, Scalar)> }

impl Save {
    fn open(raw: &[u8]) -> Result<Self> {
        let wrong = || Error::new("This is not a save of Detroit: Become Human.");
        let size = raw.u32(0).map_err(|_| wrong())? as usize;
        let mut data = Vec::new();
        flate2::read::ZlibDecoder::new(&raw[4..]).take(size as u64 + 1).read_to_end(&mut data).map_err(|_| wrong())?;
        if data.len() != size { return Err(wrong()) }
        let mut all: Vec<(String, Scalar)> = Vec::new();
        let mut from = 0;
        while let Some(tag) = find(&data, &TAG, from) {
            from = tag + TAG.len();
            let (Some(end), Some(kind)) = (tag.checked_sub(GAP), tag.checked_sub(1).map(|at| data[at])) else { continue };
            let size = match kind { FLAG => 1, WHOLE | REAL => 4, _ => continue };
            if data.len() < from + size { continue }
            let name = (1..LONGEST_NAME.min(end.saturating_sub(3))).find(|size| data.u32(end - size - 4).is_ok_and(|found| found as usize == *size)).map(|size| &data[end - size..end]);
            if let Some(name) = name.filter(|name| name.iter().all(|byte| (32..127).contains(byte))) { all.push((String::from_utf8_lossy(name).into_owned(), Scalar { kind, at: from })) }
        }
        // Some names come twice. The first is the one the game reads, but for the last chapter.
        let mut seen = HashSet::new();
        all.retain(|one| one.0.starts_with(LAST_CHAPTER) || seen.insert(one.0.clone()));
        all.reverse();
        all.retain(|one| !one.0.starts_with(LAST_CHAPTER) || seen.insert(one.0.clone()));
        all.reverse();
        Ok(Self { data, all })
    }

    fn close(&self) -> Result<Vec<u8>> {
        let mut out = flate2::write::ZlibEncoder::new((self.data.len() as u32).to_le_bytes().to_vec(), flate2::Compression::best());
        out.write_all(&self.data)?;
        Ok(out.finish()?)
    }

    fn find(&self, name: &str) -> Option<Scalar> { self.all.iter().find(|one| one.0 == name).map(|one| one.1) }

    fn value(&self, one: Scalar) -> i64 {
        match one.kind { FLAG => self.data[one.at].into(), WHOLE => self.data.i32(one.at).map_or(0, i64::from), _ => self.data.f32(one.at).map_or(0, |value| value as i64) }
    }

    fn put(&mut self, one: Scalar, value: i64) -> Result<()> {
        match one.kind { FLAG => { self.data[one.at] = u8::from(value != 0); Ok(()) } WHOLE => self.data.put32(one.at, value), _ => self.data.set(one.at, &(value as f32).to_le_bytes()) }
    }

    /// The values whose name starts like this, with the rest of the name.
    fn named<'a>(&'a self, start: &'a str) -> impl Iterator<Item = (&'a str, &'a str, Scalar)> + 'a { self.all.iter().filter_map(move |(name, one)| name.strip_prefix(start).map(|rest| (name.as_str(), rest, *one))) }
}

fn saves(path: &Path) -> Result<Vec<PathBuf>> {
    let is_save = |name: &str| name.to_lowercase().ends_with(".qdsav") && name != "Touched.qdsav";
    let mut found = saves_under(path, &is_save, "No .qdsav file here: choose the folder of the save, Default-cv1-sv7 or Checkpoints-cv1-sv7.")?;
    // The extras, the flowcharts, the checkpoint, then the chapters.
    found.sort_by_key(|file| { let name = files::name_of(file); (![OPTIONS, CHARTS, CHECKPOINT].contains(&name.as_str()), name != OPTIONS, name != CHARTS, name) });
    Ok(found)
}

/// "connorDiesProtection" in words.
fn words(name: &str) -> String {
    let mut out = String::new();
    for letter in name.trim_start_matches("XJauge").chars() {
        if letter == '_' { out.push(' '); continue }
        let before = out.chars().last();
        if letter.is_ascii_uppercase() && before.is_some_and(|last| last.is_ascii_lowercase()) || letter.is_ascii_digit() && before.is_some_and(|last| last.is_ascii_alphabetic()) { out.push(' ') }
        out.push(letter);
    }
    let mut out = out.trim().to_string();
    if let Some(first) = out.get_mut(..1) { first.make_ascii_uppercase() }
    out
}

/// A choice of the story: "GM 0301KKaraSleptInCar" is one of Kara's.
fn story(name: &str) -> Option<(&'static str, String)> {
    let rest = name.strip_prefix("GM ")?;
    let whose = match rest.get(4..5) { _ if !rest.get(..4)?.bytes().all(|byte| byte.is_ascii_digit()) => "Others", Some("K") => "Kara", Some("C") => "Connor", Some("M") => "Markus", Some("A") => "The last chapters", _ => "Others" };
    Some((whose, words(if whose == "Others" { rest.trim_start_matches("0000X").trim_start_matches('b') } else { &rest[5..] })))
}

/// Somebody of the story is dead, or taken.
fn is_fate(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("GM ").and_then(|rest| rest.get(5..)) else { return false };
    FATES.iter().filter_map(|fate| rest.strip_suffix(fate)).any(|who| PEOPLE.contains(&who.trim_end_matches("Is")))
}

/// The menu has "i01K1" for the flowchart "01KA".
fn in_menu(code: &str) -> String {
    let (number, half) = code.split_at(3);
    format!("i{number}{}", match half { "A" => "1", "B" => "2", _ => "" })
}

fn extras(save: &Save, sheet: &mut Sheet) {
    sheet.name = "Extras and points".into();
    sheet.panels_name = "Extras";
    if let Some(one) = save.find(POINTS) { let now = save.value(one); sheet.fields.push(labeled(field("points", now, "Bonus points", 0, MOST_POINTS.max(now)), "Points to spend")); }
    for (start, title, one, open) in EXTRAS {
        let mut all: Vec<_> = save.named(start).filter_map(|(name, rest, value)| Some((rest.parse::<usize>().ok()?, name, save.value(value)))).collect();
        all.sort_by_key(|one| one.0);
        sheet.panels.push(panel(title, title, all.iter().enumerate().map(|(index, (_, name, now))| toggle(*name, &format!("{one} {}", index + 1), *now >= open)).collect(), ""));
    }
    let chapters = CHAPTERS.iter().filter_map(|(code, title)| {
        let name = in_menu(code);
        save.find(&name).map(|one| toggle(name, title, save.value(one) > 0))
    }).collect();
    sheet.panels.push(panel("chapters", "Chapters in the menu", chapters, "A chapter still needs its own save to be played."));
    let rich = sheet.below(&[("points", MOST_POINTS)]);
    sheet.button("money", "All the points", "coin", "999,999 points for the extras.", json!({ "fields": rich }));
    let off = sheet.unticked(&EXTRAS.map(|one| one.1));
    sheet.button("extras", "Every extra", "book", "Magazines, models, artworks, videos and music, without spending a point.", json!({ "panels": off }));
    let off = sheet.unticked(&["chapters"]);
    sheet.button("chapters", "Every chapter", "flag", "All of them show in the chapter menu.", json!({ "panels": off }));
}

fn charts(save: &Save, sheet: &mut Sheet) {
    sheet.name = "Flowcharts".into();
    sheet.panels_name = "Chapters";
    for (code, title) in CHAPTERS {
        let start = format!("{code}_");
        let entries: Vec<Value> = save.named(&start).map(|(name, rest, one)| toggle(name, &words(rest), save.value(one) > 0)).collect();
        if !entries.is_empty() { sheet.panels.push(panel(code, title, entries, "")) }
    }
    let off = sheet.unticked(&CHAPTERS.map(|one| one.0));
    sheet.button("charts", "Every node of every flowchart", "map", "As if you had seen all the paths before. Your own choices do not change. Not tried in the game yet.", json!({ "panels": off }));
}

fn chapter(save: &Save, sheet: &mut Sheet) {
    sheet.panels_name = "Story";
    for (name, label) in BONDS { if let Some(one) = save.find(name) { let now = save.value(one); sheet.fields.push(labeled(field(name, now, "Relationships", -WIDEST.max(-now), WIDEST.max(now)), label)); } }
    for whose in ["Kara", "Connor", "Markus", "The last chapters", "Others"] {
        let entries: Vec<Value> = save.all.iter().filter(|one| one.1.kind == FLAG).filter_map(|(name, one)| story(name).filter(|found| found.0 == whose).map(|(_, label)| toggle(name.as_str(), &label, save.value(*one) != 0))).collect();
        if !entries.is_empty() { sheet.panels.push(panel(whose, whose, entries, "What the story remembers. The next scenes read it when the chapter starts.")) }
    }
    let friends: Vec<(&str, i64)> = BONDS.iter().filter(|one| ![DEVIANCE, AMANDA].contains(&one.0)).map(|one| (one.0, BEST)).collect();
    let (friends, deviant) = (sheet.below(&friends), sheet.below(&[(DEVIANCE, BEST)]));
    sheet.button("bonds", "Everybody is your friend", "heart", "Hank, Alice, Luther, North, Josh, Simon, the public and Jericho at 100.", json!({ "fields": friends }));
    sheet.button("deviant", "Connor can become a deviant", "bolt", "Software instability at 100: the choice opens at the Crossroads.", json!({ "fields": deviant }));
    let machine: Map<String, Value> = [(DEVIANCE, -BEST), (AMANDA, BEST)].iter().filter(|(name, value)| sheet.fields.iter().any(|field| field["key"] == *name && field["value"] != *value)).map(|(name, value)| ((*name).to_string(), json!(value))).collect();
    if machine.len() == 2 || sheet.fields.iter().any(|one| one["key"] == DEVIANCE && one["value"].as_i64() > Some(-BEST)) { sheet.button("machine", "Connor stays a machine", "robot", "Software instability at -100, Amanda at 100.", json!({ "fields": machine })); }
    let fates: Map<String, Value> = ["Kara", "Connor", "Markus", "The last chapters", "Others"].iter().filter_map(|whose| {
        let all: Map<String, Value> = save.all.iter().filter(|(name, one)| one.kind == FLAG && save.value(*one) != 0 && is_fate(name) && story(name).is_some_and(|found| found.0 == *whose)).map(|one| (one.0.clone(), json!(0))).collect();
        (!all.is_empty()).then(|| ((*whose).to_string(), Value::Object(all)))
    }).collect();
    sheet.button("alive", "Everybody is alive and free", "shield", "Takes back every death and arrest of the people you play and of their friends.", json!({ "panels": fates }));
}

pub fn inspect(path: &Path) -> Result {
    let mut all = Vec::new();
    for file in saves(path)? {
        let save = Save::open(&files::read(&file)?)?;
        let name = files::name_of(&file);
        let mut sheet = Sheet { id: name.clone(), file: name.clone(), name: name.trim_end_matches(".qdsav").into(), place: "Chapter".into(), ..Sheet::default() };
        match name.as_str() {
            OPTIONS => { sheet.place = "Options.qdsav".into(); extras(&save, &mut sheet) }
            CHARTS => { sheet.place = format!("{} nodes seen", save.all.iter().filter(|one| CHAPTERS.iter().any(|chapter| one.0.starts_with(chapter.0)) && save.value(one.1) > 0).count()); charts(&save, &mut sheet) }
            _ => { if name == CHECKPOINT { sheet.name = "Last checkpoint".into(); sheet.place = "Where Continue starts".into() } chapter(&save, &mut sheet) }
        }
        all.push(sheet.json());
    }
    Ok(json!({ "editor": ID, "characters": all }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let found = saves(path)?;
    let file = if changes.key("character").text().is_empty() { found.into_iter().next().ok_or_else(|| Error::new("Nothing here."))? } else { character_file(found, changes)? };
    let mut save = Save::open(&files::read(&file)?)?;
    let (mut done, mut lines) = (Vec::new(), Vec::new());
    for (key, value) in each(changes, "fields") {
        let (name, label) = if key == "points" { (POINTS, "Points") } else { BONDS.iter().find(|one| one.0 == key).copied().ok_or_else(|| Error::new(format!("Unknown value {key}.")))? };
        let one = save.find(name).ok_or_else(|| Error::new(format!("{label} is not in this save.")))?;
        let now = save.value(one);
        let (lowest, most) = if key == "points" { (0, MOST_POINTS) } else { (-WIDEST, WIDEST) };
        let value = clamp(value, lowest.min(now), most.max(now), label)?;
        save.put(one, value)?;
        done.push(format!("{label} = {value}"));
    }
    for (title, all) in changes.key("panels").as_object().into_iter().flatten() {
        for (name, value) in all.as_object().into_iter().flatten() {
            let allowed = name.starts_with("GM ") || EXTRAS.iter().any(|one| one.1 == title && name.starts_with(one.0)) || title == "chapters" && name.starts_with('i') || name.starts_with(&format!("{title}_"));
            let (Some(one), true) = (save.find(name), allowed) else { bail!("{name} is not in this save.") };
            let open = EXTRAS.iter().find(|one| one.1 == title).map_or(SEEN, |one| one.3);
            // A node of this game, or a model already bought, keeps what it says.
            let now = save.value(one);
            save.put(one, if !on(value) { 0 } else if now >= open { now } else { open })?;
            let label = story(name).map(|one| one.1).or_else(|| CHAPTERS.iter().find(|one| in_menu(one.0) == *name).map(|one| one.1.into())).unwrap_or_else(|| words(name.trim_start_matches(&format!("{title}_"))));
            lines.push(format!("{label}: {}", yes(on(value))));
        }
    }
    counted(&mut done, "Story and extras", lines);
    if done.is_empty() { bail!("There is nothing to change.") }
    let count = save.all.len();
    let written = keep(&file, &save.close()?, |data| if Save::open(data)?.all.len() == count { Ok(()) } else { bail!("A value is missing.") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(folder: &Path, name: &str, all: &[(&str, u8, i64)]) {
        let mut data = vec![7, 0, 0, 0];
        for (name, kind, value) in all {
            let value = match *kind { FLAG => vec![*value as u8], REAL => (*value as f32).to_le_bytes().to_vec(), _ => (*value as i32).to_le_bytes().to_vec() };
            data.extend([&(name.len() as u32).to_le_bytes()[..], name.as_bytes(), &[0xA0, 1, 0, 0x20, 0xED, 0x51, 0xCC, 0xFE, 1, 0xEA, 0x40, 8, 0xFF, 0xFF, 0xFF, *kind], &TAG, &value].concat());
        }
        std::fs::write(folder.join(name), Save { data, all: Vec::new() }.close().unwrap()).unwrap();
    }

    #[test]
    fn the_story_the_flowcharts_and_the_extras_change() {
        let folder = tests_folder("detroit");
        std::fs::create_dir_all(folder.join("Chapters")).unwrap();
        write(&folder, OPTIONS, &[("bMAGAZINE_2", FLAG, 0), ("bMAGAZINE_1", FLAG, 1), ("GALLERY_0", WHOLE, 1), ("SOUNDTRACK_0", WHOLE, 2), (POINTS, WHOLE, 2500), ("i01K1", WHOLE, 0), ("i04A", WHOLE, 2), ("iSubtitlesLang", WHOLE, 1)]);
        write(&folder, CHARTS, &[("01C_onBalcony", WHOLE, 2), ("01C_danielJumps", WHOLE, 0), ("04A_KB_start", WHOLE, 0), ("01C_danielJumps", WHOLE, 0), ("04A_KB_start", WHOLE, 2)]);
        let bonds: Vec<(&str, u8, i64)> = BONDS.iter().map(|one| (one.0, REAL, -20)).collect();
        write(&folder.join("Chapters"), "0101 Hostage.qdsav", &[&bonds[..], &[("GM 0101CConnorKilled", FLAG, 1), ("GM 0000XKaraIsDead", FLAG, 1), ("GM 0002ALutherArrested", FLAG, 1), ("GM 0301MMarkusKilledAndroid", FLAG, 1), ("GM 0101CTookGun", FLAG, 0)]].concat());
        let all = || inspect(&folder).unwrap()["characters"].clone();
        let names: Vec<String> = crate::js::list(&all()).iter().map(|one| one["name"].string()).collect();
        assert_eq!(names, ["Extras and points", "Flowcharts", "0101 Hostage"]);
        for who in 0..3 {
            let one = all()[who].clone();
            for preset in crate::js::list(&one["presets"]).iter().filter(|preset| preset["id"] != "machine") { apply(&folder, &crate::js::merge(&preset["changes"], json!({ "character": one["id"] }))).unwrap(); }
        }
        let after = all();
        assert!(crate::js::list(&after).iter().all(|one| crate::js::list(&one["presets"]).iter().all(|preset| preset["id"] == "machine")), "{after}");
        let charts = Save::open(&std::fs::read(folder.join(CHARTS)).unwrap()).unwrap();
        assert_eq!(["01C_onBalcony", "01C_danielJumps", "04A_KB_start"].map(|name| charts.value(charts.find(name).unwrap())), [2, 1, 2], "a choice of this game stays");
        let story = Save::open(&std::fs::read(folder.join("Chapters/0101 Hostage.qdsav")).unwrap()).unwrap();
        assert_eq!(["GM 0101CConnorKilled", "GM 0000XKaraIsDead", "GM 0002ALutherArrested", "GM 0301MMarkusKilledAndroid", DEVIANCE, AMANDA].map(|name| story.value(story.find(name).unwrap())), [0, 0, 0, 1, 100, -20]);
        let extras = Save::open(&std::fs::read(folder.join(OPTIONS)).unwrap()).unwrap();
        assert_eq!(["bMAGAZINE_2", "GALLERY_0", POINTS, "i01K1", "iSubtitlesLang"].map(|name| extras.value(extras.find(name).unwrap())), [1, 2, MOST_POINTS, 1, 1]);
        assert!(apply(&folder, &json!({ "character": OPTIONS, "panels": { "chapters": { "bSomething": 1 } } })).is_err());
    }
}
