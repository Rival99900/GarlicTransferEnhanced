//! The game data kept inside a Dark Souls II save (userdata0021).
//!
//! The game stores a copy of its parameter tables next to the characters: 8
//! bytes (compressed size, size), then a zlib stream with a BND4 archive. It is
//! not encrypted and has no checksum. Three things a player sees come from
//! there and not from the character:
//!   - the maximum HP and stamina (a table by attribute level),
//!   - the uses of a spell after a rest at a bonfire,
//!   - what each ring does.
//!
//! Table layouts from the DS2S-META project (MIT). Only numbers are changed in
//! place: the archive keeps its size, its files and their order.
use super::common::Raw;
use crate::bail;
use crate::error::{Error, Result};
use std::collections::HashMap;
use std::io::{Read, Write};

const STATS_TABLE: &str = "PhysicalStatsPerLevelStatValuesParam.param";
const SPELL_TABLE: &str = "SpellParam.param";
const ITEM_TABLE: &str = "ItemParam.param";
const RING_EVENTS: &str = "SpEffectRing.emevd";

// PhysicalStatsPerLevelStatValuesParam: one row for each attribute level (1 to 99).
const BASE_HP: usize = 4; // u16
const BASE_STAMINA: usize = 6; // u16 (x10)
const EQUIP_LOAD: usize = 8; // f32
const DEFENSE: [usize; 3] = [0x68, 0x6C, 0x70]; // f32: strike, slash, thrust
const OTHER_HP: usize = 0x8A; // u16: HP each other attribute adds
const POISE: usize = 0x90; // f32
/// The version of the tables, in the header of the archive. The console has its
/// own copy in the game: the one of a save counts only when it is newer.
const VERSION: usize = 0x18;
const NEWER: &[u8; 8] = b"02000300"; // the last one of the game is 02000200
// SpellParam: slots, then the uses for each Attunement tier (nine u8, one u16).
const SPELL_USES: usize = 0xF1;
const SPELL_TIERS: usize = 10;
const MAX_HELD: usize = 0x4A; // ItemParam, u16

/// Attribute numbers, seen on the rings whose effect the game describes.
fn multiplied(attribute: i32) -> String {
    let name = match attribute {
        7 => "Max HP", 8 => "Max stamina", 9 => "Equip load", 11 => "Counter damage", 22 => "Weapon durability loss",
        23 => "Armor durability loss", 24 => "Ring durability loss", 26 => "Healing received", 27 => "Damage dealt",
        28 => "Damage taken", 29 => "HP lost when hollow", 30 => "Souls gained", 50 => "Spell uses", 51 => "Casting time",
        53 => "Lightning spell damage", 55 => "Hex damage", 56 => "Hex damage (faith)", 57 => "Critical damage taken",
        59 => "Physical damage taken", 61 => "Damage taken from behind", _ => return format!("Effect {attribute}"),
    };
    name.into()
}

fn bonus(attribute: i32) -> String {
    let name = match attribute {
        0 => "Poise", 2 => "Poise damage", 3 => "Safe fall height", 4 | 5 => "HP threshold (%)", 10 => "Strength", 11 => "Dexterity",
        12 => "Intelligence", 13 => "Faith", 14 => "All attributes", 18 => "HP for each kill", 20 => "Attunement slots",
        21 => "Stamina bonus", 22 => "Poise damage bonus", _ => return format!("Bonus {attribute}"),
    };
    name.into()
}

