//! The values of the engine: every item is its length, the checksum of its
//! name, its kind and what it holds. A change of size is told to every item
//! around it, so what is not known stays as it was.
use super::super::common::Raw;
use crate::error::{Error, Result};

/// The number of a name: its CRC-32.
pub const fn key(name: &str) -> u32 {
    let (bytes, mut sum, mut at) = (name.as_bytes(), !0u32, 0);
    while at < bytes.len() {
        sum ^= bytes[at] as u32;
        let mut bit = 0;
        while bit < 8 {
            sum = if sum & 1 == 1 { sum >> 1 ^ 0xedb8_8320 } else { sum >> 1 };
            bit += 1;
        }
        at += 1;
    }
    !sum
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// One value of `size` bytes.
    Leaf,
    /// Values of `size` bytes in a row.
    Packed,
    /// Elements, each one with its own values.
    Array,
    /// Several values together.
    Object,
    /// One of the elements of an array.
    Element,
    /// Not read, and never changed.
    Other,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub key: u32, pub kind: Kind, pub ty: u16,
    /// The start of the item, and where what it holds starts and ends.
    pub at: usize, pub from: usize, pub to: usize,
    pub size: usize, pub count: usize,
    parent: u32,
    pub children: Vec<u32>,
}

pub struct Tree { pub data: Vec<u8>, nodes: Vec<Node>, pub roots: Vec<u32>, first: bool }

const NONE: u32 = u32::MAX;

struct Reader<'a> { data: &'a [u8], nodes: Vec<Node>, first: bool }

impl Reader<'_> {
    fn u32(&self, at: usize) -> usize { self.data.u32(at).unwrap_or(0) as usize }

    fn push(&mut self, node: Node) -> u32 {
        self.nodes.push(node);
        self.nodes.len() as u32 - 1
    }

    fn items(&mut self, mut at: usize, end: usize, parent: u32) -> Vec<u32> {
        let mut found = Vec::new();
        while at + 4 <= end {
            let length = self.u32(at);
            if length == 0 { at += 1; continue; }
            if length < 13 || at + 4 + length > end { break; }
            found.push(self.item(at, length, parent));
            at += 4 + length;
        }
        found
    }

    fn item(&mut self, at: usize, length: usize, parent: u32) -> u32 {
        let (body, end) = (at + 4, at + 4 + length);
        let (key, ty) = (self.u32(body) as u32, self.data.u16(body + 10).unwrap_or(0));
        let known = self.data[body + 12] == 0x0b;
        let plain = known && self.data[body + 8] == 0 && self.data[body + 9] == 0;
        let (low, high) = (ty & 0xff, ty >> 8);
        let mut node = Node { key, kind: Kind::Other, ty, at, from: body, to: end, size: 0, count: 0, parent, children: Vec::new() };
        let flagged = matches!(ty, 0x0a1d | 0x0a9d | 0x0b1d) && plain && length >= 18;
        if flagged || (ty == 0x0b17 && known && length >= 17) {
            let from = body + if flagged { 18 } else { 17 };
            let count = self.u32(from - 4);
            if !(flagged && count > 0 && length - 18 == count) {
                (node.kind, node.from, node.count) = (Kind::Array, from, count);
                let this = self.push(node);
                let children = self.elements(from, end, count, this);
                self.nodes[this as usize].children = children;
                return this;
            }
            (node.kind, node.from, node.count, node.size) = (Kind::Packed, from, count, 1);
            return self.push(node);
        }
        // Numbers in a row: with a mark and their count, or their count alone.
        let marked = plain && length >= 18 && self.data[body + 13] == 1 && matches!(low, 0x9d | 0x1d);
        let fixed = known && length >= 17 && (ty == 0x0397 || (self.first && matches!(low, 0x17 | 0x97)));
        if marked || fixed {
            let from = body + if marked { 18 } else { 17 };
            let (count, room) = (self.u32(from - 4), end - from);
            let size = if count == 0 { if matches!(high, 8 | 9) { 8 } else { 1 } } else if room.is_multiple_of(count) { room / count } else { 0 };
            if matches!(size, 1 | 2 | 4 | 8) && (count > 0 || room == 0) {
                (node.kind, node.from, node.count, node.size) = (Kind::Packed, from, count, size);
                return self.push(node);
            }
        }
        // An object repeats its name, then its size twice (the first one holds more).
        let object = |copy: usize| length >= copy + 12 && self.data[body + 4..body + 8] == self.data[body + copy..body + copy + 4] && self.u32(body + copy + 4) == length - copy - 8;
        let copy = match ty {
            0x13 | 0x16 if plain && object(27) => 27,
            0x13 | 0x16 if plain && self.first && object(23) => 23,
            // Here the second name is the real kind of the object.
            0x14 if plain && length >= 44 && self.u32(body + 32) == length - 36 && self.u32(body + 36) == length - 44 => 28,
            _ => 0,
        };
        if copy > 0 {
            (node.kind, node.from) = (Kind::Object, body + copy + 12);
            let this = self.push(node);
            let children = self.items(body + copy + 12, end, this);
            self.nodes[this as usize].children = children;
            return this;
        }
        if plain && length - 13 <= 12 {
            (node.kind, node.from, node.size) = (Kind::Leaf, body + 13, length - 13);
        }
        self.push(node)
    }

    fn elements(&mut self, mut at: usize, end: usize, count: usize, parent: u32) -> Vec<u32> {
        let mut found = Vec::new();
        for _ in 0..count {
            while at < end && self.data[at] == 0 { at += 1; }
            if at + 12 > end { break; }
            let (size, length) = (self.u32(at + 4), self.u32(at + 8));
            let to = (at + 12 + length).min(end);
            let this = self.push(Node { key: self.u32(at) as u32, kind: Kind::Element, ty: 0, at, from: at + 12, to, size, count: 0, parent, children: Vec::new() });
            let children = self.items(at + 12, to, this);
            self.nodes[this as usize].children = children;
            found.push(this);
            at += 8 + size;
        }
        found
    }
}

