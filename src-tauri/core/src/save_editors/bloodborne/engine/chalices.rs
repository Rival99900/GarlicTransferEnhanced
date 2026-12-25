//! Chalice altars of the Hunter's Dream: six 124-byte dungeon records and
//! their 124-byte progress flags, after the inventory. Layout from Noxde's
//! Chalice Editor, catalogue of 603 dungeons from Argagaes'
//! bloodborne-save-editor-tool (GPL-3.0, resources/chalice_dungeons.json).
//! A dungeon is only ever replaced by another record of the catalogue.

use super::{enums::Error, file::FileData};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const ALTAR_COUNT: usize = 6;
pub const RECORD_SIZE: usize = 124;
const STRIDE: usize = 0x7d;
/// Offsets of the first altar's records, relative to the inventory start.
const DUNGEON_OFFSET: usize = 88_328;
const FLAGS_OFFSET: usize = 102_704;
/// Inventory starts with this marker in every supported save.
const INVENTORY_MARKER: [u8; 4] = [0x40, 0xf0, 0xff, 0xff];
/// Category of research maps reported to crash the game.
pub const CRASH_CATEGORY: &str = "research_crash";

#[derive(Deserialize)]
struct RawCatalogue {
    categories: BTreeMap<String, Vec<RawDungeon>>,
}

#[derive(Deserialize)]
struct RawDungeon {
    glyph: String,
    desc: String,
    record: String,
}

#[derive(Serialize, Debug, Clone)]
pub struct Dungeon {
    pub index: usize,
    pub category: String,
    pub glyph: String,
    pub description: String,
    #[serde(skip)]
    pub record: [u8; RECORD_SIZE],
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Altar {
    pub slot: usize,
    pub empty: bool,
    /// Index in the catalogue, `None` for an empty altar or an unlisted record.
    pub dungeon: Option<usize>,
    /// First bytes of the record (map identifiers), shown for unlisted dungeons.
    pub prefix: String,
}

/// Order of the categories in the editor.
pub const CATEGORIES: [&str; 6] = [
    "farming",
    "equipment",
    "bloodgems",
    "testing",
    "research",
    CRASH_CATEGORY,
];

pub fn catalogue() -> &'static [Dungeon] {
    static DUNGEONS: OnceLock<Vec<Dungeon>> = OnceLock::new();
    DUNGEONS.get_or_init(|| {
        let raw: RawCatalogue =
            serde_json::from_str(include_str!("../../../../data/save-editors/bloodborne/chalice_dungeons.json"))
                .expect("chalice_dungeons.json is valid");
        let mut dungeons = Vec::new();
        for category in CATEGORIES {
            for entry in raw.categories.get(category).into_iter().flatten() {
                let mut record = [0u8; RECORD_SIZE];
                hex_into(&entry.record, &mut record).expect("dungeon records are hexadecimal");
                dungeons.push(Dungeon {
                    index: dungeons.len(),
                    category: category.to_string(),
                    glyph: entry.glyph.clone(),
                    description: entry.desc.clone(),
                    record,
                });
            }
        }
        dungeons
    })
}

fn hex_into(text: &str, out: &mut [u8]) -> Result<(), Error> {
    if text.len() != out.len() * 2 {
        return Err(Error::CustomError("Invalid dungeon record length."));
    }
    for (index, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16)
            .map_err(|_| Error::CustomError("Invalid dungeon record."))?;
    }
    Ok(())
}

/// An altar that has never received a chalice.
fn empty_record() -> [u8; RECORD_SIZE] {
    let mut record = [0xffu8; RECORD_SIZE];
    record[..12].copy_from_slice(&[0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0, 0x80, 0, 0, 0]);
    record[92..].fill(0);
    record
}

/// Progress flags written with a new dungeon (Noxde's Chalice Editor): the
/// altar is active and the dungeon starts unexplored.
fn active_flags() -> [u8; RECORD_SIZE] {
    let mut flags = [0u8; RECORD_SIZE];
    flags[..6].copy_from_slice(&[0x30, 0, 0x03, 0xe8, 0, 0x04]);
    flags[16..18].copy_from_slice(&[0x03, 0x02]);
    flags
}

fn record_offset(file: &FileData, slot: usize, base: usize) -> Result<usize, Error> {
    if !(1..=ALTAR_COUNT).contains(&slot) {
        return Err(Error::CustomError("Choose an altar from 1 to 6."));
    }
    let start = file.offsets.inventory.0;
    let last = start + FLAGS_OFFSET + STRIDE * (ALTAR_COUNT - 1) + RECORD_SIZE;
    if file.bytes.get(start..start + 4) != Some(&INVENTORY_MARKER[..]) || last > file.bytes.len() {
        return Err(Error::CustomError(
            "This save does not have a supported altar layout.",
        ));
    }
    Ok(start + base + STRIDE * (slot - 1))
}

/// Ranges of the dungeon record and the progress flags of an altar (byte editor).
pub fn ranges(file: &FileData, slot: usize) -> Result<[(usize, usize); 2], Error> {
    Ok([
        (record_offset(file, slot, DUNGEON_OFFSET)?, RECORD_SIZE),
        (record_offset(file, slot, FLAGS_OFFSET)?, RECORD_SIZE),
    ])
}

pub fn altars(file: &FileData) -> Result<Vec<Altar>, Error> {
    let empty = empty_record();
    (1..=ALTAR_COUNT)
        .map(|slot| {
            let start = record_offset(file, slot, DUNGEON_OFFSET)?;
            let record = &file.bytes[start..start + RECORD_SIZE];
            Ok(Altar {
                slot,
                empty: record == empty,
                dungeon: catalogue()
                    .iter()
                    .find(|dungeon| dungeon.record == record)
                    .map(|dungeon| dungeon.index),
                prefix: record[..8]
                    .iter()
                    .map(|byte| format!("{byte:02X}"))
                    .collect::<Vec<_>>()
                    .join(" "),
            })
        })
        .collect()
}

/// Puts a dungeon of the catalogue on an altar. Dungeons reported to crash
/// are refused unless `allow_crash` is set.
pub fn assign(
    file: &mut FileData,
    slot: usize,
    index: usize,
    allow_crash: bool,
) -> Result<Vec<Altar>, Error> {
    let dungeon = catalogue()
        .get(index)
        .ok_or(Error::CustomError("Unknown dungeon."))?;
    if dungeon.category == CRASH_CATEGORY && !allow_crash {
        return Err(Error::CustomError(
            "This dungeon is reported to crash the game.",
        ));
    }
    let record = record_offset(file, slot, DUNGEON_OFFSET)?;
    let flags = record_offset(file, slot, FLAGS_OFFSET)?;
    file.bytes[record..record + RECORD_SIZE].copy_from_slice(&dungeon.record);
    file.bytes[flags..flags + RECORD_SIZE].copy_from_slice(&active_flags());
    altars(file)
}

