//! Layer 2: the decompressed `SAV3` payload.
//!
//! Offsets stored *inside* the payload are absolute file offsets that include the
//! outer container header (`base`, normally 3,084), not offsets into the decoded
//! buffer. Every function here takes `base` and converts with [`rel`].
//!
//! Status of each claim (see docs/research.md):
//!   * footer = u32 variable-table offset + `SE`        – plan, 3 sources
//!   * two u32 (NM, RB offsets) at table offset - 10     – plan; trailing 2 bytes unknown
//!   * variable table = u32 count + count x (u32 offset, u32 size)
//!   * `RB` = tag, u32 count, count x (u16 name index, u32 offset) of the top-level `BS` nodes (proven)
//!   * `NM` + `MANU` name table (u8-length Latin-1 names)  – confirmed on 73 saves, see `read_names`
use serde::Serialize;

use super::error::{Error, Result};
use super::reader::Reader;

pub const MAGIC: &[u8; 4] = b"SAV3";
pub const FOOTER_LEN: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct VarEntry {
    pub offset: u32,
    pub size: u32,
}

/// One `RB` entry: the 1-based NM name index of a top-level `BS` and the absolute offset of
/// that `BS`. PROVEN on 118 of 118 fixture files: entry `i` is the `i`-th top-level `BS` in
/// file order (docs/research.md, 2026-11-04 "RB decoded"). Earlier code called `name` "size".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RbEntry {
    pub name: u16,
    pub offset: u32,
}

/// Everything locatable without understanding the variables themselves.
#[derive(Debug, Clone, Serialize)]
pub struct PayloadMap {
    pub base: u32,
    /// Three i32 after `SAV3`. Atvaark saw 54/10/162 on 1.x; 5.x reportedly
    /// saveVersion 66 / gameVersion 29 / buildPatch 0. Field order is UNVERIFIED.
    pub header_ints: [i32; 3],
    pub variable_table_offset: u32,
    pub nm_offset: u32,
    pub rb_offset: u32,
    /// The two bytes after the NM/RB offsets (probably a tag). Kept for Phase 0.
    pub pre_table_bytes: [u8; 2],
    pub variables: Vec<VarEntry>,
    /// Layout expectations that did not hold. Empty on a save that matches the plan.
    pub notes: Vec<String>,
}

/// Absolute file offset -> index into the decoded payload.
pub fn rel(offset: u32, base: u32, len: usize) -> Result<usize> {
    let r = offset
        .checked_sub(base)
        .ok_or_else(|| Error::Payload(format!("offset {offset} is below the container base {base}")))?
        as usize;
    if r > len {
        return Err(Error::Payload(format!("offset {offset} is past the end of the payload")));
    }
    Ok(r)
}

pub fn read_map(payload: &[u8], base: u32) -> Result<PayloadMap> {
    if payload.len() < 4 + 12 + FOOTER_LEN {
        return Err(Error::Truncated("payload shorter than header + footer".into()));
    }
    if &payload[..4] != MAGIC {
        return Err(Error::Payload(format!(
            "expected SAV3 magic, found {:?}",
            String::from_utf8_lossy(&payload[..4])
        )));
    }
    let mut hdr = Reader::at(payload, 4)?;
    let header_ints = [hdr.i32()?, hdr.i32()?, hdr.i32()?];

    // Footer is read first: the whole file is addressed from here.
    let mut foot = Reader::at(payload, payload.len() - FOOTER_LEN)?;
    let variable_table_offset = foot.u32()?;
    if foot.bytes(2)? != b"SE" {
        return Err(Error::Payload("footer does not end in `SE`".into()));
    }

    let vt = rel(variable_table_offset, base, payload.len())?;
    let pre = vt
        .checked_sub(10)
        .ok_or_else(|| Error::Payload("variable table offset leaves no room for the NM/RB pointers".into()))?;
    let mut p = Reader::at(payload, pre)?;
    let nm_offset = p.u32()?;
    let rb_offset = p.u32()?;
    let pre_table_bytes = [p.u8()?, p.u8()?];

    let mut t = Reader::at(payload, vt)?;
    let count = t.u32()? as usize;
    if count.checked_mul(8).is_none_or(|n| n > t.remaining()) {
        return Err(Error::Payload(format!("variable table claims {count} entries but the file is too short")));
    }
    let mut variables = Vec::with_capacity(count);
    for _ in 0..count {
        variables.push(VarEntry {
            offset: t.u32()?,
            size: t.u32()?,
        });
    }

    let mut notes = Vec::new();
    if t.remaining() != FOOTER_LEN {
        notes.push(format!(
            "{} bytes between the end of the variable table and the footer (expected {FOOTER_LEN} for the footer alone)",
            t.remaining() as isize - FOOTER_LEN as isize
        ));
    }

    Ok(PayloadMap {
        base,
        header_ints,
        variable_table_offset,
        nm_offset,
        rb_offset,
        pre_table_bytes,
        variables,
        notes,
    })
}

