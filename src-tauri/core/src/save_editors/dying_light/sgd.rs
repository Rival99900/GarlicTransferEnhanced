//! The parts of a Dying Light 2 or The Beast save that describe themselves: the
//! classes and their fields (SGDD), then the objects (SGDS), which hold one another
//! by the address they had in the memory of the game.
use super::odd;
use crate::error::Result;
use crate::save_editors::common::*;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::OnceLock;

const POLYNOMIAL: u64 = 0x95AC_9329_AC4B_C9B5;
const OBJECT: &[u8; 4] = b"SGDs";
const CLASS: &[u8; 4] = b"SGDd";
/// Where the fields of an object start: after its address, its class and zero.
const FIELDS: usize = 16;
/// How far before a part the sizes that hold it are.
const AROUND: usize = 200;

fn crc(data: &[u8]) -> u64 {
    static TABLE: OnceLock<[u64; 256]> = OnceLock::new();
    let table = TABLE.get_or_init(|| std::array::from_fn(|at| (0..8).fold(at as u64, |sum, _| if sum & 1 == 1 { sum >> 1 ^ POLYNOMIAL } else { sum >> 1 })));
    !data.iter().fold(u64::MAX, |sum, byte| sum >> 8 ^ table[(sum as u8 ^ byte) as usize])
}

struct Class { name: String, fields: Vec<(String, u8)> }

pub struct Part { classes: HashMap<u32, Class>, objects: HashMap<u64, Vec<u8>>, order: Vec<u64>, next: u64, start: usize, at: usize, end: usize, checked: bool }

fn text(data: &[u8], at: &mut usize) -> Option<String> {
    let length = data.u16(*at).ok()? as usize;
    let out = String::from_utf8(data.get(*at + 2..*at + 2 + length)?.to_vec()).ok()?;
    *at += 2 + length;
    Some(out)
}

/// The content of a part: (its first byte, its end).
fn content(data: &[u8], at: usize) -> Option<(usize, usize)> {
    let head = if data.u32(at + 4).ok()? == 2 { 20 } else { 12 };
    let end = at + head + data.u32(at + head - 4).ok()? as usize;
    (end <= data.len()).then_some((at + head, end))
}

impl Part {
    /// The part whose first object is of this class.
    pub fn open(data: &[u8], root: &str) -> Option<Self> {
        let mut wanted = (root.len() as u16).to_le_bytes().to_vec();
        wanted.extend(root.as_bytes());
        let named = find(data, &wanted, 0)?;
        let start = data[..named].windows(4).rposition(|word| word == b"SGDD")?;
        let (mut at, end) = content(data, start)?;
        let mut classes = HashMap::new();
        while at < end {
            if data.get(at..at + 4)? != CLASS { return None }
            let next = at + 12 + data.u32(at + 8).ok()? as usize;
            let (index, mut from) = (data.u32(at + 12).ok()?, at + 24);
            let name = text(data, &mut from)?;
            let many = data.u32(from).ok()?;
            from += 4;
            let mut fields = Vec::new();
            for _ in 0..many { let field = text(data, &mut from)?; fields.push((field, *data.get(from)?)); from += 2 }
            classes.insert(index, Class { name, fields });
            at = next;
        }
        let sizes = find(data, b"SGDS", at).filter(|found| found - at < AROUND)?;
        let (mut from, end) = content(data, sizes)?;
        let (mut objects, mut order) = (HashMap::new(), Vec::new());
        while from < end {
            if data.get(from..from + 4)? != OBJECT { return None }
            let next = from + 12 + data.u32(from + 8).ok()? as usize;
            let object = data.get(from + 12..next).filter(|object| object.len() >= FIELDS)?.to_vec();
            let address = object.as_slice().u64(0).ok()?;
            order.push(address);
            if objects.insert(address, object).is_some() { return None }
            from = next;
        }
        let part = Self { classes, next: objects.keys().max()? & !0xFFF, objects, order, start, at: sizes, end, checked: data.u32(sizes + 4).ok()? == 2 };
        // The order says who holds whom: it must be the one this editor will write.
        (part.class(part.root()) == root && part.walk() == part.order && (!part.checked || crc(data.get(sizes + 20..end)?) == data.u64(sizes + 8).ok()?)).then_some(part)
    }

    pub fn root(&self) -> u64 { self.order[0] }

    /// Where it starts in the save.
    pub fn place(&self) -> usize { self.start }

    pub fn same(&self, other: &Self) -> bool { self.order == other.walk() && self.order.iter().all(|address| self.objects.get(address) == other.objects.get(address)) }

    fn described(&self, object: u64) -> Option<&Class> { self.classes.get(&self.objects.get(&object)?.as_slice().u32(8).ok()?) }

    pub fn class(&self, object: u64) -> &str { self.described(object).map_or("", |class| &class.name) }

    fn held(&self, object: u64) -> Vec<u64> {
        let (data, mut at, mut out) = (&self.objects[&object], FIELDS, Vec::new());
        while at + 8 <= data.len() {
            match data.as_slice().u64(at).ok().filter(|address| *address != 0 && self.objects.contains_key(address)) { Some(address) => { out.push(address); at += 8 } None => at += 1 }
        }
        out
    }

    /// Every object in the order of the game: what one holds comes right after, then what the last of them holds.
    fn walk(&self) -> Vec<u64> {
        let (mut order, mut todo, mut seen) = (vec![self.root()], vec![self.root()], HashSet::from([self.root()]));
        while let Some(object) = todo.pop() {
            let new: Vec<u64> = self.held(object).into_iter().filter(|address| seen.insert(*address)).collect();
            order.extend(&new);
            todo.extend(new);
        }
        order
    }

