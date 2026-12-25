//! Event flags by number. The flag pool is laid out in groups of 1,000 flags
//! (125 bytes); the group offset comes from Argagaes' vanilla pool mapping
//! (bloodborne-save-editor-tool, flag-group-layout.js, GPL-3.0). The same
//! formula gives exactly the offset and mask of the 44 lamps and the 65
//! shortcuts of our tables (tested in `formula_matches_known_tables`).
//!
//! NPC quest flags (resources/npc_quests.json) come from the game's talk and
//! event scripts, through Argagaes' research. None is a tested quest recipe.

use super::{constants::USERNAME_TO_AOB, enums::Error, file::FileData};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Map ids of the vanilla pool, in pool order.
const MAPS: [(u32, u32); 17] = [
    (21, 0),
    (21, 1),
    (22, 0),
    (23, 0),
    (24, 0),
    (24, 1),
    (24, 2),
    (25, 0),
    (26, 0),
    (27, 0),
    (28, 0),
    (29, 0),
    (32, 0),
    (33, 0),
    (34, 0),
    (35, 0),
    (36, 0),
];

fn global_slot(kind: u32) -> Option<u32> {
    match kind {
        0 => Some(0),
        1 => Some(1),
        5 => Some(2),
        6 => Some(3),
        7 => Some(4),
        _ => None,
    }
}

fn map_type_slot(kind: u32) -> Option<u32> {
    match kind {
        1 => Some(0),
        5 => Some(1),
        6 => Some(2),
        7 => Some(3),
        9 => Some(4),
        _ => None,
    }
}

/// Offset of a 1,000-flag group from the flag base, when the group is part of
/// the vanilla pool.
pub fn group_offset(group: u32) -> Option<usize> {
    let id = u64::from(group) * 1000;
    if id > u64::from(u32::MAX) {
        return None;
    }
    let id = id as u32;
    let kind = id / 10_000_000;
    let area = (id / 100_000) % 100;
    let block = (id / 10_000) % 10;
    let z = (id / 1000) % 10;
    let key = if id < 10_000 {
        z * 5
    } else if let Some(slot) = global_slot(kind).filter(|_| area == 0 && block == 0) {
        slot + z * 5
    } else {
        let slot = map_type_slot(kind)?;
        let map = MAPS
            .iter()
            .position(|&(a, b)| a == area && b == block)
            .map(|index| index as u32)
            .or(match area {
                40 => Some(11),
                41..=46 if block == 0 => Some(17 + area - 41),
                _ => None,
            })?;
        z * 115 + 50 + 23 * slot + map
    };
    (key < 1200).then_some(377 + key as usize * 125)
}

/// Offset from the flag base and bit mask of an event flag.
pub fn relative_address(flag: u32) -> Option<(usize, u8)> {
    let base = group_offset(flag / 1000)?;
    let bit = flag % 1000;
    Some((base + bit as usize / 8, 0x80 >> (bit % 8)))
}

/// File offset and mask of an event flag, refused outside the flag area.
pub fn address(file: &FileData, flag: u32) -> Result<(usize, u8), Error> {
    let (relative, mask) =
        relative_address(flag).ok_or(Error::CustomError("This flag is not in the known pool."))?;
    let offset = file.offsets.username + USERNAME_TO_AOB + relative;
    if file.offsets.lced_offset == 0 || offset >= file.bytes.len().min(file.offsets.lced_offset) {
        return Err(Error::CustomError(
            "This flag is outside the save's flag area.",
        ));
    }
    Ok((offset, mask))
}

/// State of each flag, `None` when the flag cannot be located.
pub fn read(file: &FileData, flags: &[u32]) -> Vec<Option<bool>> {
    flags
        .iter()
        .map(|&flag| {
            address(file, flag)
                .ok()
                .map(|(offset, mask)| file.bytes[offset] & mask != 0)
        })
        .collect()
}

#[derive(Deserialize, Debug, Clone, Copy)]
pub struct FlagChange {
    pub flag: u32,
    pub on: bool,
}

/// Writes the changes; every flag is located first, so an unknown flag leaves
/// the save untouched.
pub fn write(file: &mut FileData, changes: &[FlagChange]) -> Result<(), Error> {
    let writes = changes
        .iter()
        .map(|change| Ok((address(file, change.flag)?, change.on)))
        .collect::<Result<Vec<_>, Error>>()?;
    for ((offset, mask), on) in writes {
        if on {
            file.bytes[offset] |= mask;
        } else {
            file.bytes[offset] &= !mask;
        }
    }
    Ok(())
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct QuestFlag {
    pub id: u32,
    pub section: String,
    pub note: String,
    #[serde(default)]
    pub marker: bool,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct NpcQuest {
    pub name: String,
    pub area: String,
    pub route: String,
    pub rewards: String,
    #[serde(rename = "flagsNote")]
    pub flags_note: String,
    pub range: Option<[u32; 2]>,
    pub flags: Vec<QuestFlag>,
}

#[derive(Deserialize)]
struct RawQuests {
    npcs: Vec<NpcQuest>,
}

pub fn npc_quests() -> &'static [NpcQuest] {
    static QUESTS: OnceLock<Vec<NpcQuest>> = OnceLock::new();
    QUESTS.get_or_init(|| {
        serde_json::from_str::<RawQuests>(include_str!("../../../../data/save-editors/bloodborne/npc_quests.json"))
            .expect("npc_quests.json is valid")
            .npcs
    })
}

