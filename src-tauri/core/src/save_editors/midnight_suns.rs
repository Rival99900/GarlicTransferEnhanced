//! Marvel's Midnight Suns: the ManualSave and AutoSave files. The layers of the file and the
//! history of the game come from universal-save-editor (Lucasifium, GPL-3.0); how heroes, cards
//! and resources are kept, from save-game-editor-for-marvel-midnight-suns (k0pernikus, MIT).
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::{list as items_of, Js};
use crate::{bail, files};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

const TAG: u64 = 0x9E2A_83C1;
const CHUNK: usize = 0x2_0000;
/// The history of a finished campaign is about 30 MB.
const LARGEST: usize = 512 << 20;
/// What Oodle writes before a part it keeps as it is: the consoles do not compress twice.
const STORED: [u8; 2] = [0xCC, 0x06];

const INVENTORY: &str = "GameState_CodaInventory";
const HERO: &str = "GameState_CodaCharacter";
const HUNTER: &str = "GameState_CodaPlayerCharacter";
const FRIENDS: &str = "GameState_CharacterFriendshipData";
const GEAR: &str = "GameState_Gear";
const MONEY: &str = "Currencies and blueprints";
const RICH: i64 = 9_999_999;
const PLENTY: i64 = 999;
const TOP: i64 = 25;
/// The most a bonus can be, and what the god mode gives.
const STRONG: i64 = 9_999;
/// Points of friendship to the next level, from the first one.
const NEXT: [i64; 6] = [15, 20, 25, 25, 30, 10];
/// (bonus, its name, the most that helps)
const BONUSES: [(&str, &str, i64); 9] = [("HP", "Health", STRONG), ("Attack", "Offense", STRONG), ("Crit", "Critical chance", 75), ("CritDamage", "Critical damage", STRONG), ("Fortitude", "Fortitude", STRONG), ("Power", "Power", STRONG), ("Strength", "Strength", STRONG), ("Resilience", "Resilience", STRONG), ("Willpower", "Willpower", STRONG)];
const NAMES: [(&str, &str); 18] = [("BLAD", "Blade"), ("CPTA", "Captain America"), ("CPTM", "Captain Marvel"), ("DDPL", "Deadpool"), ("DRST", "Doctor Strange"), ("GHSR", "Ghost Rider"), ("HULK", "Hulk"), ("IRNM", "Iron Man"), ("MAGK", "Magik"), ("MRBS", "Morbius"), ("NICO", "Nico Minoru"), ("SRLW", "Scarlet Witch"), ("SPDR", "Spider-Man"), ("STRM", "Storm"), ("VENM", "Venom"), ("WLVR", "Wolverine"), ("HNTR", "The Hunter"), ("CRTK", "Caretaker")];

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

fn data() -> &'static Value {
    static DATA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/midnight-suns.json")).unwrap())
}

fn rows() -> impl Iterator<Item = (&'static str, &'static Value)> {
    data()["items"].as_object().into_iter().flatten().flat_map(|(category, rows)| items_of(rows).iter().map(move |row| (category.as_str(), row)))
}

// ---- The file ----

fn checksum(data: &[u8]) -> u32 { data.iter().fold(0x811C_9DC5, |sum, byte| (sum ^ u32::from(*byte)).wrapping_mul(0x0100_0193)) }

/// The compressed parts from here on: (their content, where they end, whether they are only stored).
fn unpack(data: &[u8], mut at: usize) -> Result<(Vec<u8>, usize, bool)> {
    let (mut out, mut stored) = (Vec::new(), false);
    while data.u64(at).is_ok_and(|tag| tag == TAG) {
        let size = |place: usize| data.u64(place).ok().and_then(|size| usize::try_from(size).ok()).filter(|size| *size <= LARGEST).ok_or_else(odd);
        let (chunk, total) = (size(at + 8)?, size(at + 24)?);
        if chunk == 0 || out.len() + total > LARGEST { return Err(odd()) }
        let (table, many) = (at + 32, total.div_ceil(chunk));
        at = table + many * 16;
        for one in 0..many {
            let (packed, whole) = (size(table + one * 16)?, size(table + one * 16 + 8)?);
            let part = data.get(at..at + packed).ok_or_else(odd)?;
            let start = out.len();
            if part.starts_with(&STORED) && packed == whole + 2 {
                stored = true;
                out.extend(&part[2..]);
            } else if part.first() == Some(&0x78) {
                ZlibDecoder::new(part).take(whole as u64 + 1).read_to_end(&mut out).map_err(|_| odd())?;
            } else {
                stored = true;
                out.resize(start + whole, 0);
                oozextract::Extractor::new().read_from_slice(part, &mut out[start..]).map_err(|_| odd())?;
            }
            if out.len() != start + whole { return Err(odd()) }
            at += packed;
        }
    }
    Ok((out, at, stored))
}

