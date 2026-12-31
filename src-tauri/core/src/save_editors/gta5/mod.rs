//! Grand Theft Auto V, story mode (SGTA50000 to SGTA50014, SGTA50015 for the
//! autosave).
//!
//! What the save holds and how it is changed comes from GtaVEditor by nikankad
//! (Apache-2.0, see data/save-editors/gta-5), written again in Rust: the format,
//! the names, the garages, the missions and the collectibles. The PS4 container
//! (its key and the checksum of the title) comes from save-decrypters by bucanero
//! (GPL-3.0).
//!
//! ```text
//! 0x000  version (1), then the title of the slot (UTF-16, 0x100 bytes)
//! 0x104  checksum of the title
//! 0x114  the body: AES-256-ECB, or already open when a tool decrypted it
//!        blocks { name, size, data }: PSIN, PMAP, PSCH, PSIG, CHKS
//! ```
mod cars;
mod people;
mod pso;
mod world;

use super::common::*;
use super::resident_evil_classics::finish;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes256;
use pso::{checksum, joaat, small, Big, Node, Pso};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const KEY: [u8; 32] = [0x16, 0x85, 0xFF, 0xA3, 0x8D, 0x01, 0x0F, 0x0D, 0xFE, 0x66, 0x1C, 0xF9, 0xB5, 0x57, 0x2C, 0x50, 0x0D, 0x80, 0x26, 0x48, 0xDB, 0x37, 0xB9, 0xED, 0x0F, 0x48, 0xC5, 0x73, 0x42, 0xC0, 0x22, 0xF5];
const SEED: u32 = 0x3FAC_7125;
const TITLE: std::ops::Range<usize> = 4..0x104;
/// Where the body starts: on PS4, then in a PC save that a tool opened.
const BODIES: [usize; 2] = [0x114, 0x108];
const BIGGEST: u64 = 16 << 20;
const WHO: [&str; 3] = ["Michael", "Franklin", "Trevor"];
/// The story of the game, under the root of the document.
const SCRIPT: [u32; 3] = [0x4B04_1FD7, 0x7771_4C97, 0x412D_DFE6];
/// What its second part is called since the update of August 2024, and on PS5.
const NEWER: u32 = 0xB08F_5BE3;

pub fn is_save(name: &str) -> bool {
    name.len() == 9 && name.get(..5).is_some_and(|start| start.eq_ignore_ascii_case("SGTA5")) && name.as_bytes()[5..].iter().all(u8::is_ascii_digit)
}

fn data(name: &str) -> &'static Value {
    static TABLES: OnceLock<Vec<(&'static str, Value)>> = OnceLock::new();
    let all = TABLES.get_or_init(|| ["vehicles", "paints", "looks", "weapons", "clothes", "story"].map(|name| (name, serde_json::from_str(crate::data::text(&format!("save-editors/gta-5/{name}.json"))).expect("the tables of GTA V are valid"))).into());
    &all.iter().find(|table| table.0 == name).expect("this table exists").1
}

fn rows(table: &str, name: &str) -> &'static [Value] { crate::js::list(&data(table)[name]) }

// ── The statistics ──

/// A list of (hash of the name, value): whole numbers, decimal ones, and long ones.
/// On PC the hashes rise from one end to the other; on PS4 they do not.
struct Stats(HashMap<u32, usize>);

impl Stats {
    /// The part of the document that holds a statistic every save has.
    fn find(pso: &Pso, anchor: &str, step: usize) -> Result<Self> {
        let (wanted, mut from) = (small(anchor), 0);
        while let Some(at) = find(&pso.data, &wanted.to_be_bytes(), from) {
            from = at + 1;
            let Some(part) = pso.part_of(at).filter(|part| (at - part.start).is_multiple_of(step)) else { continue };
            let places: HashMap<u32, usize> = part.step_by(step).filter_map(|at| Some((pso.data.big(at).ok()?, at + 4))).collect();
            if places.len() > 16 { return Ok(Self(places)) }
        }
        bail!("The statistics of this save were not found.")
    }

    fn place(&self, name: &str) -> Option<usize> { self.0.get(&small(name)).copied() }
}

// ── The save ──

struct Save { head: Vec<u8>, blocks: Vec<([u8; 4], Vec<u8>)>, rest: Vec<u8>, sealed: bool, pso: Pso, script: Node, whole: Stats, decimal: Stats, long: Stats }

fn blocks(data: &mut [u8], encrypt: bool) {
    let cipher = Aes256::new(GenericArray::from_slice(&KEY));
    for block in data.as_chunks_mut::<16>().0 {
        let block = GenericArray::from_mut_slice(block);
        if encrypt { cipher.encrypt_block(block) } else { cipher.decrypt_block(block) }
    }
}