    fn range(&self, object: u64, name: &str) -> Option<Range<usize>> {
        let (class, data) = (self.described(object)?, self.objects.get(&object)?.as_slice());
        let mut at = FIELDS;
        for (field, kind) in &class.fields {
            let size = match kind {
                2 | 0x0B => 1,
                3 => 2,
                5 | 6 | 9 => 4,
                7 | 8 | 0x55 => 8,
                0x0C => 2 + data.u16(at).ok()? as usize,
                0x14 => 6 + data.u16(at + 4).ok()? as usize,
                0x56 => 4 + 8 * data.u32(at).ok()? as usize,
                _ => return None,
            };
            if field == name { return (at + size <= data.len()).then_some(at..at + size) }
            at += size;
        }
        None
    }

    pub fn get(&self, object: u64, name: &str) -> Option<&[u8]> { self.objects.get(&object)?.get(self.range(object, name)?) }

    pub fn number(&self, object: u64, name: &str) -> Option<i64> {
        let data = self.get(object, name)?;
        Some(match data.len() { 1 => data[0].into(), 2 => data.u16(0).ok()?.into(), 4 => data.u32(0).ok()?.into(), _ => data.u64(0).ok()? as i64 })
    }

    pub fn float(&self, object: u64, name: &str) -> Option<f32> { self.get(object, name)?.f32(0).ok() }

    /// A text, or the name of a choice.
    pub fn text(&self, object: u64, name: &str) -> String { self.get(object, name).map(|data| String::from_utf8_lossy(&data[if data.u16(0).is_ok_and(|size| size as usize + 2 == data.len()) { 2 } else { 6.min(data.len()) }..]).into_owned()).unwrap_or_default() }

    pub fn address(&self, object: u64, name: &str) -> Option<u64> { self.get(object, name)?.u64(0).ok().filter(|address| self.objects.contains_key(address)) }

    pub fn list(&self, object: u64, name: &str) -> Vec<u64> { self.get(object, name).map(|data| data[4..].as_chunks::<8>().0.iter().filter_map(|one| one.u64(0).ok()).collect()).unwrap_or_default() }

    pub fn has(&self, object: u64, name: &str) -> bool { self.range(object, name).is_some() }

    pub fn set(&mut self, object: u64, name: &str, value: &[u8]) -> Result<()> {
        let range = self.range(object, name).ok_or_else(odd)?;
        self.objects.get_mut(&object).ok_or_else(odd)?.splice(range, value.iter().copied());
        Ok(())
    }

    pub fn set_text(&mut self, object: u64, name: &str, value: &str) -> Result<()> {
        let mut data = (value.len() as u16).to_le_bytes().to_vec();
        data.extend(value.as_bytes());
        self.set(object, name, &data)
    }

    pub fn set_list(&mut self, object: u64, name: &str, addresses: &[u64]) -> Result<()> {
        let mut data = (addresses.len() as u32).to_le_bytes().to_vec();
        for address in addresses { data.extend(address.to_le_bytes()) }
        self.set(object, name, &data)
    }

    /// The same object, and what it holds, once more.
    pub fn copy(&mut self, object: u64) -> u64 {
        let held = self.held(object);
        let mut data = self.objects[&object].clone();
        for one in held {
            let new = self.copy(one).to_le_bytes();
            if let Some(at) = find(&data, &one.to_le_bytes(), FIELDS) { data[at..at + 8].copy_from_slice(&new) }
        }
        self.next += 0x40;
        while self.objects.contains_key(&self.next) { self.next += 0x40 }
        data[..8].copy_from_slice(&self.next.to_le_bytes());
        self.objects.insert(self.next, data);
        self.next
    }

    /// Writes this part in the save, with the sizes and the sum that depend on it.
    pub fn write(&self, data: &mut Vec<u8>) -> Result<()> {
        let mut body = Vec::new();
        for address in self.walk() {
            let object = &self.objects[&address];
            body.extend(OBJECT);
            body.extend(1u32.to_le_bytes());
            body.extend((object.len() as u32).to_le_bytes());
            body.extend(object);
        }
        let from = if self.checked { self.at + 20 } else { self.at + 12 };
        let more = body.len() as i64 - (self.end - from) as i64;
        let ends = |at: usize| data.as_slice().u32(at).map_or(0, |size| at + 4 + size as usize);
        let before = self.start.saturating_sub(AROUND)..self.start;
        let near: Vec<usize> = before.clone().filter(|at| ends(*at) == self.end).collect();
        let around: Vec<usize> = before.filter(|at| ends(*at) == self.end + 9).collect();
        let whole: Vec<usize> = (0x20..0x60).filter(|at| ends(*at) == data.len()).collect();
        if near.len() != 2 || around.len() != 1 || whole.len() != 1 { return Err(odd()) }
        for at in near.into_iter().chain(around).chain(whole).chain([from - 4]) {
            let size = u32::try_from(i64::from(data.as_slice().u32(at)?) + more).map_err(|_| odd())?;
            data[at..at + 4].copy_from_slice(&size.to_le_bytes());
        }
        if self.checked { data[self.at + 8..self.at + 16].copy_from_slice(&crc(&body).to_le_bytes()) }
        data.splice(from..self.end, body);
        Ok(())
    }
}
