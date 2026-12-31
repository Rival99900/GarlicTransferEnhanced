//! RE Engine saves (Resident Evil 2, 3, 4, 7, Village and Requiem on PS4 and
//! PS5): the "DSSS" container, its encryptions, and the tree of values inside.
//!
//! The format comes from ree-save-editor by kvasszn (GPL-3.0): the flags of the
//! container, the Mandarin encryption of Requiem and the reflection types. The
//! Blowfish key of Resident Evil 4 comes from re4-mac-save-editor by Gabriele
//! Dragotto (MIT).
//!
//! ```text
//! "DSSS", version 2, flags, [flags & 1: 3, "DSSSDSSS" encrypted], data, murmur3
//! data = (name, class)*       class = number of fields, type, field*
//! field = name, type, value, padding to 4
//! ```
//! Every name is the murmur3 of the text (seed 0xFFFFFFFF). A value is aligned
//! on its own size, counted from the start of the file.
use crate::bail;
use crate::error::{Error, Result};
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use blowfish::BlowfishLE;
use num_bigint::BigUint;

const MAGIC: &[u8] = b"DSSS";
const BLOWFISH: u32 = 1;
const MANDARIN: u32 = 0x10;
const HASHES: u32 = 0xFFEE_FFEE;

/// How the file of a game is encrypted on the console.
#[derive(Clone, Copy, PartialEq)]
pub enum Cipher {
    Plain,
    Blowfish(&'static [u8]),
    /// (seed, the fixed identifier of the PS5 version)
    Mandarin(u64, u64),
}

const RE2_KEY: &[u8] = b"K<>$cl%isqA|~nV4W5~3z_Q)j]5DHdB9sb{cI9Hn&Gqc-zO8O6zf";
const RE3_KEY: &[u8] = b"mAz{]jeQ+uxyNH*d<Dt2kC5r=3M9RV6c$TaG[b|}^%&)En4F(Wvp";
const RE4_KEY: &[u8] = b"wa9Ui_tFKa_6E_D5gVChjM69xMKDX8QxEykYKhzb4cRNLknpCZUra";
const RE7_KEY: &[u8] = b"hHGb4nS653aRT29jy";
const RE8_KEY: &[u8] = b"j1lL1AOR31sd4HKJS90fs";
/// Devil May Cry 5 has one key on the PS4 and another one on the PS5.
pub const DMC5_KEYS: [&[u8]; 2] = [b"dK7w3CX1y60OJaB4mr2LqsU9tnV58EiG", b"p4cRj0xD9zN7SeMQgH531ufW6k8Tv2Yb"];

/// The encryption of each game, by the name of its editor.
pub fn cipher(game: &str) -> Cipher {
    match game {
        "resident-evil-2" => Cipher::Blowfish(RE2_KEY),
        "resident-evil-3" => Cipher::Blowfish(RE3_KEY),
        "resident-evil-4" => Cipher::Blowfish(RE4_KEY),
        "resident-evil-7" => Cipher::Blowfish(RE7_KEY),
        "resident-evil-village" => Cipher::Blowfish(RE8_KEY),
        "resident-evil-requiem" => Cipher::Mandarin(0x61F6_8686_99C1_4DFA, 394_424_879_635_983),
        _ => Cipher::Plain,
    }
}

pub fn murmur3(data: &[u8]) -> u32 {
    let mut hash = 0xFFFF_FFFFu32;
    let mix = |block: u32| block.wrapping_mul(0xCC9E_2D51).rotate_left(15).wrapping_mul(0x1B87_3593);
    let (blocks, rest) = data.as_chunks::<4>();
    for block in blocks {
        hash = (hash ^ mix(u32::from_le_bytes(*block))).rotate_left(13).wrapping_mul(5).wrapping_add(0xE654_6B64);
    }
    let last = rest.iter().rev().fold(0u32, |sum, byte| sum << 8 | u32::from(*byte));
    if !rest.is_empty() {
        hash ^= mix(last);
    }
    hash ^= data.len() as u32;
    hash = (hash ^ hash >> 16).wrapping_mul(0x85EB_CA6B);
    hash = (hash ^ hash >> 13).wrapping_mul(0xC2B2_AE35);
    hash ^ hash >> 16
}

pub fn name(text: &str) -> u32 {
    murmur3(text.as_bytes())
}

// ── Values ──

#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    /// type, size in bytes, the bytes as a number
    Number(i32, u32, u64),
    Text(Vec<u16>),
    /// type (0x10), bytes
    Raw(i32, Vec<u8>),
    Class(Class),
    List(List),
}