impl Tree {
    /// `first`: the layout of the first game, where an object is four bytes shorter.
    pub fn read(data: Vec<u8>, start: usize, first: bool) -> Self {
        let mut reader = Reader { data: &data, nodes: Vec::new(), first };
        let roots = reader.items(start, data.len(), NONE);
        let nodes = reader.nodes;
        Self { data, nodes, roots, first }
    }

    pub fn node(&self, id: u32) -> &Node { &self.nodes[id as usize] }

    pub fn child(&self, id: u32, name: u32) -> Option<u32> {
        self.node(id).children.iter().copied().find(|child| self.node(*child).key == name)
    }

    pub fn root(&self, name: u32) -> Option<u32> {
        self.roots.iter().copied().find(|root| self.node(*root).key == name)
    }

    /// From an item, down a path of names.
    pub fn down(&self, from: u32, path: &[u32]) -> Option<u32> {
        path.iter().try_fold(from, |at, name| self.child(at, *name))
    }

    pub fn number(&self, id: u32) -> u64 {
        let node = self.node(id);
        self.data[node.from..node.from + node.size.min(8)].iter().rev().fold(0, |value, byte| value << 8 | u64::from(*byte))
    }

    /// The value of a leaf by its name.
    pub fn value(&self, id: u32, name: u32) -> Option<u64> {
        self.child(id, name).filter(|child| self.node(*child).kind == Kind::Leaf).map(|child| self.number(child))
    }

    pub fn packed(&self, id: u32) -> Vec<u64> {
        let node = self.node(id);
        if node.kind != Kind::Packed { return Vec::new(); }
        self.data[node.from..node.to].chunks_exact(node.size).map(|part| part.iter().rev().fold(0, |value, byte| value << 8 | u64::from(*byte))).collect()
    }

    /// The bytes of what an element holds.
    pub fn inside(&self, id: u32) -> &[u8] {
        &self.data[self.node(id).from..self.node(id).to]
    }

    fn start(&self) -> usize {
        self.roots.first().map_or(0, |root| self.node(*root).at)
    }

    pub fn finish(mut self, edits: Edits) -> Result<Self> {
        let Edits { values, mut cuts } = edits;
        for (at, bytes) in values { self.data.set(at, &bytes)?; }
        cuts.sort_by_key(|cut| cut.from);
        let start = self.start();
        for cut in &cuts {
            let change = cut.bytes.len() as i64 - (cut.to - cut.from) as i64;
            let mut lengths = Vec::new();
            let mut at = cut.owner;
            while at != NONE {
                let node = self.node(at);
                match node.kind {
                    Kind::Element => lengths.extend([node.at + 4, node.at + 8]),
                    Kind::Object => lengths.extend([node.at, node.from - 8, node.from - 4]),
                    _ => lengths.push(node.at),
                }
                at = node.parent;
            }
            // The whole container has its size twice too, just before its first item.
            lengths.extend([start - 8, start - 4]);
            for at in lengths {
                let value = i64::from(self.data.u32(at)?) + change;
                self.data.put32(at, value)?;
            }
            if cut.count != 0 {
                let at = self.node(cut.owner).from - 4;
                let value = i64::from(self.data.u32(at)?) + cut.count;
                self.data.put32(at, value)?;
            }
        }
        let mut out = Vec::with_capacity(self.data.len());
        let mut at = 0;
        for cut in &cuts {
            out.extend(self.data.get(at..cut.from).ok_or_else(|| Error::new("Two changes touch the same place of the save: make them one after the other."))?);
            out.extend(&cut.bytes);
            at = cut.to;
        }
        out.extend(&self.data[at..]);
        Ok(Self::read(out, start, self.first))
    }
}