impl Save {
    fn from(file: &[u8]) -> Result<Self> {
        if file.big(0)? != 1 || file.len() < 0x1000 { bail!("This is not a save of Grand Theft Auto V.") }
        let open = BODIES.into_iter().find(|at| file[*at..].starts_with(b"PSIN"));
        let start = open.unwrap_or(BODIES[0]);
        let mut body = file[start..].to_vec();
        if open.is_none() {
            blocks(&mut body, false);
            if !body.starts_with(b"PSIN") { bail!("This is not a story mode save of Grand Theft Auto V, or it is still encrypted by the console.") }
        }
        let (mut found, mut at) = (Vec::new(), 0);
        while found.last().is_none_or(|(name, _): &([u8; 4], Vec<u8>)| name != b"CHKS") {
            let (name, size) = (body.at::<4>(at)?, body.big(at + 4)? as usize);
            let end = at.checked_add(size).filter(|end| size >= 8 && *end <= body.len()).ok_or_else(|| Error::new("The blocks of this save are damaged."))?;
            found.push((name, body[at + 8..end].to_vec()));
            at = end;
        }
        let mut take = |name: &[u8; 4]| found.iter_mut().find(|block| &block.0 == name).map(|block| if name == b"PSIN" { std::mem::take(&mut block.1) } else { block.1.clone() }).ok_or_else(|| Error::new("A part of this save is missing."));
        let pso = Pso::open(take(b"PSIN")?, &take(b"PMAP")?, &take(b"PSCH")?)?;
        let script = pso.path(&pso.root(), &SCRIPT).or_else(|| pso.path(&pso.root(), &[SCRIPT[0], NEWER, SCRIPT[2]])).ok_or_else(|| Error::new("The story of this save was not found."))?;
        let [whole, decimal, long] = [("SP0_TOTAL_CASH", 8), ("TOTAL_PROGRESS_MADE", 8), ("SP0_TOTAL_PLAYING_TIME", 12)].map(|(anchor, step)| Stats::find(&pso, anchor, step));
        Ok(Self { head: file[..start].to_vec(), blocks: found, rest: body[at..].to_vec(), sealed: open.is_none(), whole: whole?, decimal: decimal?, long: long?, pso, script })
    }

    fn bytes(&self) -> Result<Vec<u8>> {
        let mut body = Vec::new();
        let mut sum = 0;
        for (name, data) in &self.blocks {
            let data = if name == b"PSIN" { &self.pso.data } else { data };
            sum = body.len() + 8;
            body.extend(name);
            body.extend((data.len() as u32 + 8).to_be_bytes());
            body.extend(data);
        }
        // The size and the checksum count as 0 in the checksum itself.
        body.set(sum, &[0; 8])?;
        let hash = checksum(&body, SEED);
        let size = body.len() as u32;
        body.put_big(sum, size)?;
        body.put_big(sum + 4, hash)?;
        body.extend(&self.rest);
        if self.sealed { blocks(&mut body, true) }
        let mut file = self.head.clone();
        if file.len() == BODIES[0] {
            let title = checksum(&file[TITLE], checksum(&1u32.to_le_bytes(), 0));
            file.put_big(TITLE.end, title)?;
        }
        file.extend(body);
        Ok(file)
    }

    fn title(&self) -> String {
        let letters: Vec<u16> = self.head[TITLE].as_chunks::<2>().0.iter().map(|two| u16::from_le_bytes(*two)).take_while(|letter| *letter != 0).collect();
        String::from_utf16_lossy(&letters)
    }

    // Statistics

    fn stat(&self, name: &str) -> Option<i32> { self.whole.place(name).map(|at| self.pso.data.big(at).unwrap_or(0) as i32) }

    /// Nothing happens when this save does not hold the statistic.
    fn set_stat(&mut self, name: &str, value: i64) -> Result<()> {
        if let Some(at) = self.whole.place(name) { return self.pso.data.put_big(at, value as u32) }
        if let Some(at) = self.decimal.place(name) { return self.pso.data.put_big(at, (value as f32).to_bits()) }
        Ok(())
    }

    fn long(&self, name: &str) -> Option<u64> { self.long.place(name).and_then(|at| self.pso.data.at(at).ok()).map(u64::from_be_bytes) }

    fn set_long(&mut self, name: &str, value: u64) -> Result<()> {
        match self.long.place(name) { Some(at) => self.pso.data.set(at, &value.to_be_bytes()), None => Ok(()) }
    }

    // Places of the script

    fn named(&self, names: &[&str]) -> Option<Node> { self.pso.path(&self.script, &names.iter().map(|name| joaat(name)).collect::<Vec<_>>()) }

