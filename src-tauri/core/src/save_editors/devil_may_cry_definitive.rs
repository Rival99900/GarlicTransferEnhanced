//! DmC Devil May Cry: Definitive Edition (SAVE-00 for Dante, SAVE-DLC-00 for
//! Vergil's Downfall).
//!
//! GarlicTransfer Enhanced's own editor. The key was found by Rival99900 in his
//! own copy of the game. DMC5_PROFILE then names nearly everything it keeps:
//! the scores of the missions, the skills that are bought, and a list of named
//! values (the orbs, the items, the counters of the trophies).
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use blowfish::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use blowfish::BlowfishLE;
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const KEY: &[u8] = b"McUnXzck4KM36JjY3r6Q";
const NAME: &str = "dmc5_profile";
const HEAD: usize = 0x1c;
const SHA: usize = 4;
const SIZE: usize = 0x18;
const BLOCK: usize = 8;

const DIFFICULTIES: [&str; 8] = ["Human", "Devil Hunter", "Nephilim", "Son of Sparda", "Dante Must Die", "Heaven or Hell", "Hell and Hell", "Gods Must Die"];
/// The same missions twice: the usual mode, then the Hardcore mode.
const MODES: [&str; 2] = ["", "Hardcore, "];
const MISSION: usize = 33;
const SSS: i32 = 6;
/// (total, rank), (style points, rank), (seconds, rank), (completion, rank)
const BEST: [i32; 8] = [9_600_000, SSS, 150_000, SSS, 60, SSS, 100, SSS];
const FIRST_VALUE: &[u8] = b"GENERAL_TOTALGAMETIME\0";
/// The kinds of the named values.
const REAL: u8 = 0x16;
const LONG: [u8; 2] = [0x15, 0x17];

/// (names in the save, label, group, highest)
const NUMBERS: [(&[&str], &str, &str, i64); 15] = [
    (&["Orb_Red"], "Red Orbs", "Orbs", 99_999_999),
    (&["Orb_Gold", "Orb_Gold_Persistent"], "Gold Orbs", "Orbs", 99),
    (&["VitalStar_Small", "VitalStar_Small_Persistent"], "Small Vital Stars", "Items", 99),
    (&["VitalStar_Large", "VitalStar_Large_Persistent"], "Large Vital Stars", "Items", 99),
    (&["DevilTriggerStar_Small", "DevilTriggerStar_Small_Persistent"], "Small Devil Stars", "Items", 99),
    (&["DevilTriggerStar_Large", "DevilTriggerStar_Large_Persistent"], "Large Devil Stars", "Items", 99),
    (&["MAXHEALTH_PLAYER"], "Health bar", "Health and Devil Trigger", 1_000_000),
    (&["MAXTRIGGERPOINTS_PLAYER"], "Devil Trigger bar", "Health and Devil Trigger", 1_000_000),
    (&["MISSION_BP_HIGHESTCOMPLETION"], "Best level of the Bloody Palace", "Progress", 101),
    (&["KILLS_TOTAL"], "Enemies killed", "Progress", 9_999_999),
    (&["COMBAT_NUMBEROFPARRIES"], "Attacks parried", "Progress", 9_999_999),
    (&["STYLE_RANKAWARDED_SSS"], "SSS style ranks", "Progress", 9_999_999),
    (&["DEVILTRIGGER_ENEMIESKILLED"], "Enemies killed in Devil Trigger", "Progress", 9_999_999),
    (&["DEATHS_TOTAL"], "Deaths", "Progress", 9_999_999),
    (&["ITEMS_USED_TOTAL"], "Items used", "Progress", 9_999_999),
];
const ITEMS: [&str; 5] = ["Gold Orbs", "Small Vital Stars", "Large Vital Stars", "Small Devil Stars", "Large Devil Stars"];
const PERKS: [(&str, &str); 4] = [
    ("Perk_SuperDante", "Super Dante: the Devil Trigger never ends"), ("PerkVergil_SuperVergil", "Super Vergil: the Devil Trigger never ends"),
    ("Perk_ItemFinder", "Item Finder: what is hidden is shown"), ("Perk_OrbHarvester", "Orb Harvester: more Red Orbs"),
];