#[derive(Debug, Clone, PartialEq)]
pub struct List {
    pub kind: i32,
    pub size: u32,
    pub classes: bool,
    /// One number for each class, in some lists.
    pub hashes: Option<Vec<u32>>,
    pub items: Vec<Data>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: u32,
    pub data: Data,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Class {
    pub kind: u32,
    pub fields: Vec<Field>,
}

// ── Reading and changing values by their names ──

const FLOAT: i32 = 11;
const DOUBLE: i32 = 12;

impl Data {
    /// A whole number, with the sign of its type.
    pub fn int(&self) -> i64 {
        match self {
            Data::Number(FLOAT | DOUBLE, ..) => self.float() as i64,
            Data::Number(1 | 3 | 5 | 7 | 9, size, value) => {
                let unused = 64 - size * 8;
                ((value << unused) as i64) >> unused
            }
            Data::Number(.., value) => *value as i64,
            Data::Raw(_, bytes) if bytes.len() == 1 => bytes[0].into(),
            _ => 0,
        }
    }

    /// Brought back to the highest number its type can hold.
    pub fn set_int(&mut self, new: i64) {
        match self {
            Data::Number(FLOAT | DOUBLE, ..) => self.set_float(new as f64),
            Data::Number(kind, size, value) => {
                let bits = *size * 8;
                let signed = matches!(*kind, 1 | 3 | 5 | 7 | 9);
                let highest = match (*kind == 2, signed, bits) {
                    (true, ..) => 1,
                    (_, true, 64) | (_, false, 63..) => i64::MAX,
                    (_, true, bits) => (1 << (bits - 1)) - 1,
                    (_, false, bits) => (1 << bits) - 1,
                };
                let new = new.clamp(if signed { -highest - 1 } else { 0 }, highest);
                *value = if bits < 64 { new as u64 & ((1 << bits) - 1) } else { new as u64 };
            }
            Data::Raw(_, bytes) if bytes.len() == 1 => bytes[0] = new as u8,
            _ => {}
        }
    }

    pub fn float(&self) -> f64 {
        match self {
            Data::Number(FLOAT, _, value) => f32::from_bits(*value as u32).into(),
            Data::Number(DOUBLE, _, value) => f64::from_bits(*value),
            _ => self.int() as f64,
        }
    }

    pub fn set_float(&mut self, new: f64) {
        match self {
            Data::Number(FLOAT, _, value) => *value = (new as f32).to_bits().into(),
            Data::Number(DOUBLE, _, value) => *value = new.to_bits(),
            _ => self.set_int(new as i64),
        }
    }

    pub fn text(&self) -> String {
        match self {
            Data::Text(text) => String::from_utf16_lossy(text).trim_end_matches('\0').into(),
            _ => String::new(),
        }
    }

    pub fn class(&self) -> Option<&Class> {
        match self { Data::Class(class) => Some(class), _ => None }
    }

    pub fn class_mut(&mut self) -> Option<&mut Class> {
        match self { Data::Class(class) => Some(class), _ => None }
    }
}

pub fn text(value: &str) -> Data {
    Data::Text(value.encode_utf16().collect())
}

/// Numbers by the names of their types, to build a new entry.
pub fn enumeration(value: i64) -> Data { Data::Number(1, 4, u64::from(value as u32)) }
pub fn boolean(value: bool) -> Data { Data::Number(2, 1, value.into()) }
pub fn signed(value: i64) -> Data { Data::Number(7, 4, u64::from(value as u32)) }
pub fn unsigned(value: u32) -> Data { Data::Number(8, 4, value.into()) }
pub fn list(items: Vec<Class>) -> Data {
    Data::List(List { kind: 0x11, size: 8, classes: true, hashes: None, items: items.into_iter().map(Data::Class).collect() })
}

impl Class {
    pub fn new(kind: &str, fields: Vec<(&str, Data)>) -> Class {
        Class { kind: name(kind), fields: fields.into_iter().map(|(field, data)| Field { name: name(field), data }).collect() }
    }

