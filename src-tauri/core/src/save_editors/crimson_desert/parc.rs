//! What a save of Crimson Desert is made of: a locked LZ4 block, then objects that
//! say themselves what they hold. The layout was first written down by geonuz and
//! AgentKush for the PC version (MIT); the PS5 uses the same one, with the same key.
use crate::error::{Error, Result};
use crate::save_editors::common::Raw;
use crate::bail;
use sha2::{Digest, Sha256};
use std::rc::Rc;

const MAGIC: &[u8] = b"SAVE";
const HEAD: usize = 0x80;
const LZ4: u32 = 2;
const WHOLE_AT: usize = 0x12;
const PACKED_AT: usize = 0x16;
const NONCE: std::ops::Range<usize> = 0x1A..0x2A;
const SUM: std::ops::Range<usize> = 0x2A..0x4A;
const BIGGEST: usize = 64 << 20;
const SECRET: [u8; 32] = *b"^Pearl--#Abyss__@!!PRIVATE_HMAC_";
const MIX: [u8; 32] = [0xc4, 0x1b, 0x8e, 0x73, 0x0d, 0xf2, 0x59, 0xa6, 0x37, 0xcc, 0x04, 0xe9, 0xb1, 0x2f, 0x96, 0x68, 0xda, 0x10, 0x7a, 0x85, 0x3e, 0x61, 0xf9, 0x22, 0x4d, 0xb8, 0x0a, 0xd7, 0x5c, 0x13, 0xef, 0x90];
/// The id of an object that has none.
const NO_ID: [u8; 8] = [0xFF; 8];
const DEEPEST: usize = 64;
/// How many kinds the body describes, after what starts every body.
const COUNT_AT: usize = 18;

fn key() -> [u8; 32] {
    let mut key: [u8; 32] = std::array::from_fn(|at| SECRET[at] ^ MIX[at]);
    key[31] = 0;
    key
}

/// ChaCha20, with its counter in the first four bytes of the nonce.
fn chacha(nonce: [u8; 16], data: &mut [u8]) {
    let word = |bytes: &[u8]| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let mut state = [0u32; 16];
    state[..4].copy_from_slice(&[0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574]);
    for (at, part) in key().chunks(4).chain(nonce.chunks(4)).enumerate() { state[4 + at] = word(part) }
    for block in data.chunks_mut(64) {
        let mut now = state;
        let mut turn = |a: usize, b: usize, c: usize, d: usize| {
            for (one, two, three, by) in [(a, b, d, 16), (c, d, b, 12), (a, b, d, 8), (c, d, b, 7)] {
                now[one] = now[one].wrapping_add(now[two]);
                now[three] = (now[three] ^ now[one]).rotate_left(by);
            }
        };
        for _ in 0..10 {
            for at in 0..4 { turn(at, at + 4, at + 8, at + 12) }
            for at in 0..4 { turn(at, (at + 1) % 4 + 4, (at + 2) % 4 + 8, (at + 3) % 4 + 12) }
        }
        let stream = now.iter().zip(&state).flat_map(|(one, first)| one.wrapping_add(*first).to_le_bytes());
        for (byte, mix) in block.iter_mut().zip(stream) { *byte ^= mix }
        state[12] = state[12].wrapping_add(1);
    }
}

/// HMAC-SHA256 with the same key.
fn sum(data: &[u8]) -> [u8; 32] {
    let pad = |with: u8| -> Vec<u8> { let mut pad = vec![with; 64]; pad.iter_mut().zip(key()).for_each(|(byte, key)| *byte ^= key); pad };
    let inner = Sha256::new().chain_update(pad(0x36)).chain_update(data).finalize();
    Sha256::new().chain_update(pad(0x5C)).chain_update(inner).finalize().into()
}

pub fn unlock(raw: &[u8]) -> Result<Vec<u8>> {
    let wrong = || Error::new("This is not a save of Crimson Desert.");
    if !raw.starts_with(MAGIC) || raw.len() < HEAD || raw.u32(0x0C)? != LZ4 { return Err(wrong()) }
    let (whole, packed) = (raw.u32(WHOLE_AT)? as usize, raw.u32(PACKED_AT)? as usize);
    if whole > BIGGEST || raw.len() != HEAD + packed { bail!("This save is damaged: its size is not the one it says.") }
    let mut data = raw[HEAD..].to_vec();
    chacha(raw.at(NONCE.start)?, &mut data);
    if sum(&data) != raw[SUM] { bail!("This save is damaged: its sum is wrong.") }
    let body = lz4_flex::block::decompress(&data, whole).map_err(|_| wrong())?;
    if body.len() != whole { return Err(wrong()) }
    Ok(body)
}

