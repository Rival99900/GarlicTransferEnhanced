//! Devil May Cry HD Collection: the three games (FILENAME.DAT on PS4; dmc1.sav,
//! dmc2.sav and dmc3.sav on PC), ten saves in each file.
//!
//! GarlicTransfer Enhanced's own editors. The places come from open-source work:
//! dmcsaveeditor by joaovitorbf and game-tools-collection by RyudoSynbios (MIT)
//! for the first game, the save patches of bucanero for the first and the second,
//! dmc3-save-converter by xaM9I4uk (MIT) and DDMK by serpentiem (zlib) for the
//! third. They were found again in real saves of the HD Collection.
use super::common::*;
use super::resident_evil_classics::{choice_field, chosen, finish, tick_all};
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const FILES: [&str; 4] = ["filename.dat", "dmc1.sav", "dmc2.sav", "dmc3.sav"];
const ORBS: i64 = 999_999;

pub fn is_save(name: &str) -> bool {
    FILES.iter().any(|file| name.eq_ignore_ascii_case(file))
}

/// Each game has its own file size: the PS4 gives the same name to all three.
const SIZES: [(usize, &str); 3] = [(24_420, "Devil May Cry"), (10_504, "Devil May Cry 2"), (18_992, "Devil May Cry 3")];

fn save_file(path: &Path, game: usize) -> Result<PathBuf> {
    if files::is_file(path) { return Ok(path.into()) }
    if !path.is_dir() { bail!("{} does not exist.", path.display()) }
    let found: Vec<_> = files::entries(path)?.into_iter().filter(|entry| entry.file && is_save(&entry.name)).collect();
    let right = found.iter().find(|entry| files::stat(&entry.path).is_some_and(|stat| stat.len() == SIZES[game].0 as u64));
    right.or(found.first()).map(|entry| entry.path.clone()).ok_or_else(|| Error::new("No FILENAME.DAT here: choose the decrypted save of the game."))
}

fn read(path: &Path, game: usize) -> Result<(PathBuf, Vec<u8>)> {
    let file = save_file(path, game)?;
    let data = files::read(&file)?;
    check_size(&data, game)?;
    Ok((file, data))
}

fn check_size(data: &[u8], game: usize) -> Result<()> {
    if data.len() == SIZES[game].0 { return Ok(()) }
    match SIZES.iter().find(|(size, _)| *size == data.len()) {
        Some((_, name)) => bail!("This is a save of {name}: open it with that editor."),
        None => bail!("This is not a save of {}, or it is still encrypted.", SIZES[game].1),
    }
}

/// A number of a save: where it is, how many bytes it has and its limits.
struct Line { key: &'static str, label: &'static str, group: &'static str, at: usize, bytes: usize, low: i64, high: i64, note: &'static str }

const fn line(key: &'static str, label: &'static str, group: &'static str, at: usize, bytes: usize, low: i64, high: i64, note: &'static str) -> Line {
    Line { key, label, group, at, bytes, low, high, note }
}

/// Frames: sixty in a second. Decimal numbers have 40 bytes here.
const TIME: usize = 60;
const FLOAT: usize = 40;

impl Line {
    fn read(&self, data: &[u8], base: usize) -> Result<i64> {
        let at = base + self.at;
        Ok(match self.bytes { 1 => data.byte(at)?.into(), 2 => data.u16(at)?.into(), FLOAT => data.f32(at)? as i64, TIME => i64::from(data.u32(at)?) / 60, _ => data.u32(at)?.into() })
    }

    fn write(&self, data: &mut [u8], base: usize, value: i64) -> Result<()> {
        let at = base + self.at;
        match self.bytes { 1 => data.set(at, &[value as u8]), 2 => data.put16(at, value), FLOAT => data.set(at, &(value as f32).to_le_bytes()), TIME => data.put32(at, value * 60), _ => data.put32(at, value) }
    }

    fn show(&self, data: &[u8], base: usize) -> Result<Value> {
        let value = self.read(data, base)?;
        let shown = if self.bytes == TIME { time_field(self.key, value, self.group) } else { field(self.key, value, self.group, self.low.min(value), self.high.max(value)) };
        let shown = labeled(shown, self.label);
        Ok(if self.note.is_empty() { shown } else { noted(shown, self.note) })
    }
}

fn show_all(lines: &[Line], data: &[u8], base: usize) -> Result<Vec<Value>> {
    lines.iter().map(|line| line.show(data, base)).collect()
}

/// Writes a number when its key is one of these lines.
fn edit(lines: &[Line], data: &mut [u8], base: usize, key: &str, value: &Value, done: &mut Vec<String>) -> Result<bool> {
    let Some(line) = lines.iter().find(|line| line.key == key) else { return Ok(false) };
    let now = line.read(data, base)?;
    let value = if line.bytes == TIME { clamp(value, 0, LONGEST.max(now), line.label)? } else { clamp(value, line.low.min(now), line.high.max(now), line.label)? };
    line.write(data, base, value)?;
    done.push(if line.bytes == TIME { format!("{} = {}", line.label, hours(value)) } else { format!("{} = {value}", line.label) });
    Ok(true)
}

fn filled(fields: &[Value], keys: &[(&str, i64)]) -> Map<String, Value> {
    keys.iter().filter(|(key, most)| fields.iter().any(|field| field["key"] == *key && field["value"].as_i64().is_some_and(|now| now < *most))).map(|(key, most)| ((*key).into(), (*most).into())).collect()
}

fn toggles(names: &[(usize, &str)], on: impl Fn(usize) -> Result<bool>) -> Result<Vec<Value>> {
    names.iter().map(|(key, name)| Ok(toggle(key, name, on(*key)?))).collect()
}

fn slot_of(changes: &Value, most: usize) -> Result<usize> {
    changes.key("character").text().parse::<usize>().ok().filter(|slot| *slot < most).ok_or_else(|| Error::new("Unknown slot."))
}

fn key_in(key: &str, names: &[(usize, &str)]) -> Result<usize> {
    key.parse::<usize>().ok().filter(|key| names.iter().any(|(at, _)| at == key)).ok_or_else(|| Error::new(format!("Unknown value {key}.")))
}