/// Several parts under one table, as the outer layer has them, or one table for each, as the history has them.
fn pack(data: &[u8], stored: bool, together: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let parts: Vec<(Vec<u8>, usize)> = data.chunks(CHUNK).map(|part| {
        let packed = if stored { [&STORED[..], part].concat() } else {
            let mut packer = ZlibEncoder::new(Vec::new(), Compression::default());
            packer.write_all(part).and_then(|()| packer.finish()).expect("packing in memory does not fail")
        };
        (packed, part.len())
    }).collect();
    for group in parts.chunks(if together { parts.len().max(1) } else { 1 }) {
        for value in [TAG, CHUNK as u64, group.iter().map(|part| part.0.len() as u64).sum(), group.iter().map(|part| part.1 as u64).sum()] { out.extend(value.to_le_bytes()) }
        for (packed, whole) in group { for value in [packed.len() as u64, *whole as u64] { out.extend(value.to_le_bytes()) } }
        for (packed, _) in group { out.extend(packed) }
    }
    out
}

fn put_text(out: &mut Vec<u8>, text: &str) { out.extend((text.len() as u32 + 1).to_le_bytes()); out.extend(text.as_bytes()); out.push(0); }

struct Save { head: Vec<u8>, body: Vec<u8>, stored: bool, list: Range<usize>, size: usize, history: Vec<u8> }

impl Save {
    fn read(data: &[u8]) -> Result<Self> {
        if !data.starts_with(b"ADOC") || data.get(16..20) != Some(b"EMIT") { bail!("This is not a decrypted save of Marvel's Midnight Suns: choose ManualSave or AutoSave.") }
        let start = 32 + data.u32(4)? as usize;
        let head = data.get(..start).filter(|head| head.len() > 52).ok_or_else(odd)?;
        if checksum(&head[32..]) != data.u32(8)? || checksum(&data[start..]) != data.u32(12)? { bail!("The checksum of this save is wrong: it is damaged, or still encrypted.") }
        let (body, end, stored) = unpack(data, start)?;
        if end != data.len() || body.len() != data.u32(48)? as usize { return Err(odd()) }
        let mut wanted = Vec::new();
        put_text(&mut wanted, "SerializedHistory");
        put_text(&mut wanted, "ArrayProperty");
        let size = find(&body, &wanted, 0).ok_or_else(|| Error::new("This file only holds settings: choose ManualSave or AutoSave."))? + wanted.len();
        let mut inner = vec![0; 4];
        put_text(&mut inner, "ByteProperty");
        inner.push(0);
        if !body.get(size + 4..).is_some_and(|rest| rest.starts_with(&inner)) { return Err(odd()) }
        let from = size + 4 + inner.len();
        let length = body.as_slice().u32(from)? as usize;
        if body.as_slice().u32(size)? as usize != length + 4 { return Err(odd()) }
        let list = from + 4..from + 4 + length;
        let (history, end, _) = unpack(body.get(..list.end).ok_or_else(odd)?, list.start)?;
        if end != list.end { return Err(odd()) }
        Ok(Self { head: head.to_vec(), body, stored, list, size, history })
    }

    fn write(&self) -> Vec<u8> {
        let packed = pack(&self.history, false, false);
        let mut body = self.body[..self.list.start].to_vec();
        let length = packed.len() as u32;
        body[self.list.start - 4..].copy_from_slice(&length.to_le_bytes());
        body[self.size..self.size + 4].copy_from_slice(&(length + 4).to_le_bytes());
        body.extend(packed);
        body.extend(&self.body[self.list.end..]);
        let mut out = self.head.clone();
        out[48..52].copy_from_slice(&(body.len() as u32).to_le_bytes());
        let sum = checksum(&out[32..]);
        out[8..12].copy_from_slice(&sum.to_le_bytes());
        let body = pack(&body, self.stored, true);
        out[12..16].copy_from_slice(&checksum(&body).to_le_bytes());
        out.extend(body);
        out
    }
}

// ---- The history: every object, then its changes ----

struct Reader<'a> { data: &'a [u8], at: usize }

impl<'a> Reader<'a> {
    fn u32(&mut self) -> Result<u32> { let value = self.data.u32(self.at)?; self.at += 4; Ok(value) }
    fn text(&mut self) -> Result<&'a str> {
        let length = self.u32()? as i32;
        // A wide text is never a name: it is only stepped over.
        let size = if length < 0 { length.unsigned_abs() as usize * 2 } else { length as usize };
        let text = self.data.get(self.at..self.at + size).ok_or_else(odd)?;
        self.at += size;
        Ok(if length > 0 { std::str::from_utf8(&text[..size - 1]).unwrap_or("") } else { "" })
    }
    /// A name, without the number that follows it.
    fn name(&mut self) -> Result<&'a str> { let text = self.text()?; self.u32()?; Ok(text) }
    /// The bytes of the path of a thing of the game.
    fn path(&mut self) -> Result<&'a [u8]> {
        let start = self.at;
        if self.u32()? != u32::MAX { return Err(odd()) }
        self.name()?;
        self.text()?;
        Ok(&self.data[start..self.at])
    }
}

/// "…/Suit_02" is written "…/Suit" and 3.
fn path_bytes(path: &str) -> Vec<u8> {
    let number = path.rsplit_once('_').filter(|(_, number)| number.len() < 10 && !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()) && (*number == "0" || !number.starts_with('0')));
    let (text, number) = number.map_or((path, 0), |(text, number)| (text, number.parse::<u32>().unwrap_or(0) + 1));
    let mut out = u32::MAX.to_le_bytes().to_vec();
    put_text(&mut out, text);
    out.extend(number.to_le_bytes());
    out.extend([0; 4]);
    out
}

