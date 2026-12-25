//! Shortcuts (doors, levers, elevators): one event-flag bit each, after the
//! username like the boss and lamp flags. Table from Argagaes'
//! bloodborne-save-editor-tool (GPL-3.0, resources/shortcuts.json): five
//! entries of Central Yharnam were opened and locked again in game one by one,
//! the 60 others are inferred from an all-shortcuts save comparison.

use super::{constants::USERNAME_TO_AOB, enums::Error, file::FileData};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct Shortcut {
    pub name: String,
    pub area: String,
    pub map: String,
    #[serde(rename = "eventFlag")]
    pub event_flag: u32,
    pub offset: usize,
    pub mask: u8,
    pub verified: bool,
    #[serde(rename = "internalName")]
    pub internal_name: String,
    /// Candidate positions in map coordinates (x, y, z), for the area maps.
    #[serde(default)]
    pub positions: Vec<[f32; 3]>,
}

#[derive(Deserialize)]
struct RawTable {
    shortcuts: Vec<Shortcut>,
}

#[derive(Deserialize, Debug, Clone, Copy)]
pub struct ShortcutChange {
    #[serde(rename = "eventFlag")]
    pub event_flag: u32,
    pub open: bool,
}

pub fn catalogue() -> &'static [Shortcut] {
    static SHORTCUTS: OnceLock<Vec<Shortcut>> = OnceLock::new();
    SHORTCUTS.get_or_init(|| {
        serde_json::from_str::<RawTable>(include_str!("../../../../data/save-editors/bloodborne/shortcuts.json"))
            .expect("shortcuts.json is valid")
            .shortcuts
    })
}

/// File offset of a shortcut bit, refused outside the event-flag area.
pub fn byte_offset(file: &FileData, shortcut: &Shortcut) -> Result<usize, Error> {
    let offset = file
        .offsets
        .username
        .checked_add(USERNAME_TO_AOB)
        .and_then(|base| base.checked_add(shortcut.offset))
        .ok_or(Error::CustomError("Shortcut flag offset overflow."))?;
    if shortcut.mask.count_ones() != 1
        || file.offsets.lced_offset == 0
        || offset >= file.bytes.len().min(file.offsets.lced_offset)
    {
        return Err(Error::CustomError(
            "Shortcut flags are outside this save's flag area.",
        ));
    }
    Ok(offset)
}

/// Open state of every shortcut, in catalogue order.
pub fn states(file: &FileData) -> Result<Vec<bool>, Error> {
    catalogue()
        .iter()
        .map(|shortcut| Ok(file.bytes[byte_offset(file, shortcut)?] & shortcut.mask != 0))
        .collect()
}

/// Opens or locks the given shortcuts. Every change is checked first, so an
/// unknown flag leaves the save untouched.
pub fn apply(file: &mut FileData, changes: &[ShortcutChange]) -> Result<Vec<bool>, Error> {
    let mut writes = Vec::with_capacity(changes.len());
    for change in changes {
        let shortcut = catalogue()
            .iter()
            .find(|shortcut| shortcut.event_flag == change.event_flag)
            .ok_or(Error::CustomError("Unknown shortcut."))?;
        writes.push((byte_offset(file, shortcut)?, shortcut.mask, change.open));
    }
    for (offset, mask, open) in writes {
        if open {
            file.bytes[offset] |= mask;
        } else {
            file.bytes[offset] &= !mask;
        }
    }
    states(file)
}