/// `RB`: tag, u32 count, count x (u16 NM name index, u32 absolute offset), one entry per
/// top-level `BS` in file order. The offsets move when anything before a block changes size;
/// `Document::rebase` rewrites them.
pub fn read_rb(payload: &[u8], map: &PayloadMap) -> Result<Vec<RbEntry>> {
    let at = rel(map.rb_offset, map.base, payload.len())?;
    let mut r = Reader::at(payload, at)?;
    r.expect_tag(b"RB")?;
    let count = r.u32()? as usize;
    if count.checked_mul(6).is_none_or(|n| n > r.remaining()) {
        return Err(Error::Payload(format!("RB claims {count} entries but the file is too short")));
    }
    (0..count)
        .map(|_| {
            Ok(RbEntry {
                name: r.u16()?,
                offset: r.u32()?,
            })
        })
        .collect()
}

/// Closing marker of the name section: the ASCII bytes of "DONE" reversed.
const NAME_TABLE_END: &[u8; 4] = b"ENOD";

/// `NM`: the name table that variables index (1-based) for their name and type.
///
/// Confirmed on 73 distinct real saves (118 files; 5.01 `saveVersion` 67 and older), see
/// docs/research.md. The section runs from the `NM` offset to the 10-byte pointer
/// block before the variable table (its `MANU` token is the last variable-table entry):
///
/// ```text
/// "NM" "MANU"          tags
/// u32 count            number of names
/// u32 0                unknown; 0 on every save, ignored
/// count x (u8 len, len bytes)   Latin-1 names, no terminator
/// u32 0                unknown; 0 on every save, ignored
/// "ENOD"
/// ```
///
/// The section must be consumed exactly; anything else is an error, not a partial table.
/// The layout was first described by Atvaark's W3SavegameEditor (MIT),
/// `ManuVariableParser`; the bytes of real saves decided every detail.
pub fn read_names(payload: &[u8], map: &PayloadMap) -> Result<Vec<String>> {
    let at = rel(map.nm_offset, map.base, payload.len())?;
    let end = rel(map.variable_table_offset, map.base, payload.len())?
        .checked_sub(10)
        .filter(|&e| e >= at)
        .ok_or_else(|| Error::Payload("NM offset is not before the pointer block".into()))?;
    parse_name_section(&payload[at..end])
}

/// Decode the bytes from the `NM` tag up to (not including) the pointer block.
pub fn parse_name_section(section: &[u8]) -> Result<Vec<String>> {
    let mut r = Reader::new(section);
    r.expect_tag(b"NM")?;
    r.expect_tag(b"MANU")?;
    let count = r.u32()? as usize;
    let _unknown = r.u32()?;
    // Every name takes at least its length byte.
    if count > r.remaining() {
        return Err(Error::Payload(format!("name table claims {count} names")));
    }
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        let len = r.u8()? as usize;
        // Latin-1: each byte is the code point of the same value (`Azurite\xa0mineral`).
        names.push(r.bytes(len)?.iter().map(|&b| b as char).collect());
    }
    let _unknown = r.u32()?;
    r.expect_tag(NAME_TABLE_END)?;
    if r.remaining() != 0 {
        return Err(Error::Payload(format!(
            "{} unexpected bytes after ENOD in the name section",
            r.remaining()
        )));
    }
    Ok(names)
}

/// Four-letter tags from the plan. Anything else is read as a two-letter tag: reading
/// "up to four uppercase letters" wrongly swallows the u16 name index that follows a
/// two-letter tag (seen in the first Phase 0 dump: `BSA`, `VLB`, ...).
const LONG_TAGS: [&[u8; 4]; 7] = [b"MANU", b"AVAL", b"PORP", b"SXAP", b"BLCK", b"SBDF", b"EBDF"];

/// The leading ASCII tag of a variable (`BS`, `SS`, `VL`, `MANU`, ...), for the dump.
pub fn tag_of(bytes: &[u8]) -> String {
    if let Some(t) = LONG_TAGS.iter().find(|t| bytes.starts_with(&t[..])) {
        return String::from_utf8_lossy(&t[..]).into_owned();
    }
    // Only the four two-letter tags Atvaark documents (`BS`, `VL`, `OP`, `SS`). Any other pair of
    // uppercase letters is the start of an untagged sub-value (a packed string whose length byte
    // happens to be a letter, e.g. `Q` = 0x51) and counted as `?`.
    match bytes {
        [b'B', b'S', ..] | [b'V', b'L', ..] | [b'O', b'P', ..] | [b'S', b'S', ..] => {
            String::from_utf8_lossy(&bytes[..2]).into_owned()
        }
        _ => "?".into(),
    }
}
