//! "Packed strings": the length-prefixed strings used for fact identifiers and names.
//!
//! Layout (from the plan; confirmed by Phase 0 round-trip of real facts):
//!   byte 0: bit 7 = single-byte (ANSI) characters, bit 6 = "more length bytes follow",
//!           bits 0..5 = low 6 bits of the length (in characters).
//!   next bytes: 7 more length bits each, bit 7 = "another length byte follows".
//!   body: `len` bytes (ANSI) or `len` UTF-16LE code units (2 bytes each).
//!
//! The 5.0.0c bug re-encoded Latin-1 identifiers as UTF-8 on every save. Writing
//! therefore picks ANSI whenever every char fits in Latin-1, and never "widens".
use super::error::{Error, Result};
use super::reader::Reader;

/// Upper bound on a decoded length. The 5.0.0c bug produced identifiers up to 512x
/// longer than normal; anything past this is corruption, not data.
const MAX_LEN: usize = 1 << 20;

/// (one byte per character, the bytes of the characters)
fn span<'a>(r: &mut Reader<'a>) -> Result<(bool, &'a [u8])> {
    let b0 = r.u8()?;
    let ansi = b0 & 0x80 != 0;
    let mut len = (b0 & 0x3F) as usize;
    if b0 & 0x40 != 0 {
        let mut shift = 6u32;
        loop {
            let b = r.u8()?;
            if shift > 28 {
                return Err(Error::Payload("packed string length overflow".into()));
            }
            len |= ((b & 0x7F) as usize) << shift;
            shift += 7;
            if b & 0x80 == 0 {
                break;
            }
        }
    }
    if len > MAX_LEN {
        return Err(Error::Payload(format!("packed string length {len} is implausible")));
    }
    Ok((ansi, r.bytes(if ansi { len } else { len * 2 })?))
}

fn text(ansi: bool, raw: &[u8]) -> Result<String> {
    if ansi {
        // Latin-1: each byte is the code point of the same value.
        return Ok(raw.iter().map(|&b| b as char).collect());
    }
    let units: Vec<u16> = raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16(&units).map_err(|e| Error::Payload(format!("bad UTF-16 in packed string: {e}")))
}

pub fn read(r: &mut Reader) -> Result<String> {
    let (ansi, raw) = span(r)?;
    text(ansi, raw)
}

/// Marks an identifier that is kept as its own bytes (see [`read_id`]).
const EXACT: char = '\u{10FFFF}';

/// The identifier of a fact. The game sometimes stores a name that is not text (a real save
/// of the Complete Edition holds one of 327 random characters): such a name becomes the bytes
/// themselves, so that the table can still be read and [`write`] puts back the same bytes.
pub fn read_id(r: &mut Reader, body: &[u8]) -> Result<String> {
    let start = r.pos();
    let (ansi, raw) = span(r)?;
    if let Ok(name) = text(ansi, raw) {
        let mut again = Vec::new();
        write(&mut again, &name);
        if again == body[start..r.pos()] {
            return Ok(name);
        }
    }
    Ok(std::iter::once(EXACT).chain(body[start..r.pos()].iter().flat_map(|b| [b >> 4, b & 15]).map(|n| char::from_digit(n.into(), 16).unwrap_or('0'))).collect())
}

pub fn write(out: &mut Vec<u8>, s: &str) {
    if let Some(exact) = s.strip_prefix(EXACT) {
        out.extend(exact.as_bytes().chunks(2).map(|two| two.iter().fold(0, |sum, n| sum << 4 | char::from(*n).to_digit(16).unwrap_or(0) as u8)));
        return;
    }
    let ansi = s.chars().all(|c| (c as u32) <= 0xFF);
    let len = s.chars().count();
    let mut first = (len & 0x3F) as u8;
    if ansi {
        first |= 0x80;
    }
    let mut rest = len >> 6;
    if rest > 0 {
        first |= 0x40;
    }
    out.push(first);
    while rest > 0 {
        let mut b = (rest & 0x7F) as u8;
        rest >>= 7;
        if rest > 0 {
            b |= 0x80;
        }
        out.push(b);
    }
    if ansi {
        out.extend(s.chars().map(|c| c as u32 as u8));
    } else {
        for u in s.encode_utf16() {
            out.extend_from_slice(&u.to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_not_text_keeps_its_bytes() {
        // Two characters of random memory (a lone surrogate), then a normal name.
        for body in [&[0x02, 0x87, 0xD8, 0x41, 0x00][..], &[0x01, 0x41, 0x00], &[0x83, b'a', b'b', b'c']] {
            let name = read_id(&mut Reader::new(body), body).unwrap();
            let mut again = Vec::new();
            write(&mut again, &name);
            assert_eq!(again, body);
        }
        assert!(read_id(&mut Reader::new(&[0x85, b'a']), &[0x85, b'a']).is_err());
    }
}