    pub fn is(&self, kind: &str) -> bool {
        self.kind == name(kind)
    }

    pub fn get(&self, field: &str) -> Option<&Data> {
        let field = name(field);
        self.fields.iter().find(|other| other.name == field).map(|found| &found.data)
    }

    pub fn get_mut(&mut self, field: &str) -> Option<&mut Data> {
        let field = name(field);
        self.fields.iter_mut().find(|other| other.name == field).map(|found| &mut found.data)
    }

    /// A field whose name is not known, by its checksum.
    pub fn at(&self, field: u32) -> Option<&Data> {
        self.fields.iter().find(|other| other.name == field).map(|found| &found.data)
    }

    pub fn at_mut(&mut self, field: u32) -> Option<&mut Data> {
        self.fields.iter_mut().find(|other| other.name == field).map(|found| &mut found.data)
    }

    pub fn int(&self, field: &str) -> i64 {
        self.get(field).map_or(0, Data::int)
    }

    pub fn set(&mut self, field: &str, value: i64) {
        if let Some(found) = self.get_mut(field) {
            found.set_int(value);
        }
    }

    pub fn text(&self, field: &str) -> String {
        self.get(field).map(Data::text).unwrap_or_default()
    }

    pub fn class(&self, field: &str) -> Option<&Class> {
        self.get(field).and_then(Data::class)
    }

    pub fn class_mut(&mut self, field: &str) -> Option<&mut Class> {
        self.get_mut(field).and_then(Data::class_mut)
    }

    pub fn list(&self, field: &str) -> &[Data] {
        match self.get(field) { Some(Data::List(list)) => &list.items, _ => &[] }
    }

    pub fn list_mut(&mut self, field: &str) -> Option<&mut Vec<Data>> {
        match self.get_mut(field) { Some(Data::List(list)) => Some(&mut list.items), _ => None }
    }

    pub fn classes(&self, field: &str) -> impl Iterator<Item = &Class> {
        self.list(field).iter().filter_map(Data::class)
    }

    pub fn classes_mut(&mut self, field: &str) -> impl Iterator<Item = &mut Class> {
        self.list_mut(field).into_iter().flatten().filter_map(Data::class_mut)
    }

    /// This class, or one inside it, a few levels down.
    fn find(&self, kind: u32, depth: usize) -> Option<&Class> {
        if self.kind == kind {
            return Some(self);
        }
        let depth = depth.checked_sub(1)?;
        self.fields.iter().find_map(|field| match &field.data {
            Data::Class(class) => class.find(kind, depth),
            Data::List(list) => list.items.iter().filter_map(Data::class).find(|class| class.kind == kind),
            _ => None,
        })
    }

    fn find_mut(&mut self, kind: u32, depth: usize) -> Option<&mut Class> {
        if self.kind == kind {
            return Some(self);
        }
        let depth = depth.checked_sub(1)?;
        self.fields.iter_mut().find_map(|field| match &mut field.data {
            Data::Class(class) => class.find_mut(kind, depth),
            Data::List(list) => list.items.iter_mut().filter_map(Data::class_mut).find(|class| class.kind == kind),
            _ => None,
        })
    }
}

impl Save {
    pub fn find(&self, kind: &str) -> Option<&Class> {
        let kind = name(kind);
        self.roots.iter().filter_map(|root| root.data.class()).find_map(|root| root.find(kind, 2))
    }

    pub fn find_mut(&mut self, kind: &str) -> Option<&mut Class> {
        let kind = name(kind);
        self.roots.iter_mut().filter_map(|root| root.data.class_mut()).find_map(|root| root.find_mut(kind, 2))
    }
}

struct Reader<'a> { data: &'a [u8], at: usize }