/// Bytes that replace others inside an array, and how many elements that makes.
struct Cut { from: usize, to: usize, bytes: Vec<u8>, owner: u32, count: i64 }

/// What to change in a tree. Nothing moves before `Tree::finish`.
#[derive(Default)]
pub struct Edits { values: Vec<(usize, Vec<u8>)>, cuts: Vec<Cut> }

impl Edits {
    pub fn set(&mut self, tree: &Tree, id: u32, value: u64) {
        let node = tree.node(id);
        self.values.push((node.from, value.to_le_bytes()[..node.size.min(8)].to_vec()));
    }

    /// Changes one value by its name; tells if it was there.
    pub fn put(&mut self, tree: &Tree, id: u32, name: u32, value: u64) -> bool {
        let found = tree.child(id, name).filter(|child| tree.node(*child).kind == Kind::Leaf);
        if let Some(child) = found { self.set(tree, child, value); }
        found.is_some()
    }

    pub fn bytes(&mut self, at: usize, bytes: &[u8]) {
        self.values.push((at, bytes.to_vec()));
    }

    /// Adds numbers at the end of a list of numbers.
    pub fn extend(&mut self, tree: &Tree, id: u32, numbers: &[u64]) {
        let node = tree.node(id);
        if node.kind != Kind::Packed || numbers.is_empty() { return; }
        let size = if node.count == 0 { 8 } else { node.size };
        let bytes = numbers.iter().flat_map(|number| number.to_le_bytes()[..size].to_vec()).collect();
        self.cuts.push(Cut { from: node.to, to: node.to, bytes, owner: id, count: numbers.len() as i64 });
    }

    /// Adds elements at the end of an array: (name, what it holds).
    pub fn append(&mut self, tree: &Tree, id: u32, name: u32, elements: &[Vec<u8>]) {
        if tree.node(id).kind != Kind::Array || elements.is_empty() { return; }
        let to = tree.node(id).to;
        let bytes = elements.iter().flat_map(|inside| element(tree.gap(), name, inside)).collect();
        self.cuts.push(Cut { from: to, to, bytes, owner: id, count: elements.len() as i64 });
    }

    /// Takes an element out of an array.
    #[cfg(test)]
    pub fn remove(&mut self, tree: &Tree, id: u32) {
        let node = tree.node(id);
        let array = tree.node(node.parent);
        let index = array.children.iter().position(|child| *child == id).unwrap_or(0);
        // The zeros before an element go with it.
        let from = if index == 0 { array.from } else { let before = tree.node(array.children[index - 1]); before.at + 8 + before.size };
        self.cuts.push(Cut { from, to: node.at + 8 + node.size, bytes: Vec::new(), owner: node.parent, count: -1 });
    }

    /// Keeps the first values of a list only.
    #[cfg(test)]
    pub fn shorten(&mut self, tree: &Tree, id: u32, keep: usize) {
        let node = tree.node(id);
        if node.count <= keep { return; }
        if node.kind == Kind::Array {
            // The zeros between two elements go with the second one.
            let last = node.children.get(keep.wrapping_sub(1)).map_or(node.from, |last| tree.node(*last).at + 8 + tree.node(*last).size);
            self.cuts.push(Cut { from: last, to: node.to, bytes: Vec::new(), owner: id, count: keep as i64 - node.count as i64 });
        } else if node.kind == Kind::Packed {
            self.cuts.push(Cut { from: node.from + keep * node.size, to: node.to, bytes: Vec::new(), owner: id, count: keep as i64 - node.count as i64 });
        }
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.cuts.is_empty()
    }
}

impl Tree {
    /// How many zeros stand before each element: 15 in the first games, 14 later.
    fn gap(&self) -> usize {
        self.nodes.iter().find(|node| node.kind == Kind::Array && !node.children.is_empty()).map_or(15, |node| self.node(node.children[0]).at - node.from)
    }
}

