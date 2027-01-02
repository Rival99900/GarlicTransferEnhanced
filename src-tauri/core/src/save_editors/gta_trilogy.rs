//! Grand Theft Auto: The Trilogy - The Definitive Edition: GTA III, Vice City
//! and San Andreas (GTA3sf1.sav, GTAVCsf1.sav, GTASAsf1.sav; on PS4
//! ue4savegame.ps4.sav), one slot in each file.
//!
//! Written again in Rust from the layout of GTA Trilogy Definitive Edition Save
//! Editor by clokyyyy (MIT): see data/save-editors/gta-trilogy. The numbers never
//! move. The game keeps in the save the name of every variable of its script,
//! and that is how the missions and the houses are found.
//!
//! ```text
//! 00 FF 00 FF, version, MD5 of the file with its first 24 bytes at zero (inverted
//! or not), version, date, name of the last mission
//! III, Vice City: simple values, names (zlib), SCR block, blocks { size, data }
//! San Andreas: { size of the name, name, data } for each block
//! ```
use super::common::*;
use super::resident_evil_classics::{choice_field, chosen, finish, tick_all};
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use flate2::read::ZlibDecoder;
use md5::{Digest, Md5};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MAGIC: [u8; 4] = [0, 0xFF, 0, 0xFF];
const PACKED: u32 = 0x9E2A_83C1;
const BIGGEST: u64 = 64 << 20;
const SEAL: std::ops::Range<usize> = 8..24;
/// The most the money line of the three games shows.
const RICH: i64 = 99_999_999;
const TOUGH: i64 = 250;
const AMMO: i64 = 99_999;
const JUST_ONE_LEFT: &str = "Everything but the last one, for the trophy: find that one in the game.";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Game { Three, Vice, Andreas }
use Game::{Andreas, Three, Vice};

impl Game {
    const ALL: [Self; 3] = [Three, Vice, Andreas];

    fn id(self) -> &'static str { match self { Three => "gta-3", Vice => "gta-vice-city", Andreas => "gta-san-andreas" } }
    fn title(self) -> &'static str { match self { Three => "GTA III", Vice => "GTA: Vice City", Andreas => "GTA: San Andreas" } }
    fn hero(self) -> &'static str { match self { Three => "Claude", Vice => "Tommy Vercetti", Andreas => "Carl Johnson" } }

    fn table(self) -> &'static Value {
        static TABLES: [OnceLock<Value>; 3] = [const { OnceLock::new() }; 3];
        TABLES[self as usize].get_or_init(|| serde_json::from_str(crate::data::text(match self {
            Three => "save-editors/gta-trilogy/gta3.json",
            Vice => "save-editors/gta-trilogy/vice-city.json",
            Andreas => "save-editors/gta-trilogy/san-andreas.json",
        })).expect("the tables of the editors are valid"))
    }

    fn weathers(self) -> &'static [&'static str] {
        match self {
            Three => &["Sunny", "Cloudy", "Rainy", "Foggy"],
            Vice => &["Sunny", "Cloudy", "Rainy", "Foggy", "Extra sunny", "Hurricane"],
            Andreas => &["Los Santos, extra sunny", "Los Santos, sunny", "Los Santos, extra sunny and smoggy", "Los Santos, sunny and smoggy", "Los Santos, cloudy", "San Fierro, sunny", "San Fierro, extra sunny", "San Fierro, cloudy", "San Fierro, rainy", "San Fierro, foggy",
                "Las Venturas, sunny", "Las Venturas, extra sunny", "Las Venturas, cloudy", "Countryside, extra sunny", "Countryside, sunny", "Countryside, cloudy", "Countryside, rainy", "Desert, extra sunny", "Desert, sunny", "Desert, sandstorm"],
        }
    }

    /// The names of the weapon slots.
    fn slots(self) -> &'static [&'static str] {
        match self {
            Three => &[],
            Vice => &["Fists", "Melee", "Thrown", "Pistol", "Shotgun", "Submachine gun", "Assault rifle", "Heavy weapon", "Sniper rifle", "Camera"],
            Andreas => &["Fists", "Melee", "Handgun", "Shotgun", "Submachine gun", "Assault rifle", "Rifle", "Heavy weapon", "Thrown", "Special", "Gift", "Equipment", "Detonator"],
        }
    }
}

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".sav") && ["gta3sf", "gtavcsf", "gtasasf"].iter().any(|start| name.starts_with(start))
}

fn save_files(path: &Path) -> Result<Vec<PathBuf>> {
    if files::is_file(path) { return Ok(vec![path.into()]) }
    if !path.is_dir() { bail!("{} does not exist.", path.display()) }
    let found: Vec<PathBuf> = files::entries(path)?.into_iter().filter(|entry| entry.file && (is_save(&entry.name) || entry.name.to_lowercase().starts_with("ue4savegame"))).map(|entry| entry.path).collect();
    if found.is_empty() { bail!("No ue4savegame.ps4.sav here: choose the decrypted save of the game.") }
    Ok(found)
}

// ── The file ──

#[derive(Clone, Copy)]
struct Variable { at: usize, count: usize, float: bool }

/// Data of a block: where it starts and how long it is.
type Place = (usize, usize);

struct Save { data: Vec<u8>, game: Game, inverted: bool, simple: usize, blocks: HashMap<&'static str, Place>, variables: HashMap<String, Variable> }

const THREE: [&str; 19] = ["", "garages", "", "", "", "", "pickups", "", "RST", "RDR", "ZNS", "GNG", "CGN", "", "AUD", "player", "stats", "", "PTP"];
const VICE: [&str; 22] = ["ped", "garages", "", "", "", "", "", "pickups", "", "RST", "RDR", "ZNS", "GNG", "CGN", "", "AUD", "", "player", "stats", "", "", "PTP"];
const ANDREAS: [(&str, &str); 28] = [("SIMPLE_VARIABLES", "simple"), ("METADATA", "names"), ("SCRIPTS", "scripts"), ("POOLS", "ped"), ("GARAGES", ""), ("GAMELOGIC", ""), ("PATHS", ""), ("PICKUPS", "pickups"), ("RESTART", ""), ("RADAR", ""), ("ZONES", ""), ("GANGS", ""), ("CARGENERATORS", ""), ("PLAYERINFO", "player"), ("STATS", "stats"),
    ("SETPIECES", ""), ("STREAMING", ""), ("PEDTYPE", ""), ("TAGS", "tags"), ("IPLS", ""), ("SHOPPING", ""), ("GANGWARS", ""), ("STUNTJUMPS", ""), ("ENTRYEXIT", ""), ("RADIO", ""), ("USER_3DMARKERS", ""), ("POSTEFFECTS", ""), ("BRIEFS", "")];

fn seal(data: &[u8]) -> [u8; 16] {
    let mut hash = Md5::new();
    hash.update([0; 24]);
    hash.update(&data[24..]);
    hash.finalize().into()
}

fn tag(name: &str) -> bool { name.len() == 3 && name.bytes().all(|letter| letter.is_ascii_uppercase()) }

/// The size of a part, when the part fits in the file.
fn size(data: &[u8], at: usize) -> Result<usize> {
    let size = data.u32(at)? as usize;
    if at + 4 + size > data.len() { bail!("A part of this save is longer than the file.") }
    Ok(size)
}

/// The names of the variables: the parts are packed one after the other.
fn unpack(data: &[u8], mut at: usize, end: usize) -> Result<String> {
    let mut text = Vec::new();
    while at < end && data.u32(at)? == PACKED {
        let (block, packed, plain) = (data.u64(at + 8)?, data.u64(at + 16)? as usize, data.u64(at + 24)?);
        if block == 0 || plain > BIGGEST { bail!("The list of the variables is damaged.") }
        let count = plain.div_ceil(block) as usize;
        let mut from = at + 32 + count * 16;
        for index in 0..count {
            let length = data.u64(at + 32 + index * 16)? as usize;
            let part = data.get(from..from.saturating_add(length)).ok_or_else(|| Error::new("The list of the variables is damaged."))?;
            ZlibDecoder::new(part).take(BIGGEST).read_to_end(&mut text).map_err(|_| Error::new("The list of the variables is damaged."))?;
            from += length;
        }
        at = at + 32 + count * 16 + packed;
    }
    if at != end || text.len() < 4 { bail!("The list of the variables is damaged.") }
    Ok(text[4..].iter().map(|byte| char::from(*byte)).collect())
}

/// "MAIN,RAMPAGE_01_FLAG,1,1234,1,0": scope, name, how many, place, used, 1 for a decimal number.
fn variables(text: &str, base: usize, room: usize) -> Result<HashMap<String, Variable>> {
    let (mut found, mut inside, mut twice) = (HashMap::new(), false, Vec::new());
    for line in text.lines().map(str::trim) {
        if let Some(title) = line.strip_prefix("//") {
            let word = title.trim().split([' ', ',']).next().unwrap_or("");
            if word.to_lowercase().starts_with("end") { inside = false }
            else if ["Globalvariables", "LocalVariables", "Labels", "ScriptNames", "VariableInfo", "ConstInfo", "ConstVals", "Scripts", "Subscripts", "Mission", "SyncPoints"].contains(&word) { inside = word == "Globalvariables" }
            continue;
        }
        if !inside { continue }
        let parts: Vec<&str> = line.split(',').map(str::trim).collect();
        let [scope, name, count, at, _, kind, ..] = parts[..] else { continue };
        let (Ok(count), Ok(at)) = (count.parse::<usize>(), at.parse::<usize>()) else { continue };
        let count = count.max(1);
        if at % 4 != 0 || at + count * 4 > room { bail!("The variables of this save are not where they should be.") }
        let variable = Variable { at: base + at, count, float: kind == "1" };
        found.insert(format!("{scope}.{name}").to_uppercase(), variable);
        if found.insert(name.to_uppercase(), variable).is_some() { twice.push(name.to_uppercase()) }
    }
    // A name that two scripts use needs its script in front.
    for name in twice { found.remove(&name); }
    Ok(found)
}

impl Save {
    fn read(path: &Path) -> Result<Self> { Self::from(files::read(path)?) }

