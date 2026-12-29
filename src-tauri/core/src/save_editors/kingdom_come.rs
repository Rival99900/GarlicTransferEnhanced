//! Kingdom Come: Deliverance and Kingdom Come: Deliverance II (.whs saves).
//!
//! GarlicTransfer Enhanced's own editor. The format of the second game, and
//! what each value does on a PS5, come from Savesmith by Juan Enrique López
//! Monteagudo (GPL-3.0); the checksum of the PC saves from the editor of Mizkii
//! (MIT); the start of the first game from the notes of Tristan Jahier. Where
//! the first game keeps its items was found here, in two real saves. The names
//! of the items are those kcd2-cheat by pryans lists.
//!
//! ```text
//! [-1, size, description] blocks (packed size, size, zlib) "0XBP" [MD5] zeros
//! data = version, node*, one byte       node = number (2), size (4), content
//! ```
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use md5::{Digest, Md5};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const BLOCK: usize = 0x8000;
const STORED: u32 = u32::MAX;
const END: &[u8] = b"0XBP";
/// The end of a PC save has a checksum, the one of a PS5 save does not.
const ENDS: [usize; 2] = [64, 48];
const BIGGEST: usize = 256 << 20;

type Guid = [u8; 16];

#[derive(Clone, Copy, PartialEq)]
enum Game { One, Two }

fn odd() -> Error { Error::new("This save is not laid out like the ones this editor knows: nothing can be changed safely.") }

// ---- The file ----

struct File { start: Vec<u8>, data: Vec<u8>, end: Vec<u8> }

impl File {
    fn read(file: &[u8]) -> Result<Self> {
        let wrong = || Error::new("This is not a save of Kingdom Come: Deliverance (.whs).");
        let size = ENDS.into_iter().find(|size| file.len().checked_sub(*size).is_some_and(|at| file[at..].starts_with(END))).ok_or_else(wrong)?;
        let stop = file.len() - size;
        let mut at = if file.starts_with(&[0xFF; 4]) { 8 + file.u32(4)? as usize } else { 0 };
        if at > stop { return Err(wrong()) }
        let (start, mut data) = (file[..at].to_vec(), Vec::new());
        while at < stop {
            let (packed, raw) = (file.u32(at)?, file.u32(at + 4)? as usize);
            let length = if packed == STORED { raw } else { packed as usize };
            let part = file.get(at + 8..at + 8 + length).filter(|_| raw <= BLOCK && at + 8 + length <= stop).ok_or_else(wrong)?;
            if packed == STORED { data.extend(part) } else {
                let before = data.len();
                flate2::read::ZlibDecoder::new(part).take(BLOCK as u64 + 1).read_to_end(&mut data).map_err(|_| Error::new("This save is damaged: one of its blocks cannot be opened."))?;
                if data.len() - before != raw { return Err(odd()) }
            }
            if data.len() > BIGGEST { return Err(wrong()) }
            at += 8 + length;
        }
        Ok(Self { start, data, end: file[stop..].to_vec() })
    }

    fn write(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut file = self.start.clone();
        for part in data.chunks(BLOCK) {
            let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
            packer.write_all(part)?;
            let packed = packer.finish()?;
            file.extend((packed.len() as u32).to_le_bytes());
            file.extend((part.len() as u32).to_le_bytes());
            file.extend(packed);
        }
        let mut end = self.end.clone();
        if end.len() == ENDS[0] {
            end[4..20].fill(0);
            let sum = Md5::new().chain_update(&file).chain_update(&end).finalize();
            end[4..20].copy_from_slice(&sum);
        }
        file.extend(end);
        Ok(file)
    }
}

// ---- The tree ----

/// A node is opened only on the way to what changes: the rest stays as it was.
#[derive(Clone)]
enum Body { Raw(Vec<u8>), Open(Vec<u8>, Vec<Node>) }

#[derive(Clone)]
struct Node { id: u16, body: Body }

/// What can come before the nodes inside a node.
const BEFORE: [usize; 12] = [0, 1, 2, 4, 8, 16, 17, 20, 24, 32, 33, 36];

/// The nodes that fill these bytes exactly.
fn split(data: &[u8]) -> Option<Vec<(u16, std::ops::Range<usize>)>> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at < data.len() {
        let (id, size) = (data.u16(at).ok()?, data.u32(at + 2).ok()? as usize);
        let end = (at + 6).checked_add(size).filter(|end| *end <= data.len())?;
        found.push((id, at + 6..end));
        at = end;
    }
    Some(found)
}

impl Node {
    fn raw(id: u16, data: Vec<u8>) -> Self { Self { id, body: Body::Raw(data) } }

    fn open_with(&mut self, before: &[usize]) -> Result<()> {
        let Body::Raw(data) = &self.body else { return Ok(()) };
        let found = before.iter().find_map(|before| Some((*before, split(data.get(*before..).filter(|rest| rest.len() >= 6)?)?)));
        let (before, nodes) = found.ok_or_else(odd)?;
        let children = nodes.into_iter().map(|(id, range)| Self::raw(id, data[before + range.start..before + range.end].to_vec())).collect();
        self.body = Body::Open(data[..before].to_vec(), children);
        Ok(())
    }

    fn children(&mut self) -> Result<&mut Vec<Node>> {
        self.open_with(&BEFORE)?;
        match &mut self.body { Body::Open(_, children) => Ok(children), Body::Raw(_) => Err(odd()) }
    }

    fn child(&mut self, id: u16) -> Result<&mut Node> {
        self.children()?.iter_mut().find(|child| child.id == id).ok_or_else(odd)
    }

    fn down(&mut self, path: &[u16]) -> Result<&mut Node> {
        path.iter().try_fold(self, |node, id| node.child(*id))
    }

    /// The bytes of a value, whatever they look like.
    fn bytes(&mut self) -> &mut Vec<u8> {
        if let Body::Open(..) = &self.body {
            let mut out = Vec::new();
            self.content(&mut out);
            self.body = Body::Raw(out);
        }
        match &mut self.body { Body::Raw(data) => data, Body::Open(before, _) => before }
    }

    fn start(&self) -> &[u8] { match &self.body { Body::Raw(data) | Body::Open(data, _) => data } }

    fn content(&self, out: &mut Vec<u8>) {
        match &self.body { Body::Raw(data) => out.extend(data), Body::Open(before, children) => { out.extend(before); children.iter().for_each(|child| child.write(out)) } }
    }

    fn write(&self, out: &mut Vec<u8>) {
        out.extend(self.id.to_le_bytes());
        let at = out.len();
        out.extend([0; 4]);
        self.content(out);
        let size = (out.len() - at - 4) as u32;
        out[at..at + 4].copy_from_slice(&size.to_le_bytes());
    }
}