/// `like` is the save before the change: its header stays, with new sizes and a new sum.
pub fn lock(like: &[u8], body: &[u8]) -> Result<Vec<u8>> {
    let mut data = lz4_flex::block::compress(body);
    let mut head = like[..HEAD].to_vec();
    head.put32(WHOLE_AT, body.len() as i64)?;
    head.put32(PACKED_AT, data.len() as i64)?;
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(|problem| Error::new(problem.to_string()))?;
    head[NONCE].copy_from_slice(&nonce);
    head[SUM].copy_from_slice(&sum(&data));
    chacha(nonce, &mut data);
    head.extend(data);
    Ok(head)
}

// ---- The objects ----

pub struct Part { pub name: String, kind: u16, size: usize }
pub struct Kind { pub name: String, number: u16, parts: Vec<Part> }

impl Kind { fn mask(&self) -> usize { self.parts.len().div_ceil(8) } }

#[derive(Clone)]
pub enum Value {
    /// A number, or a few bytes of a size that never changes.
    Plain(Vec<u8>),
    /// How many, then the bytes of all.
    Many(u32, Vec<u8>),
    One(Box<Object>),
    List(u32, Vec<Object>),
}

#[derive(Clone)]
pub struct Object { pub kind: Rc<Kind>, id: [u8; 8], parts: Vec<Option<Value>> }

impl Object {
    fn at(&self, name: &str) -> Option<usize> { self.kind.parts.iter().position(|part| part.name == name) }
    pub fn value(&self, name: &str) -> Option<&Value> { self.parts[self.at(name)?].as_ref() }
    pub fn value_mut(&mut self, name: &str) -> Option<&mut Value> { let at = self.at(name)?; self.parts[at].as_mut() }
    pub fn plain(&self, name: &str) -> Option<&[u8]> { match self.value(name)? { Value::Plain(bytes) => Some(bytes), _ => None } }
    /// A whole number; the game leaves out the ones that are 0.
    pub fn number(&self, name: &str) -> u64 { self.plain(name).map_or(0, |bytes| bytes.iter().rev().take(8).fold(0, |all, byte| all << 8 | u64::from(*byte))) }
    pub fn object(&self, name: &str) -> Option<&Object> { match self.value(name)? { Value::One(one) => Some(one), _ => None } }
    pub fn object_mut(&mut self, name: &str) -> Option<&mut Object> { match self.value_mut(name)? { Value::One(one) => Some(one), _ => None } }
    pub fn list(&self, name: &str) -> &[Object] { match self.value(name) { Some(Value::List(_, all)) => all, _ => &[] } }
    /// Makes the list when the game left it out.
    pub fn list_mut(&mut self, name: &str) -> Option<&mut Vec<Object>> {
        let at = self.at(name)?;
        if self.parts[at].is_none() && self.kind.parts[at].kind == 6 { self.parts[at] = Some(Value::List(0, Vec::new())) }
        match self.parts[at].as_mut()? { Value::List(_, all) => Some(all), _ => None }
    }
    pub fn put(&mut self, name: &str, value: u64) -> Result<()> {
        let size = self.at(name).map_or(0, |at| self.kind.parts[at].size);
        if size == 0 || size < 8 && value >> (8 * size) != 0 { bail!("{value} cannot be written in {}.", name.trim_start_matches('_')) }
        self.write(name, value.to_le_bytes()[..size.min(8)].to_vec())
    }
    pub fn write(&mut self, name: &str, bytes: Vec<u8>) -> Result<()> {
        let Some(at) = self.at(name).filter(|at| self.kind.parts[*at].kind != 1 && self.kind.parts[*at].size == bytes.len()) else { bail!("This save has no place for {}.", name.trim_start_matches('_')) };
        self.parts[at] = Some(Value::Plain(bytes));
        Ok(())
    }
    pub fn set(&mut self, name: &str, value: Option<Value>) -> Result<()> {
        let Some(at) = self.at(name) else { bail!("This save has no place for {}.", name.trim_start_matches('_')) };
        self.parts[at] = value;
        Ok(())
    }
    pub fn each(&self, seen: &mut dyn FnMut(&Object)) {
        seen(self);
        for part in self.parts.iter().flatten() {
            match part { Value::One(one) => one.each(seen), Value::List(_, all) => all.iter().for_each(|one| one.each(seen)), _ => {} }
        }
    }
    /// Every whole number of 8 bytes: the ones of the things are among them.
    pub fn long_numbers(&self) -> impl Iterator<Item = u64> + '_ { self.parts.iter().flatten().filter_map(|part| match part { Value::Plain(bytes) if bytes.len() == 8 => bytes.as_slice().u64(0).ok(), _ => None }) }
}