impl<'a> Reader<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let found = self.at.checked_add(size).and_then(|end| self.data.get(self.at..end)).ok_or_else(|| Error::new("The save stops in the middle of a value."))?;
        self.at += size;
        Ok(found)
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn align(&mut self, size: usize) {
        self.at = aligned(self.at, size);
    }

    fn count(&mut self) -> Result<usize> {
        let count = self.u32()? as usize;
        if count > self.data.len() {
            bail!("The save announces {count} values at {:#x}: this is not a save this editor can read.", self.at);
        }
        Ok(count)
    }

    fn text(&mut self) -> Result<Data> {
        self.align(4);
        let count = self.count()?;
        Ok(Data::Text(self.take(count * 2)?.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect()))
    }

    fn sized(&mut self, kind: i32, size: u32) -> Result<Data> {
        self.align(size as usize);
        let bytes = self.take(size as usize)?;
        Ok(match kind {
            0x10 => Data::Raw(kind, bytes.to_vec()),
            1..=0xE if size <= 8 => {
                let mut number = [0; 8];
                number[..bytes.len()].copy_from_slice(bytes);
                Data::Number(kind, size, u64::from_le_bytes(number))
            }
            _ => bail!("The save has a value of an unknown type ({kind}) at {:#x}.", self.at),
        })
    }

    fn value(&mut self, kind: i32) -> Result<Data> {
        match kind {
            -1 => self.list().map(Data::List),
            0x11 => self.class().map(Data::Class),
            0xF => self.text(),
            _ => {
                self.align(4);
                let size = self.u32()?;
                self.sized(kind, size)
            }
        }
    }

    fn list(&mut self) -> Result<List> {
        self.align(4);
        let (kind, size, count, classes) = (self.u32()? as i32, self.u32()?, self.count()?, self.u32()? == 1);
        let mut hashes = None;
        if classes && self.data.get(self.at..self.at + 4) == Some(&HASHES.to_le_bytes()[..]) {
            self.at += 4;
            hashes = Some((0..count).map(|_| self.u32()).collect::<Result<_>>()?);
        }
        let mut items = Vec::with_capacity(count);
        for _ in 0..count {
            items.push(if classes { Data::Class(self.class()?) } else if kind == 0xF { self.text()? } else { self.sized(kind, size)? });
        }
        self.align(4);
        Ok(List { kind, size, classes, hashes, items })
    }

    fn class(&mut self) -> Result<Class> {
        let (count, kind) = (self.count()?, self.u32()?);
        let mut fields = Vec::with_capacity(count.min(4096));
        for _ in 0..count {
            let (name, kind) = (self.u32()?, self.u32()? as i32);
            fields.push(Field { name, data: self.value(kind)? });
            self.align(4);
        }
        Ok(Class { kind, fields })
    }
}

/// The engine's own rounding, kept for the sizes that are not a power of two.
fn aligned(at: usize, size: usize) -> usize {
    if size < 2 { at } else { (at + size - 1) & !(size - 1) }
}

/// Writes at `start` bytes from the start of the file.
struct Writer {
    data: Vec<u8>,
    /// The bytes that hold nothing, between two values.
    gaps: Vec<std::ops::Range<usize>>,
}

impl Writer {
    fn u32(&mut self, value: u32) {
        self.data.extend_from_slice(&value.to_le_bytes());
    }

    fn align(&mut self, size: usize) {
        let start = self.data.len();
        self.data.resize(aligned(start, size), 0);
        if self.data.len() > start { self.gaps.push(start..self.data.len()) }
    }

    fn sized(&mut self, value: &Data) {
        match value {
            Data::Number(_, size, number) => {
                self.align(*size as usize);
                self.data.extend_from_slice(&number.to_le_bytes()[..*size as usize]);
            }
            Data::Raw(_, bytes) => {
                self.align(bytes.len());
                self.data.extend_from_slice(bytes);
            }
            Data::Text(text) => {
                self.align(4);
                self.u32(text.len() as u32);
                self.data.extend(text.iter().flat_map(|unit| unit.to_le_bytes()));
            }
            Data::Class(class) => self.class(class),
            Data::List(list) => self.list(list),
        }
    }

    fn list(&mut self, list: &List) {
        self.align(4);
        self.u32(list.kind as u32);
        self.u32(list.size);
        self.u32(list.items.len() as u32);
        self.u32(list.classes.into());
        if let Some(hashes) = &list.hashes {
            self.u32(HASHES);
            hashes.iter().for_each(|hash| self.u32(*hash));
        }
        list.items.iter().for_each(|item| self.sized(item));
        self.align(4);
    }

