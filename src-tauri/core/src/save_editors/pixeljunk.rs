//! PixelJunk Monsters 2 (memory.dat, PS4 and PS5 saves).
//!
//! GarlicTransfer Enhanced's own editor. Nobody had published this format: it
//! was read in a real save. The file is a header of twenty bytes, then the save
//! as the game writes it with .NET (its binary format, [MS-NRBF]), packed with
//! gzip and written in base64. The numbers are changed where they are.
//!
//! The second number of the header is not known: it is kept as it was.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const HEAD: usize = 20;
const LENGTH: usize = 12;
const PACKED: &[u8] = b"H4sI";
const BIGGEST: u64 = 16 << 20;
const MEDALS: i64 = 9_999;
const LEVELS: [&str; 3] = ["Fun", "Tricky", "Insane"];

/// The other games with a memory.dat do not have this start.
pub fn owns(data: &[u8]) -> bool { data.get(HEAD..HEAD + PACKED.len()) == Some(PACKED) }

// ---- The .NET format ----

#[derive(Clone, Debug, PartialEq)]
enum Item { None, Text(String), Number(usize, u8), Object(i32) }

#[derive(Default, Debug)]
struct Object { names: Vec<String>, items: Vec<Item> }

/// How the members of a class are written: (kind, number type)
type Shape = Vec<(u8, u8)>;

/// The objects of a save; a number is known by its place.
#[derive(Default)]
struct Graph { objects: HashMap<i32, Object>, classes: HashMap<i32, (Vec<String>, Shape)> }

struct Reader<'a> { data: &'a [u8], at: usize, graph: Graph }

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8> { self.at += 1; self.data.byte(self.at - 1) }
    fn int(&mut self) -> Result<i32> { self.at += 4; self.data.i32(self.at - 4) }

    fn count(&mut self) -> Result<usize> {
        usize::try_from(self.int()?).ok().filter(|count| *count <= self.data.len()).ok_or_else(odd)
    }

    fn text(&mut self) -> Result<String> {
        let (mut size, mut shift) = (0usize, 0);
        loop {
            let byte = self.byte()?;
            size |= usize::from(byte & 0x7F) << shift;
            shift += 7;
            if byte & 0x80 == 0 { break }
            if shift > 28 { return Err(odd()) }
        }
        let bytes = self.data.get(self.at..self.at + size).ok_or_else(odd)?;
        self.at += size;
        String::from_utf8(bytes.to_vec()).map_err(|_| odd())
    }

    fn number(&mut self, kind: u8) -> Result<Item> {
        if matches!(kind, 5 | 18) { return self.text().map(Item::Text) }
        let at = self.at;
        self.at += match kind { 1 | 2 | 10 => 1, 7 | 14 => 2, 8 | 11 | 15 => 4, 6 | 9 | 12 | 13 | 16 => 8, _ => return Err(odd()) };
        if self.at > self.data.len() { return Err(odd()) }
        Ok(Item::Number(at, kind))
    }

    /// What follows the kind of a member: a number type, or the name of a class.
    fn more(&mut self, kind: u8) -> Result<u8> {
        match kind {
            0 | 7 => self.byte(),
            3 => self.text().map(|_| 0),
            4 => { self.text()?; self.int().map(|_| 0) }
            _ => Ok(0),
        }
    }

    fn members(&mut self, id: i32, class: i32) -> Result<Item> {
        let (names, shape) = self.graph.classes.get(&class).cloned().ok_or_else(odd)?;
        let mut items = Vec::new();
        for (kind, number) in shape { items.push(if kind == 0 { self.number(number)? } else { self.record()?.unwrap_or(Item::None) }) }
        self.graph.objects.insert(id, Object { names, items });
        Ok(Item::Object(id))
    }

    fn list(&mut self, id: i32, count: usize) -> Result<Item> {
        let mut items = Vec::new();
        while items.len() < count {
            // A record can stand for several empty places.
            let empty = match self.data.byte(self.at)? { 13 => { self.at += 1; usize::from(self.byte()?) } 14 => { self.at += 1; self.count()? } _ => 0 };
            if empty > 0 { items.extend(std::iter::repeat_n(Item::None, empty)) } else { items.push(self.record()?.unwrap_or(Item::None)) }
        }
        self.graph.objects.insert(id, Object { names: Vec::new(), items });
        Ok(Item::Object(id))
    }

    /// One record; nothing at the end of the save.
    fn record(&mut self) -> Result<Option<Item>> {
        let kind = self.byte()?;
        Ok(Some(match kind {
            0 => { self.at += 16; Item::None }
            1 => { let (id, class) = (self.int()?, self.int()?); let known = self.graph.classes.get(&class).cloned().ok_or_else(odd)?; self.graph.classes.insert(id, known); self.members(id, class)? }
            4 | 5 => {
                let id = self.int()?;
                self.text()?;
                let count = self.count()?;
                let names = (0..count).map(|_| self.text()).collect::<Result<Vec<_>>>()?;
                let kinds = (0..count).map(|_| self.byte()).collect::<Result<Vec<_>>>()?;
                let shape = kinds.into_iter().map(|kind| Ok((kind, self.more(kind)?))).collect::<Result<Shape>>()?;
                if kind == 5 { self.int()?; }
                self.graph.classes.insert(id, (names, shape));
                self.members(id, id)?
            }
            6 => { let id = self.int()?; let text = self.text()?; self.graph.objects.insert(id, Object { names: Vec::new(), items: vec![Item::Text(text.clone())] }); Item::Text(text) }
            7 => {
                let id = self.int()?;
                let shape = self.byte()?;
                let ranks = self.count()?;
                let mut count = 1;
                for _ in 0..ranks { count *= self.count()?; }
                if shape > 2 { for _ in 0..ranks { self.int()?; } }
                let kind = self.byte()?;
                let number = self.more(kind)?;
                if kind == 0 { self.numbers(id, count, number)? } else { self.list(id, count)? }
            }
            8 => { let kind = self.byte()?; self.number(kind)? }
            9 => Item::Object(self.int()?),
            10 => Item::None,
            11 => return Ok(None),
            12 => { self.int()?; self.text()?; return self.record() }
            15 => { let id = self.int()?; let count = self.count()?; let kind = self.byte()?; self.numbers(id, count, kind)? }
            16 | 17 => { let id = self.int()?; let count = self.count()?; self.list(id, count)? }
            _ => return Err(odd()),
        }))
    }

    fn numbers(&mut self, id: i32, count: usize, kind: u8) -> Result<Item> {
        let items = (0..count).map(|_| self.number(kind)).collect::<Result<Vec<_>>>()?;
        self.graph.objects.insert(id, Object { names: Vec::new(), items });
        Ok(Item::Object(id))
    }
}