pub fn is_save(name: &str) -> bool { name.eq_ignore_ascii_case(NAME) }

/// What a finished save has: {"dante": {"skills": [name...], "found": [[name, kind, value]...]}, "vergil": …}
fn finished(vergil: bool) -> Value { table("dmc").0[if vergil { "vergil" } else { "dante" }].clone() }

fn cipher() -> BlowfishLE { BlowfishLE::new_from_slice(KEY).expect("the key has a good length") }

fn open(data: &[u8]) -> Result<Vec<u8>> {
    let wrong = || Error::new("This is not a save of DmC Devil May Cry: Definitive Edition.");
    let (mut clear, cipher) = (data.to_vec(), cipher());
    if clear.len() < HEAD || !clear.len().is_multiple_of(BLOCK) { return Err(wrong()) }
    // A file that is already in clear starts with its version, then a hash that fits.
    if !whole(&clear) { clear.as_chunks_mut::<BLOCK>().0.iter_mut().for_each(|block| cipher.decrypt_block(GenericArray::from_mut_slice(block))) }
    if !whole(&clear) { return Err(wrong()) }
    Ok(clear[HEAD..HEAD + clear.u32(SIZE)? as usize].to_vec())
}

fn whole(clear: &[u8]) -> bool {
    clear.u32(SIZE).ok().and_then(|size| clear.get(HEAD..HEAD.checked_add(size as usize)?)).is_some_and(|data| Sha1::digest(data)[..] == clear[SHA..SHA + 20])
}

fn close(body: &[u8]) -> Vec<u8> {
    let mut data = [&1u32.to_le_bytes()[..], &Sha1::digest(body), &(body.len() as u32).to_le_bytes(), body].concat();
    data.resize(data.len().next_multiple_of(BLOCK), 0);
    let cipher = cipher();
    data.as_chunks_mut::<BLOCK>().0.iter_mut().for_each(|block| cipher.encrypt_block(GenericArray::from_mut_slice(block)));
    data
}

/// A text and where it ends.
fn text_at(body: &[u8], at: usize) -> Result<(String, usize)> {
    let size = body.u32(at)? as usize;
    let text = body.get(at + 4..).and_then(|rest| rest.get(..size)).filter(|text| text.last() == Some(&0)).ok_or_else(|| Error::new("The names of this save cannot be read."))?;
    Ok((String::from_utf8_lossy(&text[..size - 1]).into_owned(), at + 4 + size))
}

fn text(name: &str) -> Vec<u8> { [&(name.len() as u32 + 1).to_le_bytes()[..], name.as_bytes(), &[0]].concat() }

struct Save {
    body: Vec<u8>,
    missions: usize,
    /// Where the size of the list of the skills is, and where the list ends.
    skills: (usize, usize), learnt: Vec<String>,
    /// Where the count of the named values is, where they end, and each one: (kind, place).
    values: (usize, usize), named: HashMap<String, (u8, usize)>,
}