    fn class(&mut self, class: &Class) {
        self.u32(class.fields.len() as u32);
        self.u32(class.kind);
        for field in &class.fields {
            self.u32(field.name);
            let (kind, size) = match &field.data {
                Data::Number(kind, size, _) => (*kind, Some(*size)),
                Data::Raw(kind, bytes) => (*kind, Some(bytes.len() as u32)),
                Data::Text(_) => (0xF, None),
                Data::Class(_) => (0x11, None),
                Data::List(_) => (-1, None),
            };
            self.u32(kind as u32);
            if let Some(size) = size {
                self.u32(size);
            }
            self.sized(&field.data);
            self.align(4);
        }
    }
}

// ── The file ──

#[derive(Clone)]
pub struct Save {
    cipher: Cipher,
    flags: u32,
    /// A file that a tool decrypted before stays decrypted.
    open: bool,
    /// Bytes before the data: the header.
    start: usize,
    pub roots: Vec<Field>,
    /// The file as it was read: some games leave old bytes between the values.
    before: Vec<u8>,
}

fn cbc(data: &mut [u8], key: &[u8], encrypt: bool) -> Result<()> {
    let cipher = BlowfishLE::new_from_slice(key).map_err(|_| Error::new("The key of this game is not valid."))?;
    let mut last = [0u8; 8];
    for block in data.as_chunks_mut::<8>().0 {
        if encrypt {
            block.iter_mut().zip(last).for_each(|(byte, before)| *byte ^= before);
            cipher.encrypt_block(GenericArray::from_mut_slice(block));
            last.copy_from_slice(block);
        } else {
            let before = std::mem::replace(&mut last, *block);
            cipher.decrypt_block(GenericArray::from_mut_slice(block));
            block.iter_mut().zip(before).for_each(|(byte, before)| *byte ^= before);
        }
    }
    Ok(())
}

impl Save {
    /// A save made from nothing, for the tests.
    #[cfg(test)]
    pub fn new(cipher: Cipher, roots: Vec<Field>) -> Save {
        let (flags, start) = match cipher { Cipher::Plain => (0, 12), Cipher::Blowfish(_) => (BLOWFISH, 24), Cipher::Mandarin(..) => (MANDARIN, 16) };
        Save { cipher, flags, open: false, start, roots, before: Vec::new() }
    }

    #[cfg(test)]
    pub fn leave_open(&mut self) { self.open = true }

    pub fn read(data: &[u8], cipher: Cipher) -> Result<Save> {
        if data.len() < 32 || !data.starts_with(MAGIC) || data[4..8] != 2u32.to_le_bytes() {
            bail!("This is not a decrypted RE Engine save (the DSSS mark is missing).");
        }
        let end = data.len() - 4;
        let mut data = data[..end].to_vec();
        let flags = u32::from_le_bytes(data[8..12].try_into().unwrap());
        let (mut open, mut start) = (false, 12);
        match (flags, cipher) {
            (0, _) => {}
            (BLOWFISH, Cipher::Blowfish(key)) => {
                start = 24;
                open = &data[16..24] == b"DSSSDSSS";
                if !open {
                    cbc(&mut data[16..24], key, false)?;
                    if &data[16..24] != b"DSSSDSSS" {
                        bail!("This save is encrypted with another key: it belongs to another game or another version.");
                    }
                    let last = 24 + (end - 24) / 8 * 8;
                    cbc(&mut data[24..last], key, false)?;
                }
            }
            (MANDARIN, Cipher::Mandarin(seed, id)) => {
                let body = mandarin::decrypt(&data[16..], seed, id)?;
                data.truncate(16);
                data.extend(body);
                start = 16;
            }
            _ => bail!("This save has an encryption this editor does not know (flags {flags:#x})."),
        }
        let mut reader = Reader { data: &data, at: start };
        let mut roots = Vec::new();
        while reader.at + 12 <= data.len() {
            roots.push(Field { name: reader.u32()?, data: Data::Class(reader.class()?) });
        }
        Ok(Save { cipher, flags, open, start, roots, before: data })
    }

    /// The values of a file whose mark is still encrypted, as some tools leave it. It is
    /// written back encrypted, as the game reads it.
    pub fn read_half(data: &[u8], key: &'static [u8]) -> Result<Save> {
        let mut data = data.to_vec();
        if let Some(mark) = data.get_mut(16..24) { cbc(mark, key, false)?; }
        let mut save = Save::read(&data, Cipher::Blowfish(key))?;
        if !save.open { bail!("This save is encrypted with another key.") }
        save.open = false;
        Ok(save)
    }