/// "Normal", "Hard"...: how many missions still have less than the best rank.
fn rank_line(key: usize, name: &str, ranks: &[u8], best: u8, better: impl Fn(u8) -> bool) -> Option<Value> {
    let done = ranks.iter().filter(|rank| **rank == best || better(**rank)).count();
    if done == 0 { return None }
    let low = ranks.iter().filter(|rank| better(**rank)).count();
    Some(noted(toggle(key, name, low == 0), &format!("{done} missions done, {} at the best rank.", done - low)))
}

// ── Devil May Cry ──

pub mod first {
    use super::*;

    const SLOT: usize = 0x970;
    const SLOTS: usize = 10;
    const SYSTEM: usize = SLOT * SLOTS;
    const UNLOCKED: usize = SYSTEM + 0x0B;
    const ITEMS: usize = 0x250;
    const COUNT: usize = 0x23B;
    const MOST_ITEMS: usize = 240;
    const CHARACTER: usize = 0x27;
    const DIFFICULTY: usize = 0x26;
    const MISSION: usize = 0x24;
    const STARS: i64 = 99;
    const CHARACTERS: [&str; 3] = ["Dante", "Legendary Dark Knight", "Super Dante"];
    const DIFFICULTIES: [&str; 4] = ["Easy Automatic", "Normal", "Hard", "Dante Must Die!"];
    const LEVELS: [u8; 4] = [2, 3, 5, 6];
    const RANKS: [(usize, &str); 3] = [(0x7BC, "Normal"), (0x7D3, "Hard"), (0x7EA, "Dante Must Die!")];
    const MISSIONS: usize = 23;

    const LINES: [Line; 14] = [
        line("RedOrbs", "Red Orbs", "Orbs", 0x634, 4, 0, ORBS, ""),
        line("YellowOrbs", "Yellow Orbs", "Orbs", 0x620, 2, 0, 999, "One more life each."),
        line("BlueFragments", "Blue Orb fragments", "Orbs", 0x638, 4, 0, 3, "Four make a Blue Orb."),
        line("Vitality", "Vitality bars", "Dante", 0x624, 1, 1, 30, "30 is the full bar."),
        line("DevilTrigger", "Devil Trigger bars", "Dante", 0x625, 1, 0, 10, "10 is the full bar."),
        line("PlayTime", "Play time", "Game", 0x2C, TIME, 0, LONGEST, ""),
        line("Saves", "Times saved", "Game", 0x20, 2, 0, 9999, ""),
        line("Cleared", "Times completed", "Game", 0x22, 2, 0, 99, ""),
        line("Retries", "Retries", "Game", 0x622, 2, 0, 9999, ""),
        line("Dull", "Combos: Dull", "Combos", 0x4D8, 4, 0, 99_999, ""),
        line("Cool", "Combos: Cool", "Combos", 0x4DC, 4, 0, 99_999, ""),
        line("Bravo", "Combos: Bravo", "Combos", 0x4E0, 4, 0, 99_999, ""),
        line("Absolute", "Combos: Absolute", "Combos", 0x4E4, 4, 0, 99_999, ""),
        line("Stylish", "Combos: Stylish", "Combos", 0x4E8, 4, 0, 99_999, ""),
    ];

    /// (byte and bit, name) after the start of the slot.
    const ALASTOR: [(usize, &str); 7] = [(0x62B * 8 + 4, "Stinger, level 1"), (0x62B * 8 + 3, "Stinger, level 2"), (0x62B * 8 + 5, "Round Trip"), (0x62B * 8 + 6, "Air Hike"), (0x62B * 8, "Air Raid"), (0x62B * 8 + 2, "Vortex, level 1"), (0x62B * 8 + 1, "Vortex, level 2")];
    const IFRIT: [(usize, &str); 7] = [(0x62A * 8 + 6, "Magma Drive"), (0x62A * 8 + 5, "Kick 13, level 1"), (0x62A * 8 + 4, "Kick 13, level 2"), (0x62A * 8 + 7, "Rolling Blaze"), (0x62A * 8 + 3, "Meteor, level 1"), (0x62A * 8 + 2, "Meteor, level 2"), (0x62A * 8 + 1, "Inferno")];
    const SECRETS: [(usize, &str); 12] = [(0x33 * 8 + 6, "Secret mission 1"), (0x33 * 8 + 5, "Secret mission 2"), (0x33 * 8 + 4, "Secret mission 3"), (0x33 * 8 + 3, "Secret mission 4"), (0x33 * 8 + 2, "Secret mission 5"), (0x32 * 8 + 4, "Secret mission 6"),
        (0x32 * 8 + 3, "Secret mission 7"), (0x32 * 8 + 5, "Secret mission 8"), (0x32 * 8 + 6, "Secret mission 9"), (0x33 * 8 + 1, "Secret mission 10"), (0x33 * 8, "Secret mission 11"), (0x32 * 8 + 7, "Secret mission 12")];
    const BITS: [(&str, &str, &[(usize, &str)]); 3] = [("alastor", "Alastor skills", &ALASTOR), ("ifrit", "Ifrit skills", &IFRIT), ("secrets", "Secret missions", &SECRETS)];
    /// (name, pages in its file)
    const ENEMIES: [(&str, u32); 20] = [("Marionette", 7), ("Bloody Mari", 7), ("Sin Scissors", 7), ("Sin Scythe", 12), ("Death Scissors", 9), ("Death Scythe", 7), ("Shadow", 8), ("Beelzebub", 6), ("Phantom", 7), ("Kyklops", 3), ("Nelo Angelo", 8), ("Blade", 10), ("Griffon", 9), ("Sargasso", 2), ("Nobody", 8), ("Fetish", 5), ("Frost", 10), ("Nightmare", 14), ("Plasma", 7), ("Mundus", 1)];
    const FILES_AT: usize = 0x6BC;