    fn from(data: Vec<u8>) -> Result<Self> {
        if data.len() < 0x40 || data[..4] != MAGIC { bail!("This is not a save of GTA: The Trilogy - The Definitive Edition, or it is still encrypted.") }
        let sum = seal(&data);
        let stored: [u8; 16] = data[SEAL].try_into().unwrap_or_default();
        let inverted = stored == sum.map(|byte| !byte);
        if !inverted && stored != sum { bail!("The checksum of this save is wrong: the file is damaged, or another tool changed it.") }
        let mut failure = None;
        for game in Game::ALL {
            match Self::read_as(&data, game) {
                Ok((simple, blocks, variables)) => return Ok(Self { data, game, inverted, simple, blocks, variables }),
                Err(error) => { if (game == Andreas) == (data.u32(4)? >= 20) { failure = Some(error) } }
            }
        }
        Err(failure.unwrap_or_else(|| Error::new("This version of the save is not known.")))
    }

    #[allow(clippy::type_complexity)]
    fn read_as(data: &[u8], game: Game) -> Result<(usize, HashMap<&'static str, Place>, HashMap<String, Variable>)> {
        let key = size(data, 0x24)?;
        if !(1..=64).contains(&key) || data.u32(4)? != data.u32(0x18)? { bail!("The header of this save is not known.") }
        let start = 0x28 + key;
        let mut blocks: HashMap<&'static str, Place> = HashMap::new();
        let (simple, names, scripts);
        if game == Andreas {
            let mut at = start;
            let mut found: Vec<(&'static str, usize, usize)> = Vec::new();
            for (name, id) in ANDREAS {
                let mut pattern = (name.len() as u32 + 1).to_le_bytes().to_vec();
                pattern.extend_from_slice(name.as_bytes());
                pattern.push(0);
                let place = find(data, &pattern, at).ok_or_else(|| Error::new(format!("The part {name} of this save was not found.")))?;
                if found.is_empty() && place > start + 16 { bail!("This is not a save of San Andreas.") }
                at = place + pattern.len();
                found.push((id, place, at));
            }
            for (index, (id, _, from)) in found.iter().enumerate() {
                blocks.insert(id, (*from, found.get(index + 1).map_or(data.len(), |next| next.1) - from));
            }
            let from = blocks["simple"].0;
            simple = from + 4 + size(data, from)?;
            let from = blocks["names"].0;
            names = (from + 4, from + 4 + size(data, from)?);
            scripts = blocks["scripts"];
        } else {
            simple = start;
            let from = start + if game == Three { 118 } else { 156 };
            names = (from + 4, from + 4 + size(data, from)?);
            if data.at::<4>(names.1)? != *b"SCR\0" { bail!("The script of this save was not found.") }
            scripts = (names.1 + 8, size(data, names.1 + 4)?);
            // Vice City has a few values of its own before the next block.
            let chain: &[&'static str] = if game == Three { &THREE } else { &VICE };
            let next = scripts.0 + scripts.1;
            let walk = |mut at: usize| -> Option<HashMap<&'static str, Place>> {
                let mut found = HashMap::new();
                for id in chain {
                    let length = size(data, at).ok()?;
                    let named = tag(id);
                    if named && (length < 8 || data.get(at + 4..at + 7) != Some(id.as_bytes())) { return None }
                    found.insert(*id, if named { (at + 12, length - 8) } else { (at + 4, length) });
                    at += 4 + length;
                }
                Some(found)
            };
            blocks = (0..=if game == Three { 0 } else { 8192 }).find_map(|gap| walk(next + gap)).ok_or_else(|| Error::new("The parts of this save were not found."))?;
        }
        let room = data.u32(scripts.0)? as usize;
        if room < 8 || scripts.0 + 12 + room > scripts.0 + scripts.1 + 8 { bail!("The variables of this save were not found.") }
        let variables = variables(&unpack(data, names.0, names.1)?, scripts.0 + 12, room - 8)?;
        // The compiler of the script keeps these numbers: they prove the places.
        let known: Vec<bool> = [("ONE_SIXTEENTH", 0.0625), ("ONE_THIRTYSECOND", 0.03125), ("ONE_SIXTYFOURTH", 0.015625)].iter()
            .filter_map(|(name, value)| variables.get(&format!("MAIN.{name}")).or(variables.get(*name)).map(|variable| data.f32(variable.at).is_ok_and(|found| found == *value))).collect();
        if known.is_empty() || known.contains(&false) { bail!("The variables of this save are not where they should be.") }
        Ok((simple, blocks, variables))
    }

    fn bytes(&self) -> Vec<u8> {
        let mut data = self.data.clone();
        let sum = seal(&data);
        data[SEAL].copy_from_slice(&if self.inverted { sum.map(|byte| !byte) } else { sum });
        data
    }

    // ── Values ──

    /// The place of a number in a block, when the block is there and long enough.
    fn at(&self, block: &str, at: usize, size: usize) -> Option<usize> {
        self.blocks.get(block).filter(|(_, length)| at + size <= *length).map(|(start, _)| start + at)
    }

    fn int(&self, block: &str, at: usize) -> i64 { self.at(block, at, 4).and_then(|at| self.data.i32(at).ok()).map_or(0, i64::from) }
    fn float(&self, block: &str, at: usize) -> f32 { self.at(block, at, 4).and_then(|at| self.data.f32(at).ok()).unwrap_or(0.0) }
    fn byte(&self, block: &str, at: usize) -> u8 { self.at(block, at, 1).and_then(|at| self.data.byte(at).ok()).unwrap_or(0) }

    fn put(&mut self, block: &str, at: usize, bytes: &[u8]) -> Result<()> {
        let at = self.at(block, at, bytes.len()).ok_or_else(|| Error::new("This value is not in this save."))?;
        self.data.set(at, bytes)
    }

    fn put_int(&mut self, block: &str, at: usize, value: i64) -> Result<()> { self.put(block, at, &(value as i32).to_le_bytes()) }

    fn variable(&self, name: &str) -> Option<Variable> { self.variables.get(&name.to_uppercase()).copied() }

    fn script(&self, name: &str, line: usize) -> Option<i64> {
        let variable = self.variable(name).filter(|variable| line < variable.count)?;
        let at = variable.at + line * 4;
        if variable.float { self.data.f32(at).ok().map(|value| value as i64) } else { self.data.i32(at).ok().map(i64::from) }
    }

    /// Nothing happens for a variable this version of the game does not have.
    fn put_script(&mut self, name: &str, line: usize, value: i64) -> Result<()> {
        let Some(variable) = self.variable(name).filter(|variable| line < variable.count) else { return Ok(()) };
        let bytes = if variable.float { (value as f32).to_le_bytes() } else { (value as i32).to_le_bytes() };
        self.data.set(variable.at + line * 4, &bytes)
    }
}

// ── What each game has ──

/// (key, label, place in the player block)
fn perks(game: Game) -> &'static [(&'static str, &'static str, usize)] {
    match game {
        Three => &[("sprint", "Sprint without getting tired", 0x1B), ("reload", "Fast reload", 0x1C), ("jail", "Get out of jail free", 0x1D), ("health", "Free hospital", 0x1E)],
        Vice => &[("sprint", "Sprint without getting tired", 0x1B), ("reload", "Fast reload", 0x1C), ("fire", "Fireproof", 0x1D), ("jail", "Get out of jail free", 0x20), ("health", "Free hospital", 0x21), ("driveby", "Shoot from cars", 0x22)],
        Andreas => &[("sprint", "Sprint without getting tired", 32), ("reload", "Fast reload", 33), ("fire", "Fireproof", 34), ("jail", "Get out of jail free", 37), ("health", "Free hospital", 38), ("driveby", "Shoot from cars", 39)],
    }
}

/// (money, money on the screen, highest health, highest armour) in the player block.
fn purse(game: Game) -> (usize, usize, Option<(usize, usize)>) {
    match game { Three => (0, 0x0F, None), Vice => (0, 0x0F, Some((0x1E, 0x1F))), Andreas => (4, 16, Some((35, 36))) }
}

/// (health, armour, weapons, bytes of a weapon) in the ped block.
fn body(game: Game) -> Option<(usize, usize, usize, usize)> {
    match game { Three => None, Vice => Some((858, 862, 1038, 24)), Andreas => Some((0x24, 0x28, 0x2C, 28)) }
}

/// (hour, minute, weather) after the start of the simple values.
fn world(game: Game) -> (usize, usize, usize) {
    if game == Andreas { (0x1F, 0x20, 0x3F) } else { (0x1C, 0x1D, 0x40) }
}

/// (key, name, how many) of what there is to find.
fn collectibles(game: Game) -> &'static [(&'static str, &'static str, i64)] {
    match game { Andreas => &[("Tags", "Gang tags sprayed", 100), ("Snapshots", "Snapshots taken", 50), ("Horseshoes", "Horseshoes found", 50), ("Oysters", "Oysters found", 50)], _ => &[("Packages", "Hidden packages", 100)] }
}