    pub fn write(&self) -> Result<Vec<u8>> {
        let mut writer = Writer { data: vec![0; self.start], gaps: Vec::new() };
        writer.data[..4].copy_from_slice(MAGIC);
        writer.data[4..8].copy_from_slice(&2u32.to_le_bytes());
        writer.data[8..12].copy_from_slice(&self.flags.to_le_bytes());
        for root in &self.roots {
            writer.u32(root.name);
            writer.sized(&root.data);
        }
        let mut data = writer.data;
        if data.len() == self.before.len() {
            for gap in writer.gaps { data[gap.clone()].copy_from_slice(&self.before[gap]) }
        }
        match (self.flags, self.cipher) {
            (BLOWFISH, Cipher::Blowfish(key)) => {
                data[12..16].copy_from_slice(&3u32.to_le_bytes());
                data[16..24].copy_from_slice(b"DSSSDSSS");
                if !self.open {
                    cbc(&mut data[16..24], key, true)?;
                    let last = 24 + (data.len() - 24) / 8 * 8;
                    cbc(&mut data[24..last], key, true)?;
                }
            }
            (MANDARIN, Cipher::Mandarin(seed, id)) => {
                let body = mandarin::encrypt(&data[16..], seed, id);
                data.truncate(16);
                data.extend(body);
            }
            _ => {}
        }
        data.resize(aligned(data.len(), 4), 0);
        let hash = murmur3(&data);
        data.extend_from_slice(&hash.to_le_bytes());
        Ok(data)
    }
}

/// The encryption of Resident Evil Requiem: blocks of AES-128-OFB whose keys
/// come from a generator, each with its keys again under ElGamal and a checksum.
mod mandarin {
    use super::*;

    const UNIT: usize = 0x4000;
    const HEAD: usize = 0x210;
    const RSA: usize = 0x80;
    // Little endian.
    const P: &str = "f33b6fb972a0b72515e45c391829e182ad8a9bdc0a64d3444d79c810ab863717";
    const Q: &str = "f99db75c39d0db920a72ae1c8c9470c156c54d6e05b269a2a63c648855c39b0b";
    const R: &str = "e66f544afcce68c5ef07b9a07b277585344a1db61376e831f73b9fbd5f44f715";
    const N: &str = "4fa448364f5b3507e945075cc21994bdedef96962c74d53159d50a5c62ed50864885ddfe79705dfad0b638220ca2299fccae152164590cc89d33698452a8f6416107a6952f126bb21ee3e332d2285db728c09bfa8cbd4c3b13b358b9838dea7cf39dc12e37066a09cf7809a0d0ea06c3bbaa14776400f403f863ed83b5bdd3c2";

    fn number(text: &str) -> BigUint {
        BigUint::from_bytes_le(&hex::decode(text).unwrap())
    }

    fn bytes<const SIZE: usize>(number: &BigUint) -> [u8; SIZE] {
        let mut out = [0; SIZE];
        let digits = number.to_bytes_le();
        let size = digits.len().min(SIZE);
        out[..size].copy_from_slice(&digits[..size]);
        out
    }

    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = *state;
        value = (value ^ value >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ value >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ value >> 31
    }

    /// The size of each block, and the generator after them.
    fn blocks(size: usize, seed: u64, id: u64) -> (Vec<usize>, u64) {
        let mut state = seed;
        let mut sizes: Vec<usize> = (0..size.div_ceil(UNIT)).map(|_| {
            let units = (state & 7) as usize + 1;
            state = next(&mut state);
            units * UNIT
        }).collect();
        let mut left = size;
        let used = sizes.iter().position(|block| { let last = left <= *block; left = left.saturating_sub(*block); last }).map_or(0, |last| last + 1);
        sizes.truncate(used);
        (sizes, state.wrapping_add(!id))
    }

    fn keys(state: &mut u64) -> ([u8; 16], [u8; 16]) {
        let (mut key, mut iv) = ([0; 16], [0; 16]);
        for index in 0..16 {
            *state = next(state);
            (key[index], iv[index]) = (*state as u8, (*state >> 8) as u8);
        }
        (key, iv)
    }