// ---- The save ----

const HENRY: &[u8] = b"Dude\0";
/// The player of the second game, always the same.
const PLAYER: Guid = [0xfb, 0xcf, 0x2d, 0x4c, 0xa1, 0xde, 0x63, 0x62, 0x72, 0xd7, 0xb3, 0x9f, 0x4d, 0xb2, 0xd8, 0xb5];
const MONEY: &str = "5ef63059322e4e1babe8926e100c770e";
const ATTRIBUTES: u16 = 4997;
const VITALS: u16 = 5003;
const SKILLS: u16 = 5005;
const LEARNED: u16 = 4990;
const ONE: u16 = 984;
const POINTS: u16 = 987;
/// The points to spend: attributes, skills, main level.
const POINT_LISTS: [u16; 3] = [123, 124, 125];

struct Save { game: Game, version: [u8; 4], world: Node, others: Vec<Node>, tail: Vec<u8> }

/// The world, then the way to the people.
const WORLD: u16 = 500;

impl Save {
    fn read(data: &[u8]) -> Result<Self> {
        let version: [u8; 4] = data.at(0)?;
        let (mut nodes, mut at) = (Vec::new(), 4);
        while let (Ok(id), Ok(size)) = (data.u16(at), data.u32(at + 2)) {
            let Some(content) = (at + 6).checked_add(size as usize).and_then(|end| data.get(at + 6..end)) else { break };
            nodes.push(Node::raw(id, content.to_vec()));
            at += 6 + content.len();
        }
        let place = nodes.iter().position(|node| node.id == WORLD).ok_or_else(odd)?;
        let mut world = nodes.remove(place);
        let has = |world: &mut Node, id| world.children().is_ok_and(|children| children.iter().any(|child| child.id == id));
        let game = if has(&mut world, 504) { Game::Two } else if has(&mut world, 502) { Game::One } else { return Err(odd()) };
        // Where the world was among the first nodes.
        nodes.insert(place, Node::raw(WORLD, Vec::new()));
        Ok(Self { game, version, world, others: nodes, tail: data[at..].to_vec() })
    }

    fn write(&self) -> Vec<u8> {
        let mut out = self.version.to_vec();
        for node in &self.others { if node.id == WORLD { self.world.write(&mut out) } else { node.write(&mut out) } }
        out.extend(&self.tail);
        out
    }

    fn player(&mut self) -> Result<&mut Node> {
        let people = match self.game { Game::One => self.world.down(&[502, 29463, 13609])?, Game::Two => self.world.down(&[504, 29448, 13609, 4449])? };
        let game = self.game;
        people.children()?.iter_mut().filter(|one| one.id == 4446).find(|one| match (game, &one.body) {
            (Game::Two, _) => one.start().starts_with(&PLAYER) && one.start()[16..].starts_with(&PLAYER),
            (Game::One, Body::Raw(data)) => find(&data[..data.len().min(80)], HENRY, 16).is_some(),
            (Game::One, Body::Open(_, parts)) => parts.iter().any(|part| part.id == 4866 && part.start().get(16..).is_some_and(|name| name.starts_with(HENRY))),
        }).ok_or_else(|| Error::new("The hero of this save was not found: it comes from another version of the game."))
    }

    /// Attributes, skills, health, and what was learned.
    fn soul(&mut self) -> Result<&mut Node> {
        let path: [u16; 2] = if self.game == Game::One { [4860, 2346] } else { [4859, 2343] };
        self.player()?.down(&path)
    }

    fn pairs(&mut self, list: u16) -> Result<Vec<(u32, u32)>> {
        let data = self.soul()?.child(list)?.bytes();
        Ok(data.as_chunks::<8>().0.iter().map(|pair| (pair.u32(0).unwrap_or(STORED), pair.u32(4).unwrap_or(0))).take_while(|pair| pair.0 != STORED).collect())
    }

    fn set_pair(&mut self, list: u16, id: u32, value: u32) -> Result<()> {
        let mut pairs = self.pairs(list)?;
        match pairs.iter_mut().find(|pair| pair.0 == id) { Some(pair) => pair.1 = value, None => { pairs.push((id, value)); pairs.sort_unstable() } }
        let mut data: Vec<u8> = pairs.iter().flat_map(|(id, value)| [id.to_le_bytes(), value.to_le_bytes()].concat()).collect();
        data.extend(STORED.to_le_bytes());
        *self.soul()?.child(list)?.bytes() = data;
        Ok(())
    }

    /// The bytes of a list of points; its parts look like nodes of their own.
    fn points(&mut self, list: usize) -> Result<&mut Vec<u8>> {
        let state = self.soul()?.down(&[LEARNED, POINTS])?;
        state.open_with(&[0])?;
        Ok(state.child(POINT_LISTS[list])?.bytes())
    }

    fn point(&mut self, list: usize, id: usize) -> Result<i64> {
        self.points(list)?.u16(if list == 2 { 0 } else { 4 + id * 2 }).map(i64::from)
    }

    fn set_point(&mut self, list: usize, id: usize, value: i64) -> Result<()> {
        self.points(list)?.put16(if list == 2 { 0 } else { 4 + id * 2 }, value)
    }

    fn learned(&mut self) -> Result<std::collections::HashSet<Guid>> {
        let mut found = std::collections::HashSet::new();
        for one in self.soul()?.child(LEARNED)?.children()?.iter_mut().filter(|one| one.id == ONE) {
            if let Ok(Ok(id)) = one.down(&[LEARNED, 4985]).map(|id| <Guid>::try_from(&id.bytes()[..])) { found.insert(id); }
        }
        Ok(found)
    }

    /// Written like the game does for a recipe; before the points, which end the list.
    fn learn(&mut self, kind: &[u8; 8], ids: &[Guid]) -> Result<usize> {
        let known = self.learned()?;
        let list = self.soul()?.child(LEARNED)?.children()?;
        let mut new = 0;
        for id in ids.iter().filter(|id| !known.contains(*id)) {
            let inner = Node { id: LEARNED, body: Body::Open(Vec::new(), vec![Node::raw(4985, id.to_vec()), Node::raw(4989, vec![1])]) };
            let one = Node { id: ONE, body: Body::Open(Vec::new(), vec![Node::raw(4984, kind.to_vec()), inner]) };
            let at = list.iter().position(|node| node.id == POINTS).unwrap_or(list.len());
            list.insert(at, one);
            new += 1;
        }
        Ok(new)
    }
}

// ---- The items ----

