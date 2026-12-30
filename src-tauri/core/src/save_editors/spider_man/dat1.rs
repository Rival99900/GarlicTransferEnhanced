//! The files of Insomniac Games ("1TAD"): a list of parts, and in the parts
//! the trees of named values the game calls DDL.
//!
//! Read in real saves; the names of the things are explained by Tkachov's
//! Overstrike and ALERT (https://github.com/Tkachov, GPL-3.0).
use super::super::common::Raw;
use crate::error::{Error, Result};
use crate::bail;
use std::sync::OnceLock;

const MAGIC: &[u8] = b"1TAD";
const TABLE: usize = 16;
const LINE: usize = 12;
/// Every part starts at a multiple of this.
const PART: usize = 16;
const TREE: u32 = 0x0315_0044;
const CRC32: u32 = 0xEDB8_8320;
const CRC64: u64 = 0xC96C_5795_D787_0F42;

pub fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

fn after(at: usize, step: usize) -> usize { at.next_multiple_of(step) }

pub fn crc32(text: &[u8]) -> u32 {
    text.iter().fold(CRC32, |sum, byte| (0..8).fold(sum ^ u32::from(*byte), |sum, _| if sum & 1 == 1 { sum >> 1 ^ CRC32 } else { sum >> 1 }))
}

/// The number the game gives to a file: "configs/inventory/inv_xp_item.config"
pub fn asset(name: &str) -> u64 {
    static TABLE: OnceLock<[u64; 256]> = OnceLock::new();
    let table = TABLE.get_or_init(|| std::array::from_fn(|index| (0..8).fold(index as u64, |sum, _| if sum & 1 == 1 { sum >> 1 ^ CRC64 } else { sum >> 1 })));
    name.to_lowercase().bytes().fold(CRC64, |sum, byte| table[(sum as u8 ^ byte) as usize] ^ sum >> 8) >> 2 | 1 << 63
}

// ---- The parts ----

pub struct File {
    /// What comes before the first part: the table, and the names of the values.
    head: Vec<u8>,
    /// (the line of the table, the bytes of the part), as they follow each other.
    parts: Vec<(usize, Vec<u8>)>,
}

impl File {
    pub fn read(data: &[u8]) -> Result<Self> {
        if !data.starts_with(MAGIC) || data.u32(8)? as usize != data.len() { bail!("This is not a decrypted save of the game."); }
        let count = data.u32(12)? as usize;
        let mut lines = (0..count).map(|line| Ok((data.u32(TABLE + line * LINE + 4)? as usize, data.u32(TABLE + line * LINE + 8)? as usize, line))).collect::<Result<Vec<_>>>()?;
        lines.sort();
        let start = lines.first().ok_or_else(odd)?.0;
        let head = data.get(..start).ok_or_else(odd)?.to_vec();
        let parts = lines.into_iter().map(|(at, size, line)| Ok((line, data.get(at..at + size).ok_or_else(odd)?.to_vec()))).collect::<Result<Vec<_>>>()?;
        let file = Self { head, parts };
        if file.write()? != data { return Err(odd()) }
        Ok(file)
    }

    pub fn write(&self) -> Result<Vec<u8>> {
        let mut data = self.head.clone();
        for (line, part) in &self.parts {
            data.resize(after(data.len(), PART), 0);
            let (at, line) = (data.len(), TABLE + line * LINE);
            data.put32(line + 4, at as i64)?;
            data.put32(line + 8, part.len() as i64)?;
            data.extend(part);
        }
        let size = data.len();
        data.put32(8, size as i64)?;
        Ok(data)
    }

    fn id(&self, line: usize) -> u32 { self.head.u32(TABLE + line * LINE).unwrap_or(0) }

    pub fn part(&mut self, id: u32) -> Option<&mut Vec<u8>> {
        let at = self.parts.iter().position(|(line, _)| self.id(*line) == id)?;
        Some(&mut self.parts[at].1)
    }

    /// The parts that are trees with this value, and their ids.
    pub fn trees(&self, first: &str) -> Result<Vec<(u32, Tree)>> {
        let trees = self.parts.iter().filter(|(_, part)| part.u32(4).is_ok_and(|kind| kind == TREE));
        let read = trees.map(|(line, part)| Ok((self.id(*line), Tree::read(&self.head, part)?))).collect::<Result<Vec<_>>>()?;
        Ok(read.into_iter().filter(|(_, tree)| tree.named(first).is_some()).collect())
    }

    pub fn put_tree(&mut self, id: u32, tree: &Tree) -> Result<()> {
        let part = self.part(id).ok_or_else(odd)?;
        part.clear();
        tree.write(part);
        Ok(())
    }
}