/// An element as the engine writes it.
fn element(gap: usize, name: u32, inside: &[u8]) -> Vec<u8> {
    let mut out = vec![0; gap];
    out.extend(name.to_le_bytes());
    out.extend((inside.len() as u32 + 8).to_le_bytes());
    out.extend((inside.len() as u32).to_le_bytes());
    out.extend(inside);
    out.extend([0; 4]);
    out
}

/// One value: its name, its kind, and its bytes.
pub fn leaf(name: u32, ty: u16, value: &[u8]) -> Vec<u8> {
    let mut out = (value.len() as u32 + 13).to_le_bytes().to_vec();
    out.extend(name.to_le_bytes());
    // The reference to something else carries its name twice.
    out.extend(if matches!(ty, 0x12 | 0x0a1d | 0x0b1d | 0x0a9d | 0x091d | 0x089d) { name } else { 0 }.to_le_bytes());
    out.extend([0, 0]);
    out.extend(ty.to_le_bytes());
    out.push(0x0b);
    out.extend(value);
    out
}

/// An array with its elements.
#[cfg(test)]
pub fn array(name: u32, ty: u16, gap: usize, inner: u32, elements: &[Vec<u8>]) -> Vec<u8> {
    let mut value = vec![1];
    value.extend((elements.len() as u32).to_le_bytes());
    value.extend(elements.iter().flat_map(|inside| element(gap, inner, inside)));
    leaf(name, ty, &value)
}

/// Several values together, under one name.
#[cfg(test)]
pub fn object(name: u32, items: &[u8]) -> Vec<u8> {
    let mut value = vec![0; 14];
    value.extend(name.to_le_bytes());
    value.extend((items.len() as u32 + 8).to_le_bytes());
    value.extend((items.len() as u32).to_le_bytes());
    value.extend(items);
    value.extend([0; 4]);
    let mut out = leaf(name, 0x13, &value);
    out[8..12].copy_from_slice(&name.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: u32 = key("GroupSaveData");
    const VALUE: u32 = key("Version");
    const IDS: u32 = key("GainedInventoryItems");

    fn sample() -> Vec<u8> {
        let inner = |number: u32| leaf(VALUE, 7, &number.to_le_bytes());
        let mut items = array(LIST, 0x0a1d, 15, key("One"), &[[inner(1), array(LIST, 0x0a1d, 15, key("One"), &[])].concat(), inner(2)]);
        items.extend(leaf(IDS, 0x091d, &[1, 1, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0]));
        let mut data = vec![0; 14];
        data.extend(key("Root").to_le_bytes());
        data.extend((items.len() as u32 + 8).to_le_bytes());
        data.extend((items.len() as u32).to_le_bytes());
        data.extend(items);
        data
    }

    #[test]
    fn the_name_of_a_value() {
        assert_eq!((key("Version"), key("InvItem_Money")), (0x70a1_ea5f, 0x12f6_b6f1));
    }

    #[test]
    fn elements_come_and_go() {
        let tree = Tree::read(sample(), 26, false);
        let list = tree.root(LIST).unwrap();
        let first = tree.node(list).children[0];
        assert_eq!((tree.node(list).children.len(), tree.value(first, VALUE), tree.packed(tree.root(IDS).unwrap())), (2, Some(1), vec![9]));
        let mut edits = Edits::default();
        edits.put(&tree, first, VALUE, 7);
        edits.append(&tree, tree.child(first, LIST).unwrap(), key("One"), &[leaf(VALUE, 7, &[5, 0, 0, 0])]);
        edits.remove(&tree, tree.node(list).children[1]);
        edits.extend(&tree, tree.root(IDS).unwrap(), &[10, 11]);
        let tree = tree.finish(edits).unwrap();
        let list = tree.root(LIST).unwrap();
        let first = tree.node(list).children[0];
        let inner = tree.node(tree.child(first, LIST).unwrap()).children[0];
        assert_eq!((tree.node(list).children.len(), tree.value(first, VALUE), tree.value(inner, VALUE), tree.packed(tree.root(IDS).unwrap())), (1, Some(7), Some(5), vec![9, 10, 11]));
        assert_eq!((tree.data.u32(18).unwrap() as usize + 18, tree.data.u32(22).unwrap() as usize), (tree.data.len() , tree.data.len() - 26));
        // Back as it was.
        let mut edits = Edits::default();
        edits.remove(&tree, inner);
        let tree = tree.finish(edits).unwrap();
        assert_eq!(tree.node(tree.child(tree.node(tree.root(LIST).unwrap()).children[0], LIST).unwrap()).count, 0);
    }
}