/// The first game turns each half of a number around, the second one its first parts.
fn guid(game: Game, hex: &str) -> Option<Guid> {
    let plain: Guid = hex::decode(hex).ok()?.try_into().ok()?;
    Some(turned(game, plain))
}

fn turned(game: Game, mut id: Guid) -> Guid {
    let parts: &[std::ops::Range<usize>] = if game == Game::One { &[0..8, 8..16] } else { &[0..4, 4..6, 6..8] };
    for part in parts { id[part.clone()].reverse() }
    id
}

fn written(game: Game, id: Guid) -> String { hex::encode(turned(game, id)) }

impl Save {
    /// The nodes of the items the hero carries.
    fn bag(&mut self) -> Result<Vec<&mut Node>> {
        if self.game == Game::Two { return Ok(self.player()?.down(&[4865, 7])?.children()?.iter_mut().filter(|item| item.id == 1 && item.start().len() >= 36).collect()) }
        let (_, items) = self.first_bag()?;
        Ok(items.iter_mut().collect())
    }

    /// The bag of the first game: its owner, how many items, the items.
    fn first_bag(&mut self) -> Result<(&mut Vec<u8>, &mut Vec<Node>)> {
        let owner: Guid = self.player()?.start().at(0)?;
        let bags = self.world.down(&[502, 29443, 3002])?.children()?;
        let bag = bags.iter_mut().find(|bag| bag.id == 7782 && bag.start().starts_with(&owner) && find(&bag.start()[..bag.start().len().min(256)], HENRY, 16).is_some()).ok_or_else(odd)?;
        if let Body::Raw(data) = &bag.body {
            let at = find(&data[..data.len().min(256)], HENRY, 16).ok_or_else(odd)? + HENRY.len();
            let count = data.u32(at)? as usize;
            bag.open_with(&[at + 4])?;
            if bag.children()?.len() != count { return Err(odd()) }
        }
        match &mut bag.body { Body::Open(start, items) => Ok((start, items)), Body::Raw(_) => Err(odd()) }
    }

    fn bag_nodes(&mut self) -> Result<&mut Vec<Node>> {
        if self.game == Game::One { Ok(self.first_bag()?.1) } else { self.player()?.down(&[4865, 7])?.children() }
    }

    /// New items: (kind, how many), at the end of the bag.
    fn put_new(&mut self, made: &[(Guid, Option<i64>)]) -> Result<()> {
        let game = self.game;
        if !made.is_empty() {
            // The plainest item of the bag is the model of the new ones.
            let mut bag = self.bag()?;
            for item in &mut bag { kind(game, item)?; }
            let like = bag.iter().min_by_key(|item| match &item.body { Body::Open(_, parts) => parts.len(), Body::Raw(_) => usize::MAX }).map(|item| (*item).clone()).ok_or_else(|| Error::new("Pick up one item in the game first."))?;
            let new = made.iter().map(|(id, count)| new_item(game, &like, *id, *count)).collect::<Result<Vec<_>>>()?;
            self.bag_nodes()?.extend(new);
        }
        self.keep_count()
    }

    /// The list of what acts on the hero of the second game, and whether the
    /// buff of the game that carries more is in it.
    fn carries_more(&mut self) -> Result<bool> {
        Ok(self.soul()?.children()?.iter().filter(|part| part.id == ACTING).any(|list| find(list.start(), &CARRY, 0).is_some() || matches!(&list.body, Body::Open(_, buffs) if buffs.iter().any(|buff| find(buff.start(), &CARRY, 0).is_some()))))
    }

    fn carry_more(&mut self) -> Result<()> {
        if self.carries_more()? { return Ok(()) }
        let soul = self.soul()?.children()?;
        if !soul.iter().any(|part| part.id == ACTING) { soul.push(Node { id: ACTING, body: Body::Open(vec![0; 4], Vec::new()) }) }
        let list = soul.iter_mut().find(|part| part.id == ACTING).ok_or_else(odd)?;
        if list.start().len() == 4 { list.body = Body::Open(list.start().to_vec(), Vec::new()) }
        list.open_with(&[4])?;
        let Body::Open(count, buffs) = &mut list.body else { return Err(odd()) };
        if count.u32(0)? as usize != buffs.len() { return Err(odd()) }
        let empty = |id| Node::raw(id, Vec::new());
        let start = [&ALWAYS[..], &CARRY, &files::random::<7>(), &[1]].concat();
        buffs.push(Node { id: 2055, body: Body::Open(start, vec![Node { id: 38119, body: Body::Open(vec![0; 4], vec![empty(0), empty(0)]) }, Node { id: 3, body: Body::Open(Vec::new(), vec![empty(43659)]) }]) });
        let new = buffs.len() as i64;
        count.put32(0, new)
    }

    fn keep_count(&mut self) -> Result<()> {
        if self.game == Game::Two { return Ok(()) }
        let (start, items) = self.first_bag()?;
        let (at, count) = (start.len() - 4, items.len() as i64);
        start.put32(at, count)
    }
}

/// The buffs of the hero, and the one of the game that lets him carry more.
const ACTING: u16 = 2344;
const ALWAYS: [u8; 8] = [0x3e, 0xb2, 0x88, 0x39, 0x3a, 0x09, 0xf5, 0x3a];
const CARRY: Guid = [0x6f, 0xe0, 0x42, 0x1a, 0xc2, 0x41, 0x0a, 0x4d, 0xbc, 0xf7, 0x93, 0x5b, 0x0c, 0x87, 0xa5, 0x6a];

/// What an item is.
fn kind(game: Game, item: &mut Node) -> Result<Guid> {
    if game == Game::Two { return item.start().at(20) }
    item.open_with(&[16])?;
    item.child(1584)?.bytes().at(0)
}

/// How many there are; nothing for a thing the game does not count.
fn amount(game: Game, item: &mut Node) -> Result<Option<i64>> {
    if game == Game::One { return Ok(Some(item.child(1584)?.bytes().u32(16)?.into())) }
    item.open_with(&[36])?;
    let Some(part) = item.children()?.iter_mut().find(|part| part.id == 0) else { return Ok(None) };
    Ok(part.bytes().u32(0).ok().map(i64::from))
}

fn set_amount(game: Game, item: &mut Node, value: i64) -> Result<()> {
    if game == Game::One { return item.child(1584)?.bytes().put32(16, value) }
    item.open_with(&[36])?;
    item.child(0)?.bytes().put32(0, value)
}