struct Weapon { id: i64, name: &'static str, slot: usize, clip: i64, usual: i64, ammo: bool }

fn weapons(game: Game) -> Vec<Weapon> {
    crate::js::list(&game.table()["weapons"]).iter().map(|row| {
        let slot = row[2].as_u64().unwrap_or(0) as usize;
        Weapon { id: row[0].as_i64().unwrap_or(0), name: row[1].text(), slot, clip: row[3].as_i64().unwrap_or(1), usual: row[4].as_i64().unwrap_or(1), ammo: row[5].as_bool().unwrap_or(slot > 1) }
    }).collect()
}

impl Save {
    fn stat_place(&self, id: usize) -> (usize, bool) { if id < 82 { (id * 4, true) } else { (82 * 4 + (id - 120) * 4, false) } }

    fn number(&self, at: usize, float: bool) -> i64 { if float { self.float("stats", at) as i64 } else { self.int("stats", at) } }

    fn put_number(&mut self, at: usize, float: bool, value: i64) -> Result<()> {
        if float { self.put("stats", at, &(value as f32).to_le_bytes()) } else { self.put_int("stats", at, value) }
    }

    /// The body of the player is in the save, and its numbers make sense.
    fn alive(&self) -> Option<(usize, usize, usize, usize)> {
        let body = body(self.game)?;
        let known = weapons(self.game);
        let right = self.int("ped", 0) == 1 && [body.0, body.1].iter().all(|at| (0.0..=1000.0).contains(&self.float("ped", *at)))
            && (0..self.game.slots().len()).all(|slot| { let id = self.int("ped", body.2 + slot * body.3); id == 0 || known.iter().any(|weapon| weapon.id == id && weapon.slot == slot) })
            && (self.game != Vice || self.blocks["ped"].1 == 1890);
        right.then_some(body)
    }

    fn collected(&self, key: &str) -> i64 {
        match key {
            "Packages" => self.int("player", 0x13),
            "Tags" => (0..self.int("tags", 0).clamp(0, 1000) as usize).filter(|tag| self.byte("tags", 4 + tag) == 0xFF).count() as i64,
            _ => self.int("stats", self.stat_place(match key { "Snapshots" => 231, "Horseshoes" => 241, _ => 243 }).0),
        }
    }

    fn collect(&mut self, key: &str, wanted: i64) -> Result<()> {
        match key {
            "Packages" => {
                self.put_int("player", 0x13, wanted)?;
                self.put_script("NUMBER_OF_PACKAGES_COLLECTED", 0, wanted)?;
            }
            "Tags" => {
                let (all, mut left) = (self.int("tags", 0).clamp(0, 1000) as usize, wanted);
                // The ones already sprayed stay, then the first ones of the list.
                let mut order: Vec<usize> = (0..all).collect();
                order.sort_by_key(|tag| self.byte("tags", 4 + tag) != 0xFF);
                for tag in order {
                    self.put("tags", 4 + tag, &[if left > 0 { 0xFF } else { 0 }])?;
                    left -= 1;
                }
                self.put_int("stats", self.stat_place(322).0, wanted)?;
                if wanted >= 100 { self.put_script("RETURNED_TAGS", 0, 100)? }
            }
            _ => {
                let (id, name) = match key { "Snapshots" => (231, "RETURNED_SNAPSHOTS"), "Horseshoes" => (241, "RETURNED_SHOEHORSES"), _ => (243, "RETURNED_OYSTERS") };
                self.put_int("stats", self.stat_place(id).0, wanted)?;
                self.put_int("stats", self.stat_place(id + 1).0, 50)?;
                if wanted >= 50 { self.put_script(name, 0, 50)? }
            }
        }
        Ok(())
    }

    /// (label, variable, its line, the value that means yes) of each line of a panel.
    fn lines(&self, panel: &'static Value) -> Vec<(&'static str, &'static str, usize, i64)> {
        crate::js::list(&panel[3]).iter().map(|row| (row[0].text(), row[1].text(), row[2].as_u64().unwrap_or(0) as usize, row[3].as_i64().unwrap_or(1)))
            .filter(|(_, name, line, _)| self.script(name, *line).is_some()).collect()
    }

    fn done(&self, name: &str, line: usize, yes: i64) -> bool { self.script(name, line).is_some_and(|value| value >= yes) }

