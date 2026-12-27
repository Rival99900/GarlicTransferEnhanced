//! The body of a GTA V save: a PSO document of Rockstar. PSIN holds the values,
//! PMAP says where each typed part of it starts, and PSCH describes every
//! structure (hash of the name, type and place of each field).
//!
//! Written again in Rust from GtaVEditor by nikankad (Apache-2.0).
use super::super::common::Raw;
use crate::bail;
use crate::error::{Error, Result};
use std::collections::HashMap;

const HEADER: usize = 8;
/// The hash of the fields that only describe what an array holds.
const ELEMENT: u32 = 0x100;
const MOST_FIELDS: usize = 100_000;
const DEEPEST: usize = 64;

pub fn joaat(name: &str) -> u32 { hash(name.as_bytes().iter().map(|byte| u32::from(*byte)), 0) }

/// The names of the models, of the weapons and of the statistics are in small letters.
pub fn small(name: &str) -> u32 { joaat(&name.to_ascii_lowercase()) }

/// The checksums of a save read each byte with its sign.
pub fn checksum(data: &[u8], seed: u32) -> u32 { hash(data.iter().map(|byte| i32::from(*byte as i8) as u32), seed) }

fn hash(bytes: impl Iterator<Item = u32>, seed: u32) -> u32 {
    let mut sum = bytes.fold(seed, |sum, byte| {
        let sum = sum.wrapping_add(byte);
        let sum = sum.wrapping_add(sum << 10);
        sum ^ sum >> 6
    });
    sum = sum.wrapping_add(sum << 3);
    sum ^= sum >> 11;
    sum.wrapping_add(sum << 15)
}

/// Numbers with the high byte first.
pub trait Big {
    fn big(&self, at: usize) -> Result<u32>;
    fn big16(&self, at: usize) -> Result<u16>;
    fn put_big(&mut self, at: usize, value: u32) -> Result<()>;
}

impl Big for [u8] {
    fn big(&self, at: usize) -> Result<u32> { self.at(at).map(u32::from_be_bytes) }
    fn big16(&self, at: usize) -> Result<u16> { self.at(at).map(u16::from_be_bytes) }
    fn put_big(&mut self, at: usize, value: u32) -> Result<()> { self.set(at, &value.to_be_bytes()) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Bool, Byte, Short, Int, Float, Structure, Array, Enum, Text, Wide(usize), Other }

fn kind_of(code: u8) -> Kind {
    match code {
        0 => Kind::Bool,
        1 | 2 => Kind::Byte,
        3 | 4 => Kind::Short,
        5 | 6 | 0xF => Kind::Int,
        7 => Kind::Float,
        8 => Kind::Wide(8),
        9 => Kind::Text,
        0xA | 0xB => Kind::Wide(16),
        0xC => Kind::Structure,
        0xD => Kind::Array,
        0xE => Kind::Enum,
        _ => Kind::Other,
    }
}

#[derive(Clone, Copy)]
struct Field { name: u32, kind: Kind, sub: u8, at: usize, link: u32 }

struct Structure { size: usize, fields: Vec<Field> }

struct Part { kind: u32, at: usize, size: usize }

pub struct Pso { pub data: Vec<u8>, structures: HashMap<u32, Structure>, parts: Vec<Part>, root: usize }

/// A place of the document: a value, a structure, or an array.
#[derive(Clone, Copy, Debug)]
pub struct Node { pub name: u32, pub kind: Kind, pub at: usize, sub: u8, structure: u32, array: Option<Array>, deep: usize }

/// What an array holds: the field that describes it, in which structure, how many, and where they start.
#[derive(Clone, Copy, Debug)]
struct Array { owner: u32, index: usize, count: usize, start: usize }

impl Node {
    pub fn is_structure(&self) -> bool { self.kind == Kind::Structure }
    /// Four bytes that hold a whole number.
    pub fn is_int(&self) -> bool { matches!(self.kind, Kind::Int) || self.kind == Kind::Enum && self.sub == 0 }
}

impl Pso {
    pub fn open(psin: Vec<u8>, pmap: &[u8], psch: &[u8]) -> Result<Self> {
        let damaged = || Error::new("The description of this save is damaged.");
        let (root, count) = (pmap.big(0)? as usize, usize::from(pmap.big16(4)?));
        let mut parts = Vec::new();
        for index in 0..count {
            let at = 8 + index * 16;
            let part = Part { kind: pmap.big(at)?, at: (pmap.big(at + 4)? as usize).checked_sub(HEADER).ok_or_else(damaged)?, size: pmap.big(at + 12)? as usize };
            if part.at.checked_add(part.size).is_none_or(|end| end > psin.len()) { return Err(damaged()) }
            parts.push(part);
        }
        if root == 0 || root > parts.len() { return Err(damaged()) }
        let (mut structures, mut left) = (HashMap::new(), MOST_FIELDS);
        for index in 0..(psch.big(0)? as usize).min(psch.len() / 8) {
            let at = (psch.big(8 + index * 8)? as usize).checked_sub(HEADER).ok_or_else(damaged)?;
            let head = psch.big(at)?;
            // Kind 1 is the list of the names of an enumeration.
            if head >> 24 != 0 { continue }
            let count = (head & 0xFFFF) as usize;
            left = left.checked_sub(count).ok_or_else(damaged)?;
            let mut fields = Vec::with_capacity(count);
            for index in 0..count {
                let at = at + 12 + index * 12;
                let [kind, sub, high, low] = psch.at::<4>(at + 4)?;
                // Two bits of the second byte are the top of the place: a few structures are over 64 KB.
                fields.push(Field { name: psch.big(at)?, kind: kind_of(kind), sub: sub & 0x3F, at: usize::from(sub >> 6) << 16 | usize::from(u16::from_be_bytes([high, low])), link: psch.big(at + 8)? });
            }
            structures.insert(psch.big(4 + index * 8)?, Structure { size: psch.big(at + 4)? as usize, fields });
        }
        Ok(Self { data: psin, structures, parts, root: root - 1 })
    }