// ---- The trees ----

#[derive(Clone, Debug, PartialEq)]
pub enum Data { Bytes(Vec<u8>), Text(String), Tree(Tree) }

#[derive(Clone, Debug, PartialEq)]
pub struct Named { pub name: String, name_at: u32, hash: u32, kind: u32, pub list: Vec<Data> }

/// The values of an object, by their names.
#[derive(Clone, Debug, PartialEq)]
pub struct Tree(pub Vec<Named>);

mod kind {
    pub const F32: u8 = 8;
    pub const TEXT: u8 = 10;
    pub const TREE: u8 = 13;
    pub const NOTHING: u8 = 0x13;
}

fn size_of(kind: u8) -> Result<usize> {
    Ok(match kind { 0 | 4 | 15 | kind::NOTHING => 1, 1 | 5 => 2, 2 | 6 | kind::F32 => 4, 3 | 7 | 9 | 17 => 8, _ => return Err(odd()) })
}

const COUNT: u32 = 0xF_FFFF;

impl Named {
    fn kind(&self) -> u8 { (self.kind >> 24) as u8 }

    /// The number of values is written with their kind.
    fn count(&mut self) { if self.kind() != kind::NOTHING { self.kind = self.kind & !(COUNT << 4) | (self.list.len() as u32 & COUNT) << 4 } }
}

impl Tree {
    pub fn read(names: &[u8], part: &[u8]) -> Result<Self> {
        let (tree, end) = Self::at(names, part, 0, 0)?;
        if end != part.len() { return Err(odd()) }
        let mut again = Vec::new();
        tree.write(&mut again);
        if again != part { return Err(odd()) }
        Ok(tree)
    }

    fn at(names: &[u8], part: &[u8], at: usize, depth: usize) -> Result<(Self, usize)> {
        const DEEPEST: usize = 64;
        if part.u32(at)? != 0 || part.u32(at + 4)? != TREE || depth > DEEPEST { return Err(odd()) }
        let (count, end) = (part.u32(at + 8)? as usize, at + 16 + part.u32(at + 12)? as usize);
        let (heads, titles) = (at + 16, at + 16 + count * 8);
        let mut place = after(titles + count * 4, 4);
        let mut values = Vec::new();
        for index in 0..count {
            let (hash, sort, name_at) = (part.u32(heads + index * 8)?, part.u32(heads + index * 8 + 4)?, part.u32(titles + index * 4)?);
            let name = names.get(name_at as usize..).and_then(|rest| rest.split(|byte| *byte == 0).next()).ok_or_else(odd)?;
            let mut value = Named { name: String::from_utf8_lossy(name).into_owned(), name_at, hash, kind: sort, list: Vec::new() };
            let many = if value.kind() == kind::NOTHING { 1 } else { sort >> 4 & COUNT };
            for _ in 0..many {
                let one = match value.kind() {
                    kind::TEXT => {
                        let size = part.u32(place)? as usize;
                        let text = part.get(place + 16..place + 16 + size).ok_or_else(odd)?;
                        place += 16 + after(size + 1, 4);
                        Data::Text(String::from_utf8(text.to_vec()).map_err(|_| odd())?)
                    }
                    kind::TREE => { let (tree, next) = Self::at(names, part, place, depth + 1)?; place = next; Data::Tree(tree) }
                    kind => { let size = size_of(kind)?; place += size; Data::Bytes(part.get(place - size..place).ok_or_else(odd)?.to_vec()) }
                };
                value.list.push(one);
            }
            values.push(value);
        }
        if after(place, 4) != end || end > part.len() { return Err(odd()) }
        Ok((Self(values), end))
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        let start = out.len();
        for number in [0, TREE, self.0.len() as u32, 0] { out.extend(number.to_le_bytes()) }
        for value in &self.0 { out.extend(value.hash.to_le_bytes()); out.extend(value.kind.to_le_bytes()); }
        for value in &self.0 { out.extend(value.name_at.to_le_bytes()) }
        out.resize(after(out.len(), 4), 0);
        for one in self.0.iter().flat_map(|value| &value.list) {
            match one {
                Data::Bytes(bytes) => out.extend(bytes),
                Data::Text(text) => {
                    let (sum, asset) = if text.is_empty() { (0, 0) } else { (crc32(text.as_bytes()), asset(text)) };
                    out.extend((text.len() as u32).to_le_bytes());
                    out.extend(sum.to_le_bytes());
                    out.extend(asset.to_le_bytes());
                    out.extend(text.as_bytes());
                    out.resize(out.len() + after(text.len() + 1, 4) - text.len(), 0);
                }
                Data::Tree(tree) => tree.write(out),
            }
        }
        out.resize(after(out.len(), 4), 0);
        let size = (out.len() - start - 16) as u32;
        out[start + 12..start + 16].copy_from_slice(&size.to_le_bytes());
    }