/// As new, and clean. Better than new stays.
fn repair(game: Game, item: &mut Node) -> Result<bool> {
    if game == Game::One {
        let data = item.child(1584)?.bytes();
        if data.f32(20)? >= 1.0 { return Ok(false) }
        data.set(20, &1f32.to_le_bytes())?;
        return Ok(true);
    }
    item.open_with(&[36])?;
    let mut changed = false;
    for part in item.children()?.iter_mut().filter(|part| matches!(part.id, 1 | 11)) {
        let data = part.bytes();
        if data.len() == 4 && data.f32(0)? > 0.0 { data.fill(0); changed = true }
    }
    Ok(changed)
}

/// A number of its own for a new item, in the family of the ones of the save.
fn instance(like: &[u8]) -> Guid {
    let mut id: Guid = like.at(0).unwrap_or_default();
    id[..8].copy_from_slice(&crate::files::random::<8>());
    id[7] = id[7] & 0x0F | 0x10;
    id
}

fn new_item(game: Game, like: &Node, id: Guid, count: Option<i64>) -> Result<Node> {
    let number = instance(like.start());
    if game == Game::One {
        // The plainest item of the bag, with another kind.
        let mut item = like.clone();
        let Body::Open(start, _) = &mut item.body else { return Err(odd()) };
        *start = number.to_vec();
        let data = item.child(1584)?.bytes();
        data.set(0, &id)?;
        data.put32(16, count.unwrap_or(1))?;
        data.set(20, &1f32.to_le_bytes())?;
        return Ok(item);
    }
    let mut parts = Vec::new();
    if let Some(count) = count { parts.push(Node::raw(0, (count as u32).to_le_bytes().to_vec())) }
    parts.push(Node::raw(2, 0x200u32.to_le_bytes().to_vec()));
    Ok(Node { id: 1, body: Body::Open([&number[..], &1u32.to_le_bytes(), &id].concat(), parts) })
}

// ---- Names ----

fn table_of(game: Game) -> &'static Table {
    static TABLES: [OnceLock<Table>; 2] = [const { OnceLock::new() }; 2];
    TABLES[game as usize].get_or_init(|| table(if game == Game::One { "kingdom-come-1" } else { "kingdom-come-2" }))
}

/// {number: (category, name)}
fn names(game: Game) -> &'static HashMap<String, (String, String)> {
    static NAMES: [OnceLock<HashMap<String, (String, String)>>; 2] = [const { OnceLock::new() }; 2];
    NAMES[game as usize].get_or_init(|| table_of(game).rows().flat_map(|(category, rows)| rows.iter().flat_map(move |row| crate::js::list(row).iter().skip(1).map(move |id| (id.string(), (category.to_string(), row[0].string()))))).collect())
}

/// Each one is a thing of its own.
const APART: [&str; 7] = ["Weapons", "Shields", "Armor", "Clothes and jewelry", "Horse gear", "Dice and tools", "Keys and documents"];
const EVERY: i64 = 999;
/// In tenths of a groschen.
const RICH: i64 = 9_999_999;

/// (number, name)
const BODY: [(u32, &str); 4] = [(0, "Strength"), (1, "Agility"), (2, "Vitality"), (3, "Speech")];
const KNOW_HOW: [&[(u32, &str)]; 2] = [
    &[(0, "Stealth"), (1, "Horsemanship"), (2, "Warfare"), (4, "Pickpocketing and lockpicking"), (6, "Alchemy"), (13, "Drinking"), (14, "Hunting"), (15, "Defence"), (16, "Sword"), (17, "Axe"), (18, "Mace"), (19, "Bow"), (24, "Unarmed"), (26, "Reading"), (30, "Maintenance")],
    &[(2, "Warfare"), (16, "Swords"), (17, "Heavy Weapons"), (23, "Polearms"), (24, "Unarmed"), (19, "Marksmanship"), (6, "Alchemy"), (8, "Craftsmanship"), (13, "Drinking"), (1, "Horsemanship"), (34, "Houndmaster"), (26, "Scholarship"), (0, "Stealth"), (14, "Survival"), (4, "Thievery")],
];
/// The experience of the highest level: read in a complete save of the first
/// game, measured on a PS5 for the second one.
const FULL: [[i64; 2]; 2] = [[851_200, 857_600], [3_500_000, 2_000_000]];
const LEVELS: [i64; 2] = [20, 30];

/// The experience a level of the second game starts at (attributes, skills).
fn experience(skill: bool, level: i64) -> i64 {
    if skill {
        return match level { ..=5 => 0, 6 => 26_000, 7 => 64_000, 8 => 103_000, 9 => 142_000, 10 => 180_000, 26 => 1_350_000, 27 => 1_550_000, 28 => 1_650_000, 29 => 1_720_000, 30.. => FULL[1][1], _ => (1421.0 * (level as f64).powf(2.1)) as i64 };
    }
    match level { 15 => 510_000, 16 => 590_000, 17 => 670_000, 18 => 800_000, 19 => 950_000, 20 => 1_030_000, 21 => 1_110_000, 22 => 1_190_000, 23 => 1_290_000, 24 => 1_390_000, 25 => 1_490_000, 26 => 1_590_000, 27 => 1_900_000, 28 => 2_200_000, 29 => 2_900_000, 30.. => FULL[1][0], _ => 2_300 * level * level }
}

fn level_of(skill: bool, value: i64) -> i64 {
    (1..=LEVELS[1]).rev().find(|level| experience(skill, *level) <= value).unwrap_or(1)
}

const SMITH: [u8; 8] = [0x88, 0xe4, 0x27, 0xd9, 0x7b, 0x55, 0xbc, 0xac];
const COMBO: [u8; 8] = [0xde, 0xa1, 0x0e, 0xb1, 0x6b, 0xbf, 0x6b, 0xfc];
/// (line, title in the table, kind in the save)
const TO_LEARN: [(&str, &str, [u8; 8]); 2] = [("recipes", "Blacksmithing recipes", SMITH), ("combos", "Combos", COMBO)];

fn lessons(title: &str) -> Vec<Guid> {
    static LESSONS: OnceLock<Table> = OnceLock::new();
    crate::js::list(&LESSONS.get_or_init(|| table("kingdom-come-2-unlocks")).0[title]).iter().filter_map(|row| guid(Game::Two, row[1].text())).collect()
}