impl Graph {
    fn read(data: &[u8]) -> Result<Self> {
        let mut reader = Reader { data, at: 0, graph: Self::default() };
        while reader.record()?.is_some() {}
        if reader.at != data.len() { return Err(odd()) }
        Ok(reader.graph)
    }

    fn get(&self, object: i32, name: &str) -> &Item {
        self.objects.get(&object).and_then(|object| object.names.iter().position(|other| other == name).and_then(|at| object.items.get(at))).unwrap_or(&Item::None)
    }

    fn inner(&self, object: i32, name: &str) -> Option<i32> {
        match self.get(object, name) { Item::Object(id) => Some(*id), _ => None }
    }

    /// The things of a List<T>: only the first ones are used.
    fn things(&self, data: &[u8], name: &str) -> Vec<i32> {
        let Some(list) = self.inner(ROOT, name) else { return Vec::new() };
        let size = whole(data, self.get(list, "_size")).unwrap_or(0) as usize;
        let items = self.inner(list, "_items").and_then(|items| self.objects.get(&items)).map_or(&[][..], |object| &object.items);
        items.iter().take(size).filter_map(|item| match item { Item::Object(id) => Some(*id), _ => None }).collect()
    }
}

/// The save itself is the first object.
const ROOT: i32 = 1;

fn whole(data: &[u8], item: &Item) -> Option<i64> {
    match item { Item::Number(at, 8) => data.i32(*at).ok().map(i64::from), Item::Number(at, 1 | 2) => data.byte(*at).ok().map(i64::from), _ => None }
}

