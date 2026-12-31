//! Satisfactory, Update 8 to 1.2. How the world is kept comes from satisfactory-file-parser
//! (etothepii4, MIT), universal-save-editor (Lucasifium, GPL-3.0) and sat_sav_parse (GreyHak,
//! GPL-3.0); the names of the values, from the headers of the Satisfactory Modding community.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::{list as items_of, Js};
use crate::{bail, files};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

const TAG: u32 = 0x9E2A_83C1;
const VERSION: u32 = 0x2222_2222;
const CHUNK: usize = 0x2_0000;
/// The oldest save whose values carry their whole type (1.0), and what a world never reaches.
const OLDEST: u32 = 53;
const LARGEST: usize = 1 << 30;
const COUPONS: i64 = 9_999_999;
const SLOTS: i64 = 260;
const ARMS: i64 = 10;
const PLENTY: i64 = 99_999;
/// More buildings than this are not worth a page each.
const MOST_STORES: usize = 60;
#[cfg(test)]
const LEVEL: &str = "Persistent_Level";
const STACKS: &str = "mInventoryStacks";
/// (value, name, where it is)
const CHEATS: [(&str, &str, &str); 5] = [("mCheatNoCost", "Buildings cost nothing", STATE), ("mCheatNoPower", "Machines need no power", STATE), ("mCheatNoFuel", "Vehicles and generators need no fuel", STATE), ("mCheatTurboProductionMode", "Instant crafting by hand", STATE), ("mCheatTurboBuildMode", "Instant building", STATE)];
const RULES: [(&str, &str, &str); 3] = [("mNoUnlockCost", "Milestones and research cost nothing", GAME_RULES), ("mUnlockInstantAltRecipes", "Alternate recipes without hard drives", GAME_RULES), ("mDisableArachnidCreatures", "No spiders", GAME_RULES)];
const PLAYER_RULES: [(&str, &str); 3] = [("GodMode", "God mode"), ("FlightMode", "Flight"), ("NoBuildCost", "This player builds for free")];
const COSTS: [(&str, &str); 3] = [("mEnergyCostMultiplier", "Power used by the machines (%)"), ("mPartsCostMultiplier", "Cost of recipes (%)"), ("mSpacePartsCostMultiplier", "Parts for the Space Elevator (%)")];
const GROUPS: [(&str, &str); 4] = [("milestones", "Milestones of the HUB"), ("research", "Research of the MAM"), ("alternate", "Alternate recipes"), ("shop", "AWESOME Shop")];
const STATE: &str = "BP_GameState_C";
const GAME_RULES: &str = "FGGameRulesSubsystem";
const UNLOCKS: &str = "BP_UnlockSubsystem_C";
const SCHEMATICS: &str = "BP_SchematicManager_C";
const RESEARCH: &str = "BP_ResearchManager_C";
const SINK: &str = "FGResourceSinkSubsystem";
const MAP: &str = "FGMapManager";
const PLAYER_STATE: &str = "BP_PlayerState_C";
const PAWN: &str = "Char_Player_C";
const INVENTORY: &str = "FGInventoryComponent";
const PLACES: [(&str, &str); 3] = [("Build_TradingPost_C", "HUB"), ("Build_SpaceElevator_C", "Space Elevator"), ("Build_Workshop_C", "Equipment Workshop")];
const STORES: [(&str, &str); 7] = [("Build_StorageContainerMk1_C", "Storage Container"), ("Build_StorageContainerMk2_C", "Industrial Storage Container"), ("Build_StoragePlayer_C", "Personal Storage Box"), ("Build_StorageIntegrated_C", "HUB Storage"), ("Build_StorageMedkit_C", "Medical Storage Box"), ("Build_StorageHazard_C", "Hazard Storage Box"), ("Build_CentralStorage_C", "Dimensional Depot Uploader")];

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

fn data() -> &'static Value {
    static DATA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/satisfactory.json")).unwrap())
}

fn rows() -> impl Iterator<Item = (&'static str, &'static Value)> {
    data()["items"].as_object().into_iter().flatten().flat_map(|(category, rows)| items_of(rows).iter().map(move |row| (category.as_str(), row)))
}

/// "Resource/Parts/Cable/Desc_Cable" is "/Game/FactoryGame/Resource/Parts/Cable/Desc_Cable.Desc_Cable_C".
fn whole(folder: &str, short: &str) -> String {
    if short.contains('.') { format!("/Game/FactoryGame/{folder}{short}") } else { format!("/Game/FactoryGame/{folder}{short}.{}_C", short.rsplit('/').next().unwrap_or(short)) }
}

fn class_of(path: &str) -> &str { path.rsplit('.').next().unwrap_or(path) }

/// (category, name, size of a stack) of each class.
fn known() -> &'static HashMap<&'static str, (&'static str, &'static str, i64)> {
    static KNOWN: std::sync::OnceLock<HashMap<&str, (&str, &str, i64)>> = std::sync::OnceLock::new();
    KNOWN.get_or_init(|| rows().map(|(category, row)| (row[0].text().rsplit('/').next().unwrap_or(""), (category, row[1].text(), row[2].as_i64().unwrap_or(1)))).collect())
}

fn shown(path: &str) -> (&'static str, String, i64) {
    let class = class_of(path).trim_end_matches("_C");
    known().get(class).map_or_else(|| ("Parts", class.trim_start_matches("Desc_").trim_start_matches("BP_EquipmentDescriptor").replace('_', " "), 1), |one| (one.0, one.1.into(), one.2))
}

// ---- The world ----

struct Reader<'a> { data: &'a [u8], at: usize }

impl<'a> Reader<'a> {
    fn u32(&mut self) -> Result<u32> { let value = self.data.u32(self.at)?; self.at += 4; Ok(value) }
    fn size(&mut self) -> Result<usize> { let size = self.u32()? as usize; if size > self.data.len() { Err(odd()) } else { Ok(size) } }
    fn skip(&mut self, many: usize) -> Result<()> { self.at += many; if self.at > self.data.len() { Err(odd()) } else { Ok(()) } }
    fn text(&mut self) -> Result<&'a str> {
        let length = self.u32()? as i32;
        let (start, size) = (self.at, if length < 0 { length.unsigned_abs() as usize * 2 } else { length as usize });
        self.skip(size)?;
        // A wide text is the name of a person, never one of the game.
        Ok(if length > 0 { std::str::from_utf8(&self.data[start..self.at - 1]).unwrap_or("") } else { "" })
    }
    /// The versions of the engine that wrote what follows.
    fn versions(&mut self) -> Result<()> { self.skip(26)?; self.text()?; let many = self.size()?; self.skip(many * 20) }
    fn kind(&mut self, deep: u8) -> Result<(&'a str, &'a str)> {
        let name = self.text()?;
        let many = self.u32()?;
        if deep > 16 || many > 64 { return Err(odd()) }
        let mut first = "";
        for at in 0..many { let inner = self.kind(deep + 1)?.0; if at == 0 { first = inner } }
        Ok((name, first))
    }
}

