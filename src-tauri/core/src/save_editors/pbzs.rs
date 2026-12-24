//! The container of a Phantom Blade Zero save (PBZS, version 3): a directory and
//! the slots, each sealed with AES-256-GCM. The key is the one of the game,
//! published by gundamff/SaveSmith (MIT). A slot is JSON text, plain or packed
//! with Oodle; the slots that change are written back without compression, as
//! blocks that the same format allows.
use crate::bail;
use crate::error::{Error, Result};
use aes_gcm::aead::{AeadInPlace, KeyInit};
use aes_gcm::{Aes256Gcm, Tag};
use std::io::Read;

const KEY: [u8; 32] = [0x15, 0xA1, 0xFE, 0x0F, 0x55, 0xE0, 0xEB, 0x29, 0x8E, 0x7C, 0x94, 0x61, 0x54, 0x83, 0x51, 0x69, 0x6A, 0x2A, 0x07, 0x00, 0xED, 0x2D, 0x17, 0xBA, 0x1F, 0x87, 0x14, 0x57, 0xE8, 0xF9, 0x3E, 0x2D];
const MAGIC: &[u8] = b"PBZS";
const HEADER: usize = 12;
/// The seal of a part: its mark, a random number of 12 bytes, a tag of 16.
const SEAL: usize = 36;
const MARK: [u8; 8] = [b'P', b'B', b'Z', b'S', 1, 1, 0, 0];
const CHUNK: usize = 0x40000;
const MOST_TEXT: usize = 64 * 1024 * 1024;

const PLAIN: u8 = 0;
const ZLIB: u8 = 1;
const OODLE: u8 = 2;

#[derive(Clone)]
pub struct Slot { pub name: String, method: u8, flag: u8, size: usize, sealed: Vec<u8> }

pub struct Container { start: [u8; 6], pub slots: Vec<Slot> }

fn cipher() -> Aes256Gcm {
    Aes256Gcm::new(&KEY.into())
}

fn damaged() -> Error {
    Error::new("This save is damaged: one of its parts cannot be opened.")
}

fn open(part: &[u8]) -> Result<Vec<u8>> {
    if part.len() < SEAL || part[..4] != MARK[..4] {
        return Err(damaged());
    }
    let mut text = part[SEAL..].to_vec();
    cipher().decrypt_in_place_detached(part[8..20].into(), &[], &mut text, Tag::from_slice(&part[20..SEAL])).map_err(|_| damaged())?;
    Ok(text)
}

fn seal(text: &[u8]) -> Result<Vec<u8>> {
    let mut nonce = [0x5A; 12];
    if std::env::var_os("GTE_FIXED_RANDOM").is_none() {
        getrandom::fill(&mut nonce).map_err(|error| Error::new(error.to_string()))?;
    }
    let mut data = text.to_vec();
    let tag = cipher().encrypt_in_place_detached(&nonce.into(), &[], &mut data).map_err(|_| damaged())?;
    Ok([&MARK[..], &nonce, &tag, &data].concat())
}

pub fn is_container(data: &[u8]) -> bool {
    data.starts_with(MAGIC)
}

impl Container {
    pub fn read(data: &[u8]) -> Result<Self> {
        if !is_container(data) || data.len() < HEADER {
            bail!("This is not a Phantom Blade Zero save.");
        }
        if data[4] != 3 {
            bail!("This save is in version {} of its format: only version 3 is known.", data[4]);
        }
        let count = usize::from(u16::from_le_bytes([data[6], data[7]]));
        let size = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let body = HEADER.checked_add(size).filter(|end| *end <= data.len()).ok_or_else(damaged)?;
        let directory = open(&data[HEADER..body])?;
        let (mut at, mut slots) = (HEADER, Vec::new());
        let mut take = |size: usize| -> Result<&[u8]> { let part = directory.get(at..at + size).ok_or_else(damaged)?; at += size; Ok(part) };
        let number = |bytes: &[u8]| u32::from_le_bytes(bytes.try_into().unwrap()) as usize;
        for _ in 0..count {
            let length = take(2)?;
            let name = String::from_utf8(take(usize::from(u16::from_le_bytes([length[0], length[1]])))?.to_vec()).map_err(|_| damaged())?;
            let entry = take(14)?;
            let start = body.checked_add(number(&entry[6..10])).ok_or_else(damaged)?;
            let sealed = start.checked_add(number(&entry[10..14])).and_then(|end| data.get(start..end)).ok_or_else(damaged)?.to_vec();
            slots.push(Slot { name, method: entry[0], flag: entry[1], size: number(&entry[2..6]), sealed });
        }
        Ok(Self { start: data[..6].try_into().unwrap(), slots })
    }