#[cfg(test)]
fn path_text(bytes: &[u8]) -> String {
    let mut reader = Reader { data: bytes, at: 4 };
    let text = reader.text().unwrap_or("").to_owned();
    match reader.u32() { Ok(number) if number > 0 => format!("{text}_{}", number - 1), _ => text }
}

/// "/Game/…/Currency_Gloss" is the thing "/Game/…/Currency_Gloss.Currency_Gloss".
fn asset(short: &str) -> Vec<u8> { path_bytes(&format!("{short}.{}", short.rsplit('/').next().unwrap_or(short))) }

/// A property of an object: where it starts, where its size is, and its value.
#[derive(Clone)]
struct Prop<'a> { name: &'a str, start: usize, size: usize, value: Range<usize> }

fn props(data: &[u8], span: Range<usize>) -> Result<Vec<Prop<'_>>> {
    let (mut reader, mut out) = (Reader { data, at: span.start }, Vec::new());
    loop {
        let start = reader.at;
        let name = reader.name()?;
        if name == "None" { return Ok(out) }
        let kind = reader.name()?;
        let size = reader.at;
        let length = reader.u32()? as usize;
        reader.u32()?;
        match kind {
            "StructProperty" => { reader.name()?; reader.at += 16 }
            "ArrayProperty" | "SetProperty" | "ByteProperty" | "EnumProperty" => { reader.name()?; }
            "MapProperty" => { reader.name()?; reader.name()?; }
            "BoolProperty" => reader.at += 1,
            _ => {}
        }
        reader.at += if data.get(reader.at) == Some(&0) { 1 } else { 17 };
        let value = reader.at..reader.at + length;
        if value.end > span.end { return Err(odd()) }
        reader.at = value.end;
        out.push(Prop { name, start, size, value });
    }
}

struct Object<'a> { class: &'a str, before: Option<usize>, span: Range<usize> }

fn objects(history: &[u8]) -> Result<Vec<Object<'_>>> {
    let mut reader = Reader { data: history, at: 8 };
    let many = reader.u32()? as usize;
    if many > history.len() / 20 { return Err(odd()) }
    let mut all = Vec::with_capacity(many);
    for _ in 0..many {
        let class = reader.text()?;
        reader.at += 12;
        let before = reader.u32()? as i32;
        all.push(Object { class: class.rsplit('.').next().unwrap_or(class), before: usize::try_from(before).ok(), span: 0..0 });
    }
    for one in &mut all {
        let length = history.u64(reader.at)? as usize;
        one.span = reader.at + 8..(reader.at + 8).checked_add(length).filter(|end| *end <= history.len()).ok_or_else(odd)?;
        reader.at = one.span.end;
    }
    if reader.at != history.len() { return Err(odd()) }
    Ok(all)
}

/// An object as it is now: its newest number in the list, and the newest value of each property.
struct Now<'a> { last: usize, id: u32, props: HashMap<&'a str, Prop<'a>>, newest: Vec<Prop<'a>>, all: Vec<Prop<'a>> }

const NUMBER_TAG: &[u8] = b"\x03\0\0\0ID\0\0\0\0\0\x0c\0\0\0IntProperty\0\0\0\0\0\x04\0\0\0\0\0\0\0\0";

/// The number of an object, inside a property that names it.
fn number_in(data: &[u8]) -> Option<u32> { find(data, NUMBER_TAG, 0).and_then(|at| data.u32(at + NUMBER_TAG.len()).ok()) }

struct World<'a> { history: &'a [u8], now: Vec<(&'a str, Now<'a>)>, list: Vec<Object<'a>> }

impl<'a> World<'a> {
    fn read(history: &'a [u8]) -> Result<Self> {
        let list = objects(history)?;
        let (mut place, mut now): (HashMap<usize, usize>, Vec<(&str, Now)>) = (HashMap::new(), Vec::new());
        for (at, one) in list.iter().enumerate() {
            let Some(class) = [INVENTORY, HERO, HUNTER, FRIENDS, GEAR].into_iter().find(|class| *class == one.class) else { continue };
            let found = props(history, one.span.clone())?;
            let index = match one.before {
                Some(before) => *place.get(&before).ok_or_else(odd)?,
                None => {
                    let id = found.iter().find(|prop| prop.name == "ObjectID").and_then(|prop| number_in(&history[prop.value.clone()])).unwrap_or(0);
                    now.push((class, Now { last: at, id, props: HashMap::new(), newest: Vec::new(), all: Vec::new() }));
                    now.len() - 1
                }
            };
            place.insert(at, index);
            let known = &mut now[index].1;
            known.last = at;
            for prop in &found { known.props.insert(prop.name, prop.clone()); known.all.push(prop.clone()) }
            known.newest = found;
        }
        Ok(Self { history, now, list })
    }