impl Save {
    fn read(body: Vec<u8>) -> Result<Self> {
        let missions = body.u32(8)? as usize;
        if body.u32(4)? as usize != DIFFICULTIES.len() || !(1..=64).contains(&missions) { bail!("This profile is not one this editor knows.") }
        let after = 4 + MODES.len() * (4 + DIFFICULTIES.len() * (4 + MISSION * missions));
        // The Bloody Palace, one run more, and a number.
        let size_at = after + 4 + body.u32(after)? as usize * MISSION + MISSION + 4;
        let (mut at, mut learnt) = (size_at + 8, Vec::new());
        for _ in 0..body.u32(size_at + 4)? { let (name, next) = text_at(&body, at)?; learnt.push(name); at = next + 4; }
        if at != size_at + 4 + body.u32(size_at)? as usize { bail!("The skills of this save cannot be read.") }
        let skills = (size_at, at);
        let first = find(&body, FIRST_VALUE, at).filter(|first| *first >= 8).ok_or_else(|| Error::new("The values of this save cannot be read."))?;
        let count_at = first - 8;
        let (mut at, mut named) = (first - 4, HashMap::new());
        for _ in 0..body.u32(count_at)? {
            let (name, next) = text_at(&body, at)?;
            let kind = body.byte(next)?;
            named.insert(name, (kind, next + 1));
            at = next + 1 + if LONG.contains(&kind) { 8 } else { 4 };
        }
        if at > body.len() { bail!("This save ends too early.") }
        Ok(Self { missions, skills, learnt, values: (count_at, at), named, body })
    }

    fn get(&self, name: &str) -> Option<i64> {
        let (kind, at) = self.named.get(name)?;
        if *kind == REAL { self.body.f32(*at).ok().map(|value| value as i64) } else { self.body.i32(*at).ok().map(i64::from) }
    }

    fn set(&mut self, name: &str, value: i64) -> Result<()> {
        let Some((kind, at)) = self.named.get(name) else { return Ok(()) };
        if *kind == REAL { self.body.set(*at, &(value as f32).to_le_bytes()) } else { self.body.put32(*at, value) }
    }

    /// Puts bytes in, then reads the places again.
    fn insert(&mut self, at: usize, bytes: &[u8]) -> Result<()> {
        let mut body = std::mem::take(&mut self.body);
        body.splice(at..at, bytes.iter().copied());
        *self = Self::read(body)?;
        Ok(())
    }

    fn mission(&self, mode: usize, difficulty: usize, mission: usize) -> usize {
        4 + mode * (4 + DIFFICULTIES.len() * (4 + MISSION * self.missions)) + 4 + difficulty * (4 + MISSION * self.missions) + 4 + mission * MISSION
    }

    /// Each level of a mode, as (open, SSS everywhere).
    fn level(&self, mode: usize, difficulty: usize) -> (bool, bool) {
        let all = |good: &dyn Fn(usize) -> bool| (0..self.missions).all(|mission| good(self.mission(mode, difficulty, mission)));
        (all(&|at| self.body[at] != 0), all(&|at| self.body.i32(at + 5).unwrap_or(0) >= SSS))
    }

    /// (name, where its tick is)
    fn perks(&self) -> Vec<(&'static str, &'static str, usize)> {
        let list = &self.body[self.skills.1..self.values.0];
        PERKS.iter().filter_map(|(key, label)| {
            let name = text(key);
            // The name comes once in the shop, then with its tick.
            let (mut from, mut last) = (0, None);
            while let Some(at) = find(list, &name, from) { last = Some(at); from = at + name.len(); }
            let at = self.skills.1 + last? + name.len();
            (self.body.byte(at).ok()? <= 1).then_some((*key, *label, at))
        }).collect()
    }

    /// The names of `wanted` that are not learnt yet.
    fn unknown(&self, wanted: &Value) -> Vec<String> {
        crate::js::list(wanted).iter().map(|name| name.string()).filter(|name| !self.learnt.contains(name)).collect()
    }

    fn all_found(&self, found: &Value) -> bool {
        crate::js::list(found).iter().all(|one| self.get(one[0].text()).is_some_and(|value| value != 0))
    }
}

fn read(file: &Path) -> Result<Save> { Save::read(open(&files::read(file)?)?) }

fn saves(path: &Path) -> Result<Vec<PathBuf>> {
    saves_under(path, &is_save, "No DMC5_PROFILE here: choose the save SAVE-00 (Dante) or SAVE-DLC-00 (Vergil's Downfall) of the game.")
}

fn id_of(file: &Path) -> String {
    let folder = file.parent().map(files::name_of).unwrap_or_default();
    format!("{folder}/{}", files::name_of(file))
}