    /// The totals the game keeps next to the flags.
    fn count_again(&mut self, panel: &'static Value) -> Result<()> {
        let done = self.lines(panel).iter().filter(|(_, name, line, yes)| self.done(name, *line, *yes)).count() as i64;
        let (three, vice) = (self.game == Three, self.game == Vice);
        match panel[0].text() {
            "rampages" if three || vice => {
                self.put_script("TOTAL_RAMPAGES_PASSED", 0, done)?;
                self.put_script("RAMPAGE_REWARD", 0, done * if three { 5000 } else { 50 })?;
                self.put_int("stats", if three { 0x108 } else { 284 }, done)
            }
            "jumps" if three || vice => {
                self.put_script("TOTAL_COMPLETED_USJ", 0, done)?;
                self.put_script("CASH_REWARD_USJ", 0, (done + 1) * if three { 5000 } else { 100 })?;
                self.put_int("stats", if three { 0xB0 } else { 188 }, done)
            }
            "shops" if vice => self.put("stats", 320, &(done as f32).to_le_bytes()),
            _ => Ok(()),
        }
    }

    /// (story missions done, all of them)
    fn story(&self) -> (i64, i64) {
        let table = self.game.table();
        if self.game == Andreas {
            return crate::js::list(&table["strands"]).iter().filter_map(|row| { let all = row[1].as_i64()?; Some((self.script(row[0].text(), 0)?.clamp(0, all), all)) }).fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
        }
        let missions: Vec<i64> = crate::js::list(&table["missions"]).iter().filter_map(|name| self.script(name.text(), 0)).collect();
        (missions.iter().filter(|done| **done != 0).count() as i64, missions.len() as i64)
    }
}

// ── What is still to find, on a map ──

/// The places a pickup can be in, in the three games.
const PICKUPS: usize = 336;
const PICKUPS_ANDREAS: usize = 620;

/// Something nobody picked up yet: its number in the list, what it is, where it is.
struct Mark { index: usize, kind: &'static str, at: [f32; 3] }

/// The parts of a city: (name in the save, name on the screen). Their corners are in the save.
fn areas(game: Game) -> &'static [(&'static str, &'static str)] {
    match game {
        Three => &[("PORT_W", "Callahan Point"), ("PORT_S", "Atlantic Quays"), ("PORT_E", "Portland Harbor"), ("PORT_I", "Trenton"), ("CHINA", "Chinatown"), ("REDLIGH", "Red Light District"), ("TOWERS", "Hepburn Heights"), ("LITTLEI", "Saint Mark's"), ("HARWOOD", "Harwood"), ("EASTBAY", "Portland Beach"), ("S_VIEW", "Portland View"),
            ("CONSTRU", "Fort Staunton"), ("STADIUM", "Aspatria"), ("YAKUSA", "Torrington"), ("SHOPING", "Bedford Point"), ("COM_EAS", "Newport"), ("PARK", "Belleville Park"), ("UNIVERS", "Liberty Campus"), ("HOSPI_2", "Rockford"), ("AIRPORT", "Francis International"), ("PROJECT", "Wichita Gardens"), ("SWANKS", "Cedar Grove"), ("SUB_IND", "Pike Creek"), ("BIG_DAM", "Cochrane Dam")],
        Vice => &[("DTOWN", "Downtown"), ("BEACH3", "Vice Point"), ("BEACH2", "Washington Beach"), ("BEACH1", "Ocean Beach"), ("A_PORT", "Escobar International"), ("STARI", "Starfish Island"), ("PORNI", "Prawn Island"), ("GOLFC", "Leaf Links"), ("JUNKY", "Junkyard"), ("DOCKS", "Viceport"), ("HAVANA", "Little Havana"), ("HAITI", "Little Haiti")],
        Andreas => &[],
    }
}
/// San Andreas keeps no zone in its save: its counties, with their corners.
const COUNTIES: [(&str, [f32; 4]); 8] = [
    ("Los Santos", [44.0, -2892.0, 2997.0, -768.0]), ("San Fierro", [-2997.0, -1115.0, -1213.0, 1659.0]), ("Las Venturas", [869.0, 596.0, 2997.0, 2993.0]), ("Red County", [-1213.0, -768.0, 2997.0, 596.0]),
    ("Flint County", [-1213.0, -2892.0, 44.0, -768.0]), ("Whetstone", [-2997.0, -2892.0, -1213.0, -1115.0]), ("Tierra Robada", [-2997.0, 1659.0, -480.0, 2993.0]), ("Bone County", [-480.0, 596.0, 869.0, 2993.0]),
];

impl Save {
    fn spot(&self, block: &str, at: usize) -> [f32; 3] { [0, 4, 8].map(|next| self.float(block, at + next)) }

    fn marks(&self) -> Vec<Mark> {
        let found = |index: usize| -> Option<Mark> {
            Some(match self.game {
                Three => { let at = index * 28; (self.byte("pickups", at) == 5 && self.byte("pickups", at + 1) == 0).then(|| Mark { index, kind: "Hidden package", at: self.spot("pickups", at + 16) })? }
                Vice => { let at = index * 52; (self.byte("pickups", at + 46) == 6 && self.byte("pickups", at + 47) == 0).then(|| Mark { index, kind: "Hidden package", at: self.spot("pickups", at) })? }
                Andreas => {
                    let at = index * 32;
                    let kind = match self.int("pickups", at + 24) & 0xFFFF { 953 => "Oyster", 954 => "Horseshoe", 1253 => "Snapshot", _ => return None };
                    if self.byte("pickups", at + 28) == 0 { return None }
                    let place = |next: usize| f32::from(self.int("pickups", at + next) as i16) / 8.0;
                    Mark { index, kind, at: [place(16), place(18), place(20)] }
                }
            })
        };
        (0..if self.game == Andreas { PICKUPS_ANDREAS } else { PICKUPS }).filter_map(found).collect()
    }

    fn zones(&self) -> Vec<(&'static str, [f32; 4])> {
        if self.game == Andreas { return COUNTIES.to_vec() }
        let Some(&(from, size)) = self.blocks.get("ZNS") else { return Vec::new() };
        areas(self.game).iter().filter_map(|(id, name)| {
            let mut wanted = [0; 8];
            wanted[..id.len()].copy_from_slice(id.as_bytes());
            let at = find(&self.data[from..from + size], &wanted, 0)? + 8;
            let corner = |next: usize| self.float("ZNS", at + next);
            Some((*name, [corner(0), corner(4), corner(12), corner(16)]))
        }).collect()
    }

    /// Where cars are parked: together they draw the streets.
    fn streets(&self) -> Vec<[f32; 2]> {
        const FIRST: usize = 20;
        let step = match self.game { Three => 72, Vice => 44, Andreas => return Vec::new() };
        let size = self.int("CGN", FIRST - 4).clamp(0, 100_000) as usize;
        (0..size / step).map(|index| { let [x, y, _] = self.spot("CGN", FIRST + index * step + 4); [x, y] }).filter(|[x, y]| x.abs() < 3500.0 && y.abs() < 3500.0 && (*x, *y) != (0.0, 0.0)).collect()
    }