    pub fn named(&self, name: &str) -> Option<&Named> { self.0.iter().find(|value| value.name == name) }
    pub fn named_mut(&mut self, name: &str) -> Option<&mut Named> { self.0.iter_mut().find(|value| value.name == name) }

    pub fn get(&self, name: &str) -> Option<&Data> { self.named(name)?.list.first() }

    /// The tree behind several names: "SaveData/Obj"
    pub fn inner(&self, path: &str) -> Option<&Tree> {
        path.split('/').try_fold(self, |tree, name| match tree.get(name) { Some(Data::Tree(tree)) => Some(tree), _ => None })
    }

    pub fn inner_mut(&mut self, path: &str) -> Option<&mut Tree> {
        path.split('/').try_fold(self, |tree, name| match tree.named_mut(name)?.list.first_mut() { Some(Data::Tree(tree)) => Some(tree), _ => None })
    }

    pub fn trees(&self, name: &str) -> impl Iterator<Item = &Tree> {
        self.named(name).into_iter().flat_map(|value| &value.list).filter_map(|one| match one { Data::Tree(tree) => Some(tree), _ => None })
    }

    pub fn text(&self, name: &str) -> &str { match self.get(name) { Some(Data::Text(text)) => text, _ => "" } }

    pub fn number(&self, name: &str) -> Option<i64> {
        let value = self.named(name)?;
        match value.list.first()? {
            Data::Bytes(bytes) if value.kind() == kind::F32 => bytes.as_slice().f32(0).ok().map(|value| value.round() as i64),
            Data::Bytes(bytes) if bytes.len() <= 4 => Some(bytes.iter().rev().fold(0, |sum, byte| sum << 8 | i64::from(*byte))),
            _ => None,
        }
    }

    pub fn put_text(&mut self, name: &str, text: &str) -> Result<()> {
        match self.named_mut(name).and_then(|value| value.list.first_mut()) { Some(Data::Text(old)) => { *old = text.into(); Ok(()) } _ => Err(odd()) }
    }

    pub fn put(&mut self, name: &str, number: f64) -> Result<()> {
        let value = self.named_mut(name).ok_or_else(odd)?;
        let real = value.kind() == kind::F32;
        match value.list.first_mut() {
            Some(Data::Bytes(bytes)) if real => *bytes = (number as f32).to_le_bytes().to_vec(),
            Some(Data::Bytes(bytes)) if bytes.len() <= 4 && number >= 0.0 && number < 256f64.powi(bytes.len() as i32) => { let size = bytes.len(); *bytes = (number as u32).to_le_bytes()[..size].to_vec() }
            _ => return Err(odd()),
        }
        Ok(())
    }

    pub fn push(&mut self, name: &str, tree: Tree) -> Result<()> {
        let value = self.named_mut(name).filter(|value| value.kind() == kind::TREE).ok_or_else(odd)?;
        value.list.push(Data::Tree(tree));
        value.count();
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A value for a save made from nothing: (name, kind, values)
    pub fn value(names: &mut Vec<u8>, name: &str, kind: u8, list: Vec<Data>) -> Named {
        let name_at = names.len() as u32;
        names.extend(name.as_bytes());
        names.push(0);
        let mut value = Named { name: name.into(), name_at, hash: crc32(name.as_bytes()), kind: u32::from(kind) << 24, list };
        value.count();
        value
    }

    /// The start of the names of a save: the table goes there.
    pub fn names() -> Vec<u8> { vec![0; 200] }

    /// A save with these names and parts: (id, the part)
    pub fn file(names: &[u8], parts: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let mut head = names.to_vec();
        head[..4].copy_from_slice(MAGIC);
        head.put32(4, 9).unwrap();
        head.put32(12, parts.len() as i64).unwrap();
        for (line, part) in parts.iter().enumerate() { head.put32(TABLE + line * LINE, part.0.into()).unwrap() }
        File { head, parts: parts.iter().enumerate().map(|(line, part)| (line, part.1.clone())).collect() }.write().unwrap()
    }

    #[test]
    fn names_have_the_numbers_of_the_game() {
        assert_eq!(asset("configs/inventory/inv_xp_item.config"), 0xAA40_6AAD_7F3C_6C12);
        assert_eq!((crc32(b"FogOfWarSystem"), asset("FogOfWarSystem")), (0x155A_A788, 0x8E74_C71B_2230_4225));
    }
}