pub struct Body { schema: Vec<u8>, kinds: Vec<Rc<Kind>>, pub blocks: Vec<Object> }

struct Reader<'a> { data: &'a [u8], at: usize, kinds: &'a [Rc<Kind>] }

fn strange() -> Error { Error::new("This save of Crimson Desert has a form the editor does not know yet.") }

impl<'a> Reader<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let part = self.at.checked_add(size).and_then(|end| self.data.get(self.at..end)).ok_or_else(strange)?;
        self.at += size;
        Ok(part)
    }
    fn short(&mut self) -> Result<u16> { self.take(2)?.u16(0) }
    fn int(&mut self) -> Result<u32> { self.take(4)?.u32(0) }
    fn expect(&mut self, wanted: &[u8]) -> Result<()> { if self.take(wanted.len())? == wanted { Ok(()) } else { Err(strange()) } }
    fn text(&mut self) -> Result<String> { let size = self.int()? as usize; Ok(String::from_utf8_lossy(self.take(size)?).into_owned()) }
    fn mask(&mut self) -> Result<&'a [u8]> { let size = self.short()?; self.take(size.into()) }
    fn kind(&self, number: usize, mask: &[u8]) -> Result<Rc<Kind>> { self.kinds.get(number).filter(|kind| kind.mask() == mask.len()).cloned().ok_or_else(strange) }

    fn object(&mut self, depth: usize) -> Result<Object> {
        if depth > DEEPEST { return Err(strange()) }
        let mask = self.mask()?;
        let number = self.short()?;
        let kind = self.kind(number.into(), mask)?;
        self.expect(&[0])?;
        let id = self.take(8)?.at(0)?;
        if self.int()? as usize != self.at { return Err(strange()) }
        let start = self.at;
        self.expect(&[0; 4])?;
        let parts = self.parts(&kind, mask, depth)?;
        let size = self.at - start;
        if self.int()? as usize != size { return Err(strange()) }
        Ok(Object { kind, id, parts })
    }

    fn parts(&mut self, kind: &Kind, mask: &[u8], depth: usize) -> Result<Vec<Option<Value>>> {
        kind.parts.iter().enumerate().map(|(at, part)| {
            if mask[at / 8] >> (at % 8) & 1 == 0 {
                if matches!(part.kind, 3 | 6 | 7) { self.expect(&[1])? }
                return Ok(None);
            }
            Ok(Some(match part.kind {
                0 | 2 => Value::Plain(self.take(part.size)?.to_vec()),
                1 | 3 => {
                    if part.kind == 3 { self.expect(&[0])? }
                    let count = self.int()?;
                    Value::Many(count, self.take((count as usize).checked_mul(part.size).ok_or_else(strange)?)?.to_vec())
                }
                4 | 5 => {
                    if part.kind == 5 { self.expect(&[1])? }
                    Value::One(Box::new(self.object(depth + 1)?))
                }
                6 | 7 => {
                    self.expect(&[0])?;
                    let count = self.int()?;
                    self.expect(&[0])?;
                    let next = self.int()?;
                    self.expect(&[0; 8])?;
                    Value::List(next, (0..count).map(|_| self.object(depth + 1)).collect::<Result<_>>()?)
                }
                _ => return Err(strange()),
            }))
        }).collect()
    }
}