fn put_text(out: &mut Vec<u8>, text: &str) { out.extend((text.len() as u32 + 1).to_le_bytes()); out.extend(text.as_bytes()); out.push(0); }

/// A property: its size, its flags and its value are where these say.
#[derive(Clone)]
struct Prop<'a> { name: &'a str, kind: &'a str, size: usize, flags: usize, value: Range<usize> }

const TRUE: u8 = 16;

/// The properties from here, and where the word that ends them is.
fn props<'a>(reader: &mut Reader<'a>) -> Result<(Vec<Prop<'a>>, usize)> {
    let mut out = Vec::new();
    loop {
        let start = reader.at;
        let name = reader.text()?;
        if name == "None" { return Ok((out, start)) }
        if name.is_empty() { return Err(odd()) }
        let (kind, _) = reader.kind(0)?;
        let size = reader.at;
        let length = reader.size()?;
        let flags = reader.at;
        reader.skip(1)?;
        let bits = reader.data[flags];
        if bits & 4 != 0 { return Err(odd()) }
        reader.skip(if bits & 1 != 0 { 4 } else { 0 } + if bits & 2 != 0 { 16 } else { 0 })?;
        let value = reader.at..reader.at + length;
        reader.skip(length)?;
        out.push(Prop { name, kind, size, flags, value });
    }
}

struct Object<'a> { class: &'a str, name: &'a str, entity: bool, place: usize, data: Range<usize>, level: usize }

struct World<'a> { data: &'a [u8], objects: Vec<Object<'a>> }

impl<'a> World<'a> {
    fn read(data: &'a [u8]) -> Result<Self> {
        let mut reader = Reader { data, at: 8 };
        if data.u64(0)? as usize != data.len() - 8 { return Err(odd()) }
        reader.versions()?;
        for _ in 0..reader.size()? {
            reader.text()?;
            reader.skip(8)?;
            for _ in 0..reader.size()? { reader.text()?; reader.skip(4)?; }
        }
        let levels = reader.size()?;
        let mut objects = Vec::new();
        for at in 0..=levels {
            let last = at == levels;
            if !last { reader.text()?; }
            let length = reader.size()?;
            reader.u32()?;
            let names = reader.at;
            reader.skip(length)?;
            let level = reader.at;
            let size = reader.size()?;
            reader.u32()?;
            let content = reader.at;
            reader.skip(size)?;
            if last {
                for _ in 0..reader.size()? { reader.text()?; for _ in 0..reader.size()? { reader.text()?; reader.text()?; } }
            } else {
                reader.u32()?;
                for _ in 0..reader.size()? { reader.text()?; reader.text()?; }
                if reader.u32()? >= 1 { reader.versions()? }
            }
            let mut heads = Reader { data, at: names };
            let many = heads.size()?;
            let mut found = Vec::with_capacity(many.min(1 << 16));
            for _ in 0..many {
                let entity = heads.u32()? == 1;
                let class = class_of(heads.text()?);
                heads.text()?;
                let name = heads.text()?;
                heads.skip(4)?;
                let place = heads.at;
                if entity { heads.skip(48)? } else { heads.text()?; }
                found.push(Object { class, name, entity, place, data: 0..0, level });
            }
            let mut bodies = Reader { data, at: content };
            if bodies.size()? != many { return Err(odd()) }
            for one in &mut found {
                bodies.skip(8)?;
                let size = bodies.size()?;
                one.data = bodies.at..bodies.at + size;
                bodies.skip(size)?;
                if bodies.u32()? == 1 { bodies.versions()? }
            }
            if bodies.at != content + size { return Err(odd()) }
            objects.extend(found);
        }
        Ok(Self { data, objects })
    }

    fn of(&self, class: &'static str) -> impl Iterator<Item = &Object<'a>> { self.objects.iter().filter(move |one| one.class == class) }

    fn props(&self, object: &Object) -> Result<(Vec<Prop<'a>>, usize)> {
        let mut reader = Reader { data: &self.data[..object.data.end], at: object.data.start };
        if object.entity { reader.text()?; reader.text()?; for _ in 0..reader.size()? { reader.text()?; reader.text()?; } }
        reader.skip(1)?;
        props(&mut reader)
    }

    /// The path of a thing, after its level.
    fn path(&self, prop: &Prop) -> Result<&'a str> { let mut reader = Reader { data: self.data, at: prop.value.start }; reader.text()?; reader.text() }

    fn paths(&self, prop: &Prop) -> Result<Vec<&'a str>> {
        let mut reader = Reader { data: self.data, at: prop.value.start };
        (0..reader.size()?).map(|_| { reader.text()?; reader.text() }).collect()
    }

    fn number(&self, prop: Option<&Prop>) -> Option<i64> { prop.and_then(|prop| self.data.i32(prop.value.start).ok()).map(i64::from) }

    fn is_on(&self, props: &[Prop], name: &str) -> bool { props.iter().any(|prop| prop.name == name && self.data[prop.flags] & TRUE != 0) }
}

fn named<'p, 'a>(props: &'p [Prop<'a>], name: &str) -> Option<&'p Prop<'a>> { props.iter().find(|prop| prop.name == name) }

/// Bytes put in place of others, and the sizes that follow.
struct Edit { span: Range<usize>, new: Vec<u8>, sizes: Vec<usize> }

fn edited(data: &[u8], mut edits: Vec<Edit>) -> Result<Vec<u8>> {
    let (mut sizes, mut total): (BTreeMap<usize, i64>, i64) = (BTreeMap::new(), 0);
    for edit in &edits {
        let more = edit.new.len() as i64 - edit.span.len() as i64;
        total += more;
        for at in &edit.sizes { *sizes.entry(*at).or_default() += more }
    }
    let mut base = data.to_vec();
    base[..8].copy_from_slice(&((data.u64(0)? as i64 + total) as u64).to_le_bytes());
    for (at, more) in sizes {
        let size = u32::try_from(i64::from(data.u32(at)?) + more).map_err(|_| odd())?;
        base[at..at + 4].copy_from_slice(&size.to_le_bytes());
    }
    edits.sort_by_key(|edit| edit.span.start);
    let (mut out, mut at) = (Vec::with_capacity(base.len() + total.max(0) as usize), 0);
    for edit in edits {
        if edit.span.start < at { return Err(odd()) }
        out.extend(&base[at..edit.span.start]);
        out.extend(edit.new);
        at = edit.span.end;
    }
    out.extend(&base[at..]);
    Ok(out)
}

/// What a value is written as, when the game left it out.
enum New { Flag(bool), Int(i64), Float(f32) }