    fn of(&self, class: &'static str) -> impl Iterator<Item = &Now<'a>> { self.now.iter().filter(move |one| one.0 == class).map(|one| &one.1) }

    fn number(&self, now: &Now, name: &str) -> Option<i64> { now.props.get(name).and_then(|prop| self.history.i32(prop.value.start).ok()).map(i64::from) }

    fn value(&self, now: &Now, name: &str) -> &'a [u8] { now.props.get(name).map_or(&[], |prop| &self.history[prop.value.clone()]) }

    /// What the team owns: the bytes of its path, how many, and where the count is.
    fn owned(&self) -> Result<Vec<(&'a [u8], i64, usize)>> {
        let mut out: Vec<(&[u8], i64, usize)> = Vec::new();
        let mut places: HashMap<&[u8], usize> = HashMap::new();
        for prop in self.inventory()?.all.iter().filter(|prop| prop.name == "TemplateSet") {
            let mut reader = Reader { data: self.history, at: prop.value.start };
            for _ in 0..reader.u32()? { if let Some(at) = places.remove(reader.path()?) { out[at].2 = 0 } }
            for _ in 0..reader.u32()? {
                let path = reader.path()?;
                let one = (path, i64::from(self.history.i32(reader.at)?), reader.at);
                reader.at += 4;
                match places.get(path) { Some(at) => out[*at] = one, None => { places.insert(path, out.len()); out.push(one) } }
            }
            if reader.at != prop.value.end { return Err(odd()) }
        }
        out.retain(|one| one.2 > 0);
        Ok(out)
    }

    fn inventory(&self) -> Result<&Now<'a>> { self.of(INVENTORY).last().ok_or_else(|| Error::new("This save has no team yet: play until the Abbey first.")) }

    /// The heroes of the team: (code, object).
    fn heroes(&self) -> Vec<(String, &Now<'a>)> {
        let code = |now: &Now| -> Option<String> { let name = Reader { data: self.value(now, "TemplateName_DEBUG"), at: 0 }.text().ok()?.to_owned(); name.strip_prefix("Character_HR_").and_then(|rest| rest.get(..4)).map(str::to_owned) };
        let hunter = self.of(HUNTER).filter(|now| now.props.contains_key("StatRewards")).max_by_key(|now| now.last);
        let mut out: Vec<(String, &Now)> = hunter.into_iter().map(|now| ("HNTR".into(), now)).collect();
        // The first mission has its own heroes: the ones of the team come after them.
        for (code, now) in self.of(HERO).filter(|now| now.props.contains_key("StatRewards")).filter_map(|now| code(now).map(|code| (code, now))) {
            if !NAMES.iter().take(16).any(|one| one.0 == code) { continue }
            match out.iter_mut().find(|one| one.0 == code) { Some(one) if one.1.last < now.last => one.1 = now, Some(_) => {} None => out.push((code, now)) }
        }
        out
    }

    /// The bonuses of a hero: the last value of each one.
    fn bonuses(&self, props: &[Prop]) -> Result<BTreeMap<String, i64>> {
        let mut out = BTreeMap::new();
        for prop in props.iter().filter(|prop| prop.name == "StatRewards") {
            let mut reader = Reader { data: self.history, at: prop.value.start };
            for _ in 0..reader.u32()? { out.remove(reader.name()?.trim_start_matches(STAT)); }
            for _ in 0..reader.u32()? { let name = reader.name()?.trim_start_matches(STAT).to_owned(); out.insert(name, i64::from(reader.u32()? as i32)); }
            if reader.at != prop.value.end { return Err(odd()) }
        }
        Ok(out)
    }

    /// The cards that can still be upgraded.
    fn plain_cards(&self) -> Vec<&Now<'a>> {
        self.of(GEAR).filter(|now| !now.props.contains_key("bRemoved") && self.number(now, "ItemLevel").unwrap_or(0) == 0 && find(self.value(now, "GrantedAbilities"), b"/Ability_HR_", 0).is_some()).collect()
    }

    fn friend(&self, now: &Now) -> Option<&Now<'a>> { let id = number_in(self.value(now, "FriendDataID"))?; self.of(FRIENDS).find(|one| one.id == id) }
}

const STAT: &str = "ECharStatType::";

/// Bytes put in place of others.
struct Edit { span: Range<usize>, new: Vec<u8> }

/// The edits of the whole history, with the sizes of the objects they are in.
fn edited(world: &World, mut edits: Vec<Edit>) -> Vec<u8> {
    let mut grown: HashMap<usize, i64> = HashMap::new();
    for edit in &edits {
        let object = world.list.partition_point(|one| one.span.end < edit.span.start);
        *grown.entry(object).or_default() += edit.new.len() as i64 - edit.span.len() as i64;
    }
    for (object, more) in grown.into_iter().filter(|one| one.1 != 0) {
        let span = &world.list[object].span;
        edits.push(Edit { span: span.start - 8..span.start, new: ((span.len() as i64 + more) as u64).to_le_bytes().to_vec() });
    }
    edits.sort_by_key(|edit| (edit.span.start, edit.span.end));
    let (mut out, mut at) = (Vec::with_capacity(world.history.len() + 4096), 0);
    for edit in edits {
        out.extend(&world.history[at..edit.span.start]);
        out.extend(edit.new);
        at = edit.span.end;
    }
    out.extend(&world.history[at..]);
    out
}

fn put_name(out: &mut Vec<u8>, text: &str) { put_text(out, text); out.extend([0; 4]); }

fn number_prop(name: &str, value: i64) -> Vec<u8> {
    let mut out = Vec::new();
    put_name(&mut out, name);
    put_name(&mut out, "IntProperty");
    out.extend([4, 0, 0, 0, 0, 0, 0, 0, 0]);
    out.extend((value as i32).to_le_bytes());
    out
}