    pub fn write(&self) -> Result<Vec<u8>> {
        let mut entries = Vec::new();
        let mut body = Vec::new();
        for slot in &self.slots {
            entries.extend((slot.name.len() as u16).to_le_bytes());
            entries.extend(slot.name.as_bytes());
            entries.extend([slot.method, slot.flag]);
            for number in [slot.size, body.len(), slot.sealed.len()] {
                entries.extend((number as u32).to_le_bytes());
            }
            body.extend(&slot.sealed);
        }
        let mut header = self.start.to_vec();
        header.extend((self.slots.len() as u16).to_le_bytes());
        header.extend(((SEAL + HEADER + entries.len()) as u32).to_le_bytes());
        let directory = seal(&[&header[..], &entries].concat())?;
        Ok([header, directory, body].concat())
    }
}

impl Slot {
    /// The text of the slot.
    pub fn text(&self) -> Result<Vec<u8>> {
        let packed = open(&self.sealed)?;
        if self.size > MOST_TEXT {
            return Err(damaged());
        }
        match self.method {
            PLAIN => Ok(packed),
            ZLIB => {
                let mut text = Vec::new();
                flate2::read::ZlibDecoder::new(&packed[..]).take(MOST_TEXT as u64).read_to_end(&mut text).map_err(|_| damaged())?;
                Ok(text)
            }
            OODLE => {
                let mut text = vec![0; self.size];
                let size = oozextract::Extractor::new().read_from_slice(&packed, &mut text).map_err(|_| Error::new("The compression of this save slot is not known."))?;
                if size != self.size { Err(damaged()) } else { Ok(text) }
            }
            other => bail!("The compression of this save slot is not known ({other})."),
        }
    }

    pub fn set_text(&mut self, text: &[u8]) -> Result<()> {
        let packed = match self.method {
            OODLE => {
                // The second byte is the kind of compressor of the slot: it is kept.
                let kind = open(&self.sealed)?.get(1).copied().unwrap_or(0x0A);
                text.chunks(CHUNK).flat_map(|chunk| [&[0xCC, kind], chunk].concat()).collect()
            }
            ZLIB => {
                let mut packer = flate2::read::ZlibEncoder::new(text, flate2::Compression::default());
                let mut packed = Vec::new();
                packer.read_to_end(&mut packed).map_err(|error| Error::new(error.to_string()))?;
                packed
            }
            _ => text.to_vec(),
        };
        self.size = text.len();
        self.sealed = seal(&packed)?;
        Ok(())
    }

    #[cfg(test)]
    pub fn new(name: &str, method: u8, text: &[u8]) -> Self {
        let mut slot = Self { name: name.into(), method, flag: 1, size: 0, sealed: seal(&[0xCC, 0x06]).unwrap() };
        slot.set_text(text).unwrap();
        slot
    }
}

#[cfg(test)]
impl Container {
    pub fn new(slots: Vec<Slot>) -> Self {
        Self { start: [b'P', b'B', b'Z', b'S', 3, 1], slots }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_come_back_as_they_were() {
        let long: Vec<u8> = (0..CHUNK * 2 + 77).map(|at| b"abcdefgh"[at % 8]).collect();
        let container = Container::new(vec![Slot::new("AutoSave0", OODLE, &long), Slot::new("Zip", ZLIB, b"{}"), Slot::new("Plain", PLAIN, b"[1]")]);
        let data = container.write().unwrap();
        let read = Container::read(&data).unwrap();
        assert_eq!(read.slots.iter().map(|slot| slot.name.as_str()).collect::<Vec<_>>(), ["AutoSave0", "Zip", "Plain"]);
        assert_eq!((read.slots[0].text().unwrap(), read.slots[1].text().unwrap(), read.slots[2].text().unwrap()), (long, b"{}".to_vec(), b"[1]".to_vec()));
        let mut damaged = data;
        *damaged.last_mut().unwrap() ^= 1;
        assert!(Container::read(&damaged).unwrap().slots[2].text().is_err());
        assert!(Container::read(b"PBZS\x04\x01\0\0\0\0\0\0").is_err());
    }
}