fn element(number: i16) -> &'static str {
    match number {
        0 => "physical", 1 => "magic", 2 => "lightning", 3 => "fire", 4 => "dark", 5 => "poison", 6 => "bleed", 8 => "curse", 9 => "petrify",
        _ => "other status",
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Form { Ratio, Whole, Short }

/// A number a ring adds or multiplies.
pub struct Effect { pub key: String, pub ring: u32, pub label: String, pub form: Form, at: usize }

pub struct Stats { pub vigor: u16, pub endurance: u16, pub vitality: u16, pub others: Vec<u16> }

pub struct GameData { blob: Vec<u8>, raw: Vec<u8>, files: HashMap<String, usize>, pub changed: bool }

impl GameData {
    pub fn new(blob: Vec<u8>) -> Result<Self> {
        let (packed, size) = (blob.u32(0)? as usize, blob.u32(4)? as usize);
        let unreadable = || Error::new("The game data of this save (userdata0021) could not be read.");
        let mut raw = Vec::with_capacity(size.min(1 << 28));
        let stream = blob.get(8..8 + packed).ok_or_else(unreadable)?;
        flate2::read::ZlibDecoder::new(stream).read_to_end(&mut raw).map_err(|_| unreadable())?;
        if raw.len() != size || !raw.starts_with(b"BND4") {
            bail!("The game data of this save (userdata0021) has an unknown format.");
        }
        let mut files = HashMap::new();
        for index in 0..raw.u32(0x0C)? as usize {
            let row = 0x40 + index * 0x18;
            let (start, name) = (raw.u32(row + 16)? as usize, raw.u32(row + 20)? as usize);
            let name: Vec<u8> = raw.get(name..).unwrap_or(&[]).iter().take(256).take_while(|byte| **byte != 0).copied().collect();
            files.insert(String::from_utf8_lossy(&name).into_owned(), start);
        }
        Ok(Self { blob, raw, files, changed: false })
    }

    fn file(&self, name: &str) -> Result<usize> {
        self.files.get(name).copied().ok_or_else(|| Error::new("The game data of this save (userdata0021) has an unknown format."))
    }

    /// (row ID, place) of a parameter table.
    fn rows(&self, table: &str) -> Result<Vec<(u64, usize)>> {
        let start = self.file(table)?;
        (0..self.raw.u16(start + 0x0A)? as usize).map(|index| {
            let row = start + 0x40 + index * 24;
            Ok((self.raw.u64(row)?, start + self.raw.u64(row + 8)? as usize))
        }).collect()
    }

    fn row(&self, table: &str, id: u64) -> Result<usize> {
        let found = self.rows(table)?.into_iter().rev().find(|row| row.0 == id);
        found.map(|row| row.1).ok_or_else(|| Error::new(format!("{id} is not in the game data of this save.")))
    }

    fn put(&mut self, at: usize, bytes: &[u8]) -> Result<()> {
        if self.raw.get(at..at + bytes.len()) != Some(bytes) {
            self.raw.set(at, bytes)?;
            self.changed = true;
        }
        Ok(())
    }

    fn put16(&mut self, at: usize, value: i64) -> Result<()> {
        self.put(at, &(value as u16).to_le_bytes())
    }

    /// Tables from before the version was raised: the game keeps its own.
    pub fn ignored(&self) -> bool {
        self.raw.at::<8>(VERSION).is_ok_and(|version| version < *NEWER)
    }

    pub fn pack(mut self) -> Result<Vec<u8>> {
        if self.ignored() {
            self.raw.set(VERSION, NEWER)?;
        }
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        encoder.write_all(&self.raw)?;
        let packed = encoder.finish()?;
        if packed.len() + 8 > self.blob.len() {
            bail!("The edited game data no longer fits in the save.");
        }
        self.blob.put_all(0, &[packed.len() as u32, self.raw.len() as u32])?;
        self.blob.set(8, &packed)?;
        Ok(self.blob)
    }

    // ---- Attributes -> HP, stamina and equip load ----

    fn base_hp(&self, stats: &Stats) -> Result<usize> {
        Ok(self.row(STATS_TABLE, stats.vigor.into())? + BASE_HP)
    }

    /// What the game shows: the HP of the Vigor level, plus a little for each
    /// other attribute (all at 99: 1945 + 8 x 70 = 2505).
    pub fn max_hp(&self, stats: &Stats) -> Result<i64> {
        let mut total = i64::from(self.raw.u16(self.base_hp(stats)?)?);
        for value in &stats.others {
            total += i64::from(self.raw.u16(self.row(STATS_TABLE, (*value).into())? + OTHER_HP)?);
        }
        Ok(total)
    }

    pub fn set_max_hp(&mut self, stats: &Stats, wanted: i64) -> Result<()> {
        let at = self.base_hp(stats)?;
        let others = self.max_hp(stats)? - i64::from(self.raw.u16(at)?);
        self.put16(at, (wanted.min(0xFFFF) - others).max(1))
    }

    pub fn stamina(&self, stats: &Stats) -> Result<f64> {
        Ok(f64::from(self.raw.u16(self.row(STATS_TABLE, stats.endurance.into())? + BASE_STAMINA)?) / 10.0)
    }

    pub fn set_stamina(&mut self, stats: &Stats, wanted: i64) -> Result<()> {
        self.put16(self.row(STATS_TABLE, stats.endurance.into())? + BASE_STAMINA, (wanted * 10).min(0xFFFF - 0xFFFF % 10))
    }

    pub fn equip_load(&self, stats: &Stats) -> Result<f64> {
        Ok(f64::from(self.raw.f32(self.row(STATS_TABLE, stats.vitality.into())? + EQUIP_LOAD)?))
    }

    pub fn set_equip_load(&mut self, stats: &Stats, wanted: i64) -> Result<()> {
        self.put(self.row(STATS_TABLE, stats.vitality.into())? + EQUIP_LOAD, &(wanted as f32).to_le_bytes())
    }

    /// The rows of the nine attributes: which one gives the defense is not known.
    fn levels(&self, stats: &Stats) -> Result<Vec<usize>> {
        [stats.vigor].iter().chain(&stats.others).map(|value| self.row(STATS_TABLE, (*value).into())).collect()
    }

    fn highest(&self, stats: &Stats, places: &[usize]) -> Result<f64> {
        let mut highest = 0.0_f32;
        for row in self.levels(stats)? {
            for place in places {
                highest = highest.max(self.raw.f32(row + place)?);
            }
        }
        Ok(highest.into())
    }

    fn set_all(&mut self, stats: &Stats, places: &[usize], wanted: i64) -> Result<()> {
        for row in self.levels(stats)? {
            for place in places {
                self.put(row + place, &(wanted as f32).to_le_bytes())?;
            }
        }
        Ok(())
    }

    pub fn defense(&self, stats: &Stats) -> Result<f64> { self.highest(stats, &DEFENSE) }
    pub fn set_defense(&mut self, stats: &Stats, wanted: i64) -> Result<()> { self.set_all(stats, &DEFENSE, wanted) }
    pub fn poise(&self, stats: &Stats) -> Result<f64> { self.highest(stats, &[POISE]) }
    pub fn set_poise(&mut self, stats: &Stats, wanted: i64) -> Result<()> { self.set_all(stats, &[POISE], wanted) }

    // ---- Spells ----

    /// (spell ID, uses at the highest Attunement)
    pub fn spell_uses(&self) -> Result<Vec<(u32, u16)>> {
        self.rows(SPELL_TABLE)?.into_iter().filter(|row| row.0 > 1000).map(|(id, at)| Ok((id as u32, self.raw.u16(at + SPELL_USES + SPELL_TIERS - 1)?))).collect()
    }

    /// The same uses whatever the Attunement (up to 255 below the last tier).
    pub fn set_spell_uses(&mut self, spell: u64, uses: i64) -> Result<()> {
        let at = self.row(SPELL_TABLE, spell)? + SPELL_USES;
        self.put(at, &[uses.min(0xFF) as u8; SPELL_TIERS - 1])?;
        self.put16(at + SPELL_TIERS - 1, uses.min(0xFFFF))
    }

    // ---- How many of an item a character can carry ----

    fn held(&self) -> Result<Vec<(usize, u16)>> {
        let rows = self.rows(ITEM_TABLE)?.into_iter().map(|(_, at)| Ok((at + MAX_HELD, self.raw.u16(at + MAX_HELD)?)));
        Ok(rows.collect::<Result<Vec<_>>>()?.into_iter().filter(|(_, held)| *held > 1).collect())
    }

    pub fn carry_limit(&self) -> Result<u16> {
        self.held()?.into_iter().map(|(_, held)| held).min().ok_or_else(|| Error::new("The game data of this save (userdata0021) has an unknown format."))
    }

    pub fn set_carry_limit(&mut self, limit: i64) -> Result<()> {
        self.held()?.into_iter().try_for_each(|(at, _)| self.put16(at, limit.min(0xFFFF)))
    }

    // ---- Rings ----

    pub fn ring_effects(&self) -> Result<Vec<Effect>> {
        let raw = &self.raw;
        let start = self.file(RING_EVENTS)?;
        let (events, first_event, instructions) = (raw.u64(start + 0x10)? as usize, raw.u64(start + 0x18)? as usize, raw.u64(start + 0x28)? as usize);
        let arguments = raw.u64(start + 0x78)? as usize;
        let mut found = Vec::new();
        for index in 0..events {
            let event = start + first_event + 48 * index;
            let (ring, count, first) = (raw.u64(event)?, raw.u64(event + 8)?, raw.u64(event + 16)? as usize);
            for number in 0..count as usize {
                let at = start + instructions + first + 32 * number;
                let (bank, command, place) = (raw.u32(at)?, raw.u32(at + 4)?, raw.u64(at + 16)? as i64);
                if place < 0 {
                    continue;
                }
                let at = start + arguments + place as usize;
                let (label, form, at) = match (bank, command) {
                    (1000, 1) => {
                        let name = multiplied(raw.i32(at)?);
                        let lower = ["taken", "loss", "lost", "time"].iter().any(|word| name.contains(word));
                        (format!("{name} (x{})", if lower { ", lower is better" } else { "" }), Form::Ratio, at + 8)
                    }
                    (1000, 0) => (format!("{} (+)", bonus(raw.i32(at)?)), Form::Whole, at + 8),
                    (100_090, 2 | 4) => (format!("{}, {} (+)", if command == 2 { "Attack" } else { "Defense" }, element(raw.u16(at + 4)? as i16)), Form::Short, at + 6),
                    (100_090, 1) => ("Stamina recovery (x)".into(), Form::Ratio, at + 4),
                    (100_040, 7) => ("Spell duration (x)".into(), Form::Ratio, at),
                    _ => continue,
                };
                found.push(Effect { key: format!("{ring}:{number}"), ring: ring as u32, label, form, at });
            }
        }
        Ok(found)
    }

    pub fn effect(&self, effect: &Effect) -> Result<f64> {
        Ok(match effect.form {
            Form::Ratio => (f64::from(self.raw.f32(effect.at)?) * 1000.0).round() / 1000.0,
            Form::Whole => f64::from(self.raw.i32(effect.at)?),
            Form::Short => f64::from(self.raw.u16(effect.at)? as i16),
        })
    }

    pub fn set_effect(&mut self, effect: &Effect, value: f64) -> Result<()> {
        match effect.form {
            Form::Ratio => self.put(effect.at, &(value as f32).to_le_bytes()),
            Form::Whole => self.put(effect.at, &(value as i32).to_le_bytes()),
            Form::Short => self.put(effect.at, &(value.min(32767.0) as i16).to_le_bytes()),
        }
    }
}