    fn under(&self, names: &[u32]) -> Option<Node> { self.pso.path(&self.script, names) }
}

/// Bits of a number, as many as asked from the lowest one.
fn low_bits(count: u32) -> i32 { ((1i64 << count) - 1) as i32 }

// ── The page ──

fn slot_of(name: &str) -> String {
    match name.get(5..).and_then(|number| number.parse::<u32>().ok()) { Some(15) => "Autosave".into(), Some(number) => format!("Slot {}", number + 1), None => name.into() }
}

fn sheet(save: &Save, name: &str) -> Result<Value> {
    let place = slot_of(name);
    let mut characters: Vec<Value> = (0..WHO.len()).map(|who| people::sheet(save, who, name)).collect::<Result<_>>()?;
    characters.push(world::sheet(save, name, &place));
    Ok(json!({ "editor": "gta-5", "characters": characters, "vehicles": cars::vehicles(), "paints": rows("paints", "paints"), "looks": data("looks") }))
}

fn read(path: &Path) -> Result<(PathBuf, Save)> {
    let file = if files::is_file(path) { path.to_path_buf() } else {
        files::entries(path)?.into_iter().find(|entry| entry.file && is_save(&entry.name)).map(|entry| entry.path).ok_or_else(|| Error::new("No SGTA50000 here: choose the decrypted save folder of Grand Theft Auto V."))?
    };
    if files::stat(&file).is_some_and(|stat| stat.len() > BIGGEST) { bail!("This is not a save of Grand Theft Auto V.") }
    let save = Save::from(&files::read(&file)?)?;
    Ok((file, save))
}

pub fn inspect(path: &Path) -> Result {
    let (file, save) = read(path)?;
    sheet(&save, &files::name_of(&file))
}