/// Puts a property in the newest version of an object, in place of the one it has.
fn put(edits: &mut Vec<Edit>, world: &World, now: &Now, name: &str, new: Vec<u8>) {
    let span = now.newest.iter().find(|prop| prop.name == name).map_or_else(|| { let end = now.newest.last().map_or(world.list[now.last].span.start, |prop| prop.value.end); end..end }, |prop| prop.start..prop.value.end);
    // Two new properties at the same place follow each other.
    if let Some(edit) = edits.iter_mut().find(|edit| edit.span == span && span.is_empty()) { edit.new.extend(new) } else { edits.push(Edit { span, new }) }
}

// ---- The page ----

fn name_of(code: &str) -> &str { NAMES.iter().find(|one| one.0 == code).map_or(code, |one| one.1) }

fn known() -> &'static HashMap<Vec<u8>, (&'static str, &'static str, &'static str)> {
    static KNOWN: std::sync::OnceLock<HashMap<Vec<u8>, (&str, &str, &str)>> = std::sync::OnceLock::new();
    KNOWN.get_or_init(|| rows().map(|(category, row)| (asset(row[0].text()), (category, row[0].text(), row[1].text()))).collect())
}

fn counted_one(category: &str) -> bool { [MONEY, "Reagents", "Gifts"].contains(&category) }

fn most(category: &str) -> i64 { if category == MONEY { RICH } else { PLENTY } }

fn xp(code: &str, level: i64) -> i64 { data()[if code == "HNTR" { "hunterXp" } else { "xp" }][(level - 1) as usize].as_i64().unwrap_or(0) }