fn sheet(file: &Path, save: &Save) -> Value {
    let vergil = save.missions < 10;
    let mut sheet = Sheet { id: id_of(file), file: files::name_of(file), name: if vergil { "Vergil" } else { "Dante" }.into(), place: if vergil { "Vergil's Downfall" } else { "Story" }.into(), panels_name: "Missions and skills", ..Sheet::default() };
    for (names, label, group, high) in NUMBERS {
        let Some(now) = save.get(names[0]) else { continue };
        sheet.fields.push(labeled(field(names[0], now, group, 0, high.max(now)), label));
    }
    let finished = finished(vergil);
    let left = save.unknown(&finished["skills"]).len();
    sheet.panels.push(panel("skills", "Skills", vec![toggle("all", &format!("Every skill, at its highest level{}", if left > 0 { format!(" ({left} to learn)") } else { String::new() }), left == 0)], "Nothing is paid, and no upgrade point is used."));
    let perks: Vec<Value> = save.perks().iter().map(|(key, label, at)| toggle(key, label, save.body[*at] != 0)).collect();
    if !perks.is_empty() { sheet.panels.push(panel("perks", "Perks", perks, "The ones the shop sells. They can be turned off in the game.")) }
    let (mut open, mut best) = (Vec::new(), Vec::new());
    for (mode, prefix) in MODES.iter().enumerate() {
        for (difficulty, name) in DIFFICULTIES.iter().enumerate() {
            let (is_open, is_best) = save.level(mode, difficulty);
            open.push(toggle(format!("{mode}{difficulty}"), &format!("{prefix}{name}"), is_open));
            best.push(toggle(format!("{mode}{difficulty}"), &format!("{prefix}{name}"), is_best));
        }
    }
    sheet.panels.push(panel("open", "Missions to choose", open, "Every mission of the difficulty can be chosen in the menu."));
    sheet.panels.push(panel("best", "SSS rank on every mission", best, "The score, the style, the time and the completion. The game gives the trophies when you finish one more mission."));
    sheet.panels.push(panel("found", "Collectibles", vec![toggle("all", if vergil { "Every orb fragment and Lost Soul" } else { "Every key, Lost Soul and secret mission" }, save.all_found(&finished["found"]))], ""));
    let rich = sheet.below(&[("Orb_Red", 9_999_999)]);
    sheet.button("money", "Red Orbs", "gem", "9,999,999 Red Orbs to spend in the shop.", json!({ "fields": rich }));
    let items: Vec<(&str, i64)> = NUMBERS.iter().filter(|(_, label, ..)| ITEMS.contains(label)).map(|(names, ..)| (names[0], 99)).collect();
    let items = sheet.below(&items);
    sheet.button("items", "99 of each item", "flask", "The Gold Orbs, the Vital Stars and the Devil Stars. The game keeps more than its shop sells; not tried in the game yet.", json!({ "fields": items }));
    let god = sheet.below(&[("MAXHEALTH_PLAYER", 100_000), ("MAXTRIGGERPOINTS_PLAYER", 100_000)]);
    let perks: serde_json::Map<String, Value> = save.perks().iter().filter(|(key, _, at)| key.contains("Super") && save.body[*at] == 0).map(|(key, ..)| (key.to_string(), 1.into())).collect();
    sheet.button("god", "God mode", "shield", "A health bar a hundred times longer and a Devil Trigger that never ends. Not tried in the game yet: 1000 is the full bar of the game.", json!({ "fields": god, "panels": if perks.is_empty() { json!({}) } else { json!({ "perks": perks }) } }));
    for (id, name, icon, note, panels) in [
        ("skills", "Every skill", "sword", "Every move of every weapon.", &["skills"][..]), ("open", "Every mission and difficulty", "key", "The two hidden difficulties and the Hardcore mode too.", &["open"]),
        ("trophies", "Trophies: SSS everywhere", "trophy", "Every mission of every difficulty, with the best rank. Finish one mission after it for the trophies to come.", &["open", "best"]), ("found", "Every collectible", "star", "All that is hidden in the missions.", &["found"]),
    ] {
        let panels = sheet.unticked(panels);
        sheet.button(id, name, icon, note, json!({ "panels": panels }));
    }
    if let Some((_, at)) = save.named.get("GENERAL_TOTALGAMETIME") { if let Ok(time) = save.body.at(*at).map(f64::from_le_bytes) { sheet.about.push(json!(["Time played", hours(time as i64)])) } }
    sheet.json()
}