    fn ofb(data: &mut [u8], key: [u8; 16], iv: [u8; 16]) {
        let cipher = aes::Aes128::new(&key.into());
        let mut mask = GenericArray::from(iv);
        for block in data.chunks_mut(16) {
            cipher.encrypt_block(&mut mask);
            block.iter_mut().zip(mask).for_each(|(byte, mask)| *byte ^= mask);
        }
    }

    pub fn decrypt(data: &[u8], seed: u64, id: u64) -> Result<Vec<u8>> {
        let Some(tail) = data.len().checked_sub(8) else { bail!("The encrypted part of this save is cut.") };
        let size = u64::from_le_bytes(data[tail..].try_into().unwrap()) as usize;
        if size > data.len() {
            bail!("The encrypted part of this save is cut.");
        }
        let (sizes, mut state) = blocks(size, seed, id);
        let (mut out, mut at) = (Vec::with_capacity(size), 0);
        for block in sizes {
            let Some(part) = data.get(at..at + HEAD + block) else { bail!("The encrypted part of this save is cut.") };
            at += part.len();
            let (key, iv) = keys(&mut state);
            let mut head = part[..HEAD].to_vec();
            for byte in &mut head {
                state = next(&mut state);
                *byte ^= state as u8;
            }
            let mut body = part[HEAD..].to_vec();
            ofb(&mut body, key, iv);
            body.truncate(size - out.len());
            if cityhasher::hash::<u64>(&body) != u64::from_le_bytes(head[0x200..0x208].try_into().unwrap()) {
                bail!("This save could not be decrypted: it does not come from the PS5 version of the game.");
            }
            out.extend(body);
        }
        Ok(out)
    }

    pub fn encrypt(data: &[u8], seed: u64, id: u64) -> Vec<u8> {
        let (p, r, power) = (number(P), number(R), BigUint::from(0x14u8));
        let shared = r.modpow(&(BigUint::from(!id) % number(Q)), &p);
        let (first, second) = (r.modpow(&power, &p), shared.modpow(&power, &p));
        let (sizes, mut state) = blocks(data.len(), seed, id);
        let (mut out, mut at) = (Vec::new(), 0);
        for block in sizes {
            let (key, iv) = keys(&mut state);
            let part = &data[at..data.len().min(at + block)];
            at += part.len();
            let mut head = Vec::with_capacity(HEAD);
            for half in key.chunks(8).chain(iv.chunks(8)) {
                head.extend(bytes::<64>(&first));
                head.extend(bytes::<64>(&(&second * BigUint::from_bytes_le(half))));
            }
            head.extend(cityhasher::hash::<u64>(part).to_le_bytes());
            head.resize(HEAD, 0);
            for byte in &mut head {
                state = next(&mut state);
                *byte ^= state as u8;
            }
            let mut body = part.to_vec();
            body.resize(block, 0);
            ofb(&mut body, key, iv);
            out.extend(head);
            out.extend(body);
        }
        // The identifier again, under RSA.
        let mut plain = [0u8; 32];
        let mut generator = 0;
        for byte in &mut plain {
            next(&mut generator);
            *byte = generator as u8;
        }
        plain[..8].copy_from_slice(&(!id).to_le_bytes());
        out.extend(bytes::<RSA>(&BigUint::from_bytes_le(&plain).modpow(&BigUint::from(65537u32), &number(N))));
        out.extend((data.len() as u64).to_le_bytes());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Some games leave old bytes between the values: a save that did not change is written as it was.
    #[test]
    fn the_bytes_between_the_values_stay() {
        let class = Class::new("root", vec![("small", Data::Number(6, 2, 2)), ("big", Data::Number(8, 4, 7))]);
        let mut data = Save::new(Cipher::Plain, vec![Field { name: name("root"), data: Data::Class(class) }]).write().unwrap();
        let end = data.len() - 4;
        let gap = 12 + 4 + 8 + 12 + 2;
        assert_eq!(data[gap..gap + 2], [0, 0]);
        data[gap..gap + 2].fill(0xFF);
        let sum = murmur3(&data[..end]).to_le_bytes();
        data[end..].copy_from_slice(&sum);
        assert_eq!(Save::read(&data, Cipher::Plain).unwrap().write().unwrap(), data);
    }
}