/// (line, trophy, what to do when it does not come alone, counters)
const TROPHIES: [(&str, &str, &str, &[(&str, i64)]); 5] = [
    ("pressure", "Under Pressure", "Win a fight while bleeding.", &[("SkirmishesWonWhileBleeding", 3)]),
    ("groschen", "Groschen Must Flow", "Buy something from a trader.", &[("MoneySpentInShops", 100_000)]),
    ("weapons", "Weapon of Choice", "Defeat an enemy.", &[("HumansKilledWithDagger", 1), ("HumansKilledWithFlail", 1), ("HumansKilledWithMace", 1), ("HumansKilledWithSabre", 1), ("HumansKilledWithSword", 1), ("HumansKilledWithLongSword", 1), ("HumansKilledWithHuntingSword", 1), ("HumansKilledWithAxe", 1), ("HumansKilledWithHalberd", 1), ("HumansKilledWithBow", 1), ("HumansKilledWithUnarmed", 1), ("HumansKilledWithCrossbow", 1), ("HumansKilledWithRifle", 1)]),
    ("fingers", "Nimble Fingers", "Pick a very hard lock.", &[("VeryHardLocksPicked", 1)]),
    ("combo", "Fancy Fighting", "Defeat an enemy with a combo.", &[("EnemiesKilledWithCombo", 1)]),
];

impl Save {
    /// The counters of the second game: (name, place of the number in its node)
    fn counter(&mut self, name: &str) -> Option<&mut Vec<u8>> {
        let start = [name.as_bytes(), &[0, 0x8f, 0x37, 4, 0, 0, 0]].concat();
        self.world.down(&[504, 29448, 13614]).ok()?.children().ok()?.iter_mut().filter(|one| one.id == 6009).map(Node::bytes).find(|data| data.starts_with(&start) && data.len() == start.len() + 4)
    }

    fn count(&mut self, name: &str) -> Option<i64> {
        self.counter(name).and_then(|data| data.u32(data.len() - 4).ok()).map(i64::from)
    }

    /// The places of the map of the second game: a number of eight bytes, then 16 + 4 for each.
    fn places(&mut self) -> Option<&mut Vec<u8>> {
        let data = self.world.down(&[504, 29448, 13613, 17506]).ok()?.bytes();
        (data.u64(0).ok()? as usize * 20 + 8 == data.len()).then_some(data)
    }
}
const FOUND: u32 = 2;

// ---- What the page shows ----

/// The saves of a slot, not the settings.
pub fn is_save(name: &str) -> bool { name.to_lowercase().ends_with(".whs") }

pub fn files_of(path: &Path) -> Result<Vec<PathBuf>> {
    saves_under(path, &is_save, "No .whs save here: choose the decrypted save folder of the game (playline0).")
}

fn open(game: Game, file: &Path) -> Result<(File, Save)> {
    let read = File::read(&files::read(file)?)?;
    let save = Save::read(&read.data)?;
    if save.game != game { bail!("This save belongs to {}: open it with its own editor.", if game == Game::One { "Kingdom Come: Deliverance II" } else { "the first Kingdom Come: Deliverance" }); }
    Ok((read, save))
}

fn title_of(file: &str) -> String {
    let stem = file.to_lowercase().trim_end_matches(".whs").to_string();
    let (word, number) = stem.split_at(stem.find(|c: char| c.is_ascii_digit()).unwrap_or(stem.len()));
    let name = match word { "autosave" => "Autosave", "permanent" => "Main save", "save" => "Save", "exit" => "Save on exit", other => other };
    format!("{name} {}", number.trim_start_matches('0')).trim().into()
}

fn sheet(save: &mut Save, file: &str) -> Result<Sheet> {
    let game = save.game;
    let which = game as usize;
    let mut sheet = Sheet { id: file.into(), file: file.into(), name: "Henry".into(), place: title_of(file), apart: APART.to_vec(), panels_name: "Skills and world", ..Sheet::default() };
    sheet.add = table_of(game).categories();
    // The items.
    let (names, money) = (names(game), guid(game, MONEY));
    let (mut coins, mut nameless, mut worn_out) = (0, 0, 0);
    for (at, item) in save.bag()?.into_iter().enumerate() {
        let id = kind(game, item)?;
        let count = amount(game, item)?;
        if Some(id) == money { coins += count.unwrap_or(0); continue }
        if repair(game, &mut item.clone())? { worn_out += 1 }
        let Some((category, name)) = names.get(&written(game, id)) else { nameless += 1; continue };
        let mut line = match count { Some(count) if !APART.contains(&category.as_str()) => stack(at, written(game, id), name, category, count, EVERY), _ => single(at, written(game, id), name, category) };
        // Something else can point at what is worn.
        if APART.contains(&category.as_str()) { line["removable"] = false.into() }
        sheet.items.push(line);
    }
    sheet.fields.push(noted(labeled(field("money", coins, "Money", 0, RICH.max(coins)), "Groschen, in tenths"), "10 is one groschen."));
    // The hero.
    for (list, skill, lines, group) in [(ATTRIBUTES, false, &BODY[..], "Attributes"), (SKILLS, true, KNOW_HOW[which], "Skills")] {
        let now: HashMap<u32, u32> = save.pairs(list)?.into_iter().collect();
        for (id, label) in lines {
            let Some(value) = now.get(id).map(|value| i64::from(*value)).or_else(|| (game == Game::Two).then_some(0)) else { continue };
            let key = format!("{}:{id}", if skill { "skill" } else { "body" });
            let full = FULL[which][usize::from(skill)];
            sheet.fields.push(if game == Game::Two { labeled(field(&key, level_of(skill, value), group, 1, LEVELS[1]), label) } else { noted(labeled(field(&key, value, group, 0, full.max(value)), label), &format!("Experience: {full} is level {}.", LEVELS[0])) });
        }
    }
    let main = save.point(2, 0)?;
    sheet.fields.push(labeled(field("point:2:0", main, "Perk points to spend", 0, EVERY.max(main)), "Main level"));
    for (list, lines) in [(0, &BODY[..]), (1, KNOW_HOW[which])] {
        for (id, label) in lines {
            if let Ok(value) = save.point(list, *id as usize) { sheet.fields.push(labeled(field(&format!("point:{list}:{id}"), value, "Perk points to spend", 0, EVERY.max(value)), label)) }
        }
    }
    let vitals = save.soul()?.child(VITALS)?.bytes().clone();
    for (at, label) in ["Health", "Stamina", "Nourishment", "Energy"].iter().enumerate() {
        let value = vitals.f32(at * 4)? as i64;
        sheet.fields.push(labeled(field(&format!("vital:{at}"), value, "Right now", 0, VITAL_MOST.max(value)), label));
    }
    panels(save, &mut sheet, worn_out)?;
    presets(&mut sheet, game);
    sheet.about = vec![json!(["Items without a known name", nameless.to_string()])];
    Ok(sheet)
}
const VITAL_MOST: i64 = 99_999;