/// Changes a value of an object, or adds it at the end of its list.
fn put(edits: &mut Vec<Edit>, data: &[u8], sizes: &[usize], (props, end): &(Vec<Prop>, usize), name: &str, new: New) {
    let (kind, value, flags) = match new { New::Flag(on) => ("BoolProperty", Vec::new(), if on { TRUE } else { 0 }), New::Int(value) => ("IntProperty", (value as i32).to_le_bytes().to_vec(), 0), New::Float(value) => ("FloatProperty", value.to_le_bytes().to_vec(), 0) };
    match named(props, name) {
        Some(prop) if kind == "BoolProperty" => edits.push(Edit { span: prop.flags..prop.flags + 1, new: vec![data[prop.flags] & !TRUE | flags], sizes: Vec::new() }),
        Some(prop) => edits.push(Edit { span: prop.value.clone(), new: value, sizes: Vec::new() }),
        None => {
            let mut out = Vec::new();
            put_text(&mut out, name);
            put_text(&mut out, kind);
            out.extend([0; 4]);
            out.extend((value.len() as u32).to_le_bytes());
            out.push(flags);
            out.extend(value);
            edits.push(Edit { span: *end..*end, new: out, sizes: sizes.to_vec() });
        }
    }
}

fn sizes_of(object: &Object) -> Vec<usize> { vec![object.level, object.data.start - 4] }

// ---- Inventories ----

/// A pocket: its bytes, and in them the size of its thing, its thing and its count.
#[derive(Clone)]
struct Pocket { raw: Vec<u8>, size: usize, item: Range<usize>, count: usize, path: String }

impl Pocket {
    fn many(&self) -> i64 { self.raw.as_slice().i32(self.count).unwrap_or(0).into() }

    fn fill(&mut self, path: &str, many: i64) {
        let mut thing = vec![0; 4];
        if path.is_empty() { thing.extend([0; 4]) } else { put_text(&mut thing, path) }
        thing.extend([0; 4]);
        self.raw[self.count..self.count + 4].copy_from_slice(&(many as i32).to_le_bytes());
        self.raw[self.size..self.size + 4].copy_from_slice(&(thing.len() as u32).to_le_bytes());
        let more = thing.len() as i64 - self.item.len() as i64;
        self.raw.splice(self.item.clone(), thing.iter().copied());
        self.count = (self.count as i64 + more) as usize;
        self.item.end = self.item.start + thing.len();
        self.path = path.into();
    }
}

struct Bag<'a> { object: &'a Object<'a>, props: (Vec<Prop<'a>>, usize), stacks: Prop<'a>, pockets: Vec<Pocket> }

fn bag<'a>(world: &'a World<'a>, object: &'a Object<'a>) -> Result<Option<Bag<'a>>> {
    let props = world.props(object)?;
    let Some(stacks) = named(&props.0, STACKS).cloned() else { return Ok(None) };
    let mut reader = Reader { data: &world.data[..stacks.value.end], at: stacks.value.start };
    let mut pockets = Vec::new();
    for _ in 0..reader.size()? {
        let start = reader.at;
        let (parts, _) = self::props(&mut reader)?;
        let (Some(item), Some(count)) = (named(&parts, "Item"), named(&parts, "NumItems").filter(|prop| prop.kind == "IntProperty")) else { return Err(odd()) };
        if item.value.start > count.value.start { return Err(odd()) }
        pockets.push(Pocket { raw: world.data[start..reader.at].to_vec(), size: item.size - start, item: item.value.start - start..item.value.end - start, count: count.value.start - start, path: world.path(item)?.into() });
    }
    if reader.at != stacks.value.end { return Err(odd()) }
    Ok(Some(Bag { object, props, stacks, pockets }))
}

impl Bag<'_> {
    /// The whole list again; the two lists beside it have one line for each pocket.
    fn write(&self, data: &[u8], edits: &mut Vec<Edit>, before: usize) {
        let sizes = |prop: &Prop| { let mut sizes = sizes_of(self.object); sizes.push(prop.size); sizes };
        let mut new = (self.pockets.len() as u32).to_le_bytes().to_vec();
        for pocket in &self.pockets { new.extend(&pocket.raw) }
        edits.push(Edit { span: self.stacks.value.clone(), new, sizes: sizes(&self.stacks) });
        let more = self.pockets.len() - before;
        if more == 0 { return }
        for (name, size) in [("mArbitrarySlotSizes", 4), ("mAllowedItemDescriptors", 8)] {
            let Some(prop) = named(&self.props.0, name) else { continue };
            let many = data.u32(prop.value.start).unwrap_or(0) + more as u32;
            let mut new = many.to_le_bytes().to_vec();
            new.extend(&data[prop.value.start + 4..prop.value.end]);
            new.resize(new.len() + more * size, 0);
            edits.push(Edit { span: prop.value.clone(), new, sizes: sizes(prop) });
        }
    }
}

// ---- The file ----

struct Save { file: PathBuf, head: Vec<u8>, body: Vec<u8> }

fn unpack(data: &[u8], mut at: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    while at < data.len() {
        let size = |place: usize| data.u64(place).ok().and_then(|size| usize::try_from(size).ok()).filter(|size| *size <= LARGEST).ok_or_else(odd);
        if data.u32(at)? != TAG || data.u32(at + 4)? != VERSION { return Err(odd()) }
        let (packed, whole) = (size(at + 17)?, size(at + 25)?);
        at += 49;
        let (part, start) = (data.get(at..at + packed).ok_or_else(odd)?, out.len());
        ZlibDecoder::new(part).take(whole as u64 + 1).read_to_end(&mut out).map_err(|_| odd())?;
        if out.len() != start + whole || out.len() > LARGEST { return Err(odd()) }
        at += packed;
    }
    Ok(out)
}

/// The checksum of the head says that a save was edited: the game asks editors to leave it as it is.
fn pack(head: &[u8], body: &[u8]) -> Vec<u8> {
    let mut out = head.to_vec();
    for part in body.chunks(CHUNK) {
        let mut packer = ZlibEncoder::new(Vec::new(), Compression::default());
        let packed = packer.write_all(part).and_then(|()| packer.finish()).expect("packing in memory does not fail");
        out.extend(TAG.to_le_bytes());
        out.extend(VERSION.to_le_bytes());
        out.extend((CHUNK as u64).to_le_bytes());
        out.push(3);
        for _ in 0..2 { out.extend((packed.len() as u64).to_le_bytes()); out.extend((part.len() as u64).to_le_bytes()) }
        out.extend(packed);
    }
    out
}

fn is_file(name: &str) -> bool { let name = name.to_lowercase(); name.ends_with(".sav") }