    pub fn root(&self) -> Node {
        let part = &self.parts[self.root];
        Node { name: 0, kind: Kind::Structure, at: part.at, sub: 0, structure: part.kind, array: None, deep: 0 }
    }

    /// The typed part that holds a place.
    pub fn part_of(&self, at: usize) -> Option<std::ops::Range<usize>> { self.parts.iter().map(|part| part.at..part.at + part.size).find(|part| part.contains(&at)) }

    /// Where a pointer leads, and the kind of structure there.
    pub fn follow(&self, at: usize) -> Option<(usize, u32)> {
        let pointer = self.data.big(at).ok()?;
        let part = self.parts.get((pointer as usize & 0xFFF).checked_sub(1)?)?;
        let inside = (pointer >> 12) as usize;
        (inside <= part.size).then_some((part.at + inside, part.kind))
    }

    pub fn children(&self, node: &Node) -> Vec<Node> {
        if node.deep >= DEEPEST { return Vec::new() }
        if let Some(array) = node.array {
            let Some(field) = self.structures.get(&array.owner).and_then(|owner| owner.fields.get(array.index)) else { return Vec::new() };
            let size = self.size(field);
            if size == 0 { return Vec::new() }
            let count = array.count.min(self.data.len().saturating_sub(array.start) / size);
            return (0..count).filter_map(|index| self.make(field, array.owner, array.start + index * size, node.name, node.deep + 1)).collect();
        }
        if !node.is_structure() { return Vec::new() }
        let Some(structure) = self.structures.get(&node.structure) else { return Vec::new() };
        let mut fields: Vec<&Field> = structure.fields.iter().filter(|field| field.name != ELEMENT).collect();
        fields.sort_by_key(|field| field.at);
        fields.into_iter().filter_map(|field| self.make(field, node.structure, node.at + field.at, field.name, node.deep + 1)).collect()
    }

    fn size(&self, field: &Field) -> usize {
        match (field.kind, field.sub) {
            (Kind::Bool | Kind::Byte, _) => 1,
            (Kind::Short, _) => 2,
            (Kind::Int | Kind::Float, _) | (Kind::Enum, 0) => 4,
            (Kind::Wide(size), _) => size,
            (Kind::Structure, 0) => self.structures.get(&field.link).map_or(0, |structure| structure.size),
            (Kind::Structure, _) => 8,
            (Kind::Array, 0) => 16,
            _ => 0,
        }
    }