fn panels(save: &mut Save, sheet: &mut Sheet, worn_out: usize) -> Result<()> {
    let mut world = vec![noted(toggle("repair", "Every item as new and clean", worn_out == 0), &format!("{worn_out} to repair."))];
    if save.game == Game::Two {
        if let Some(places) = save.places() {
            let hidden = places[8..].as_chunks::<20>().0.iter().filter(|place| place.u32(16) != Ok(FOUND)).count();
            world.push(noted(toggle("places", "Every place of the map found, for the fast travel", hidden == 0), &format!("{hidden} left to find.")));
        }
        world.push(toggle("carry", "Carry up to 600", save.carries_more()?));
        let known = save.learned()?;
        let lines = TO_LEARN.iter().map(|(id, title, _)| {
            let all = lessons(title);
            let missing = all.iter().filter(|one| !known.contains(*one)).count();
            noted(toggle(id, title, missing == 0), &format!("{} of {} known.", all.len() - missing, all.len()))
        }).collect();
        sheet.panels.push(panel("learn", "Learn everything", lines, ""));
        let mut trophies = Vec::new();
        for (id, name, action, counters) in TROPHIES {
            let now: Vec<bool> = counters.iter().filter_map(|(counter, goal)| save.count(counter).map(|now| now >= *goal)).collect();
            if !now.is_empty() { trophies.push(noted(toggle(id, name, now.iter().all(|done| *done)), &format!("It comes when the save loads. If not: {}", action.to_lowercase()))) }
        }
        if !trophies.is_empty() { sheet.panels.push(panel("trophies", "Trophies", trophies, "The counters go to their goal: the game gives the trophy.")) }
    }
    sheet.panels.push(panel("world", "World", world, ""));
    Ok(())
}

fn presets(sheet: &mut Sheet, game: Game) {
    let best: Map<String, Value> = sheet.fields.iter().filter(|field| ["Attributes", "Skills"].contains(&field["group"].text()) && field["value"].as_i64() < field["max"].as_i64()).map(|field| (field["key"].string(), field["max"].clone())).collect();
    let vitals: Vec<(String, i64)> = (0..4).map(|at| (format!("vital:{at}"), if at < 2 { VITAL_MOST } else { 100 })).collect();
    let mut god = sheet.below(&vitals.iter().map(|(key, value)| (key.as_str(), *value)).collect::<Vec<_>>());
    god.extend(best.clone());
    sheet.button("god", "God mode (to try)", "shield", "99,999 of health and stamina, fed and rested, and every attribute and skill at its highest level. The game can bring the health back to its bar after a night.", json!({ "fields": god }));
    sheet.button("best", "Every attribute and skill at the top", "star", if game == Game::Two { "Level 30 everywhere. The perk points are given apart." } else { "Level 20 everywhere. The perk points are given apart." }, json!({ "fields": best }));
    let points: Map<String, Value> = sheet.fields.iter().filter(|field| field["group"] == "Perk points to spend" && field["value"].as_i64() < Some(30)).map(|field| (field["key"].string(), 30.into())).collect();
    sheet.button("points", "30 perk points everywhere", "star", "To choose the perks of each attribute and skill in the game.", json!({ "fields": points }));
    let rich = sheet.below(&[("money", RICH)]);
    sheet.button("money", "All the groschen", "coin", "999,999.9 groschen in the purse.", json!({ "fields": rich }));
    let stacks = sheet.stacks();
    sheet.button("stacks", "Fill every stack", "bag", "999 of each arrow, potion, herb, food and material you carry. They weigh as much as in the game.", json!({ "quantities": stacks }));
    let repair = sheet.unticked(&["world"]);
    sheet.button("world", if game == Game::Two { "Repair everything, the whole map, carry 600" } else { "Repair everything" }, "helmet", "Weapons, armor and clothes as new and clean.", json!({ "panels": repair }));
    let learn = sheet.unticked(&["learn"]);
    sheet.button("learn", "Every combo and blacksmithing recipe", "sword", "The combos of every weapon, and what you can forge.", json!({ "panels": learn }));
    let trophies = sheet.unticked(&["trophies"]);
    sheet.button("trophies", "Trophies of the counters", "trophy", "Under Pressure, Groschen Must Flow, Weapon of Choice, Nimble Fingers and Fancy Fighting.", json!({ "panels": trophies }));
}

fn show(game: Game, path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in files_of(path)? {
        match open(game, &file).and_then(|(_, mut save)| sheet(&mut save, &files::name_of(&file))) {
            Ok(sheet) => characters.push(sheet.json()),
            Err(error) => { failed.get_or_insert(error); }
        }
    }
    match failed { Some(error) if characters.is_empty() => Err(error), _ => Ok(json!({ "editor": if game == Game::One { "kingdom-come-deliverance" } else { "kingdom-come-deliverance-2" }, "characters": characters })) }
}

// ---- Changes ----

fn change_field(save: &mut Save, key: &str, value: &Value, done: &mut Vec<String>) -> Result<()> {
    let game = save.game;
    let unknown = || Error::new(format!("Unknown value {key}."));
    let pieces: Vec<&str> = key.split(':').collect();
    let number = |at: usize| pieces.get(at).and_then(|piece| piece.parse::<u32>().ok()).ok_or_else(unknown);
    match pieces[0] {
        "money" => {
            let money = guid(game, MONEY);
            let mut purses = Vec::new();
            for item in save.bag()? { if Some(kind(game, item)?) == money { purses.push(item) } }
            let mut total = 0;
            for purse in &mut purses { total += amount(game, purse)?.unwrap_or(0) }
            let value = clamp(value, 0, RICH.max(total), "Groschen")?;
            // The first purse has it all; without one, a new one.
            let new = purses.is_empty();
            for (at, purse) in purses.into_iter().enumerate() { set_amount(game, purse, if at == 0 { value } else { 0 })? }
            if new { save.put_new(&[(money.ok_or_else(odd)?, Some(value))])? }
            done.push(format!("Groschen = {}.{}", value / 10, value % 10));
        }
        "body" | "skill" => {
            let (id, skill) = (number(1)?, pieces[0] == "skill");
            let (list, lines) = if skill { (SKILLS, KNOW_HOW[game as usize]) } else { (ATTRIBUTES, &BODY[..]) };
            let label = lines.iter().find(|line| line.0 == id).ok_or_else(unknown)?.1;
            let now = save.pairs(list)?.into_iter().find(|pair| pair.0 == id).map_or(0, |pair| i64::from(pair.1));
            let new = if game == Game::Two {
                let level = clamp(value, 1, LEVELS[1], label)?;
                done.push(format!("{label}: level {level}"));
                // The level it already has keeps its experience.
                if level_of(skill, now) == level { return Ok(()) }
                experience(skill, level)
            } else {
                let value = clamp(value, 0, FULL[0][usize::from(skill)].max(now), label)?;
                done.push(format!("{label}: {value} of experience"));
                value
            };
            save.set_pair(list, id, new as u32)?;
        }
        "point" => {
            let (list, id) = (number(1)? as usize, number(2)? as usize);
            if list > 2 { return Err(unknown()) }
            let now = save.point(list, id)?;
            let value = clamp(value, 0, EVERY.max(now), "Perk points")?;
            save.set_point(list, id, value)?;
            let label = match list { 0 => BODY.iter().find(|line| line.0 as usize == id).map(|line| line.1), 1 => KNOW_HOW[game as usize].iter().find(|line| line.0 as usize == id).map(|line| line.1), _ => Some("Main level") };
            done.push(format!("Perk points of {} = {value}", label.ok_or_else(unknown)?));
        }
        "vital" => {
            let at = number(1)? as usize;
            let label = ["Health", "Stamina", "Nourishment", "Energy"].get(at).ok_or_else(unknown)?;
            let value = clamp(value, 0, VITAL_MOST, label)?;
            save.soul()?.child(VITALS)?.bytes().set(at * 4, &(value as f32).to_le_bytes())?;
            done.push(format!("{label} = {value}"));
        }
        _ => return Err(unknown()),
    }
    Ok(())
}