fn put(data: &mut [u8], item: &Item, value: i64) -> Result<()> {
    match item { Item::Number(at, 8) => data.put32(*at, value), Item::Number(at, 1 | 2) => data.set(*at, &[value as u8]), _ => Err(odd()) }
}

// ---- The file ----

struct Opened { file: PathBuf, data: Vec<u8>, size: usize, save: Vec<u8>, graph: Graph }

fn open(file: PathBuf, data: Vec<u8>) -> Result<Opened> {
    if !owns(&data) { bail!("This is not a decrypted save of PixelJunk Monsters 2 (memory.dat)."); }
    let size = data.u32(LENGTH)? as usize;
    let text = data.get(HEAD..HEAD + size).ok_or_else(odd)?;
    let packed = BASE64.decode(text).map_err(|_| Error::new("This save is damaged: its text cannot be read."))?;
    let mut save = Vec::new();
    flate2::read::GzDecoder::new(&packed[..]).take(BIGGEST).read_to_end(&mut save).map_err(|_| Error::new("This save is damaged: it cannot be unpacked."))?;
    let graph = Graph::read(&save)?;
    if whole(&save, graph.get(ROOT, "medalsInTheBank")).is_none() { return Err(odd()) }
    Ok(Opened { file, data, size, save, graph })
}

fn read(path: &Path) -> Result<Opened> {
    let file = file_of(path, &|name| name.eq_ignore_ascii_case("memory.dat"), "No memory.dat here: choose the decrypted save of the game.")?;
    let data = files::read(&file)?;
    open(file, data)
}

fn closed(opened: &Opened) -> Result<Vec<u8>> {
    let mut packer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    packer.write_all(&opened.save)?;
    let text = BASE64.encode(packer.finish()?);
    let mut data = opened.data.clone();
    if HEAD + text.len() > data.len() { bail!("The edited save does not fit in its file."); }
    data[HEAD..HEAD + opened.size.max(text.len())].fill(0);
    data.set(HEAD, text.as_bytes())?;
    data.set(LENGTH, &(text.len() as u32).to_le_bytes())?;
    Ok(data)
}

// ---- What the page shows ----

/// (name in the save, label, group, highest)
const NUMBERS: [(&str, &str, &str, i64); 2] = [("medalsInTheBank", "Medals in the bank", "Medals", MEDALS), ("randomRainbowAmount", "Rainbows of the random stages", "Medals", MEDALS)];
const FLAGS: [(&str, &str); 3] = [("hasUnlockedHard", "Insane difficulty"), ("hasSeenFirstGameClear", "Game finished once"), ("hasSeenPerfectClear", "Every stage perfect")];

/// "tl_costume_name_02_08" is the eighth shell.
fn clothing(name: &str) -> Option<(&'static str, String)> {
    let (kind, number) = name.strip_prefix("tl_costume_name_")?.split_once('_')?;
    let number = number.parse::<u32>().ok()? + 1;
    match kind { "01" => Some(("masks", format!("Mask {number}"))), "02" => Some(("shells", format!("Shell {number}"))), _ => None }
}

fn name_of(graph: &Graph, object: i32, field: &str) -> String {
    match graph.get(object, field) { Item::Text(text) => text.clone(), Item::Object(id) => match graph.objects.get(id).and_then(|object| object.items.first()) { Some(Item::Text(text)) => text.clone(), _ => String::new() }, _ => String::new() }
}