    const WEAPONS: &str = "Weapons";
    const STAR: &str = "Items";
    const KEY: &str = "Key items";
    /// (kind and number, name, category)
    const NAMES: [(u16, &str, &str); 37] = [
        (0x000, "Handgun", WEAPONS), (0x001, "Shotgun", WEAPONS), (0x002, "Needlegun", WEAPONS), (0x003, "Grenadegun", WEAPONS), (0x004, "Nightmare-β", WEAPONS), (0x005, "Force Edge", WEAPONS), (0x006, "Alastor", WEAPONS), (0x007, "Ifrit", WEAPONS), (0x008, "Sparda", WEAPONS), (0x009, "Yamato", WEAPONS),
        (0x20A, "Vital Star", STAR), (0x20B, "Devil Star", STAR), (0x20C, "Untouchable", STAR), (0x20D, "Holy Water", STAR),
        (0x100, "Bangle of Time", KEY), (0x101, "Luminite", KEY), (0x20E, "Rusty Key", KEY), (0x20F, "Staff of Hermes", KEY), (0x210, "Amulet", KEY), (0x211, "Emblem Shield", KEY), (0x400, "Staff of Judgment", KEY), (0x401, "Death Sentence", KEY), (0x402, "Death Sentence", KEY), (0x403, "Melancholy Soul", KEY), (0x404, "Trident", KEY),
        (0x405, "Guiding Light", KEY), (0x406, "Pride of Lion", KEY), (0x502, "Sign of Chastity", KEY), (0x505, "Chalice", KEY), (0x506, "Pair of Lances", KEY), (0x507, "Wheel of Destiny", KEY), (0x601, "Philosopher's Egg", KEY), (0x602, "Elixir", KEY), (0x603, "Quicksilver", KEY), (0x604, "Philosopher's Stone", KEY), (0x606, "Perfect Amulet", KEY), (0x501, "Knight Portrait", KEY),
    ];

    fn used(data: &[u8], slot: usize) -> bool { data.u32(slot * SLOT).is_ok_and(|mark| mark == 1) }
    fn bit(data: &[u8], base: usize, bit: usize) -> Result<bool> { Ok(data.byte(base + bit / 8)? >> (bit % 8) & 1 == 1) }

    fn put_bit(data: &mut [u8], base: usize, bit: usize, on: bool) -> Result<()> {
        let (at, mask) = (base + bit / 8, 1 << (bit % 8));
        let byte = data.byte(at)?;
        data.set(at, &[if on { byte | mask } else { byte & !mask }])
    }

    /// The bytes of the slot added together, after the sum itself.
    fn sum(data: &[u8], at: usize, end: usize) -> u32 { data[at..end].iter().map(|byte| u32::from(*byte)).sum() }

    fn seal(data: &mut [u8], slot: usize) -> Result<()> {
        let base = slot * SLOT;
        data.put32(base + 8, sum(data, base + 0x10, base + SLOT).into())?;
        data.put32(SYSTEM, sum(data, SYSTEM + 4, data.len()).into())
    }

    fn items(data: &[u8], base: usize) -> Result<Vec<Value>> {
        (0..usize::from(data.byte(base + COUNT)?).min(MOST_ITEMS)).map(|line| {
            let at = base + ITEMS + line * 4;
            let (id, count) = (u16::from(data.byte(at)?) << 8 | u16::from(data.byte(at + 1)?), i64::from(data.u16(at + 2)?));
            let known = NAMES.iter().find(|name| name.0 == id);
            let category = known.map_or(KEY, |name| name.2);
            Ok(json!({ "ref": line.to_string(), "id": id, "name": known.map_or_else(|| format!("Item {id}"), |name| name.1.into()), "category": category, "quantity": if category == STAR { count } else { 1 }, "max": STARS.max(count), "editable": category == STAR, "stack": category == STAR, "worn": false, "removable": false, "movable": false, "replaceable": false }))
        }).collect()
    }

    fn sheet(data: &[u8], slot: usize) -> Result<Value> {
        let base = slot * SLOT;
        let mut fields = show_all(&LINES, data, base)?;
        let (character, difficulty) = (usize::from(data.byte(base + CHARACTER)?), data.byte(base + DIFFICULTY)?);
        fields.push(noted(choice_field("Character", "Character", "Game", &CHARACTERS, Some(character).filter(|at| *at < 3), character as u32), "Tick \"Every character\" first for the last two."));
        fields.push(choice_field("Difficulty", "Difficulty", "Game", &DIFFICULTIES, LEVELS.iter().position(|level| *level == difficulty), difficulty.into()));
        let items = items(data, base)?;
        let mut panels = BITS.iter().map(|(id, title, names)| Ok(panel(id, title, toggles(names, |at| bit(data, base, at))?, ""))).collect::<Result<Vec<_>>>()?;
        let ranks: Vec<Value> = RANKS.iter().filter_map(|(at, name)| rank_line(*at, name, data.get(base + at..base + at + MISSIONS)?, 0, |rank| (1..=4).contains(&rank))).collect();
        if !ranks.is_empty() { panels.push(panel("ranks", "S rank on every mission done", ranks, "Only the missions you already played.")) }
        panels.push(panel("enemies", "Enemy files", ENEMIES.iter().enumerate().map(|(index, (name, pages))| { let all = (1u32 << pages) - 1; Ok(toggle(index, name, data.u32(base + FILES_AT + index * 4)? & all == all)) }).collect::<Result<_>>()?, "Every page of the file."));
        panels.push(panel("unlocks", "For the whole file", vec![toggle("all", "Every character and difficulty", data.byte(UNLOCKED)? & 0xF5 >= 0xF1)], "Shown on the new game screen of the ten saves."));
        let mut presets = Vec::new();
        let orbs = filled(&fields, &[("RedOrbs", ORBS), ("YellowOrbs", 999)]);
        if !orbs.is_empty() { presets.push(preset("orbs", "All the orbs", "soul", "999,999 Red Orbs and 999 Yellow Orbs.", json!({ "fields": orbs }))) }
        let bars = filled(&fields, &[("Vitality", 30), ("DevilTrigger", 10)]);
        if !bars.is_empty() { presets.push(preset("bars", "Full bars", "heart", "The longest vitality and Devil Trigger bars.", json!({ "fields": bars }))) }
        let missing: Vec<Value> = NAMES.iter().filter(|name| name.2 == STAR).filter(|name| !items.iter().any(|item| item["id"] == name.0)).map(|name| json!({ "id": name.0, "name": name.1, "category": STAR, "quantity": STARS })).collect();
        let low: Map<String, Value> = items.iter().filter(|item| item["editable"] == true && item["quantity"].as_i64().is_some_and(|now| now < STARS)).map(|item| (item["ref"].string(), STARS.into())).collect();
        if !missing.is_empty() || !low.is_empty() { presets.push(preset("stars", "99 of every star", "bag", "Vital Star, Devil Star, Untouchable and Holy Water.", json!({ "quantities": low, "add": missing }))) }
        let arms: Vec<Value> = NAMES.iter().filter(|name| name.2 == WEAPONS && offered(character, name.0)).filter(|name| !items.iter().any(|item| item["id"] == name.0)).map(|name| json!({ "id": name.0, "name": name.1, "category": WEAPONS, "quantity": 1 })).collect();
        if !arms.is_empty() { presets.push(preset("weapons", "Every weapon", "sword", "The ones Dante can hold without a crash.", json!({ "add": arms }))) }
        presets.extend(tick_all("skills", "Every skill", "star", "Alastor and Ifrit.", &panels, &["alastor", "ifrit"]));
        presets.extend(tick_all("trophies", "Trophies: secrets, files and S ranks", "trophy", "The secret missions, the enemy files, and the S rank on the missions you did.", &panels, &["secrets", "enemies", "ranks", "unlocks"]));
        let mission = data.byte(base + MISSION)?;
        Ok(json!({ "id": slot.to_string(), "file": "FILENAME.DAT", "name": CHARACTERS.get(character).copied().unwrap_or("Dante"), "place": format!("Slot {}", slot + 1), "slot": slot + 1, "fields": fields, "inventory": items, "canAdd": [WEAPONS, STAR], "separateCopies": [WEAPONS], "panels": panels, "places": [], "groups": [], "presets": presets, "warnings": [],
            "about": [["Mission", if mission == 0 { "Prologue".into() } else { mission.to_string() }], ["Difficulty", LEVELS.iter().position(|level| *level == difficulty).map_or("Unknown", |at| DIFFICULTIES[at])]] }))
    }