fn change_items(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let game = save.game;
    let names = names(game);
    let mut wanted: Map<String, Value> = changes.key("quantities").as_object().cloned().unwrap_or_default();
    let removed: std::collections::HashSet<usize> = list(changes, "remove").iter().filter_map(|at| at.string().parse().ok()).collect();
    wanted.retain(|at, _| !at.parse().is_ok_and(|at| removed.contains(&at)));
    let (mut lines, mut news) = (Vec::new(), Vec::new());
    let mut bag = save.bag()?;
    let name_at = |bag: &mut Vec<&mut Node>, at: usize| -> Result<String> {
        let Some(item) = bag.get_mut(at) else { return gone() };
        Ok(names.get(&written(game, kind(game, item)?)).map_or("Item".into(), |known| known.1.clone()))
    };
    for (at, value) in &wanted {
        let at = at.parse::<usize>().map_err(|_| Error::new("Unknown item."))?;
        let name = name_at(&mut bag, at)?;
        let now = amount(game, bag[at])?.unwrap_or(1);
        let value = clamp(value, 1, EVERY.max(now), "Quantity")?;
        set_amount(game, bag[at], value)?;
        lines.push(format!("{name} x{value}"));
    }
    for at in &removed { lines.push(format!("{} removed", name_at(&mut bag, *at)?)) }
    let ids: Vec<Guid> = removed.iter().filter_map(|at| bag[*at].start().at(0).ok()).collect();
    let mut made = Vec::new();
    for one in list(changes, "add") {
        let id = one.key("id").string();
        let Some((category, name)) = names.get(&id) else { bail!("Unknown item {id}.") };
        let (kind_of, apart) = (guid(game, &id).ok_or_else(odd)?, APART.contains(&category.as_str()));
        let copies = if apart { clamp_or(one.key("copies"), 1, 1, 99, "Copies")? } else { 1 };
        let count = if apart { 1 } else { clamp_or(one.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?.min(EVERY) };
        news.push(added(name, (!apart).then_some(count), copies));
        let mut held = None;
        for item in bag.iter_mut() { if kind(game, item)? == kind_of && amount(game, item)?.is_some() { held = Some(item); break } }
        if let (Some(item), false) = (held, apart) {
            let now = amount(game, item)?.unwrap_or(0);
            set_amount(game, item, now.max((now + count).min(EVERY)))?;
            continue;
        }
        made.extend((0..copies).map(|_| (kind_of, (!apart || game == Game::One).then_some(count))));
    }
    drop(bag);
    if !ids.is_empty() { save.bag_nodes()?.retain(|node| !node.start().at::<16>(0).is_ok_and(|id| ids.contains(&id))) }
    save.put_new(&made)?;
    counted(done, "Items", lines);
    counted(done, "New items", news);
    Ok(())
}

fn change(game: Game, path: &Path, changes: &Value) -> Result {
    let file = character_file(files_of(path)?, changes)?;
    let (read, mut save) = open(game, &file)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") { change_field(&mut save, key, value, &mut done)?; }
    if touches(changes, &["quantities", "remove", "add"]) { change_items(&mut save, changes, &mut done)?; }
    let panels = changes.key("panels");
    let ticked = |panel: &str, id: &str| each(panels, panel).any(|(key, value)| key == id && on(value));
    if ticked("world", "repair") {
        let mut count = 0;
        for item in save.bag()? { kind(game, item)?; count += usize::from(repair(game, item)?) }
        done.push(format!("{count} items as new"));
    }
    if ticked("world", "places") && game == Game::Two {
        let places = save.places().ok_or_else(odd)?;
        for place in places[8..].as_chunks_mut::<20>().0 { place.set(16, &FOUND.to_le_bytes())? }
        done.push("Every place of the map found".into());
    }
    if ticked("world", "carry") && game == Game::Two { save.carry_more()?; done.push("Henry carries up to 600".into()); }
    for (id, title, kind) in TO_LEARN {
        if ticked("learn", id) && game == Game::Two { done.push(format!("{title}: {} learned", save.learn(&kind, &lessons(title))?)) }
    }
    for (id, name, _, counters) in TROPHIES {
        if !ticked("trophies", id) || game != Game::Two { continue }
        for (counter, goal) in counters {
            if let Some(data) = save.counter(counter) { let at = data.len() - 4; if i64::from(data.u32(at)?) < *goal { data.put32(at, *goal)? } }
        }
        done.push(format!("Trophy ready: {name}"));
    }
    let data = save.write();
    let new = read.write(&data)?;
    let written = keep(&file, &new, |new| {
        let again = File::read(new)?;
        if again.data != data { bail!("different") }
        Save::read(&again.data)?.bag().map(|_| ())
    })?;
    Ok(json!({ "written": written, "changes": done }))
}

fn all(game: Game) -> Value {
    Value::Object(table_of(game).rows().map(|(category, rows)| (category.to_string(), rows.iter().map(|row| json!({ "id": row[1], "name": row[0] })).collect())).collect())
}

pub mod one {
    use super::*;
    pub fn inspect(path: &Path) -> Result { show(Game::One, path) }
    pub fn apply(path: &Path, changes: &Value) -> Result { change(Game::One, path, changes) }
    pub fn catalog() -> Value { all(Game::One) }
}

pub mod two {
    use super::*;
    pub fn inspect(path: &Path) -> Result { show(Game::Two, path) }
    pub fn apply(path: &Path, changes: &Value) -> Result { change(Game::Two, path, changes) }
    pub fn catalog() -> Value { all(Game::Two) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: u16, children: Vec<Node>) -> Node { Node { id, body: Body::Open(Vec::new(), children) } }
    fn with(id: u16, before: Vec<u8>, children: Vec<Node>) -> Node { Node { id, body: Body::Open(before, children) } }

    fn soul() -> Vec<Node> {
        let pairs = |ids: &[u32]| [ids.iter().flat_map(|id| [id.to_le_bytes(), 1000u32.to_le_bytes()].concat()).collect(), vec![0xFF; 4]].concat();
        let points = |count: u32| [count.to_le_bytes().to_vec(), vec![0; count as usize * 2]].concat();
        vec![Node::raw(ATTRIBUTES, pairs(&[0, 1, 2, 3])), Node::raw(VITALS, [100f32, 150., 80., 70., 0., 0.].iter().flat_map(|value| value.to_le_bytes()).collect()), Node::raw(SKILLS, pairs(&[0, 1, 2])),
            node(LEARNED, vec![node(ONE, vec![Node::raw(4984, SMITH.to_vec()), node(LEARNED, vec![Node::raw(4985, vec![7; 16]), Node::raw(4989, vec![1])])]), node(POINTS, vec![Node::raw(123, points(10)), Node::raw(124, points(35)), Node::raw(125, vec![2, 0])])])]
    }

    /// A save made from nothing, in the layout of each game.
    fn made(game: Game) -> Vec<u8> {
        let money = guid(game, MONEY).unwrap();
        let owner = [9u8; 16];
        let world = if game == Game::Two {
            let purse = with(1, [&[1u8; 16][..], &1u32.to_le_bytes(), &money].concat(), vec![Node::raw(0, 500u32.to_le_bytes().to_vec()), Node::raw(2, vec![0, 2, 0, 0])]);
            let player = with(4446, [PLAYER, PLAYER].concat(), vec![Node::raw(4857, HENRY.to_vec()), node(4859, vec![node(2343, soul())]), node(4865, vec![node(7, vec![Node::raw(0, vec![0; 20]), purse])])]);
            let places = [2u64.to_le_bytes().to_vec(), vec![3; 16], vec![0; 4], vec![4; 16], vec![2, 0, 0, 0]].concat();
            let counter = |name: &str| Node::raw(6009, [name.as_bytes(), &[0, 0x8f, 0x37, 4, 0, 0, 0, 0, 0, 0, 0]].concat());
            vec![node(504, vec![node(29448, vec![node(13609, vec![node(4449, vec![with(4446, vec![5; 32], vec![Node::raw(1, vec![0; 4])]), player])]), node(13613, vec![Node::raw(17506, places)]), node(13614, vec![counter("VeryHardLocksPicked"), counter("MoneySpentInShops")])])])]
        } else {
            let item = |id: Guid, number: u8| with(778, vec![number; 16], vec![Node::raw(1584, [&id[..], &40u32.to_le_bytes(), &0.5f32.to_le_bytes(), &[0; 50]].concat())]);
            let player = with(4446, owner.to_vec(), vec![Node::raw(4866, [&owner[..], HENRY].concat()), node(4860, vec![node(2346, soul())])]);
            let bag = with(7782, [&owner[..], &owner, &[0; 40], HENRY, &1u32.to_le_bytes()].concat(), vec![item(money, 1)]);
            vec![node(502, vec![node(29443, vec![with(3002, 1u32.to_le_bytes().to_vec(), vec![bag])]), node(29463, vec![node(13609, vec![player])])])]
        };
        let mut data = vec![23, 0, 0, 0];
        Node::raw(501, vec![1, 2, 3]).write(&mut data);
        node(WORLD, world).write(&mut data);
        data.push(0x62);
        let start = if game == Game::Two { [&[0xFF; 4][..], &4u32.to_le_bytes(), b"<C/>"].concat() } else { Vec::new() };
        let end = [END, &vec![0; if game == Game::Two { 44 } else { 60 }][..]].concat();
        File { start, data: Vec::new(), end }.write(&data).unwrap()
    }

    #[test]
    fn henry_gets_rich_in_both_games() {
        for (game, name, inspect, apply) in [(Game::One, "permanent001.whs", one::inspect as fn(&Path) -> Result, one::apply as fn(&Path, &Value) -> Result), (Game::Two, "save003.whs", two::inspect, two::apply)] {
            let folder = tests_folder(if game == Game::One { "kingdom-come-1" } else { "kingdom-come-2" });
            std::fs::write(folder.join(name), made(game)).unwrap();
            let before = inspect(&folder).unwrap()["characters"][0].clone();
            assert_eq!(before["fields"][0]["value"], if game == Game::One { 40 } else { 500 });
            let arrow = all(game)["Ammunition"][0]["id"].clone();
            let die = all(game)["Dice and tools"][0]["id"].clone();
            let mut changes = json!({ "character": name, "add": [{ "id": arrow, "category": "Ammunition", "quantity": 50 }, { "id": die, "category": "Dice and tools", "copies": 2 }] });
            for preset in crate::js::list(&before["presets"]) {
                for part in ["fields", "panels"] {
                    for (key, value) in each(&preset["changes"], part) { changes[part][key] = value.clone() }
                }
            }
            apply(&folder, &changes).unwrap();
            let after = inspect(&folder).unwrap()["characters"][0].clone();
            let bag: Vec<i64> = crate::js::list(&after["inventory"]).iter().map(|item| item["quantity"].as_i64().unwrap()).collect();
            assert_eq!(bag, [50, 1, 1]);
            for field in crate::js::list(&after["fields"]).iter().filter(|field| ["Money", "Attributes", "Skills"].contains(&field["group"].text())) { assert_eq!(field["value"], field["max"], "{field}") }
            assert!(crate::js::list(&after["panels"]).iter().flat_map(|panel| crate::js::list(&panel["entries"])).all(|entry| entry["value"] == 1), "{after}");
            apply(&folder, &json!({ "character": name, "remove": [after["inventory"][0]["ref"]] })).unwrap();
            assert_eq!(crate::js::list(&inspect(&folder).unwrap()["characters"][0]["inventory"]).len(), 2);
            let other = if game == Game::One { two::inspect(&folder) } else { one::inspect(&folder) };
            assert!(other.unwrap_err().message.contains("its own editor"));
        }
    }

    #[test]
    fn the_levels_and_the_experience_agree() {
        for skill in [false, true] { for level in if skill { 6 } else { 1 }..=30 { assert_eq!(level_of(skill, experience(skill, level)), level) } }
    }
}