/// The weapons, by category.
pub fn catalog() -> Value {
    let mut all = Map::new();
    for (index, weapon) in rows("weapons", "weapons").iter().enumerate() {
        let most = weapon[5].as_i64().unwrap_or(0);
        let entry = json!({ "id": index, "name": weapon[1], "category": weapon[2], "max": if most > 1 { 9_999_999 } else { 1 }, "single": most == 0, "gun": most > 1, "quantity": most.max(1), "stack": most.max(1) });
        all.entry(weapon[2].text()).or_insert_with(|| json!([])).as_array_mut().expect("a category is a list").push(entry);
    }
    all.into()
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut save) = read(path)?;
    let mut done = Vec::new();
    match changes.key("character").text() {
        "world" => world::apply(&mut save, changes, &mut done)?,
        who => {
            let who = who.parse::<usize>().ok().filter(|who| *who < WHO.len()).ok_or_else(|| Error::new("Unknown character."))?;
            people::apply(&mut save, who, changes, &mut done)?;
            cars::apply(&mut save, who, changes.key("parking"), &mut done)?;
        }
    }
    let written = save.bytes()?;
    finish(&file, &written, |data| {
        let again = Save::from(data)?;
        if again.pso.data != save.pso.data || again.bytes()? != written { bail!("The checksum does not match.") }
        Ok(())
    }, done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A document with only what the editor needs: the story, the armour of the
    /// three characters, and the statistics.
    fn made() -> Vec<u8> { made_with(SCRIPT[1]) }

    fn made_with(second: u32) -> Vec<u8> {
        let (mut psin, mut parts) = (vec![0u8; 8], Vec::new());
        let mut part = |kind: u32, data: Vec<u8>| { parts.push((kind, psin.len() + 8, data.len())); psin.extend(data); };
        let armour: Vec<u8> = [10u32, 20, 30].iter().flat_map(|value| value.to_be_bytes()).collect();
        part(1, armour);
        for (anchor, long) in [("SP0_TOTAL_CASH", false), ("TOTAL_PROGRESS_MADE", false), ("SP0_TOTAL_PLAYING_TIME", true)] {
            // Not sorted, like on PS4.
            let names = (0..20).map(|number| 9_000 - number * 7).chain([small(anchor), small("SP1_TOTAL_CASH") + u32::from(anchor != "SP0_TOTAL_CASH")]);
            part(9, names.flat_map(|name| { let mut line = name.to_be_bytes().to_vec(); line.extend(if long { vec![0; 8] } else { vec![0; 4] }); line }).collect());
        }
        let mut pmap = vec![0, 0, 0, 1, 0, parts.len() as u8, 0x70, 0x70];
        for (kind, at, size) in parts { for value in [kind, at as u32, 0, size as u32] { pmap.extend(value.to_be_bytes()) } }
        // Three structures in one another, then the one of the characters, which is a list of three numbers.
        let kinds: [&[(u32, [u8; 4], u32)]; 5] = [&[(SCRIPT[0], [0x0C, 0, 0, 0], 2)], &[(second, [0x0C, 0, 0, 0], 3)], &[(SCRIPT[2], [0x0C, 0, 0, 0], 4)], &[(0x6228_52C8, [0x0C, 0, 0, 0], 5)], &[(0x100, [5, 0, 0, 0], 0), (0x9CDB_82CB, [0x0D, 1, 0, 0], 3 << 16)]];
        let (mut index, mut body) = (Vec::new(), Vec::new());
        for (number, fields) in kinds.iter().enumerate() {
            index.extend((number as u32 + 1).to_be_bytes());
            index.extend((8 + 4 + kinds.len() as u32 * 8 + body.len() as u32).to_be_bytes());
            body.extend((fields.len() as u32).to_be_bytes());
            body.extend([0, 0, 0, 12, 0, 0, 0, 0]);
            for (name, kind, link) in *fields { body.extend(name.to_be_bytes()); body.extend(kind); body.extend(link.to_be_bytes()) }
        }
        let psch = [(kinds.len() as u32).to_be_bytes().to_vec(), index, body].concat();
        let mut file = vec![0u8; BODIES[0]];
        file[3] = 1;
        file[4] = b'A';
        for (name, data) in [(b"PSIN", psin), (b"PMAP", pmap), (b"PSCH", psch), (b"PSIG", vec![0; 0x1000]), (b"CHKS", vec![0; 12])] {
            file.extend(name);
            file.extend((data.len() as u32 + 8).to_be_bytes());
            file.extend(data);
        }
        while !(file.len() - BODIES[0]).is_multiple_of(16) { file.push(0) }
        Save::from(&file).unwrap().bytes().unwrap()
    }

    #[test]
    fn money_armour_and_the_seal_change_and_the_rest_stays() {
        let folder = files::temporary_folder(&std::env::temp_dir(), "gte-gta5-").unwrap();
        let file = folder.join("SGTA50003");
        let before = made();
        std::fs::write(&file, &before).unwrap();
        let shown = inspect(&folder).unwrap();
        assert_eq!((shown["characters"].as_array().unwrap().len(), shown["characters"][3]["about"][0][1].text(), shown["characters"][1]["name"].text()), (4, "Slot 4", "Franklin"));
        apply(&file, &json!({ "character": "1", "fields": { "Money": 5_000_000, "Armour": 100 } })).unwrap();
        let after = files::read(&file).unwrap();
        let save = Save::from(&after).unwrap();
        assert_eq!((save.stat("SP1_TOTAL_CASH"), save.stat("SP0_TOTAL_CASH"), save.sealed), (Some(5_000_000), Some(0), false));
        let armour: Vec<_> = (0..3).map(|who| people::sheet(&save, who, "").unwrap()["fields"].as_array().unwrap().iter().find(|field| field["key"] == "Armour").unwrap()["value"].clone()).collect();
        assert_eq!(armour, [10, 100, 30]);
        // The money, the armour and the checksum: nothing else.
        assert!((0..before.len()).filter(|at| before[*at] != after[*at]).count() <= 12);
        apply(&file, &json!({ "character": "world", "panels": { "file": { "sealed": 1 } } })).unwrap();
        let sealed = files::read(&file).unwrap();
        assert!(sealed.len() == after.len() && !sealed[BODIES[0]..].starts_with(b"PSIN") && Save::from(&sealed).unwrap().sealed);
        apply(&file, &json!({ "character": "world", "panels": { "file": { "sealed": 0 } } })).unwrap();
        assert_eq!(files::read(&file).unwrap(), after);
        assert!(Save::from(&after[..after.len() - 0x800]).is_err() && Save::from(&[0; 0x2000]).is_err());
        // The PS5 has another name for one part of the story.
        std::fs::write(&file, made_with(NEWER)).unwrap();
        assert_eq!(inspect(&folder).unwrap()["characters"].as_array().unwrap().len(), 4);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_tables_are_the_ones_of_the_game() {
        assert_eq!((small("adder"), joaat("WEAPONS") == small("WEAPONS")), (0xB779_A091, false));
        assert!(is_save("SGTA50015") && !is_save("SGTA5001") && !is_save("SARC0001"));
        let places: Vec<_> = rows("weapons", "weapons").iter().map(|row| (row[3].clone(), row[8].clone())).collect();
        assert!((1..places.len()).all(|index| !places[..index].contains(&places[index])), "two weapons in one place");
        assert_eq!((rows("story", "missions").len(), rows("story", "strangers").len()), (93, 63));
    }
}