pub fn inspect(path: &Path) -> Result {
    let mut characters = Vec::new();
    for file in saves(path)? { characters.push(sheet(&file, &read(&file)?)) }
    Ok(json!({ "editor": "dmc-definitive-edition", "characters": characters }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let wanted = changes.key("character").text();
    let all = saves(path)?;
    let file = all.iter().find(|file| id_of(file) == wanted).or_else(|| all.first().filter(|_| wanted.is_empty())).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))?;
    let mut save = read(file)?;
    let finished = finished(save.missions < 10);
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        let Some((names, label, _, high)) = NUMBERS.iter().find(|number| number.0[0] == key) else { bail!("Unknown value {key}.") };
        let value = clamp(value, 0, (*high).max(save.get(key).unwrap_or(0)), label)?;
        for name in *names { save.set(name, value)? }
        done.push(format!("{label} = {value}"));
    }
    let panels = changes.key("panels");
    for (key, value) in each(panels, "perks") {
        let Some((_, label, at)) = save.perks().into_iter().find(|perk| perk.0 == key) else { bail!("Unknown perk {key}.") };
        save.body[at] = on(value).into();
        done.push(format!("{}: {}", label.split(':').next().unwrap_or(label), yes(on(value))));
    }
    for (kind, what) in [("open", "missions open"), ("best", "SSS on every mission")] {
        for (key, _) in each(panels, kind).filter(|(_, value)| on(value)) {
            let number = key.parse::<usize>().ok().filter(|number| number / 10 < MODES.len() && number % 10 < DIFFICULTIES.len()).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
            let (mode, difficulty) = (number / 10, number % 10);
            for mission in 0..save.missions {
                let at = save.mission(mode, difficulty, mission);
                save.body[at] = 1;
                if kind == "best" && save.body.i32(at + 5)? < SSS { for (index, value) in BEST.iter().enumerate() { save.body.put32(at + 1 + index * 4, i64::from(*value))? } }
            }
            done.push(format!("{}{}: {what}", MODES[mode], DIFFICULTIES[difficulty]));
        }
    }
    if on(panels.key("skills").key("all")) {
        let names = save.unknown(&finished["skills"]);
        let bytes: Vec<u8> = names.iter().flat_map(|name| [text(name), vec![0; 4]].concat()).collect();
        let (size_at, end) = save.skills;
        let (size, count) = (i64::from(save.body.u32(size_at)?), i64::from(save.body.u32(size_at + 4)?));
        save.body.put32(size_at, size + bytes.len() as i64)?;
        save.body.put32(size_at + 4, count + names.len() as i64)?;
        save.insert(end, &bytes)?;
        done.push(format!("Skills: {} learnt", names.len()));
    }
    if on(panels.key("found").key("all")) {
        let mut bytes = Vec::new();
        let mut new = 0;
        for one in crate::js::list(&finished["found"]) {
            let (name, value) = (one[0].text(), one[2].as_i64().unwrap_or(1));
            if save.named.contains_key(name) { if save.get(name) == Some(0) { save.set(name, value)? } } else {
                new += 1;
                bytes.extend([text(name), vec![one[1].as_u64().unwrap_or(0) as u8], (value as u32).to_le_bytes().to_vec()].concat());
            }
        }
        for (name, value) in [("COLLECTIBLES_LOSTSOULS", 80), ("LOSTSOUL", 80), ("COLLECTIBLES_MUNDUSKEYS_TOTAL", 21), ("COLLECTIBLES_MUNDUSDOORS_TOTAL", 21), ("SECRETMISSIONS_UNLOCKED_TOTAL", 21), ("SECRETMISSIONS_COMPLETED_TOTAL", 21)] {
            if save.missions >= 10 && save.get(name).is_some_and(|now| now < value) { save.set(name, value)? }
        }
        let (count_at, end) = save.values;
        let count = i64::from(save.body.u32(count_at)?) + new;
        save.body.put32(count_at, count)?;
        save.insert(end, &bytes)?;
        done.push("Every collectible found".into());
    }
    if done.is_empty() { bail!("There is nothing to change.") }
    let written = keep(file, &close(&save.body), |data| Save::read(open(data)?).map(|_| ()))?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: u8 = 0x14;

    /// A save at its start: one skill, a few values, two missions of Vergil.
    fn made(missions: u32) -> Vec<u8> {
        let mut body = 38u32.to_le_bytes().to_vec();
        let mission = |open: u8| [vec![open], [0i32, -1].repeat(4).iter().flat_map(|one| one.to_le_bytes()).collect()].concat();
        for _ in MODES {
            body.extend(8u32.to_le_bytes());
            for difficulty in 0..8 { body.extend(missions.to_le_bytes()); for _ in 0..missions { body.extend(mission(u8::from(difficulty == 0))) } }
        }
        body.extend(1u32.to_le_bytes());
        body.extend([mission(0), mission(0), vec![0; 4]].concat());
        let skill = [text("Dante_Rebellion_Drive"), vec![0; 4]].concat();
        body.extend([&(skill.len() as u32 + 4).to_le_bytes()[..], &1u32.to_le_bytes(), &skill, &[7; 24]].concat());
        body.extend([&3u32.to_le_bytes()[..], &text("Perk_SuperDante"), &3u32.to_le_bytes(), &text("Perk_SuperDante"), &[0], &[9; 12]].concat());
        let values: [(&str, u8, Vec<u8>); 5] = [
            ("GENERAL_TOTALGAMETIME", 0x17, 3661f64.to_le_bytes().to_vec()), ("Orb_Red", WHOLE, 50u32.to_le_bytes().to_vec()), ("MAXHEALTH_PLAYER", REAL, 500f32.to_le_bytes().to_vec()),
            ("COLLECTIBLES_LOSTSOULS", WHOLE, vec![0; 4]), ("Ch1_LS1", 0, vec![0; 4]),
        ];
        body.extend((values.len() as u32).to_le_bytes());
        for (name, kind, value) in values { body.extend([text(name), vec![kind], value].concat()) }
        body.extend([5; 10]);
        body
    }

    #[test]
    fn a_new_save_becomes_a_finished_one() {
        let folder = tests_folder("dmc");
        let file = folder.join("DMC5_PROFILE");
        std::fs::write(&file, close(&made(20))).unwrap();
        let one = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((one["name"].text(), one["fields"][0]["value"].as_i64(), one["about"][0][1].text()), ("Dante", Some(50), "1:01:01"));
        for preset in crate::js::list(&one["presets"]) { apply(&folder, &crate::js::merge(&preset["changes"], json!({ "character": one["id"] }))).unwrap(); }
        let after = inspect(&folder).unwrap()["characters"][0].clone();
        assert!(crate::js::list(&after["presets"]).is_empty(), "{}", after["presets"]);
        let save = read(&file).unwrap();
        assert_eq!((save.learnt.len(), save.get("SM21"), save.get("COLLECTIBLES_LOSTSOULS"), save.get("MAXHEALTH_PLAYER")), (79, Some(8), Some(80), Some(100_000)));
        assert!(save.body.ends_with(&[5; 10]));
        // A file that does not fit its hash is refused.
        let mut wrong = std::fs::read(&file).unwrap();
        wrong[40] ^= 1;
        std::fs::write(&file, wrong).unwrap();
        assert!(inspect(&folder).is_err());
    }
}