impl Body {
    pub fn read(data: &[u8]) -> Result<Self> {
        let mut reader = Reader { data, at: 0, kinds: &[] };
        if reader.take(COUNT_AT)?[..3] != [0xFF, 0xFF, 4] { return Err(strange()) }
        let kinds = (0..reader.short()?).map(|number| {
            let name = reader.text()?;
            let parts = (0..reader.short()?).map(|_| {
                let name = reader.text()?;
                reader.text()?;
                let (kind, size) = (reader.short()?, reader.short()?.into());
                reader.int()?;
                Ok(Part { name, kind, size })
            }).collect::<Result<_>>()?;
            Ok(Rc::new(Kind { name, number, parts }))
        }).collect::<Result<Vec<_>>>()?;
        let schema = data[..reader.at].to_vec();
        reader.expect(&[0; 4])?;
        let count = reader.int()?;
        if reader.int()? as usize != data.len() { return Err(strange()) }
        let table = (0..count).map(|_| {
            let number = reader.int()? as usize;
            reader.expect(&NO_ID)?;
            Ok((number, reader.int()? as usize, reader.int()? as usize))
        }).collect::<Result<Vec<_>>>()?;
        let mut reader = Reader { data, at: reader.at, kinds: &kinds };
        let blocks = table.into_iter().map(|(number, at, size)| {
            if at != reader.at { return Err(strange()) }
            let mask = reader.mask()?;
            let kind = reader.kind(number, mask)?;
            reader.expect(&[0; 4])?;
            let parts = reader.parts(&kind, mask, 0)?;
            if reader.at != at + size { return Err(strange()) }
            Ok(Object { kind, id: NO_ID, parts })
        }).collect::<Result<_>>()?;
        if reader.at != data.len() { return Err(strange()) }
        let body = Self { schema, kinds, blocks };
        // Only a save that comes back byte for byte can be changed.
        if body.write() != data { return Err(strange()) }
        Ok(body)
    }

    pub fn write(&self) -> Vec<u8> {
        const ROW: usize = 20;
        let mut out = self.schema.clone();
        out.extend([0; 4]);
        out.extend((self.blocks.len() as u32).to_le_bytes());
        let table = out.len();
        out.resize(table + 4 + ROW * self.blocks.len(), 0);
        for (index, block) in self.blocks.iter().enumerate() {
            let at = out.len();
            write_mask(&mut out, block);
            out.extend([0; 4]);
            write_parts(&mut out, block);
            let row = [&u32::from(block.kind.number).to_le_bytes()[..], &NO_ID, &(at as u32).to_le_bytes(), &((out.len() - at) as u32).to_le_bytes()].concat();
            out[table + 4 + ROW * index..][..ROW].copy_from_slice(&row);
        }
        let size = (out.len() as u32).to_le_bytes();
        out[table..table + 4].copy_from_slice(&size);
        out
    }

    pub fn block(&self, name: &str) -> Option<&Object> { self.blocks.iter().find(|block| block.kind.name == name) }
    pub fn block_mut(&mut self, name: &str) -> Result<&mut Object> { self.blocks.iter_mut().find(|block| block.kind.name == name).ok_or_else(strange) }

    /// A save only describes the kinds of objects it holds: a new game lacks some.
    pub fn describe(&mut self, name: &str, parts: &[(&str, &str, u16, u16)]) -> Result<()> {
        if self.kinds.iter().any(|kind| kind.name == name) { return Ok(()) }
        let text = |text: &str| [&(text.len() as u32).to_le_bytes()[..], text.as_bytes()].concat();
        let number = self.kinds.len() as u16;
        self.schema.set(COUNT_AT, &(number + 1).to_le_bytes())?;
        self.schema.extend([text(name), (parts.len() as u16).to_le_bytes().to_vec()].concat());
        for (name, of, kind, size) in parts { self.schema.extend([&text(name)[..], &text(of), &kind.to_le_bytes(), &size.to_le_bytes(), &[0; 4]].concat()) }
        self.kinds.push(Rc::new(Kind { name: name.into(), number, parts: parts.iter().map(|(name, _, kind, size)| Part { name: (*name).into(), kind: *kind, size: (*size).into() }).collect() }));
        Ok(())
    }