fn open(path: &Path) -> Result<Save> {
    let mut failed = None;
    for file in saves_under(path, &is_file, "No save here: choose the decrypted folder of a Satisfactory world.")? {
        let data = files::read(&file)?;
        let mut mark = TAG.to_le_bytes().to_vec();
        mark.extend(VERSION.to_le_bytes());
        let Some(start) = find(&data, &mark, 0).filter(|_| !data.starts_with(b"GVAS")) else { failed.get_or_insert(Error::new("This file only holds the settings of the game: choose the folder of a world.")); continue };
        if data.as_slice().u32(4)? < OLDEST { bail!("This world was saved before Satisfactory 1.1: open it once in the newest game, save it, then try again.") }
        return Ok(Save { file, body: unpack(&data, start)?, head: data[..start].to_vec() });
    }
    Err(failed.unwrap_or_else(|| Error::new("No save of the game here.")))
}

// ---- The page ----

struct Player<'a> { pawn: &'a Object<'a>, bag: Option<Bag<'a>>, state: Option<(&'a Object<'a>, (Vec<Prop<'a>>, usize))> }

fn players<'a>(world: &'a World<'a>) -> Result<Vec<Player<'a>>> {
    let mut states = Vec::new();
    for state in world.of(PLAYER_STATE) { let props = world.props(state)?; let pawn = named(&props.0, "mOwnedPawn").map(|prop| world.path(prop)).transpose()?.unwrap_or(""); states.push((pawn, state, props)) }
    let mut out = Vec::new();
    for pawn in world.of(PAWN) {
        let own = format!("{}.inventory", pawn.name);
        let bag = match world.of(INVENTORY).find(|one| one.name.eq_ignore_ascii_case(&own)) { Some(object) => bag(world, object)?, None => None };
        let state = states.iter().position(|one| one.0 == pawn.name).map(|at| { let (_, object, props) = states.swap_remove(at); (object, props) });
        out.push(Player { pawn, bag, state });
    }
    Ok(out)
}

/// The class of what an inventory belongs to: "…PersistentLevel.Build_StorageContainerMk1_C_2147.StorageInventory".
fn owner(name: &str) -> &str { name.rsplit('.').nth(1).unwrap_or("").trim_end_matches(|letter: char| letter.is_ascii_digit()).trim_end_matches('_') }

/// (name, inventory) of the buildings that keep things.
fn stores<'a>(world: &'a World<'a>) -> Result<Vec<(String, Bag<'a>)>> {
    let (mut seen, mut out): (HashMap<&str, usize>, Vec<(String, Bag)>) = (HashMap::new(), Vec::new());
    for object in world.of(INVENTORY) {
        let Some((class, name)) = STORES.iter().find(|one| one.0 == owner(object.name)) else { continue };
        let Some(bag) = bag(world, object)? else { continue };
        let at = seen.entry(class).or_default();
        *at += 1;
        if out.len() < MOST_STORES { out.push((format!("{name} {at}"), bag)) }
    }
    Ok(out)
}

/// Where a player can go: (name, the bytes of the place).
fn places(world: &World) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (class, name) in PLACES { if let Some(one) = world.of(class).next() { out.push((name.to_owned(), one.place)) } }
    for (class, name) in STORES.iter().take(2) { for (at, one) in world.objects.iter().filter(|one| one.class == *class).take(20).enumerate() { out.push((format!("{name} {}", at + 1), one.place)) } }
    out
}

fn purchased<'a>(world: &World<'a>) -> Result<HashSet<&'a str>> {
    let Some(object) = world.of(SCHEMATICS).next() else { return Ok(HashSet::new()) };
    Ok(named(&world.props(object)?.0, "mPurchasedSchematics").map(|prop| world.paths(prop)).transpose()?.unwrap_or_default().into_iter().collect())
}

/// The things to unlock of a group: whole paths.
fn group(id: &str) -> Vec<String> { items_of(&data()["schematics"][id]).iter().map(|short| whole("Schematics/", short.text())).collect() }