    /// Yamato and Sparda belong to the other characters: in Dante's hands the game can stop.
    fn offered(character: usize, id: u16) -> bool { !matches!(id, 0x008 | 0x009) || character == 1 && id == 0x009 }

    pub fn inspect(path: &Path) -> Result {
        let (_, data) = read(path, 0)?;
        let characters = (0..SLOTS).filter(|slot| used(&data, *slot)).map(|slot| sheet(&data, slot)).collect::<Result<Vec<_>>>()?;
        if characters.is_empty() { bail!("Every slot of this save is empty.") }
        Ok(json!({ "editor": "devil-may-cry-1", "characters": characters }))
    }

    pub fn catalog() -> Value {
        let list = |category: &str| -> Value { NAMES.iter().filter(|name| name.2 == category && offered(0, name.0)).map(|name| offer(name.0, name.1, 0, false)).collect() };
        json!({ WEAPONS: list(WEAPONS), STAR: list(STAR) })
    }

    pub fn apply(path: &Path, changes: &Value) -> Result {
        let (file, mut data) = read(path, 0)?;
        let slot = slot_of(changes, SLOTS)?;
        if !used(&data, slot) { bail!("This slot is empty.") }
        let (base, mut done) = (slot * SLOT, Vec::new());
        for (key, value) in each(changes, "fields") {
            if edit(&LINES, &mut data, base, key, value, &mut done)? { continue }
            match key {
                "Character" => if let Some(at) = chosen(value, &CHARACTERS, "Character", &mut done)? { data.set(base + CHARACTER, &[at as u8])? },
                "Difficulty" => if let Some(at) = chosen(value, &DIFFICULTIES, "Difficulty", &mut done)? { data.set(base + DIFFICULTY, &[LEVELS[at]])? },
                _ => bail!("Unknown value {key}."),
            }
        }
        let count = usize::from(data.byte(base + COUNT)?);
        for (at, quantity) in each(changes, "quantities") {
            let line = at.parse::<usize>().ok().filter(|line| *line < count).ok_or_else(|| Error::new("This item is no longer in the inventory."))?;
            let shown = items(&data, base)?.swap_remove(line);
            if shown["editable"] != true { bail!("The quantity of {} cannot change.", shown["name"].text()) }
            let value = clamp(quantity, 1, shown["max"].as_i64().unwrap_or(STARS), shown["name"].text())?;
            data.put16(base + ITEMS + line * 4 + 2, value)?;
            done.push(format!("{} x{value}", shown["name"].text()));
        }
        for change in list(changes, "add") {
            let id = id(change.key("id"))?;
            let (id, name, category) = NAMES.iter().find(|name| u32::from(name.0) == id && name.2 != KEY).ok_or_else(|| Error::new(format!("Unknown item {id}.")))?;
            let quantity = if *category == STAR { clamp_or(change.key("quantity"), 1, 1, STARS, "Quantity")? } else { 1 };
            let count = usize::from(data.byte(base + COUNT)?);
            let held = items(&data, base)?.iter().position(|item| item["id"] == *id);
            let line = held.unwrap_or(count);
            if line >= MOST_ITEMS { bail!("The bag is full.") }
            let at = base + ITEMS + line * 4;
            let quantity = if held.is_some() && *category == STAR { more(data.u16(at + 2)?.into(), quantity).min(STARS) } else { quantity };
            data.set(at, &[(id >> 8) as u8, *id as u8])?;
            data.put16(at + 2, quantity)?;
            if held.is_none() { data.set(base + COUNT, &[count as u8 + 1])? }
            done.push(added(name, (*category == STAR).then_some(quantity), 1));
        }
        let panels = changes.key("panels");
        for (id, title, names) in BITS {
            let mut changed = 0;
            for (key, value) in each(panels, id) { put_bit(&mut data, base, key_in(key, names)?, on(value))?; changed += 1 }
            if changed > 0 { done.push(format!("{title}: {changed} changed")) }
        }
        for (key, value) in each(panels, "ranks") {
            let at = key_in(key, &RANKS)?;
            if on(value) {
                for mission in base + at..base + at + MISSIONS { if (1..=4).contains(&data.byte(mission)?) { data.set(mission, &[0])? } }
                done.push("S rank on every mission done".into());
            }
        }
        for (key, value) in each(panels, "enemies") {
            let index = key.parse::<usize>().ok().filter(|index| *index < ENEMIES.len()).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
            let at = base + FILES_AT + index * 4;
            let now = data.u32(at)?;
            data.put32(at, if on(value) { now | ((1 << ENEMIES[index].1) - 1) } else { 0 }.into())?;
            done.push(format!("File of {}: {}", ENEMIES[index].0, yes(on(value))));
        }
        if on(panels.key("unlocks").key("all")) {
            let now = data.byte(UNLOCKED)?;
            data.set(UNLOCKED, &[now | 0xF5])?;
            done.push("Every character and difficulty".into());
        }
        seal(&mut data, slot)?;
        finish(&file, &data, |data| { check_size(data, 0)?; sheet(data, slot).map(|_| ()) }, done)
    }
}