fn team(world: &World, file: &str) -> Result<Sheet> {
    let mut sheet = Sheet { id: "team".into(), file: file.into(), name: "The Abbey".into(), place: "The team".into(), panels_name: "Heroes and cards", ..Sheet::default() };
    let (mut held, mut full) = (HashSet::new(), Map::new());
    for (path, many, _) in world.owned()? {
        let Some((category, id, name)) = known().get(path) else { continue };
        held.insert(*id);
        if many < 1 && !counted_one(category) { held.remove(id); continue }
        if counted_one(category) {
            if many < most(category) { full.insert(id.to_string(), most(category).into()); }
            let mut line = stack(id, *id, name, category, many, most(category));
            line["removable"] = false.into();
            sheet.items.push(line);
        } else { let mut line = single(id, *id, name, category); line["removable"] = false.into(); sheet.items.push(line) }
    }
    sheet.add = data()["items"].as_object().into_iter().flatten().map(|(category, _)| category.as_str()).collect();
    let (cards, heroes) = (world.plain_cards().len(), world.heroes());
    let low = heroes.iter().filter(|(_, now)| world.number(now, "CharacterLevel").unwrap_or(1) < TOP).count();
    let mut weak = 0;
    for (_, now) in &heroes { let bonuses = world.bonuses(&now.all)?; if ["HP", "Attack"].iter().any(|key| bonuses.get(*key).copied().unwrap_or(0) < STRONG) { weak += 1 } }
    sheet.panels.push(panel("heroes", "Every hero", vec![noted(toggle("level", "Level 25", low == 0), &format!("{} of {} heroes", heroes.len() - low, heroes.len())), noted(toggle("god", "God mode: 9,999 more health and offense", weak == 0), &format!("{} of {} heroes", heroes.len() - weak, heroes.len())), noted(toggle("cards", "Every card upgraded", cards == 0), &format!("{cards} cards left"))], "The page of each hero changes one hero only."));
    let missing = |wanted: &[&str], many: &dyn Fn(&str) -> i64| -> Vec<Value> { rows().filter(|(category, row)| wanted.contains(category) && !held.contains(row[0].text())).map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": many(category), "copies": 1 })).collect() };
    let of = |wanted: &[&str]| -> Map<String, Value> { full.iter().filter(|(id, _)| rows().any(|(category, row)| wanted.contains(&category) && row[0] == **id)).map(|(id, many)| (id.clone(), many.clone())).collect() };
    sheet.button("money", "Infinite credits, gloss, essences and blueprints", "coin", "9,999,999 of each one, with intel, compliments and arcane keys.", json!({ "quantities": of(&[MONEY]), "add": missing(&[MONEY], &most) }));
    sheet.button("god", "God mode for every hero", "shield", "9,999 more health and offense: most enemies fall in one card.", if weak > 0 { json!({ "panels": { "heroes": { "god": 1 } } }) } else { json!({}) });
    sheet.button("level", "Every hero at level 25", "star", "With the experience that goes with it.", if low > 0 { json!({ "panels": { "heroes": { "level": 1 } } }) } else { json!({}) });
    sheet.button("cards", "Every card upgraded", "book", "The decks and the spare cards of all heroes.", if cards > 0 { json!({ "panels": { "heroes": { "cards": 1 } } }) } else { json!({}) });
    sheet.button("plants", "999 of every reagent", "herb", "Mushrooms, plants and minerals of the Abbey.", json!({ "quantities": of(&["Reagents"]), "add": missing(&["Reagents"], &most) }));
    sheet.button("gifts", "999 of every gift", "heart", "To become the best friend of everyone: the friendship trophies.", json!({ "quantities": of(&["Gifts"]), "add": missing(&["Gifts"], &most) }));
    sheet.button("recipes", "Every recipe of the combat items", "potion", "To craft them all in C.E.N.T.R.A.L.", json!({ "add": missing(&["Recipes of combat items"], &|_| 1) }));
    sheet.button("look", "Every outfit and color", "body", "The suits, abbey clothes, swimsuits, weapons and palettes of the list, extra content too.", json!({ "add": missing(&["Outfits", "Weapons of the heroes", "Colors", "Photo booth"], &|_| 1) }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. A reagent of the story given early can change a quest that asks for it.".into());
    Ok(sheet)
}

fn hero(world: &World, code: &str, now: &Now, file: &str) -> Result<Sheet> {
    let level = world.number(now, "CharacterLevel").unwrap_or(1);
    let mut sheet = Sheet { id: code.into(), file: file.into(), name: name_of(code).into(), place: format!("Level {level}"), ..Sheet::default() };
    sheet.fields.push(labeled(field("level", level, "Hero", 1, TOP.max(level)), "Level"));
    if let Some(friend) = world.friend(now) {
        let (points, rank) = (world.number(friend, "FriendshipXP").unwrap_or(0), world.number(friend, "FriendLevelIndex").unwrap_or(0));
        sheet.fields.push(labeled(field("friendship", points, "Hero", 0, NEXT[(rank.max(0) as usize).min(NEXT.len() - 1)].max(points)), "Friendship points to the next level"));
    }
    let bonuses = world.bonuses(&now.all)?;
    for (key, label, most) in BONUSES { let value = bonuses.get(key).copied().unwrap_or(0); sheet.fields.push(labeled(field(key, value, "Bonuses, added to the stats", 0, most.max(value)), label)) }
    let next = sheet.fields.iter().find(|one| one["key"] == "friendship").and_then(|one| one["max"].as_i64()).unwrap_or(0);
    let (strong, god) = (sheet.below(&[("level", TOP), ("friendship", next)]), sheet.below(&BONUSES.map(|one| (one.0, one.2))));
    sheet.button("strong", "Level 25 and next friendship level", "star", "The friendship goes up after the next talk, with its rewards.", json!({ "fields": strong }));
    sheet.button("god", "God mode: highest bonuses", "shield", "9,999 of health and offense, critical hits every time.", json!({ "fields": god }));
    Ok(sheet)
}

fn is_file(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".sav") && ["ue4savegame.", "manualsave", "autosave"].iter().any(|start| name.starts_with(start))
}

fn open(path: &Path) -> Result<(PathBuf, Save)> {
    let file = file_of(path, &is_file, "No save here: choose the decrypted folder ManualSave0Day2 or AutoSave of the game.")?;
    let save = Save::read(&files::read(&file)?)?;
    Ok((file, save))
}

pub fn inspect(path: &Path) -> Result {
    let (file, save) = open(path)?;
    let (world, file) = (World::read(&save.history)?, files::name_of(&file));
    let mut characters = vec![team(&world, &file)?.json()];
    for (code, now) in world.heroes() { characters.push(hero(&world, &code, now, &file)?.json()) }
    Ok(json!({ "editor": "midnight-suns", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(data()["items"].as_object().into_iter().flatten().map(|(category, rows)| (category.clone(), items_of(rows).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

/// The bonuses of a hero in its newest version, with other values.
fn put_bonuses(edits: &mut Vec<Edit>, world: &World, now: &Now, wanted: &[(&str, i64)]) -> Result<()> {
    // Only what this version changes is written again: the rest stays in the older ones.
    let mut values = world.bonuses(&now.newest)?;
    for (key, value) in wanted { values.insert((*key).into(), *value); }
    let mut map = vec![0; 4];
    map.extend((values.len() as u32).to_le_bytes());
    for (key, value) in &values { put_name(&mut map, &format!("{STAT}{key}")); map.extend((*value as i32).to_le_bytes()) }
    let mut new = Vec::new();
    for text in ["StatRewards", "MapProperty"] { put_name(&mut new, text) }
    new.extend((map.len() as u64).to_le_bytes());
    for text in ["EnumProperty", "IntProperty"] { put_name(&mut new, text) }
    new.push(0);
    new.extend(map);
    put(edits, world, now, "StatRewards", new);
    Ok(())
}

fn put_level(edits: &mut Vec<Edit>, world: &World, code: &str, now: &Now, level: i64) {
    put(edits, world, now, "CharacterLevel", number_prop("CharacterLevel", level));
    put(edits, world, now, "TotalCharacterLevelXP", number_prop("TotalCharacterLevelXP", xp(code, level.min(TOP))));
}

fn change_team(world: &World, changes: &Value, edits: &mut Vec<Edit>, done: &mut Vec<String>) -> Result<()> {
    let owned: HashMap<&[u8], (i64, usize)> = world.owned()?.into_iter().map(|one| (one.0, (one.1, one.2))).collect();
    let mut wanted: BTreeMap<Vec<u8>, i64> = BTreeMap::new();
    let mut lines = Vec::new();
    for (key, value) in each(changes, "quantities") {
        let path = asset(key);
        let (Some((category, _, name)), Some((now, _))) = (known().get(&path), owned.get(path.as_slice())) else { return gone() };
        let value = clamp(value, 0, most(category).max(*now), "Quantity")?;
        lines.push(format!("{name} x{value}"));
        wanted.insert(path, value);
    }
    counted(done, "Items", lines);
    if !list(changes, "remove").is_empty() { bail!("The game keeps what a hero wears by its name: nothing can be removed here.") }
    let mut lines = Vec::new();
    for one in list(changes, "add") {
        let path = asset(one.key("id").text());
        let Some((category, _, name)) = known().get(&path) else { bail!("Unknown item {}.", one.key("id").text()) };
        let (quantity, copies) = (clamp_or(one.key("quantity"), 1, 1, most(category), "Quantity")?, clamp_or(one.key("copies"), 1, 1, 99, "Copies")?);
        let now = wanted.get(&path).copied().or_else(|| owned.get(path.as_slice()).map(|one| one.0)).unwrap_or(0);
        let value = if counted_one(category) { (now + quantity * copies).min(most(category).max(now)) } else { 1 };
        lines.push(added(name, (value > 1).then_some(value), 1));
        wanted.insert(path, value);
    }
    counted(done, "New items", lines);
    let mut new = Vec::new();
    for (path, value) in &wanted {
        match owned.get(path.as_slice()) {
            Some((_, at)) => edits.push(Edit { span: *at..at + 4, new: (*value as i32).to_le_bytes().to_vec() }),
            None => { new.push([path.as_slice(), &(*value as i32).to_le_bytes()].concat()) }
        }
    }
    if !new.is_empty() {
        let prop = world.inventory()?.all.iter().rev().find(|prop| prop.name == "TemplateSet").ok_or_else(odd)?.clone();
        let mut reader = Reader { data: world.history, at: prop.value.start };
        for _ in 0..reader.u32()? { reader.path()?; }
        let (at, many) = (reader.at, reader.u32()?);
        let bytes = new.concat();
        edits.push(Edit { span: at..at + 4, new: (many + new.len() as u32).to_le_bytes().to_vec() });
        edits.push(Edit { span: prop.size..prop.size + 4, new: ((prop.value.len() + bytes.len()) as u32).to_le_bytes().to_vec() });
        edits.push(Edit { span: prop.value.end..prop.value.end, new: bytes });
    }
    for (key, _) in each(changes.key("panels"), "heroes").filter(|(_, value)| on(value)) {
        let heroes = world.heroes();
        match key {
            "level" => { for (code, now) in heroes.iter().filter(|(_, now)| world.number(now, "CharacterLevel").unwrap_or(1) < TOP) { put_level(edits, world, code, now, TOP) } done.push("Every hero at level 25".into()) }
            "god" => { for (_, now) in &heroes { put_bonuses(edits, world, now, &[("HP", STRONG), ("Attack", STRONG)])? } done.push("God mode for every hero".into()) }
            "cards" => { let cards = world.plain_cards(); done.push(format!("Cards: {} upgraded", cards.len())); for card in cards { put(edits, world, card, "ItemLevel", number_prop("ItemLevel", 1)) } }
            _ => bail!("Unknown value {key}."),
        }
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut save) = open(path)?;
    let (mut done, mut edits) = (Vec::new(), Vec::new());
    let world = World::read(&save.history)?;
    let id = changes.key("character").text();
    if id == "team" || id.is_empty() { change_team(&world, changes, &mut edits, &mut done)? } else {
        let heroes = world.heroes();
        let Some((code, now)) = heroes.iter().find(|one| one.0 == id) else { bail!("{id} is not in this save.") };
        let mut bonuses = Vec::new();
        for (key, value) in each(changes, "fields") {
            match key {
                "level" => { let level = clamp(value, 1, TOP.max(world.number(now, "CharacterLevel").unwrap_or(1)), "Level")?; put_level(&mut edits, &world, code, now, level); done.push(format!("Level = {level}")) }
                "friendship" => {
                    let friend = world.friend(now).ok_or_else(odd)?;
                    let points = clamp(value, 0, NEXT[4].max(world.number(friend, "FriendshipXP").unwrap_or(0)), "Friendship")?;
                    put(&mut edits, &world, friend, "FriendshipXP", number_prop("FriendshipXP", points));
                    done.push(format!("Friendship points = {points}"));
                }
                key => {
                    let Some((key, label, _)) = BONUSES.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
                    let value = clamp(value, 0, i64::from(i32::MAX), label)?;
                    bonuses.push((*key, value));
                    done.push(format!("{label}: {value} more"));
                }
            }
        }
        if !bonuses.is_empty() { put_bonuses(&mut edits, &world, now, &bonuses)? }
    }
    let history = edited(&world, edits);
    World::read(&history)?.owned()?;
    save.history = history;
    let written = keep(&file, &save.write(), |data| if Save::read(data)?.history == save.history { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prop(name: &str, kind: &str, inner: &[&str], value: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        put_name(&mut out, name);
        put_name(&mut out, kind);
        out.extend((value.len() as u64).to_le_bytes());
        for one in inner { put_name(&mut out, one) }
        if kind == "StructProperty" { out.extend([0; 16]) }
        out.push(0);
        out.extend(value);
        out
    }

    fn id(name: &str, number: u32) -> Vec<u8> { let mut value = NUMBER_TAG.to_vec(); value.extend(number.to_le_bytes()); put_name(&mut value, "None"); prop(name, "StructProperty", &["StateObjectID"], &value) }

    fn named(name: &str) -> Vec<u8> { let mut value = Vec::new(); put_name(&mut value, name); prop("TemplateName_DEBUG", "NameProperty", &[], &value) }

    fn things(all: &[(&str, i32)]) -> Vec<u8> {
        let mut value = vec![0; 4];
        value.extend((all.len() as u32).to_le_bytes());
        for (path, many) in all { value.extend(asset(path)); value.extend(many.to_le_bytes()) }
        prop("TemplateSet", "MapProperty", &["ObjectProperty", "IntProperty"], &value)
    }

    fn stats(all: &[(&str, i32)]) -> Vec<u8> {
        let mut value = vec![0; 4];
        value.extend((all.len() as u32).to_le_bytes());
        for (key, many) in all { put_name(&mut value, &format!("{STAT}{key}")); value.extend(many.to_le_bytes()) }
        prop("StatRewards", "MapProperty", &["EnumProperty", "IntProperty"], &value)
    }

    const GLOSS: &str = "/Game/Coda/Templates/Items/Resources/Currencies/Currency_Gloss";

    fn game(stored: bool) -> Vec<u8> {
        let ability = prop("GrantedAbilities", "ArrayProperty", &["StructProperty"], b"x/Ability_HR_BLAD_Strike");
        let all: Vec<(&str, i32, Vec<Vec<u8>>)> = vec![
            (INVENTORY, -1, vec![things(&[(GLOSS, 5)]), id("ObjectID", 1)]),
            (HERO, -1, vec![number_prop("CharacterLevel", 2), stats(&[("HP", 3), ("Block", 4)]), id("FriendDataID", 3), named("Character_HR_BLAD"), id("ObjectID", 2)]),
            (FRIENDS, -1, vec![number_prop("FriendshipXP", 4), id("ObjectID", 3)]),
            (GEAR, -1, vec![ability, id("ObjectID", 4)]),
            ("GameStateFrame", -1, vec![number_prop("NumSessions", 1)]),
            (INVENTORY, 0, vec![things(&[(GLOSS, 7)])]),
            (HERO, 1, vec![number_prop("MissionCount", 9)]),
        ];
        let mut history = vec![1; 8];
        history.extend((all.len() as u32).to_le_bytes());
        for (class, before, _) in &all { put_text(&mut history, &format!("/Script/CodaGame.{class}")); history.extend([2; 12]); history.extend(before.to_le_bytes()) }
        for (_, _, props) in &all { let mut bytes = props.concat(); put_name(&mut bytes, "None"); history.extend((bytes.len() as u64).to_le_bytes()); history.extend(bytes) }
        let mut body = Vec::new();
        for text in ["SerializedHistory", "ArrayProperty"] { put_text(&mut body, text) }
        let size = body.len();
        body.extend([0; 8]);
        put_text(&mut body, "ByteProperty");
        body.extend([0; 5]);
        let list = body.len()..body.len();
        put_text(&mut body, "None");
        let mut head = b"ADOC\x40\0\0\0........EMIT".to_vec();
        head.resize(96, 3);
        Save { head, body, stored, list, size, history }.write()
    }

    #[test]
    fn the_newest_values_are_changed_and_the_sizes_follow() {
        for stored in [true, false] {
            let folder = tests_folder(&format!("midnight-suns-{stored}"));
            let file = folder.join("ue4savegame.dpx.sav");
            std::fs::write(&file, game(stored)).unwrap();
            let before = inspect(&folder).unwrap();
            assert_eq!(before["characters"][0]["inventory"][0]["quantity"], 7, "the newest count");
            assert_eq!(before["characters"][1]["name"], "Blade");
            for preset in items_of(&before["characters"][0]["presets"]) { apply(&folder, &preset["changes"]).unwrap(); }
            let after = inspect(&folder).unwrap();
            assert!(items_of(&after["characters"][0]["presets"]).is_empty(), "{}", after["characters"][0]["presets"]);
            assert_eq!(after["characters"][0]["inventory"].as_array().unwrap().len(), rows().count());
            assert_eq!(after["characters"][1]["place"], "Level 25");
            apply(&folder, &json!({ "character": "BLAD", "fields": { "HP": 50, "Crit": 75, "friendship": 15 } })).unwrap();
            let blade = inspect(&folder).unwrap()["characters"][1].clone();
            let value = |key: &str| items_of(&blade["fields"]).iter().find(|one| one["key"] == key).unwrap()["value"].clone();
            assert_eq!((value("HP"), value("Attack"), value("Crit"), value("friendship")), (json!(50), json!(STRONG), json!(75), json!(15)));
            assert!(apply(&folder, &json!({ "character": "BLAD", "fields": { "level": 99 } })).is_err());
            let mut wrong = std::fs::read(&file).unwrap();
            let last = wrong.len() - 1;
            wrong[last] ^= 1;
            std::fs::write(&file, wrong).unwrap();
            assert!(inspect(&folder).is_err(), "the checksum");
        }
    }

    #[test]
    fn a_number_at_the_end_of_a_name_is_kept_apart() {
        let bytes = path_bytes("/Game/Suit_1602");
        assert_eq!((path_text(&bytes).as_str(), bytes[bytes.len() - 8]), ("/Game/Suit_1602", 0x43));
        assert_eq!(path_text(&path_bytes("/Game/Suit_01")), "/Game/Suit_01");
    }
}