    fn make(&self, field: &Field, owner: u32, at: usize, name: u32, deep: usize) -> Option<Node> {
        let node = Node { name, kind: field.kind, at, sub: field.sub, structure: 0, array: None, deep };
        let whole = |size: usize| at.checked_add(size).is_some_and(|end| end <= self.data.len());
        match field.kind {
            Kind::Structure if field.sub == 0 => whole(1).then_some(Node { structure: field.link, ..node }),
            Kind::Structure => {
                let (at, structure) = self.follow(at).unwrap_or((at, 0));
                whole(4).then_some(Node { at, structure, ..node })
            }
            Kind::Array => {
                let index = (field.link & 0xFFFF) as usize;
                let (count, start) = match field.sub {
                    // A pointer, then how many: 16 bits.
                    0 => self.follow(at).zip(self.data.big16(at + 8).ok()).map_or((0, at), |((start, _), count)| (count.into(), start)),
                    // In the structure itself: how many is in the link.
                    1 => ((field.link >> 16) as usize, at),
                    _ => (0, at),
                };
                whole(1).then_some(Node { array: Some(Array { owner, index, count, start }), ..node })
            }
            _ => whole(self.size(field).max(1)).then_some(node),
        }
    }

    pub fn child(&self, node: &Node, name: u32) -> Option<Node> { self.children(node).into_iter().find(|child| child.name == name) }

    /// The field at the end of a path of names.
    pub fn path(&self, from: &Node, names: &[u32]) -> Option<Node> { names.iter().try_fold(*from, |node, name| self.child(&node, *name)) }

    /// The first structure of this name, anywhere under a place.
    pub fn find(&self, from: &Node, name: u32) -> Option<Node> {
        let (mut left, mut waiting) = (MOST_FIELDS, vec![*from]);
        while let Some(node) = waiting.pop() {
            if node.name == name && node.is_structure() && node.deep > 0 { return Some(node) }
            left = left.checked_sub(1)?;
            waiting.extend(self.children(&node).into_iter().rev().filter(|child| child.is_structure() || child.array.is_some()));
        }
        None
    }

    pub fn int(&self, node: &Node) -> i32 { self.data.big(node.at).unwrap_or(0) as i32 }
    pub fn float(&self, node: &Node) -> f32 { f32::from_bits(self.data.big(node.at).unwrap_or(0)) }

    /// Writes a number with the size of the field: a flag, one, two or four bytes, or a decimal number.
    pub fn put(&mut self, node: &Node, value: i64) -> Result<()> {
        match node.kind {
            Kind::Bool => self.data.set(node.at, &[u8::from(value != 0)]),
            Kind::Byte => self.data.set(node.at, &[value as u8]),
            Kind::Short => self.data.set(node.at, &(value as u16).to_be_bytes()),
            Kind::Int => self.data.put_big(node.at, value as u32),
            Kind::Enum if node.sub == 0 => self.data.put_big(node.at, value as u32),
            Kind::Float => self.data.put_big(node.at, (value as f32).to_bits()),
            _ => bail!("This value cannot be changed."),
        }
    }

    pub fn put_float(&mut self, node: &Node, value: f32) -> Result<()> { self.data.put_big(node.at, value.to_bits()) }

    /// A value of one, two or four bytes.
    pub fn value(&self, node: &Node) -> i64 {
        match node.kind {
            Kind::Bool | Kind::Byte => self.data.byte(node.at).unwrap_or(0).into(),
            Kind::Short => self.data.big16(node.at).unwrap_or(0).into(),
            _ => self.int(node).into(),
        }
    }

    /// Every value under a place back to 0.
    pub fn clear(&mut self, node: &Node) -> Result<()> {
        for child in self.children(node) {
            if child.is_structure() || child.array.is_some() { self.clear(&child)? } else if !matches!(child.kind, Kind::Text | Kind::Wide(_) | Kind::Other) && !(child.kind == Kind::Enum && child.sub != 0) { self.put(&child, 0)? }
        }
        Ok(())
    }
}