// ── Devil May Cry 2 ──

pub mod second {
    use super::*;

    const SLOT: usize = 0x200;
    const EACH: usize = 10;
    const FIRST: [usize; 2] = [0x100, 0x1500];
    const HEROES: [&str; 2] = ["Dante", "Lucia"];
    const UNLOCKED: usize = 0x65;
    const ALL_UNLOCKED: [u8; 3] = [1, 7, 7];
    const STAGES: usize = 0x20;
    /// 7: the three difficulties; then the missions each one has.
    const ALL_STAGES: [[u8; 4]; 2] = [[0x07, 0x11, 0x11, 0x11], [0x07, 0x0C, 0x0C, 0x0C]];
    const RANKS: [(usize, &str); 4] = [(0xB0, "Normal"), (0xC2, "Hard"), (0xD4, "Dante Must Die"), (0xE6, "Other modes")];
    const MISSIONS: usize = 18;
    const MISSION: usize = 0x16;

    const LINES: [Line; 8] = [
        line("RedOrbs", "Red Orbs", "Orbs", 0x1C, 4, 0, ORBS, ""),
        line("GoldOrbs", "Gold Orbs", "Orbs", 0x51, 1, 0, 99, "One more life each."),
        line("Shop1", "Shop item 1", "Items", 0x57, 1, 0, 10, "The save has no name for these five: they are in the order of the shop. 10 is the most the game sells."),
        line("Shop2", "Shop item 2", "Items", 0x58, 1, 0, 30, ""),
        line("Shop3", "Shop item 3", "Items", 0x59, 1, 0, 10, ""),
        line("Shop4", "Shop item 4", "Items", 0x5A, 1, 0, 30, ""),
        line("Shop5", "Shop item 5", "Items", 0x5B, 1, 0, 10, ""),
        line("PlayTime", "Play time", "Game", 0x18, TIME, 0, LONGEST, ""),
    ];

    fn base_of(slot: usize) -> usize { FIRST[slot / EACH] + slot % EACH * SLOT }

    /// A save has a date.
    fn used(data: &[u8], slot: usize) -> bool { data.u16(base_of(slot) + 8).is_ok_and(|year| (2000..2200).contains(&year)) }

    fn sheet(data: &[u8], slot: usize) -> Result<Value> {
        let (base, hero) = (base_of(slot), slot / EACH);
        let fields = show_all(&LINES, data, base)?;
        let stages = &ALL_STAGES[hero];
        let open = data.at::<4>(base + STAGES)?.iter().zip(stages).all(|(now, all)| now >= all);
        let ranks: Vec<Value> = RANKS.iter().filter_map(|(at, name)| rank_line(*at, name, data.get(base + at..base + at + MISSIONS)?, 1, |rank| (2..=5).contains(&rank))).collect();
        let mut panels = Vec::new();
        if !ranks.is_empty() { panels.push(panel("ranks", "S rank on every mission done", ranks, "Only the missions you already played.")) }
        panels.push(panel("unlocks", "Unlocks", vec![toggle("stages", "Every mission in the three difficulties", open), toggle("all", "Every character and difficulty, for the whole file", data.at::<3>(UNLOCKED)?.iter().zip(ALL_UNLOCKED).all(|(now, all)| *now >= all))], ""));
        let mut presets = Vec::new();
        let orbs = filled(&fields, &[("RedOrbs", ORBS), ("GoldOrbs", 99)]);
        if !orbs.is_empty() { presets.push(preset("orbs", "All the orbs", "soul", "999,999 Red Orbs and 99 Gold Orbs.", json!({ "fields": orbs }))) }
        let shop = filled(&fields, &[("Shop1", 10), ("Shop2", 30), ("Shop3", 10), ("Shop4", 30), ("Shop5", 10)]);
        if !shop.is_empty() { presets.push(preset("shop", "Fill the items of the shop", "bag", "The most the game lets you carry.", json!({ "fields": shop }))) }
        presets.extend(tick_all("trophies", "Every mission and S rank", "trophy", "Opens every mission and difficulty, and puts the S rank on the ones you did.", &panels, &["ranks", "unlocks"]));
        Ok(json!({ "id": slot.to_string(), "file": "FILENAME.DAT", "name": HEROES[hero], "place": format!("{}, slot {}", HEROES[hero], slot % EACH + 1), "slot": slot % EACH + 1, "fields": fields, "inventory": [], "canAdd": [], "separateCopies": [], "panels": panels, "places": [], "groups": [], "presets": presets, "warnings": [],
            "about": [["Mission", data.byte(base + MISSION)?.to_string()], ["Saved", format!("{}-{:02}-{:02}", data.u16(base + 8)?, data.byte(base + 10)?, data.byte(base + 11)?)]] }))
    }

    pub fn inspect(path: &Path) -> Result {
        let (_, data) = read(path, 1)?;
        let characters = (0..EACH * 2).filter(|slot| used(&data, *slot)).map(|slot| sheet(&data, slot)).collect::<Result<Vec<_>>>()?;
        if characters.is_empty() { bail!("Every slot of this save is empty.") }
        Ok(json!({ "editor": "devil-may-cry-2", "characters": characters }))
    }

    pub fn catalog() -> Value { json!({}) }