pub fn inspect(path: &Path) -> Result {
    let Opened { file, save, graph, .. } = read(path)?;
    let file = files::name_of(&file);
    let mut sheet = Sheet { id: file.clone(), file, name: "Tikiman".into(), place: "One save".into(), panels_name: "Masks and stages", ..Sheet::default() };
    for (key, label, group, high) in NUMBERS {
        if let Some(value) = whole(&save, graph.get(ROOT, key)) { sheet.fields.push(labeled(field(key, value, group, 0, high.max(value)), label)) }
    }
    let mut wear: Vec<(u32, &str, Value)> = Vec::new();
    for thing in graph.things(&save, "clothingUnlocks") {
        let name = name_of(&graph, thing, "unlockName");
        let Some((kind, label)) = clothing(&name) else { continue };
        let number = label.rsplit(' ').next().and_then(|number| number.parse().ok()).unwrap_or(0);
        wear.push((number, kind, toggle(name, &label, whole(&save, graph.get(thing, "soldOut")) == Some(1))));
    }
    wear.sort_by_key(|one| one.0);
    for (kind, title) in [("masks", "Masks"), ("shells", "Shells")] {
        let lines: Vec<Value> = wear.iter().filter(|one| one.1 == kind).map(|one| one.2.clone()).collect();
        if !lines.is_empty() { sheet.panels.push(panel(kind, title, lines, "In the order of the shop. A ticked one is yours.")) }
    }
    let mut stages = Vec::new();
    for (level, label) in LEVELS.iter().enumerate() {
        let done: Vec<bool> = graph.things(&save, "loadedRecords").into_iter().filter(|stage| graph.inner(*stage, "difficulty").and_then(|level| whole(&save, graph.get(level, "value__"))) == Some(level as i64)).map(|stage| whole(&save, graph.get(stage, "perfect")) == Some(1)).collect();
        if !done.is_empty() { stages.push(noted(toggle(level, &format!("Perfect on every stage played in {label}"), done.iter().all(|done| *done)), &format!("{} of {}.", done.iter().filter(|done| **done).count(), done.len()))) }
    }
    if !stages.is_empty() { sheet.panels.push(panel("stages", "Stages", stages, "Perfect: no baby was lost. Only the stages you already finished.")) }
    let flags: Vec<Value> = FLAGS.iter().filter_map(|(key, label)| Some(toggle(key, label, whole(&save, graph.get(ROOT, key))? == 1))).collect();
    if !flags.is_empty() { sheet.panels.push(panel("unlocks", "Unlocks", flags, "")) }
    let rich = sheet.below(&NUMBERS.map(|number| (number.0, number.3)));
    sheet.button("money", "Medals and rainbows", "coin", "9,999 of each, for the shop and the random stages.", json!({ "fields": rich }));
    let wear = sheet.unticked(&["masks", "shells"]);
    sheet.button("outfits", "Every mask and shell", "helmet", "All those the shop shows you are yours.", json!({ "panels": wear }));
    let all = sheet.unticked(&["stages", "unlocks"]);
    sheet.button("trophies", "Trophies: perfect stages and difficulties", "trophy", "Every stage you finished becomes perfect, and the last difficulty is open. Finish one more stage for the trophies to come.", json!({ "panels": all }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. This game has no health in its save, so there is no god mode.".into());
    Ok(json!({ "editor": "pixeljunk-monsters-2", "characters": [sheet.json()] }))
}

pub fn catalog() -> Value { json!({}) }

pub fn apply(path: &Path, changes: &Value) -> Result {
    let mut opened = read(path)?;
    let (graph, save, mut done) = (&opened.graph, &mut opened.save, Vec::new());
    for (key, value) in each(changes, "fields") {
        let Some((_, label, _, high)) = NUMBERS.iter().find(|number| number.0 == key) else { bail!("Unknown value {key}.") };
        let item = graph.get(ROOT, key);
        let value = clamp(value, 0, (*high).max(whole(save, item).unwrap_or(0)), label)?;
        put(save, item, value)?;
        done.push(format!("{label} = {value}"));
    }
    let panels = changes.key("panels");
    let mut wear = Vec::new();
    for (name, value) in each(panels, "masks").chain(each(panels, "shells")) {
        let Some((_, label)) = clothing(name) else { bail!("Unknown outfit {name}.") };
        let Some(thing) = graph.things(save, "clothingUnlocks").into_iter().find(|thing| name_of(graph, *thing, "unlockName") == name) else { bail!("Unknown outfit {name}.") };
        put(save, graph.get(thing, "soldOut"), i64::from(on(value)))?;
        wear.push(format!("{label}: {}", if on(value) { "yours" } else { "back in the shop" }));
    }
    counted(&mut done, "Masks and shells", wear);
    for (level, _) in each(panels, "stages").filter(|(_, value)| on(value)) {
        let level = level.parse::<usize>().ok().filter(|level| *level < LEVELS.len()).ok_or_else(|| Error::new("Unknown difficulty."))?;
        for stage in graph.things(save, "loadedRecords") {
            if graph.inner(stage, "difficulty").and_then(|at| whole(save, graph.get(at, "value__"))) == Some(level as i64) { put(save, graph.get(stage, "perfect"), 1)?; }
        }
        done.push(format!("Every stage played in {} is perfect", LEVELS[level]));
    }
    for (key, value) in each(panels, "unlocks") {
        let Some((_, label)) = FLAGS.iter().find(|flag| flag.0 == key) else { bail!("Unknown value {key}.") };
        put(save, graph.get(ROOT, key), i64::from(on(value)))?;
        done.push(format!("{label}: {}", yes(on(value))));
    }
    let data = closed(&opened)?;
    let written = keep(&opened.file, &data, |data| if open(opened.file.clone(), data.to_vec())?.save == opened.save { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(out: &mut Vec<u8>, value: &str) { out.push(value.len() as u8); out.extend(value.as_bytes()); }

    fn class(out: &mut Vec<u8>, id: i32, name: &str, members: &[(&str, u8, u8)]) {
        out.push(5);
        out.extend(id.to_le_bytes());
        text(out, name);
        out.extend((members.len() as i32).to_le_bytes());
        for member in members { text(out, member.0) }
        out.extend(members.iter().map(|member| member.1));
        out.extend(members.iter().filter(|member| member.1 == 0).map(|member| member.2));
        out.extend(2i32.to_le_bytes());
    }

    /// A save made from nothing: 12 medals and two masks, one of them bought.
    fn made() -> Vec<u8> {
        let mut out = vec![0];
        for number in [1i32, -1, 1, 0] { out.extend(number.to_le_bytes()) }
        out.push(12);
        out.extend(2i32.to_le_bytes());
        text(&mut out, "Assembly-CSharp");
        class(&mut out, 1, "Q4.SaveData+DataBlob", &[("medalsInTheBank", 0, 8), ("hasUnlockedHard", 0, 1), ("clothingUnlocks", 2, 0)]);
        out.extend(12i32.to_le_bytes());
        out.push(0);
        out.push(9);
        out.extend(3i32.to_le_bytes());
        class(&mut out, 3, "List", &[("_items", 2, 0), ("_size", 0, 8)]);
        out.push(9);
        out.extend(4i32.to_le_bytes());
        out.extend(2i32.to_le_bytes());
        out.push(16);
        out.extend(4i32.to_le_bytes());
        out.extend(4i32.to_le_bytes());
        class(&mut out, 5, "Q4.SaveData+ClothingUnlockInfo", &[("unlockName", 1, 0), ("soldOut", 0, 1)]);
        out.push(6);
        out.extend(6i32.to_le_bytes());
        text(&mut out, "tl_costume_name_01_00");
        out.push(1);
        out.push(1);
        out.extend(7i32.to_le_bytes());
        out.extend(5i32.to_le_bytes());
        out.push(6);
        out.extend(8i32.to_le_bytes());
        text(&mut out, "tl_costume_name_01_01");
        out.push(0);
        out.extend([13, 2, 11]);
        let graph = Graph::read(&out).unwrap();
        let mut data = vec![0; 4096];
        data[0] = 1;
        data.put32(8, 3).unwrap();
        closed(&Opened { file: PathBuf::new(), data, size: 0, save: out, graph }).unwrap()
    }

    #[test]
    fn the_medals_and_the_masks_change() {
        let folder = tests_folder("pixeljunk");
        let made = made();
        assert!(owns(&made));
        std::fs::write(folder.join("memory.dat"), &made).unwrap();
        let sheet = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((sheet["fields"][0]["value"].as_i64(), sheet["panels"][0]["entries"][1]["value"].as_i64()), (Some(12), Some(0)));
        apply(&folder, &json!({ "fields": { "medalsInTheBank": 500 }, "panels": { "masks": { "tl_costume_name_01_01": 1 }, "unlocks": { "hasUnlockedHard": 1 } } })).unwrap();
        let sheet = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!(sheet["fields"][0]["value"], 500);
        assert!(crate::js::list(&sheet["panels"]).iter().flat_map(|panel| crate::js::list(&panel["entries"])).all(|entry| entry["value"] == 1));
        assert_eq!(files::read(folder.join("memory.dat")).unwrap().len(), made.len());
    }
}