fn world_sheet(world: &World, file: &str) -> Result<Sheet> {
    let mut sheet = Sheet { id: "world".into(), file: file.into(), name: "World".into(), place: "Rules and unlocks".into(), panels_name: "Rules and unlocks", ..Sheet::default() };
    let empty = || (Vec::new(), 0);
    let of = |class: &'static str| -> Result<(Vec<Prop>, usize)> { world.of(class).next().map_or_else(|| Ok(empty()), |object| world.props(object)) };
    let (state, rules, unlocks, sink) = (of(STATE)?, of(GAME_RULES)?, of(UNLOCKS)?, of(SINK)?);
    let coupons = world.number(named(&sink.0, "mNumResourceSinkCoupons")).unwrap_or(0);
    sheet.fields.push(labeled(field("coupons", coupons, "World", 0, COUPONS.max(coupons)), "FICSIT Coupons"));
    let (slots, arms) = (world.number(named(&unlocks.0, "mNumTotalInventorySlots")).unwrap_or(0), world.number(named(&unlocks.0, "mNumTotalArmEquipmentSlots")).unwrap_or(0));
    sheet.fields.push(labeled(field("slots", slots, "World", slots.min(18), SLOTS.max(slots)), "Pockets of each player"));
    sheet.fields.push(labeled(field("arms", arms, "World", arms.min(1), ARMS.max(arms)), "Hand slots of each player"));
    for (key, label) in COSTS {
        let now = named(&state.0, key).and_then(|prop| world.data.f32(prop.value.start).ok()).unwrap_or(1.0);
        let now = (now * 100.0).round() as i64;
        sheet.fields.push(labeled(field(key, now, "Costs", 0, 1000.max(now)), label));
    }
    let creative = world.is_on(&state.0, "mIsCreativeModeEnabled");
    let mut lines = vec![noted(toggle("creative", "Advanced Game Settings", creative), "Then the menu of the game has them too")];
    lines.extend(CHEATS.iter().map(|(key, label, _)| toggle(key, label, world.is_on(&state.0, key))));
    lines.extend(RULES.iter().map(|(key, label, _)| toggle(key, label, world.is_on(&rules.0, key))));
    sheet.panels.push(panel("rules", "Advanced settings", lines, "The settings the game offers itself. A world with advanced settings can stop giving trophies: use a copy of your world."));
    let owned = purchased(world)?;
    let lines = GROUPS.iter().map(|(id, label)| { let all = group(id); let have = all.iter().filter(|one| owned.contains(one.as_str())).count(); noted(toggle(id, label, have == all.len()), &format!("{have} of {}", all.len())) }).collect();
    sheet.panels.push(panel("unlocks", "Unlocks", lines, "The game gives the recipes the next time it loads the world (to try). Seasonal ones are left out."));
    if let Some(prop) = named(&of(MAP)?.0, "mFogOfWarRawData") {
        let clear = world.data[prop.value.start + 4..prop.value.end].as_chunks::<4>().0.iter().all(|dot| *dot == CLEAR);
        sheet.panels.push(panel("map", "Map", vec![toggle("clear", "The whole map is revealed", clear)], ""));
    }
    let coupons = sheet.below(&[("coupons", COUPONS)]);
    sheet.button("money", "Infinite coupons", "coin", "9,999,999 FICSIT Coupons for the AWESOME Shop.", json!({ "fields": coupons }));
    let pockets = sheet.below(&[("slots", SLOTS), ("arms", ARMS)]);
    sheet.button("pockets", "Biggest inventory", "bag", "260 pockets and 10 hand slots.", json!({ "fields": pockets }));
    let costs: Map<String, Value> = sheet.fields.iter().filter(|field| field["group"] == "Costs" && field["value"].as_i64() > Some(0)).map(|field| (field["key"].string(), 0.into())).collect();
    let free = |keys: &[&str]| -> Map<String, Value> { items_of(&sheet.panels[0]["entries"]).iter().filter(|entry| keys.contains(&entry["key"].text()) && entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect() };
    let mut on: Vec<&str> = CHEATS.iter().map(|one| one.0).collect();
    on.extend(["creative", "mNoUnlockCost", "mUnlockInstantAltRecipes"]);
    let rules = free(&on);
    sheet.button("free", "Free buildings, power and fuel", "hammer", "The advanced settings of the game: nothing costs anything any more.", json!({ "panels": { "rules": rules } }));
    sheet.button("costs", "Recipes and machines at 0 %", "gear", "Recipes, power and the Space Elevator.", json!({ "fields": costs }));
    let (unlocks, map) = (sheet.unticked(&["unlocks"]), sheet.unticked(&["map"]));
    sheet.button("unlocks", "Every milestone, research and recipe", "book", "With the alternate recipes and the AWESOME Shop.", json!({ "panels": unlocks }));
    sheet.button("map", "Reveal the whole map", "map", "Without the radar towers.", json!({ "panels": map }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes, and load the world once before you go on playing.".into());
    Ok(sheet)
}

const CLEAR: [u8; 4] = [0, 0, 255, 255];

fn bag_sheet(id: String, name: String, file: &str, bag: Option<&Bag>) -> Sheet {
    let mut sheet = Sheet { id, file: file.into(), name, panels_name: "Player", ..Sheet::default() };
    let (mut full, mut empty, mut many) = (Map::new(), 0, Map::new());
    for (at, pocket) in bag.iter().flat_map(|bag| bag.pockets.iter().enumerate()) {
        if pocket.path.is_empty() { empty += 1; continue }
        let (category, name, size) = shown(&pocket.path);
        let mut line = if size == 1 && pocket.many() <= 1 { single(at, class_of(&pocket.path), &name, category) } else { stack(at, class_of(&pocket.path), &name, category, pocket.many(), PLENTY) };
        if size > 1 {
            if pocket.many() < size { full.insert(at.to_string(), size.into()); }
            if pocket.many() < PLENTY { many.insert(at.to_string(), PLENTY.into()); }
        }
        // The game never makes one stack of two: joining them would leave a pocket it cannot refill.
        line["stack"] = false.into();
        sheet.items.push(line);
    }
    if let Some(bag) = bag { sheet.place = format!("{empty} of {} pockets empty", bag.pockets.len()) }
    sheet.add = data()["items"].as_object().into_iter().flatten().map(|(category, _)| category.as_str()).collect();
    sheet.button("full", "Fill every stack", "bag", "Each one to the size of a stack of the game.", json!({ "quantities": full }));
    sheet.button("many", "99,999 of what is here (to try)", "star", "Far more than a stack: the game takes them out, but does not put them back together.", json!({ "quantities": many }));
    sheet
}

fn look(save: &Save) -> Result<Vec<Value>> {
    let (world, file) = (World::read(&save.body)?, files::name_of(&save.file));
    let mut out = vec![world_sheet(&world, &file)?.json()];
    let slots = slots(&world)?;
    let goals: Vec<String> = places(&world).into_iter().map(|one| one.0).collect();
    for (at, player) in players(&world)?.iter().enumerate() {
        let mut sheet = bag_sheet(format!("player{at}"), format!("Player {}", at + 1), &file, player.bag.as_ref());
        let on: Vec<&str> = rules_of(&world, player)?.map_or_else(Vec::new, |(_, (props, _))| PLAYER_RULES.iter().map(|one| one.0).filter(|key| world.is_on(&props, key)).collect());
        if player.state.is_some() { sheet.panels.push(panel("own", "Advanced settings", PLAYER_RULES.iter().map(|(key, label)| toggle(key, label, on.contains(key))).collect(), "They need the Advanced Game Settings of the world: these toggles turn them on too.")) }
        if !goals.is_empty() {
            let mut names = vec!["Stay here"];
            names.extend(goals.iter().map(String::as_str));
            sheet.panels.push(panel("travel", "Travel", vec![choice("to", "Start the game at", Some(0), &names)], "A few meters above the building."));
        }
        let own = sheet.unticked(&["own"]);
        sheet.button("god", "God mode, flight and free buildings", "shield", "For this player.", json!({ "panels": own }));
        let held: HashSet<&str> = player.bag.iter().flat_map(|bag| &bag.pockets).map(|pocket| class_of(&pocket.path)).collect();
        let free = player.bag.as_ref().map_or(0, |bag| bag.pockets.iter().filter(|pocket| pocket.path.is_empty()).count() + (slots as usize).saturating_sub(bag.pockets.len()));
        let kits = |wanted: &[&str]| -> Vec<Value> { rows().filter(|(category, row)| wanted.contains(category) && !held.contains(format!("{}_C", row[0].text().rsplit('/').next().unwrap_or("")).as_str())).take(free).map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": row[2], "copies": 1 })).collect() };
        for (id, name, icon, wanted) in [("parts", "A stack of every part", "gear", &["Parts", "Ores and raw materials"][..]), ("space", "A stack of every part of the Space Elevator", "ore", &["Project parts"]), ("gear", "Every equipment and ammunition", "rifle", &["Equipment", "Ammunition"]), ("alien", "Power shards, slugs, spheres and somersloops", "gem", &["Power slugs and alien objects"])] {
            sheet.button(id, name, icon, &format!("As far as the {free} free pockets go."), json!({ "add": kits(wanted) }));
        }
        out.push(sheet.json());
    }
    for (at, (name, bag)) in stores(&world)?.into_iter().enumerate() { out.push(bag_sheet(format!("store{at}"), name, &file, Some(&bag)).json()) }
    Ok(out)
}

fn slots(world: &World) -> Result<i64> { let Some(object) = world.of(UNLOCKS).next() else { return Ok(0) }; Ok(world.number(named(&world.props(object)?.0, "mNumTotalInventorySlots")).unwrap_or(0)) }

/// The rules of a player: the property that holds them, and what is inside.
#[allow(clippy::type_complexity)]
fn rules_of<'a>(world: &World<'a>, player: &Player<'a>) -> Result<Option<(Prop<'a>, (Vec<Prop<'a>>, usize))>> {
    let Some(prop) = player.state.as_ref().and_then(|state| named(&state.1 .0, "mPlayerRules")).cloned() else { return Ok(None) };
    let mut reader = Reader { data: &world.data[..prop.value.end], at: prop.value.start };
    let inside = props(&mut reader)?;
    Ok(Some((prop, inside)))
}

pub fn inspect(path: &Path) -> Result { Ok(json!({ "editor": "satisfactory", "characters": look(&open(path)?)? })) }

pub fn catalog() -> Value {
    Value::Object(data()["items"].as_object().into_iter().flatten().map(|(category, rows)| (category.clone(), items_of(rows).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

// ---- Changes ----

fn change_bag(world: &World, bag: &mut Bag, most: usize, changes: &Value, edits: &mut Vec<Edit>, done: &mut Vec<String>) -> Result<()> {
    let before = bag.pockets.len();
    let mut lines = Vec::new();
    for (key, value) in each(changes, "quantities") {
        let Some(pocket) = key.parse::<usize>().ok().and_then(|at| bag.pockets.get_mut(at)).filter(|pocket| !pocket.path.is_empty()) else { return gone() };
        let value = clamp(value, 1, PLENTY.max(pocket.many()), "Quantity")?;
        let count = pocket.count;
        pocket.raw[count..count + 4].copy_from_slice(&(value as i32).to_le_bytes());
        lines.push(format!("{} x{value}", shown(&pocket.path).1));
    }
    for key in list(changes, "remove") {
        let Some(pocket) = key.text().parse::<usize>().ok().and_then(|at| bag.pockets.get_mut(at)).filter(|pocket| !pocket.path.is_empty()) else { return gone() };
        lines.push(format!("{} removed", shown(&pocket.path).1));
        pocket.fill("", 0);
    }
    counted(done, "Items", lines);
    let mut lines = Vec::new();
    for one in list(changes, "add") {
        let Some((_, row)) = rows().find(|(_, row)| row[0] == *one.key("id")) else { bail!("Unknown item {}.", one.key("id").text()) };
        let (quantity, copies) = (clamp_or(one.key("quantity"), 1, 1, PLENTY, "Quantity")?, clamp_or(one.key("copies"), 1, 1, 99, "Copies")?);
        for _ in 0..copies {
            let place = match bag.pockets.iter().position(|pocket| pocket.path.is_empty()) {
                Some(place) => place,
                None if bag.pockets.len() < most && before > 0 => { let mut pocket = bag.pockets[0].clone(); pocket.fill("", 0); bag.pockets.push(pocket); bag.pockets.len() - 1 }
                None => bail!("There is no empty pocket left for {}: raise \"Pockets of each player\" on the World page, or remove something.", row[1].text()),
            };
            bag.pockets[place].fill(&whole("", row[0].text()), quantity);
        }
        lines.push(added(row[1].text(), (quantity > 1).then_some(quantity), copies));
    }
    counted(done, "New items", lines);
    bag.write(world.data, edits, before);
    Ok(())
}

/// Things added at the end of a list of paths.
fn more_paths(world: &World, object: &Object, name: &str, new: &[String], edits: &mut Vec<Edit>) -> Result<()> {
    let props = world.props(object)?;
    let prop = named(&props.0, name).ok_or_else(|| Error::new("Unlock something in the game first, then try again."))?;
    let mut bytes = (world.data.u32(prop.value.start)? + new.len() as u32).to_le_bytes().to_vec();
    bytes.extend(&world.data[prop.value.start + 4..prop.value.end]);
    for path in new { bytes.extend([0; 4]); put_text(&mut bytes, path) }
    let mut sizes = sizes_of(object);
    sizes.push(prop.size);
    edits.push(Edit { span: prop.value.clone(), new: bytes, sizes });
    Ok(())
}

fn change_world(world: &World, changes: &Value, edits: &mut Vec<Edit>, done: &mut Vec<String>) -> Result<bool> {
    let mut wanted: Vec<(&'static str, &str, New)> = Vec::new();
    let mut creative = false;
    for (key, value) in each(changes, "fields") {
        if let Some((key, label)) = COSTS.iter().find(|one| one.0 == key) {
            let value = clamp(value, 0, 10_000, label)?;
            wanted.push((STATE, key, New::Float(value as f32 / 100.0)));
            done.push(format!("{label}: {value}"));
            continue;
        }
        let (class, name, label, most) = match key { "coupons" => (SINK, "mNumResourceSinkCoupons", "FICSIT Coupons", i64::from(i32::MAX)), "slots" => (UNLOCKS, "mNumTotalInventorySlots", "Pockets", 1000), "arms" => (UNLOCKS, "mNumTotalArmEquipmentSlots", "Hand slots", 100), _ => bail!("Unknown value {key}.") };
        let value = clamp(value, 0, most, label)?;
        wanted.push((class, name, New::Int(value)));
        done.push(format!("{label} = {value}"));
    }
    let panels = changes.key("panels");
    for (key, value) in each(panels, "rules") {
        let on = on(value);
        if on || key == "creative" { creative = on }
        if key == "creative" { done.push(format!("Advanced Game Settings: {}", yes(on))); continue }
        let Some((key, label, class)) = CHEATS.iter().chain(&RULES).find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
        wanted.push((class, key, New::Flag(on)));
        // The rules of a game are read again only when it says it is new.
        if *class == GAME_RULES && !wanted.iter().any(|one| one.1 == "mHasInitialized") { wanted.push((GAME_RULES, "mHasInitialized", New::Flag(false))) }
        done.push(format!("{label}: {}", yes(on)));
    }
    if creative || each(panels, "rules").any(|(key, _)| key == "creative") { wanted.push((STATE, "mIsCreativeModeEnabled", New::Flag(creative))) }
    let mut read: HashMap<&str, (&Object, (Vec<Prop>, usize))> = HashMap::new();
    for (class, name, new) in wanted {
        if !read.contains_key(class) { let object = world.of(class).next().ok_or_else(odd)?; read.insert(class, (object, world.props(object)?)); }
        let (object, props) = &read[class];
        put(edits, world.data, &sizes_of(object), props, name, new);
    }
    let owned = purchased(world)?;
    let mut new: Vec<String> = Vec::new();
    for (key, _) in each(panels, "unlocks").filter(|(_, value)| on(value)) {
        let Some((id, label)) = GROUPS.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
        let missing: Vec<String> = group(id).into_iter().filter(|one| !owned.contains(one.as_str())).collect();
        done.push(format!("{label}: {} new", missing.len()));
        new.extend(missing);
        if *id != "research" { continue }
        let Some(object) = world.of(RESEARCH).next() else { continue };
        let props = world.props(object)?;
        let Some(prop) = named(&props.0, "mUnlockedResearchTrees") else { continue };
        let open = world.paths(prop)?;
        let trees: Vec<String> = items_of(&data()["trees"]).iter().map(|short| whole("Schematics/", short.text())).filter(|tree| !open.contains(&tree.as_str())).collect();
        if !trees.is_empty() { more_paths(world, object, "mUnlockedResearchTrees", &trees, edits)? }
    }
    if !new.is_empty() { more_paths(world, world.of(SCHEMATICS).next().ok_or_else(odd)?, "mPurchasedSchematics", &new, edits)? }
    if each(panels, "map").any(|(_, value)| on(value)) {
        let props = world.props(world.of(MAP).next().ok_or_else(odd)?)?;
        let span = named(&props.0, "mFogOfWarRawData").ok_or_else(odd)?.value.clone();
        edits.push(Edit { span: span.start + 4..span.end, new: CLEAR.repeat((span.len() - 4) / 4), sizes: Vec::new() });
        done.push("The whole map is revealed".into());
    }
    Ok(creative)
}

fn change_player(world: &World, player: &Player, changes: &Value, edits: &mut Vec<Edit>, done: &mut Vec<String>) -> Result<bool> {
    let panels = changes.key("panels");
    let mut creative = false;
    if each(panels, "own").next().is_some() {
        let (prop, inside) = rules_of(world, player)?.ok_or_else(|| Error::new("This player has no rules yet: load the world once in the game first."))?;
        let mut sizes = sizes_of(player.state.as_ref().ok_or_else(odd)?.0);
        sizes.push(prop.size);
        for (key, value) in each(panels, "own") {
            let Some((key, label)) = PLAYER_RULES.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
            creative |= on(value);
            put(edits, world.data, &sizes, &inside, key, New::Flag(on(value)));
            done.push(format!("{label}: {}", yes(on(value))));
        }
    }
    if creative {
        let state = world.of(STATE).next().ok_or_else(odd)?;
        put(edits, world.data, &sizes_of(state), &world.props(state)?, "mIsCreativeModeEnabled", New::Flag(true));
    }
    let to = panels.key("travel").key("to").as_i64().unwrap_or(0);
    if to > 0 {
        let places = places(world);
        let Some((name, place)) = places.get(to as usize - 1) else { bail!("Unknown place.") };
        // The place comes after the word that says it is one, and how it is turned.
        let at = place + 20;
        let mut new = world.data[at..at + 12].to_vec();
        // A little beside the building, and above it: numbers are centimeters.
        for (axis, more) in [(0, 1200.0), (2, 1500.0)] { let value = world.data.f32(at + axis * 4)? + more; new[axis * 4..axis * 4 + 4].copy_from_slice(&f32::to_le_bytes(value)) }
        let own = player.pawn.place + 20;
        edits.push(Edit { span: own..own + 12, new, sizes: Vec::new() });
        done.push(format!("Travel to {name}"));
    }
    Ok(creative)
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let Save { file, mut head, body } = open(path)?;
    let world = World::read(&body)?;
    let (mut done, mut edits) = (Vec::new(), Vec::new());
    let id = changes.key("character").text();
    let things = ["quantities", "remove", "add"].iter().any(|name| each(changes, name).next().is_some() || !list(changes, name).is_empty());
    let mut creative = false;
    if id == "world" || id.is_empty() { creative = change_world(&world, changes, &mut edits, &mut done)? }
    else if let Some(at) = id.strip_prefix("player").and_then(|at| at.parse::<usize>().ok()) {
        let mut players = players(&world)?;
        let Some(player) = players.get_mut(at) else { bail!("This player is not in this world.") };
        creative = change_player(&world, player, changes, &mut edits, &mut done)?;
        if things { change_bag(&world, player.bag.as_mut().ok_or_else(|| Error::new("This player has no inventory yet."))?, slots(&world)? as usize, changes, &mut edits, &mut done)? }
    } else if let Some(at) = id.strip_prefix("store").and_then(|at| at.parse::<usize>().ok()) {
        let mut stores = stores(&world)?;
        let Some((_, bag)) = stores.get_mut(at) else { bail!("This building is not in this world.") };
        if things { change_bag(&world, bag, 0, changes, &mut edits, &mut done)? }
    } else { bail!("Unknown page {id}.") }
    let body = edited(&body, edits)?;
    World::read(&body)?;
    // The list of the worlds says it too.
    if creative { let at = head.len() - 4; head[at..].copy_from_slice(&1u32.to_le_bytes()) }
    let start = head.len();
    let written = keep(&file, &pack(&head, &body), |data| if unpack(data, start)? == body { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Vec<u8> { let mut out = Vec::new(); if value.is_empty() { out.extend([0; 4]) } else { put_text(&mut out, value) } out }

    fn prop(name: &str, kind: &[&str], flags: u8, value: &[u8]) -> Vec<u8> {
        let mut out = text(name);
        for (at, one) in kind.iter().enumerate() { out.extend(text(one)); out.extend(u32::from(at + 1 < kind.len()).to_le_bytes()) }
        out.extend((value.len() as u32).to_le_bytes());
        out.push(flags);
        out.extend(value);
        out
    }

    fn paths(all: &[&str]) -> Vec<u8> { let mut out = (all.len() as u32).to_le_bytes().to_vec(); for one in all { out.extend(text("")); out.extend(text(one)) } out }

    fn pocket(path: &str, many: i32) -> Vec<u8> {
        let thing = [text(""), text(path), text("")].concat();
        [prop("Item", &["StructProperty", "InventoryItem"], 8, &thing), prop("NumItems", &["IntProperty"], 0, &many.to_le_bytes()), text("None")].concat()
    }

    const CABLE: &str = "/Game/FactoryGame/Resource/Parts/Cable/Desc_Cable.Desc_Cable_C";
    const PLAYER: &str = "Persistent_Level:PersistentLevel.Char_Player_C_21";

    fn versions() -> Vec<u8> { let mut out = vec![0; 26]; out.extend(text("branch")); out.extend(1u32.to_le_bytes()); out.extend([7; 20]); out }

    fn level(objects: &[(&str, String, bool, Vec<Vec<u8>>)]) -> Vec<u8> {
        let many = (objects.len() as u32).to_le_bytes();
        let (mut names, mut content) = (many.to_vec(), many.to_vec());
        for (class, name, entity, props) in objects {
            names.extend(u32::from(*entity).to_le_bytes());
            for one in [&format!("/Script/FactoryGame.{class}"), LEVEL, name] { names.extend(text(one)) }
            names.extend([0; 4]);
            if *entity { names.extend([1u32.to_le_bytes().to_vec(), vec![0; 16], [100f32, 200.0, 300.0].iter().flat_map(|one| one.to_le_bytes()).collect(), vec![0; 16]].concat()) } else { names.extend(text("owner")) }
            let mut body = Vec::new();
            if *entity { body.extend(text("")); body.extend(text("")); body.extend([0; 4]) }
            body.push(0);
            body.extend(props.concat());
            body.extend(text("None"));
            body.extend([0; 4]);
            content.extend(60u32.to_le_bytes());
            content.extend([0; 4]);
            content.extend((body.len() as u32).to_le_bytes());
            content.extend(body);
            content.extend(0u32.to_le_bytes());
        }
        [(names.len() as u64).to_le_bytes().to_vec(), names, (content.len() as u64).to_le_bytes().to_vec(), content].concat()
    }

    fn game() -> Vec<u8> {
        let stacks = |all: &[(&str, i32)]| { let mut value = (all.len() as u32).to_le_bytes().to_vec(); for (path, many) in all { value.extend(pocket(path, *many)) } prop(STACKS, &["ArrayProperty", "StructProperty", "InventoryStack"], 0, &value) };
        let main = level(&[
            (STATE, "a.State".into(), true, vec![prop("mEnergyCostMultiplier", &["FloatProperty"], 0, &0.5f32.to_le_bytes()), prop("mCheatNoFuel", &["BoolProperty"], 0, &[])]),
            (GAME_RULES, "a.Rules".into(), true, vec![prop("mHasInitialized", &["BoolProperty"], TRUE, &[])]),
            (UNLOCKS, "a.Unlocks".into(), true, vec![prop("mNumTotalInventorySlots", &["IntProperty"], 0, &4i32.to_le_bytes())]),
            (SINK, "a.Sink".into(), true, vec![]),
            (SCHEMATICS, "a.Schematics".into(), true, vec![prop("mPurchasedSchematics", &["ArrayProperty", "ObjectProperty"], 0, &paths(&["/Game/FactoryGame/Schematics/Tutorial/Schematic_Tutorial1.Schematic_Tutorial1_C"]))]),
            (RESEARCH, "a.Research".into(), true, vec![prop("mUnlockedResearchTrees", &["ArrayProperty", "ObjectProperty"], 0, &paths(&[]))]),
            (MAP, "a.Map".into(), true, vec![prop("mFogOfWarRawData", &["ArrayProperty", "ByteProperty"], 0, &[4, 0, 0, 0, 0, 0, 0, 255])]),
            (PLAYER_STATE, "a.Player".into(), true, vec![prop("mPlayerRules", &["StructProperty", "PlayerRules"], 0, &[prop("HasInitialized", &["BoolProperty"], TRUE, &[]), text("None")].concat()), prop("mOwnedPawn", &["ObjectProperty"], 0, &[text(LEVEL), text(PLAYER)].concat())]),
            (PAWN, PLAYER.into(), true, vec![]),
            ("Build_TradingPost_C", "a.Hub".into(), true, vec![]),
            (INVENTORY, format!("{PLAYER}.inventory"), false, vec![stacks(&[(CABLE, 20), ("", 0)]), prop("mArbitrarySlotSizes", &["ArrayProperty", "IntProperty"], 0, &[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]),
            (INVENTORY, "a.Build_StorageContainerMk1_C_33.StorageInventory".into(), false, vec![stacks(&[("", 0)])]),
        ]);
        let mut body = vec![0; 8];
        body.extend(versions());
        body.extend([1u32.to_le_bytes().to_vec(), text("grid"), vec![0; 8], 1u32.to_le_bytes().to_vec(), text("cell"), vec![0; 4]].concat());
        body.extend(1u32.to_le_bytes());
        body.extend([text("Part_1"), level(&[]), 60u32.to_le_bytes().to_vec(), 1u32.to_le_bytes().to_vec(), text("x"), text("y"), 1u32.to_le_bytes().to_vec(), versions()].concat());
        body.extend([main, 0u32.to_le_bytes().to_vec(), vec![0; 4]].concat());
        let size = body.len() as u64 - 8;
        body[..8].copy_from_slice(&size.to_le_bytes());
        let mut head = 14u32.to_le_bytes().to_vec();
        head.extend(60u32.to_le_bytes());
        head.extend([0; 40]);
        pack(&head, &body)
    }

    #[test]
    fn a_world_keeps_its_sizes() {
        let folder = tests_folder("satisfactory");
        std::fs::write(folder.join("ue4savegame.dpx.sav"), game()).unwrap();
        let before = inspect(&folder).unwrap();
        assert_eq!(before["characters"].as_array().unwrap().len(), 3);
        for sheet in items_of(&before["characters"]) {
            for preset in items_of(&sheet["presets"]) {
                if ["parts", "space", "gear", "alien", "pockets"].contains(&preset["id"].text()) { continue }
                let mut changes = preset["changes"].clone();
                changes["character"] = sheet["id"].clone();
                apply(&folder, &changes).unwrap();
            }
        }
        let after = inspect(&folder).unwrap();
        let (world, player) = (&after["characters"][0], &after["characters"][1]);
        assert!(items_of(&world["presets"]).iter().all(|one| one["id"] == "pockets"), "{}", world["presets"]);
        assert_eq!((player["inventory"][0]["quantity"].as_i64(), items_of(&player["presets"]).iter().any(|one| one["id"] == "god")), (Some(PLENTY), false));
        apply(&folder, &json!({ "character": "player0", "panels": { "travel": { "to": 1 } }, "add": [{ "id": "Resource/Parts/Cable/Desc_Cable", "quantity": 7, "copies": 3 }] })).unwrap();
        assert!(apply(&folder, &json!({ "character": "player0", "add": [{ "id": "Resource/Parts/Cable/Desc_Cable" }] })).is_err(), "four pockets, no more");
        apply(&folder, &json!({ "character": "player0", "remove": ["0"] })).unwrap();
        apply(&folder, &json!({ "character": "store0", "add": [{ "id": "Resource/Parts/Cable/Desc_Cable", "quantity": 50 }] })).unwrap();
        let after = inspect(&folder).unwrap();
        assert_eq!((after["characters"][1]["inventory"].as_array().unwrap().len(), after["characters"][2]["inventory"][0]["name"].text()), (3, "Cable"));
        let save = open(&folder).unwrap();
        let world = World::read(&save.body).unwrap();
        assert_eq!(world.data.f32(world.of(PAWN).next().unwrap().place + 20).unwrap(), 1300.0);
        assert_eq!(save.head[save.head.len() - 4], 1, "the list of the worlds says it is creative");
    }
}