    pub fn apply(path: &Path, changes: &Value) -> Result {
        let (file, mut data) = read(path, 1)?;
        let slot = slot_of(changes, EACH * 2)?;
        if !used(&data, slot) { bail!("This slot is empty.") }
        let (base, hero, mut done) = (base_of(slot), slot / EACH, Vec::new());
        for (key, value) in each(changes, "fields") {
            if !edit(&LINES, &mut data, base, key, value, &mut done)? { bail!("Unknown value {key}.") }
        }
        let panels = changes.key("panels");
        for (key, value) in each(panels, "ranks") {
            let at = key_in(key, &RANKS)?;
            if on(value) {
                for mission in base + at..base + at + MISSIONS { if (2..=5).contains(&data.byte(mission)?) { data.set(mission, &[1])? } }
                done.push("S rank on every mission done".into());
            }
        }
        if on(panels.key("unlocks").key("stages")) {
            for (index, all) in ALL_STAGES[hero].iter().enumerate() { let at = base + STAGES + index; let now = data.byte(at)?; data.set(at, &[now.max(*all)])? }
            done.push("Every mission in the three difficulties".into());
        }
        if on(panels.key("unlocks").key("all")) {
            for (index, all) in ALL_UNLOCKED.iter().enumerate() { let now = data.byte(UNLOCKED + index)?; data.set(UNLOCKED + index, &[now.max(*all)])? }
            done.push("Every character and difficulty".into());
        }
        finish(&file, &data, |data| { check_size(data, 1)?; sheet(data, slot).map(|_| ()) }, done)
    }
}

// ── Devil May Cry 3 ──

pub mod third {
    use super::*;

    const SLOTS: usize = 10;
    const DATA: usize = 0x708;
    const SHORT: usize = 0x3C;
    const VERGIL: u8 = 0x0B;
    const WEAPONS_HELD: usize = 0x5C;
    const RANKS_AT: usize = 0x66C;
    const MISSIONS: usize = 20;
    const STYLE: usize = 0xB4;
    const STYLE_LEVELS: usize = 0xB8;
    const STYLE_POINTS: usize = 0xD0;
    const GUNS: usize = 0x78;
    const MOVES: usize = 0xE8;
    /// Every move of a finished save, for both brothers.
    const ALL_MOVES: [u32; 8] = [0xFFFF_7FFF, 0xFFFF_AFFF, 0xAFFF_FFF3, 0xCFFF_FFFF, 0xFBFB_FFFE, 0xFFFF_EFFD, 0xFFFF_FEFF, 0xFFFF_FFFF];
    const RANKS: [(usize, &str); 6] = [(0, "Easy"), (1, "Normal"), (2, "Hard"), (3, "Very Hard"), (4, "Dante Must Die"), (5, "Heaven or Hell")];
    const STYLES: [&str; 6] = ["Swordmaster", "Gunslinger", "Trickster", "Royalguard", "Quicksilver", "Doppelganger"];
    const ARMS: [(usize, &str); 8] = [(0x1F, "Cerberus"), (0x20, "Agni & Rudra"), (0x22, "Nevan"), (0x23, "Beowulf"), (0x25, "Shotgun"), (0x26, "Artemis"), (0x27, "Spiral"), (0x29, "Kalina Ann")];
    const EXTRA_STYLES: [(usize, &str); 2] = [(0x2A, "Quicksilver"), (0x2B, "Doppelganger")];
    const GUN_NAMES: [&str; 5] = ["Ebony & Ivory", "Shotgun", "Artemis", "Spiral", "Kalina Ann"];

    const LINES: [Line; 11] = [
        line("RedOrbs", "Red Orbs", "Orbs", 0x04, 4, 0, ORBS, ""),
        line("GoldOrbs", "Gold Orbs", "Orbs", 0x0D, 1, 0, 99, "For the Gold mode."),
        line("YellowOrbs", "Yellow Orbs", "Orbs", 0x0E, 1, 0, 99, "For the Yellow mode."),
        line("BlueOrbs", "Blue Orbs bought", "Orbs", 0x0F, 1, 0, 6, "At 0, all six can be bought again."),
        line("PurpleOrbs", "Purple Orbs bought", "Orbs", 0x10, 1, 0, 7, "At 0, all seven can be bought again."),
        line("Health", "Vitality", "Fighter", 0xAC, FLOAT, 1, 20_000, "20,000 is the full bar."),
        line("DevilTrigger", "Devil Trigger", "Fighter", 0xB0, FLOAT, 0, 10_000, "10,000 is the full bar."),
        line("BigStars", "Vital Star L", "Items", 0x18, 1, 0, 99, "The game stops buying at 30."),
        line("SmallStars", "Vital Star S", "Items", 0x19, 1, 0, 99, ""),
        line("DevilStars", "Devil Star", "Items", 0x1A, 1, 0, 99, ""),
        line("HolyWater", "Holy Water", "Items", 0x1B, 1, 0, 99, ""),
    ];

    fn short_at(slot: usize) -> usize { 0x138 + slot * 0x40 }
    fn data_at(slot: usize) -> usize { if slot == 0 { 0x3B8 } else { 0xAC4 + (slot - 1) * 0x70C } }
    fn used(data: &[u8], slot: usize) -> bool { data.u16(short_at(slot) + SHORT).is_ok_and(|mark| mark == 1) && data.u16(data_at(slot) + DATA).is_ok_and(|mark| mark == 1) }

    /// The words of a part added together, taken from a fixed number.
    fn sum(data: &[u8], from: usize, to: usize, big: bool) -> u16 {
        let words = data[from..to].as_chunks::<2>().0.iter().map(|pair| u64::from(if big { u16::from_be_bytes([pair[0], pair[1]]) } else { u16::from_le_bytes([pair[0], pair[1]]) })).sum::<u64>() % 0xFFFF;
        ((if big { 0xFEFF } else { 0xFFFE } + 0xFFFF - words) % 0xFFFF) as u16
    }

    /// (first byte, end, whether the words are big end first), in the order the game needs.
    fn parts() -> Vec<(usize, usize, bool)> {
        let mut parts: Vec<_> = (1..SLOTS).map(|slot| (short_at(slot), short_at(slot) + SHORT, true)).collect();
        parts.extend((1..SLOTS).map(|slot| (data_at(slot), data_at(slot) + DATA, true)));
        parts.extend([(short_at(1), data_at(0) + DATA, true), (0, 0x134, false), (0, short_at(0) + SHORT, false)]);
        parts
    }

    fn seal(data: &mut [u8]) -> Result<()> {
        for (from, to, big) in parts() {
            if data.u16(to)? != 1 { continue }
            let sum = sum(data, from, to, big);
            data.set(to + 2, &if big { sum.to_be_bytes() } else { sum.to_le_bytes() })?;
        }
        Ok(())
    }