    /// The smallest part of the city around a place.
    fn zone_of(zones: &[(&'static str, [f32; 4])], [x, y, _]: [f32; 3]) -> &'static str {
        zones.iter().filter(|(_, [left, low, right, high])| (*left..=*right).contains(&x) && (*low..=*high).contains(&y)).min_by(|one, two| { let size = |zone: &[f32; 4]| (zone[2] - zone[0]) * (zone[3] - zone[1]); size(&one.1).total_cmp(&size(&two.1)) }).map_or("Outside the city", |one| one.0)
    }

    fn map(&self) -> Value {
        if !self.blocks.contains_key("pickups") { return Value::Null }
        let zones = self.zones();
        if zones.is_empty() { return Value::Null }
        let marks: Vec<Value> = self.marks().iter().map(|mark| json!({ "id": mark.index, "name": mark.kind, "zone": Self::zone_of(&zones, mark.at), "x": mark.at[0], "y": mark.at[1], "z": mark.at[2] })).collect();
        // Nothing in the list, and yet the counters are not full: the page must not say that all is found.
        let full = match self.game { Andreas => ["Snapshots", "Horseshoes", "Oysters"].iter().all(|key| self.collected(key) >= 50), _ => self.collected("Packages") >= 100 };
        let empty = if full { "Nothing is left: this save has them all." } else { "The save lists nothing left to pick up, yet its counters on the World page are not full. The game places them at the start of a new story: play a little, save, and open the save again." };
        json!({
            "empty": empty, "title": "What you have not picked up yet",
            "note": match self.game { Andreas => "The snapshots, the horseshoes and the oysters. The save does not say where each tag is.", _ => "The hidden packages still in the city, as the save has them. The total above can be wrong when another tool changed it: this list is not." },
            "zones": zones.iter().map(|(name, box_)| json!({ "name": name, "box": box_ })).collect::<Vec<_>>(), "streets": self.streets(), "marks": marks,
        })
    }

    /// Takes them out of the city, and counts again what is left.
    fn pick_up(&mut self, wanted: &[Value], done: &mut Vec<String>) -> Result<()> {
        if wanted.is_empty() { return Ok(()) }
        let marks = self.marks();
        for index in wanted {
            let mark = marks.iter().find(|mark| *index == mark.index).ok_or_else(|| Error::new("This one is no longer on the map."))?;
            match self.game {
                Three => self.put("pickups", mark.index * 28, &[0, 1])?,
                Vice => self.put("pickups", mark.index * 52 + 46, &[0, 1])?,
                Andreas => {
                    self.put("pickups", mark.index * 32 + 28, &[0])?;
                    let key = match mark.kind { "Oyster" => "Oysters", "Horseshoe" => "Horseshoes", _ => "Snapshots" };
                    let now = self.collected(key);
                    self.collect(key, (now + 1).min(50))?;
                }
            }
        }
        if self.game != Andreas { self.collect("Packages", 100 - (self.marks().len() as i64).min(100))?; }
        done.push(format!("{} marked as found", wanted.len()));
        Ok(())
    }
}

// ── GTA III: the cars of the safehouses ──

const CARS: usize = 16;

impl Save {
    /// (line, place, model) of each car.
    fn cars(&self) -> Vec<(usize, usize, i64)> {
        if self.game != Three || self.blocks["garages"].1 != 744 + 43 * 140 { return Vec::new() }
        (0..CARS).map(|line| (line, 40 + line * 44, self.int("garages", 40 + line * 44))).filter(|(.., model)| *model != 0).collect()
    }
}

fn vehicles() -> Vec<(i64, &'static str)> {
    // Boats, planes, trains and the cars of the script do not fit in a garage.
    const NEVER: [&str; 21] = ["Dead Dodo", "Police Helicopter", "Corpse Manana", "Panlantic", "Dodo", "Reefer", "Predator", "Speeder", "Ghost", "Train", "Chopper", "Airtrain", "Deaddodo", "Escape", "RC Bandit", "Toyz Van", "Coach", "Bus", "Linerunner", "Flatbed", "Barracks OL"];
    crate::js::list(&Three.table()["vehicles"]).iter().map(|row| (row[0].as_i64().unwrap_or(0), row[1].text())).filter(|(_, name)| !NEVER.contains(name) && !name.contains("plane") && !name.contains("rain")).collect()
}

// ── What the page shows ──

fn items(save: &Save) -> Vec<Value> {
    let Some((.., first, step)) = save.alive() else { return Vec::new() };
    let known = weapons(save.game);
    (0..save.game.slots().len()).filter_map(|slot| {
        let at = first + slot * step;
        let id = save.int("ped", at);
        let weapon = known.iter().find(|weapon| weapon.id == id)?;
        let ammo = save.int("ped", at + 12);
        Some(json!({ "ref": slot.to_string(), "id": id, "name": weapon.name, "category": "Weapons", "quantity": if weapon.ammo { ammo } else { 1 }, "max": AMMO.max(ammo), "editable": weapon.ammo, "gun": weapon.ammo, "stack": weapon.ammo, "quantityLabel": "Ammo", "worn": false, "removable": true, "movable": false, "replaceable": false, "note": save.game.slots()[slot] }))
    }).collect()
}

fn fields(save: &Save) -> Vec<Value> {
    let (game, (money, _, most)) = (save.game, purse(save.game));
    let now = save.int("player", money);
    let mut found = vec![field("Money", now, "Money", 0.min(now), RICH.max(now))];
    if let Some((health, armour, ..)) = save.alive() {
        found.push(field("Health", save.float("ped", health) as i64, "Player", 1, 1000));
        if let Some((most, _)) = most { found.push(labeled(field("MostHealth", save.byte("player", most), "Player", 1, 255), "Full health")) }
        found.push(labeled(field("Armor", save.float("ped", armour) as i64, "Player", 0, 1000), "Armour"));
        if let Some((_, most)) = most { found.push(labeled(field("MostArmor", save.byte("player", most), "Player", 0, 255), "Full armour")) }
    }
    for (key, name, all) in collectibles(game) {
        let now = save.collected(key);
        found.push(noted(labeled(field(key, now, "To find", 0, (*all).max(now)), name), &format!("{all} in the game.")));
    }
    let (hour, minute, weather) = world(game);
    let byte = |at: usize| i64::from(save.data.byte(save.simple + at).unwrap_or(0));
    found.push(field("Hour", byte(hour), "World", 0, 23));
    found.push(field("Minute", byte(minute), "World", 0, 59));
    let now = usize::from(save.data.u16(save.simple + weather + 2).unwrap_or(0));
    found.push(choice_field("Weather", "Weather", "World", game.weathers(), Some(now).filter(|now| *now < game.weathers().len()), now as u32));
    found
}

fn panels(save: &Save) -> Vec<Value> {
    let table = save.game.table();
    let mut found = vec![panel("perks", "Rewards", perks(save.game).iter().map(|(key, label, at)| toggle(key, label, save.byte("player", *at) != 0)).collect(), "What the game gives for the ambulance, the fire truck and the taxis.")];
    for one in crate::js::list(&table["panels"]) {
        let entries: Vec<Value> = save.lines(one).iter().map(|(label, name, line, yes)| toggle(format!("{name}:{line}"), label, save.done(name, *line, *yes))).collect();
        if !entries.is_empty() { found.push(panel(one[0].text(), one[1].text(), entries, one[2].text())) }
    }
    for (index, crane) in crate::js::list(&table["cranes"]).iter().enumerate() {
        let entries: Vec<Value> = crate::js::list(&crane[3]).iter().map(|row| (format!("{}{}", crane[1].text(), row[0]), row[1].text())).filter(|(name, _)| save.script(name, 0).is_some()).map(|(name, car)| toggle(&name, car, save.done(&name, 0, 1))).collect();
        if !entries.is_empty() { found.push(panel(&format!("crane{index}"), crane[0].text(), entries, "The cars already delivered.")) }
    }
    let cars = save.cars();
    if !cars.is_empty() {
        let known = vehicles();
        let names: Vec<&str> = known.iter().map(|(_, name)| *name).collect();
        let entries = cars.iter().map(|(line, at, model)| {
            let place = match save.float("garages", at + 4) { x if x < -500.0 => "Shoreside Vale", x if x < 700.0 => "Staunton Island", _ => "Portland" };
            choice(line, &format!("{place}, car {}", line + 1), known.iter().position(|(id, _)| id == model), &names)
        }).collect();
        found.push(panel("cars", "Cars in your garages", entries, "Another car takes the same place in the garage. Its paint stays the one of the old car."));
    }
    let counters: Vec<Value> = crate::js::list(&table["counters"]).iter().filter_map(|row| { let now = save.script(row[1].text(), 0)?; Some(entry(row[1].text(), row[0].text(), now, 0, 99_999.max(now))) }).collect();
    if !counters.is_empty() { found.push(panel("counters", "Vehicle jobs, numbers", counters, "")) }
    if save.game == Andreas {
        for (index, group) in crate::js::list(&table["stats"]).iter().enumerate() {
            let entries = crate::js::list(&group[1]).iter().map(|row| { let id = row[0].as_u64().unwrap_or(0) as usize; let (at, float) = save.stat_place(id); let now = save.number(at, float); entry(id, row[1].text(), now, 0.min(now), row[2].as_i64().unwrap_or(1000).max(now)) }).collect();
            found.push(panel(&format!("stats{index}"), group[0].text(), entries, if group[0] == "Weapon skills" { "999 for two weapons at once with the pistol, the sawn-off shotgun and the micro SMG." } else { "" }));
        }
        let entries = crate::js::list(&table["other"]).iter().map(|row| { let id = row[0].as_u64().unwrap_or(0) as usize; let (at, float) = save.stat_place(id); let now = save.number(at, float); entry(id, row[1].text(), now, 0.min(now), MOST.max(now)) }).collect();
        found.push(panel("other", "Every other statistic", entries, "The numbers of the statistics screen."));
        return found;
    }
    let rows = crate::js::list(&table["stats"]);
    let mut groups: Vec<&str> = Vec::new();
    for row in rows { if !groups.contains(&row[3].text()) { groups.push(row[3].text()) } }
    for group in groups {
        let entries = rows.iter().filter(|row| row[3] == group).map(|row| { let at = row[1].as_u64().unwrap_or(0) as usize; let now = save.number(at, row[2] == "f"); entry(at, row[0].text(), now, 0.min(now), MOST.max(now)) }).collect();
        found.push(panel(&format!("stats-{}", group.to_lowercase()), &format!("Statistics: {}", group.to_lowercase()), entries, ""));
    }
    found
}

fn presets(save: &Save, fields: &[Value], items: &[Value], panels: &[Value]) -> Vec<Value> {
    let now = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64());
    let mut found = Vec::new();
    if now("Money").is_some_and(|money| money < RICH) { found.push(preset("money", "$99,999,999", "soul", "The most the game shows.", json!({ "fields": { "Money": RICH } }))) }
    let weak: Map<String, Value> = ["MostHealth", "Health", "MostArmor", "Armor"].iter().filter(|key| now(key).is_some_and(|value| value < TOUGH)).map(|key| ((*key).into(), TOUGH.into())).collect();
    if !weak.is_empty() { found.push(preset("god", "Health and armour at 250", "heart", "Full bars that hold more than the game gives.", json!({ "fields": weak }))) }
    found.extend(tick_all("perks", "Every reward", "star", "Sprint, reload, fireproof, free hospital and police station.", panels, &["perks"]));
    let ammo: Map<String, Value> = items.iter().filter(|item| item["editable"] == true && item["quantity"].as_i64().is_some_and(|now| now < 9999)).map(|item| (item["ref"].string(), 9999.into())).collect();
    if !ammo.is_empty() { found.push(preset("ammo", "9,999 rounds for each weapon", "ammo", "", json!({ "quantities": ammo }))) }
    if save.alive().is_some() {
        const ARSENAL: [&str; 24] = ["Chainsaw", "Grenades", "Colt Python", "SPAS-12", "MP5", "M4", "Minigun", "PSG-1 laser scope", "Camera", "Brass knuckles", "Katana", "Desert Eagle", "Combat shotgun", "Micro SMG / Uzi", "Sniper rifle", "Satchel charges", "Spray can", "Parachute", "Flowers", "", "", "", "", ""];
        let known = weapons(save.game);
        let missing: Vec<Value> = (0..save.game.slots().len()).filter(|slot| !items.iter().any(|item| item["ref"] == *slot))
            .filter_map(|slot| ARSENAL.iter().find_map(|name| known.iter().find(|weapon| weapon.slot == slot && weapon.name == *name)))
            .map(|weapon| json!({ "id": weapon.id, "name": weapon.name, "category": "Weapons", "quantity": if weapon.ammo { 9999 } else { 1 } })).collect();
        if !missing.is_empty() { found.push(preset("arsenal", "A weapon in every slot", "sword", "Only in the slots that are empty.", json!({ "add": missing }))) }
    }
    if save.game == Andreas {
        let best: Map<String, Value> = panels.iter().filter(|panel| ["stats1", "stats2"].contains(&panel["id"].text())).filter_map(|panel| {
            let low: Map<String, Value> = crate::js::list(&panel["entries"]).iter().filter(|entry| entry["value"].as_i64().is_some_and(|now| now < 1000)).map(|entry| (entry["key"].string(), 1000.into())).collect();
            (!low.is_empty()).then(|| (panel["id"].string(), low.into()))
        }).collect();
        if !best.is_empty() { found.push(preset("skills", "Every skill at its best", "star", "Driving, flying, bikes and every weapon at the Hitman level.", json!({ "panels": best }))) }
    }
    let almost: Map<String, Value> = collectibles(save.game).iter().filter(|(key, _, all)| now(key).is_some_and(|now| now < all - 1)).map(|(key, _, all)| ((*key).into(), (all - 1).into())).collect();
    if !almost.is_empty() { found.push(preset("collect", "Trophies: everything to find", "trophy", JUST_ONE_LEFT, json!({ "fields": almost }))) }
    found.extend(tick_all("houses", "Every safehouse", "map", "All of them bought.", panels, &["houses", "safehouses"]));
    let side: &[&str] = match save.game { Three => &["rampages", "jumps", "offroad"], Vice => &["rampages", "jumps", "jobs", "races", "challenges", "shops"], Andreas => &["jobs", "schools", "races", "gyms"] };
    found.extend(tick_all("side", "Every side activity", "trophy", "Everything next to the story, for the 100%.", panels, side));
    found
}

fn sheet(path: &Path, save: &Save) -> Value {
    let (fields, items, panels) = (fields(save), items(save), panels(save));
    let presets = presets(save, &fields, &items, &panels);
    let ((done, all), name) = (save.story(), files::name_of(path));
    let slot = name.to_lowercase().split_once("sf").and_then(|(_, end)| end.split('.').next()?.parse::<u32>().ok());
    let place = slot.map_or_else(String::new, |slot| if slot == 9 { "Autosave".into() } else { format!("Slot {slot}") });
    let alive = save.alive().is_some();
    json!({ "id": name, "file": name, "name": save.game.hero(), "place": place, "fields": fields, "inventory": items, "canAdd": if alive { json!(["Weapons"]) } else { json!([]) }, "separateCopies": [], "panels": panels, "places": [], "groups": [], "map": save.map(), "presets": presets,
        "warnings": if save.game == Three { json!(["GTA III does not keep the health, the armour and the weapons in its save: the game gives them again when it loads."]) } else { json!([]) },
        "about": [["Game", save.game.title()], ["Story", format!("{done} of {all} missions")]] })
}

fn inspect_as(game: Game, path: &Path) -> Result {
    let (mut characters, mut failure) = (Vec::new(), None);
    for file in save_files(path)? {
        match Save::read(&file) {
            Ok(save) if save.game != game => { failure.get_or_insert_with(|| Error::new(format!("This is a save of {}: open it with that editor.", save.game.title()))); }
            Ok(save) => characters.push(sheet(&file, &save)),
            Err(error) => { failure.get_or_insert(error); }
        }
    }
    if characters.is_empty() { return Err(failure.unwrap_or_else(|| Error::new("No save of this game here."))) }
    Ok(json!({ "editor": game.id(), "characters": characters }))
}

fn catalog_of(game: Game) -> Value {
    let list: Vec<Value> = weapons(game).iter().map(|weapon| merge(&offer(weapon.id, weapon.name, 0, false), json!({ "quantity": weapon.usual }))).collect();
    if list.is_empty() { json!({}) } else { json!({ "Weapons": list }) }
}

// ── Changes ──

fn change_field(save: &mut Save, key: &str, value: &Value, done: &mut Vec<String>) -> Result<()> {
    let (money, shown, most) = purse(save.game);
    if let Some((_, name, all)) = collectibles(save.game).iter().find(|one| one.0 == key) {
        let value = clamp(value, 0, (*all).max(save.collected(key)), name)?;
        save.collect(key, value)?;
        done.push(format!("{name} = {value}"));
        return Ok(());
    }
    let (hour, minute, weather) = world(save.game);
    let simple = save.simple;
    match key {
        "Money" => {
            let now = save.int("player", money);
            let value = clamp(value, 0.min(now), RICH.max(now), "Money")?;
            save.put_int("player", money, value)?;
            save.put_int("player", shown, value)?;
            done.push(format!("Money = {value}"));
        }
        "Health" | "Armor" => {
            let (health, armour, ..) = save.alive().ok_or_else(|| Error::new("The player is not in this save."))?;
            let value = clamp(value, i64::from(key == "Health"), 1000, key)?;
            save.put("ped", if key == "Health" { health } else { armour }, &(value as f32).to_le_bytes())?;
            done.push(format!("{key} = {value}"));
        }
        "MostHealth" | "MostArmor" => {
            let (health, armour) = most.ok_or_else(|| Error::new("This value is not in this save."))?;
            let (at, name) = if key == "MostHealth" { (health, "Full health") } else { (armour, "Full armour") };
            let value = clamp(value, i64::from(key == "MostHealth"), 255, name)?;
            save.put("player", at, &[value as u8])?;
            done.push(format!("{name} = {value}"));
        }
        "Hour" | "Minute" => {
            let value = clamp(value, 0, if key == "Hour" { 23 } else { 59 }, key)?;
            save.data.set(simple + if key == "Hour" { hour } else { minute }, &[value as u8])?;
            done.push(format!("{key} = {value}"));
        }
        "Weather" => {
            if let Some(now) = chosen(value, save.game.weathers(), "Weather", done)? {
                save.data.put16(simple + weather, now as i64)?;
                save.data.put16(simple + weather + 2, now as i64)?;
                save.data.set(simple + weather + 6, &0f32.to_le_bytes())?;
            }
        }
        _ => bail!("Unknown value {key}."),
    }
    Ok(())
}

fn change_weapons(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    if !touches(changes, &ITEM_CHANGES) { return Ok(()) }
    let (.., first, step) = save.alive().ok_or_else(|| Error::new("The weapons are not in this save."))?;
    let (held, known) = (items(save), weapons(save.game));
    let item = |at: &str| held.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    let place = |at: &str| at.parse::<usize>().map(|slot| first + slot * step).map_err(|_| Error::new("This item is no longer in the inventory."));
    for (at, quantity) in each(changes, "quantities") {
        let item = item(at)?;
        if item["editable"] != true { bail!("{} has no ammo.", item["name"].text()) }
        let (value, slot) = (clamp(quantity, 1, AMMO, item["name"].text())?, place(at)?);
        let clip = save.int("ped", slot + 8).min(value);
        save.put_int("ped", slot + 8, clip)?;
        save.put_int("ped", slot + 12, value)?;
        done.push(format!("{} x{value}", item["name"].text()));
    }
    for at in list(changes, "remove") {
        let item = item(at.text())?;
        save.put("ped", place(at.text())?, &[0; 20])?;
        done.push(format!("{} removed", item["name"].text()));
    }
    for change in list(changes, "add") {
        let id = i64::from(id(change.key("id"))?);
        let weapon = known.iter().find(|weapon| weapon.id == id).ok_or_else(|| Error::new(format!("Unknown item {id}.")))?;
        let total = if weapon.ammo { clamp_or(change.key("quantity"), weapon.usual, 1, AMMO, "Ammo")? } else { 1 };
        let clip = if weapon.ammo { total.min(weapon.clip) } else if save.game == Vice { 1 } else { 0 };
        let at = first + weapon.slot * step;
        let old = known.iter().find(|other| other.id == save.int("ped", at) && other.id != id).map(|other| other.name);
        for (index, value) in [id, 0, clip, total, 0].into_iter().enumerate() { save.put_int("ped", at + index * 4, value)? }
        done.push(old.map_or_else(|| added(weapon.name, weapon.ammo.then_some(total), 1), |old| replaced(old, weapon.name)));
    }
    Ok(())
}

fn change_panels(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let table = save.game.table();
    let panels = changes.key("panels");
    for (key, value) in each(panels, "perks") {
        let (_, label, at) = perks(save.game).iter().find(|perk| perk.0 == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        save.put("player", *at, &[u8::from(on(value))])?;
        done.push(format!("{label}: {}", yes(on(value))));
    }
    for one in crate::js::list(&table["panels"]) {
        let mut count = 0;
        let lines = save.lines(one);
        for (key, value) in each(panels, one[0].text()) {
            let (_, name, line, wanted) = lines.iter().find(|(_, name, line, _)| format!("{name}:{line}") == key).ok_or_else(|| Error::new(format!("{} has no line {key}.", one[1].text())))?;
            let now = save.script(name, *line).unwrap_or(0);
            // A flag the game already put higher stays there.
            save.put_script(name, *line, if on(value) { now.max(*wanted) } else if *wanted > 1 { now.min(wanted - 1) } else { 0 })?;
            count += 1;
        }
        if count > 0 {
            save.count_again(one)?;
            done.push(format!("{}: {count} changed", one[1].text()));
        }
    }
    for (index, crane) in crate::js::list(&table["cranes"]).iter().enumerate() {
        let names: Vec<String> = crate::js::list(&crane[3]).iter().map(|row| format!("{}{}", crane[1].text(), row[0])).collect();
        let mut count = 0;
        for (key, value) in each(panels, &format!("crane{index}")) {
            if !names.iter().any(|name| name == key) { bail!("{} has no line {key}.", crane[0].text()) }
            save.put_script(key, 0, i64::from(on(value)))?;
            count += 1;
        }
        if count > 0 {
            let filled = names.iter().filter(|name| save.done(name, 0, 1)).count() as i64;
            save.put_script(crane[2].text(), 0, filled)?;
            done.push(format!("{}: {count} changed", crane[0].text()));
        }
    }
    let (cars, known) = (save.cars(), vehicles());
    for (key, value) in each(panels, "cars") {
        let (_, at, _) = cars.iter().find(|(line, ..)| line.to_string() == key).ok_or_else(|| Error::new("This car is no longer in the garage."))?;
        if let Some((model, name)) = usize::try_from(value.as_i64().unwrap_or(-1)).ok().and_then(|value| known.get(value)) {
            save.put_int("garages", *at, *model)?;
            done.push(format!("Garage: {name}"));
        }
    }
    for (key, value) in each(panels, "counters") {
        let row = crate::js::list(&table["counters"]).iter().find(|row| row[1] == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        let value = clamp(value, 0, 99_999.max(save.script(key, 0).unwrap_or(0)), row[0].text())?;
        save.put_script(key, 0, value)?;
        done.push(format!("{} = {value}", row[0].text()));
    }
    // The statistics: only the lines the page showed.
    for shown in self::panels(save).iter().filter(|panel| panel["id"].text().starts_with("stats") || panel["id"] == "other") {
        for (key, value) in each(panels, shown["id"].text()) {
            let line = crate::js::list(&shown["entries"]).iter().find(|entry| entry["key"] == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
            let value = clamp(value, line["min"].as_i64().unwrap_or(0), line["max"].as_i64().unwrap_or(MOST), line["label"].text())?;
            let number = key.parse::<usize>().map_err(|_| Error::new(format!("Unknown value {key}.")))?;
            let (at, float) = if save.game == Andreas { save.stat_place(number) } else { (number, crate::js::list(&table["stats"]).iter().any(|row| row[1] == number && row[2] == "f")) };
            save.put_number(at, float, value)?;
            done.push(format!("{} = {value}", line["label"].text()));
        }
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let files = save_files(path)?;
    let wanted = changes.key("character").text();
    let file = files.iter().find(|file| files::name_of(file) == wanted).or(files.first().filter(|_| wanted.is_empty())).ok_or_else(|| Error::new("This save is no longer in the folder."))?;
    let mut save = Save::read(file)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") { change_field(&mut save, key, value, &mut done)? }
    save.pick_up(list(changes, "found"), &mut done)?;
    change_weapons(&mut save, changes, &mut done)?;
    change_panels(&mut save, changes, &mut done)?;
    let (data, game) = (save.bytes(), save.game);
    finish(file, &data, |data| Save::from(data.to_vec()).and_then(|save| if save.game == game { Ok(()) } else { bail!("The game changed.") }), done)
}

pub mod three {
    pub fn inspect(path: &std::path::Path) -> crate::error::Result { super::inspect_as(super::Three, path) }
    pub fn catalog() -> serde_json::Value { super::catalog_of(super::Three) }
}

pub mod vice {
    pub fn inspect(path: &std::path::Path) -> crate::error::Result { super::inspect_as(super::Vice, path) }
    pub fn catalog() -> serde_json::Value { super::catalog_of(super::Vice) }
}

pub mod andreas {
    pub fn inspect(path: &std::path::Path) -> crate::error::Result { super::inspect_as(super::Andreas, path) }
    pub fn catalog() -> serde_json::Value { super::catalog_of(super::Andreas) }
}

#[cfg(test)]
mod tests {
    use super::super::simple::tests_folder;
    use super::*;
    use flate2::{write::ZlibEncoder, Compression};
    use std::io::Write;

    /// A GTA III save with only the variables the test needs.
    fn made(inverted: bool) -> Vec<u8> {
        let names = ["ONE_SIXTEENTH", "RAMPAGE_01_FLAG", "TOTAL_RAMPAGES_PASSED"];
        let text = format!("0000//Globalvariables, 3\n{}\n//EndGlobalvariables\n", names.iter().enumerate().map(|(index, name)| format!("MAIN,{name},1,{},1,{}", index * 4, u8::from(index == 0))).collect::<Vec<_>>().join("\n"));
        let mut packed = ZlibEncoder::new(Vec::new(), Compression::fast());
        packed.write_all(text.as_bytes()).unwrap();
        let packed = packed.finish().unwrap();
        let mut record = PACKED.to_le_bytes().to_vec();
        record.extend_from_slice(&[0; 4]);
        for number in [0x20000, packed.len() as u64, text.len() as u64, packed.len() as u64, text.len() as u64] { record.extend_from_slice(&number.to_le_bytes()) }
        record.extend_from_slice(&packed);
        let mut data = MAGIC.to_vec();
        data.extend_from_slice(&16u32.to_le_bytes());
        data.extend_from_slice(&[0; 16]);
        data.extend_from_slice(&16u32.to_le_bytes());
        data.extend_from_slice(&[0; 8]);
        data.extend_from_slice(&4u32.to_le_bytes());
        data.extend_from_slice(b"LM1\0");
        data.extend_from_slice(&[0; 118]);
        data.extend_from_slice(&(record.len() as u32).to_le_bytes());
        data.extend_from_slice(&record);
        let mut script = 20u32.to_le_bytes().to_vec();
        script.extend_from_slice(&[0; 8]);
        script.extend_from_slice(&0.0625f32.to_le_bytes());
        script.extend_from_slice(&[0; 8]);
        data.extend_from_slice(b"SCR\0");
        data.extend_from_slice(&(script.len() as u32).to_le_bytes());
        data.extend_from_slice(&script);
        for id in THREE {
            let length = match id { "player" => 0x40, "stats" => 0x300, "pickups" => PICKUPS * 28, "ZNS" => 64, _ if tag(id) => 8, _ => 4 };
            data.extend_from_slice(&(length as u32).to_le_bytes());
            let mut block = vec![0; length];
            if tag(id) { block[..3].copy_from_slice(id.as_bytes()) }
            if id == "ZNS" {
                block[8..14].copy_from_slice(b"PORT_W");
                for (index, corner) in [-10.0f32, -20.0, 0.0, 10.0, 20.0].iter().enumerate() { block[16 + index * 4..][..4].copy_from_slice(&corner.to_le_bytes()) }
            }
            if id == "pickups" {
                for index in [3, 9] { block[index * 28] = 5; block[index * 28 + 16..][..4].copy_from_slice(&(index as f32).to_le_bytes()) }
            }
            data.extend_from_slice(&block);
        }
        let sum = seal(&data);
        data[SEAL].copy_from_slice(&if inverted { sum.map(|byte| !byte) } else { sum });
        data
    }

    #[test]
    fn the_flags_their_total_and_the_seal_change_together() {
        for inverted in [true, false] {
            let folder = files::temporary_folder(&std::env::temp_dir(), "gte-gta-").unwrap();
            let file = folder.join("GTA3sf2.sav");
            std::fs::write(&file, made(inverted)).unwrap();
            let done = apply(&file, &json!({ "character": "", "fields": { "Money": 1234, "Packages": 99, "Hour": 8, "Weather": 1 }, "panels": { "perks": { "sprint": 1 }, "rampages": { "RAMPAGE_01_FLAG:0": 1 } } })).unwrap();
            assert_eq!(done["changes"].as_array().unwrap().len(), 6);
            let save = Save::read(&file).unwrap();
            assert_eq!((save.game, save.inverted), (Three, inverted));
            assert_eq!([save.int("player", 0), save.int("player", 0x0F), save.collected("Packages"), save.int("stats", 0x108)], [1234, 1234, 99, 1]);
            assert_eq!([save.script("RAMPAGE_01_FLAG", 0), save.script("MAIN.TOTAL_RAMPAGES_PASSED", 0)], [Some(1); 2]);
            let sheet = inspect_as(Three, &file).unwrap();
            assert_eq!(sheet["characters"][0]["place"], "Slot 2");
            assert!(inspect_as(Vice, &file).unwrap_err().to_string().contains("GTA III"));
            std::fs::remove_dir_all(folder).unwrap();
        }
    }

    #[test]
    fn what_is_left_to_find_is_on_the_map() {
        let folder = tests_folder("gta-map");
        let file = folder.join("GTA3sf1.sav");
        std::fs::write(&file, made(true)).unwrap();
        let map = || inspect_as(Three, &file).unwrap()["characters"][0]["map"].clone();
        let marks = map()["marks"].clone();
        assert_eq!((marks[0]["id"].as_i64(), marks[0]["zone"].text(), marks[1]["x"].as_f64(), marks.as_array().unwrap().len()), (Some(3), "Callahan Point", Some(9.0), 2));
        apply(&file, &json!({ "found": [3] })).unwrap();
        assert_eq!((map()["marks"][0]["id"].as_i64(), Save::read(&file).unwrap().collected("Packages")), (Some(9), 99));
        assert!(apply(&file, &json!({ "found": [3] })).is_err());
    }

    #[test]
    fn a_changed_byte_is_refused() {
        let mut data = made(true);
        let last = data.len() - 1;
        data[last] ^= 1;
        assert!(Save::from(data).is_err());
    }

    #[test]
    fn every_weapon_has_a_slot_of_the_game() {
        for game in [Vice, Andreas] {
            for weapon in weapons(game) { assert!(weapon.slot < game.slots().len(), "{}", weapon.name) }
        }
    }
}