    /// An object with nothing in it.
    pub fn blank(&self, name: &str) -> Result<Object> {
        let kind = self.kinds.iter().find(|kind| kind.name == name).cloned().ok_or_else(strange)?;
        Ok(Object { id: NO_ID, parts: vec![None; kind.parts.len()], kind })
    }
}

fn write_mask(out: &mut Vec<u8>, object: &Object) {
    let mut mask = vec![0u8; object.kind.mask()];
    for at in (0..object.parts.len()).filter(|at| object.parts[*at].is_some()) { mask[at / 8] |= 1 << (at % 8) }
    out.extend((mask.len() as u16).to_le_bytes());
    out.extend(mask);
}

fn write_object(out: &mut Vec<u8>, object: &Object) {
    write_mask(out, object);
    out.extend(object.kind.number.to_le_bytes());
    out.push(0);
    out.extend(object.id);
    let start = out.len() + 4;
    out.extend((start as u32).to_le_bytes());
    out.extend([0; 4]);
    write_parts(out, object);
    out.extend(((out.len() - start) as u32).to_le_bytes());
}

fn write_parts(out: &mut Vec<u8>, object: &Object) {
    for (part, value) in object.kind.parts.iter().zip(&object.parts) {
        match value {
            None => if matches!(part.kind, 3 | 6 | 7) { out.push(1) },
            Some(Value::Plain(bytes)) => out.extend(bytes),
            Some(Value::Many(count, bytes)) => {
                if part.kind == 3 { out.push(0) }
                out.extend(count.to_le_bytes());
                out.extend(bytes);
            }
            Some(Value::One(one)) => {
                if part.kind == 5 { out.push(1) }
                write_object(out, one);
            }
            Some(Value::List(next, all)) => {
                out.push(0);
                out.extend((all.len() as u32).to_le_bytes());
                out.push(0);
                out.extend(next.to_le_bytes());
                out.extend([0; 8]);
                all.iter().for_each(|one| write_object(out, one));
            }
        }
    }
}

#[cfg(test)]
pub mod made {
    use super::*;

    /// (name, [(part, kind, size)])
    pub type Shape<'a> = (&'a str, &'a [(&'a str, u16, u16)]);

    /// A body with these kinds, and a block of each of the names, empty.
    pub fn body(shapes: &[Shape], blocks: &[&str]) -> Body {
        let text = |text: &str| [&(text.len() as u32).to_le_bytes()[..], text.as_bytes()].concat();
        let mut schema = vec![0xFF, 0xFF, 4];
        schema.resize(18, 0);
        schema.extend((shapes.len() as u16).to_le_bytes());
        for (name, parts) in shapes {
            schema.extend(text(name));
            schema.extend((parts.len() as u16).to_le_bytes());
            for (name, kind, size) in *parts { schema.extend([&text(name)[..], &text("x"), &kind.to_le_bytes(), &size.to_le_bytes(), &[0; 4]].concat()) }
        }
        let kinds: Vec<_> = shapes.iter().enumerate().map(|(number, (name, parts))| Rc::new(Kind { name: (*name).into(), number: number as u16, parts: parts.iter().map(|(name, kind, size)| Part { name: (*name).into(), kind: *kind, size: (*size).into() }).collect() })).collect();
        let mut body = Body { schema, kinds, blocks: Vec::new() };
        body.blocks = blocks.iter().map(|name| body.blank(name).unwrap()).collect();
        body
    }

    pub fn head() -> Vec<u8> {
        let mut head = [MAGIC, &[2, 0, 0x80, 0], &[0; 4], &LZ4.to_le_bytes()].concat();
        head.resize(HEAD, 0);
        head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stream_is_the_one_of_chacha20() {
        // The same bytes as the "cryptography" module of Python, also after the first block.
        let mut data = vec![0u8; 70];
        chacha(std::array::from_fn(|at| at as u8), &mut data);
        let first: String = data[..8].iter().chain(&data[64..70]).map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(first, "b8a9f904c15da614dbea98eacc1a");
    }

    #[test]
    fn a_save_is_locked_and_opened_again() {
        let body = vec![5u8; 3000];
        let raw = lock(&made::head(), &body).unwrap();
        assert_eq!(unlock(&raw).unwrap(), body);
        let mut broken = raw.clone();
        broken[HEAD + 3] ^= 1;
        assert!(unlock(&broken).is_err());
    }
}