    fn sealed(data: &[u8]) -> bool {
        parts().iter().all(|(from, to, big)| data.u16(*to).is_ok_and(|mark| mark != 1) || data.at::<2>(to + 2).is_ok_and(|stored| { let sum = sum(data, *from, *to, *big); stored == if *big { sum.to_be_bytes() } else { sum.to_le_bytes() } }))
    }

    #[cfg(test)]
    pub fn reseal(file: &Path) {
        let mut data = files::read(file).unwrap();
        seal(&mut data).unwrap();
        std::fs::write(file, data).unwrap();
    }

    fn sheet(data: &[u8], slot: usize) -> Result<Value> {
        let base = data_at(slot);
        let vergil = data.byte(base + WEAPONS_HELD)? == VERGIL;
        let mut fields = show_all(&LINES, data, base)?;
        let style = data.u32(base + STYLE)?;
        if !vergil { fields.push(choice_field("Style", "Style", "Fighter", &STYLES, usize::try_from(style).ok().filter(|at| *at < STYLES.len()), style)) }
        let mut panels = Vec::new();
        if !vergil {
            panels.push(panel("arms", "Weapons", toggles(&ARMS, |at| Ok(data.byte(base + at)? != 0))?, "Rebellion and Ebony & Ivory are always there."));
            panels.push(panel("guns", "Level of the guns", GUN_NAMES.iter().enumerate().map(|(index, name)| Ok(entry(index, name, data.u32(base + GUNS + index * 4)? + 1, 1, 3))).collect::<Result<_>>()?, ""));
            panels.push(panel("levels", "Level of the styles", STYLES.iter().enumerate().map(|(index, name)| Ok(entry(index, name, data.u32(base + STYLE_LEVELS + index * 4)? + 1, 1, 3))).collect::<Result<_>>()?, ""));
            panels.push(panel("extra", "Hidden styles", toggles(&EXTRA_STYLES, |at| Ok(data.byte(base + at)? != 0))?, ""));
        }
        let learned = ALL_MOVES.iter().enumerate().map(|(index, all)| Ok(data.u32(base + MOVES + index * 4)? & all == *all)).collect::<Result<Vec<_>>>()?.iter().all(|all| *all);
        panels.push(panel("moves", "Moves", vec![toggle("all", "Every move learned", learned), toggle("trigger", "Devil Trigger", data.byte(base + 0xA9)? != 0)], ""));
        let ranks: Vec<Value> = RANKS.iter().filter_map(|(index, name)| { let at = base + RANKS_AT + 1 + index * (MISSIONS + 1); rank_line(*index, name, data.get(at..at + MISSIONS)?, 5, |rank| (1..5).contains(&rank)) }).collect();
        if !ranks.is_empty() { panels.push(panel("ranks", "SS rank on every mission done", ranks, "Only the missions you already played.")) }
        let mut presets = Vec::new();
        let orbs = filled(&fields, &[("RedOrbs", ORBS), ("GoldOrbs", 99), ("YellowOrbs", 99)]);
        if !orbs.is_empty() { presets.push(preset("orbs", "All the orbs", "soul", "999,999 Red Orbs, 99 Gold and Yellow Orbs.", json!({ "fields": orbs }))) }
        let bars = filled(&fields, &[("Health", 20_000), ("DevilTrigger", 10_000)]);
        if !bars.is_empty() { presets.push(preset("bars", "Full bars", "heart", "The longest vitality and Devil Trigger bars.", json!({ "fields": bars }))) }
        let stars = filled(&fields, &[("BigStars", 99), ("SmallStars", 99), ("DevilStars", 99), ("HolyWater", 99)]);
        if !stars.is_empty() { presets.push(preset("stars", "99 of every star", "bag", "Vital Stars, Devil Star and Holy Water.", json!({ "fields": stars }))) }
        if data.byte(base + 0x0F)? + data.byte(base + 0x10)? > 0 {
            presets.push(preset("shop", "Buy the Blue and Purple Orbs again", "coin", "The shop forgets the Blue Orbs and the Purple Orbs you bought. The bars you have stay.", json!({ "fields": { "BlueOrbs": 0, "PurpleOrbs": 0 } })));
        }
        let mut best = Map::new();
        for id in ["guns", "levels"] {
            let low: Map<String, Value> = panels.iter().filter(|panel| panel["id"] == id).flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["value"].as_i64().is_some_and(|now| now < 3)).map(|entry| (entry["key"].string(), 3.into())).collect();
            if !low.is_empty() { best.insert(id.into(), low.into()); }
        }
        if let Some(ticked) = tick_all("", "", "", "", &panels, &["arms", "extra", "moves"]) { best.extend(ticked["changes"]["panels"].as_object().cloned().unwrap_or_default()) }
        if !best.is_empty() { presets.push(preset("arsenal", "Every weapon, style and move", "sword", "All at their highest level.", json!({ "panels": best }))) }
        presets.extend(tick_all("ranks", "Trophies: SS rank everywhere", "trophy", "On the missions you did. It opens the costumes and the next difficulties.", &panels, &["ranks"]));
        let short = short_at(slot);
        Ok(json!({ "id": slot.to_string(), "file": "FILENAME.DAT", "name": if vergil { "Vergil" } else { "Dante" }, "place": format!("Slot {}", slot + 1), "slot": slot + 1, "fields": fields, "inventory": [], "canAdd": [], "separateCopies": [], "panels": panels, "places": [], "groups": [], "presets": presets, "warnings": [],
            "about": [["Next mission", data.u32(short + 8)?.to_string()], ["Missions done", data.u32(short + 12)?.to_string()], ["Times saved", data.u32(short + 16)?.to_string()]] }))
    }

    pub fn inspect(path: &Path) -> Result {
        let (_, data) = read(path, 2)?;
        let characters = (0..SLOTS).filter(|slot| used(&data, *slot)).map(|slot| sheet(&data, slot)).collect::<Result<Vec<_>>>()?;
        if characters.is_empty() { bail!("Every slot of this save is empty.") }
        Ok(json!({ "editor": "devil-may-cry-3", "characters": characters }))
    }

    pub fn catalog() -> Value { json!({}) }

    pub fn apply(path: &Path, changes: &Value) -> Result {
        let (file, mut data) = read(path, 2)?;
        if !sealed(&data) { bail!("A checksum of this save is wrong: the file is damaged, or another tool changed it.") }
        let slot = slot_of(changes, SLOTS)?;
        if !used(&data, slot) { bail!("This slot is empty.") }
        let (base, mut done) = (data_at(slot), Vec::new());
        for (key, value) in each(changes, "fields") {
            if edit(&LINES, &mut data, base, key, value, &mut done)? { continue }
            if key != "Style" { bail!("Unknown value {key}.") }
            if let Some(at) = chosen(value, &STYLES, "Style", &mut done)? {
                // A hidden style has to be there first.
                if let Some((flag, _)) = at.checked_sub(4).and_then(|at| EXTRA_STYLES.get(at)) { data.set(base + flag, &[1])? }
                data.put32(base + STYLE, at as i64)?;
            }
        }
        let panels = changes.key("panels");
        for (id, title, names) in [("arms", "Weapons", &ARMS[..]), ("extra", "Hidden styles", &EXTRA_STYLES[..])] {
            for (key, value) in each(panels, id) {
                let at = key_in(key, names)?;
                data.set(base + at, &[u8::from(on(value))])?;
                done.push(format!("{title}, {}: {}", names.iter().find(|(place, _)| *place == at).map_or("", |name| name.1), yes(on(value))));
            }
        }
        for (id, names, place) in [("guns", &GUN_NAMES[..], GUNS), ("levels", &STYLES[..], STYLE_LEVELS)] {
            for (key, value) in each(panels, id) {
                let index = key.parse::<usize>().ok().filter(|index| *index < names.len()).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
                let level = clamp(value, 1, 3, names[index])?;
                data.put32(base + place + index * 4, level - 1)?;
                // The points of a style follow its level.
                if id == "levels" && level == 3 { data.set(base + STYLE_POINTS + index * 4, &99_999f32.to_le_bytes())? }
                done.push(format!("{}: level {level}", names[index]));
            }
        }
        if on(panels.key("moves").key("all")) {
            for (index, all) in ALL_MOVES.iter().enumerate() { let at = base + MOVES + index * 4; let now = data.u32(at)?; data.put32(at, (now | all).into())? }
            done.push("Every move learned".into());
        }
        if !panels.key("moves").key("trigger").is_null() {
            let yes = on(panels.key("moves").key("trigger"));
            data.set(base + 0xA9, &[u8::from(yes)])?;
            done.push(format!("Devil Trigger: {}", super::yes(yes)));
        }
        for (key, value) in each(panels, "ranks") {
            let index = key_in(key, &RANKS)?;
            if on(value) {
                for mission in 0..MISSIONS { let at = base + RANKS_AT + 1 + index * (MISSIONS + 1) + mission; if (1..5).contains(&data.byte(at)?) { data.set(at, &[5])? } }
                done.push(format!("{}: SS rank on every mission done", RANKS[index].1));
            }
        }
        seal(&mut data)?;
        finish(&file, &data, |data| { check_size(data, 2)?; if !sealed(data) { bail!("A checksum is wrong.") } sheet(data, slot).map(|_| ()) }, done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(data: &[u8]) -> PathBuf {
        let file = files::temporary_folder(&std::env::temp_dir(), "gte-dmc-").unwrap().join("FILENAME.DAT");
        std::fs::write(&file, data).unwrap();
        file
    }

    fn forget(file: &Path) { std::fs::remove_dir_all(file.parent().unwrap()).unwrap() }

    #[test]
    fn the_first_game_adds_items_and_raises_only_the_ranks_done() {
        let mut data = vec![0; SIZES[0].0];
        data[0] = 1;
        data[0x7BC..0x7BC + 23].fill(0xFF);
        data[0x7BC] = 3;
        let file = kept(&data);
        first::apply(&file, &json!({ "character": "0", "fields": { "RedOrbs": 5000 }, "add": [{ "id": 0x20A, "category": "Items", "quantity": 5 }, { "id": 7, "category": "Weapons" }], "panels": { "ranks": { "1980": 1 }, "ifrit": { "12630": 1 } } })).unwrap();
        let data = files::read(&file).unwrap();
        assert_eq!((&data[0x7BC..0x7BE], data[0x23B], &data[0x250..0x258]), (&[0, 0xFF][..], 2, &[2, 10, 5, 0, 0, 7, 1, 0][..]));
        assert_eq!(data.u32(8).unwrap(), data[0x10..0x970].iter().map(|byte| u32::from(*byte)).sum::<u32>());
        assert_eq!(first::inspect(&file).unwrap()["characters"][0]["inventory"].as_array().unwrap().len(), 2);
        assert!(second::inspect(&file).unwrap_err().to_string().contains("open it with that editor"));
        forget(&file);
    }

    #[test]
    fn the_second_game_keeps_what_is_higher() {
        let mut data = vec![0; SIZES[1].0];
        data.put16(0x1500 + 8, 2020).unwrap();
        data[0x1520] = 0x0F;
        let file = kept(&data);
        second::apply(&file, &json!({ "character": "10", "fields": { "GoldOrbs": 7 }, "panels": { "unlocks": { "stages": 1, "all": 1 } } })).unwrap();
        let data = files::read(&file).unwrap();
        assert_eq!((&data[0x1520..0x1524], data[0x1551], &data[0x65..0x68]), (&[0x0F, 0x0C, 0x0C, 0x0C][..], 7, &[1, 7, 7][..]));
        forget(&file);
    }

    #[test]
    fn the_third_game_seals_its_parts_again() {
        let mut data = vec![0; SIZES[2].0];
        for at in [0x134, 0x178 + 0x3C, 0xAC4 + 0x708] { data.put16(at, 1).unwrap() }
        let file = kept(&data);
        assert!(third::apply(&file, &json!({ "character": "1" })).is_err(), "a wrong checksum");
        third::reseal(&file);
        third::apply(&file, &json!({ "character": "1", "fields": { "RedOrbs": 777, "Style": 5 }, "panels": { "levels": { "2": 3 }, "moves": { "all": 1 } } })).unwrap();
        let data = files::read(&file).unwrap();
        assert_eq!((data.u32(0xAC4 + 4).unwrap(), data[0xAC4 + 0x2B], data.u32(0xAC4 + 0xC0).unwrap()), (777, 1, 2));
        third::apply(&file, &json!({ "character": "1", "fields": { "RedOrbs": 778 } })).unwrap();
        forget(&file);
    }
}
