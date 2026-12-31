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
/// The difficulties, and the panel of each one.
const LEVELS: [(&str, &str); 3] = [("fun", "Fun"), ("tricky", "Tricky"), ("mayhem", "Mayhem")];
const STATES: [&str; 3] = ["Not finished", "Finished", "Perfect"];
/// The score of a stage added by the editor, when the save has none for it.
const SCORE: i64 = 20_000;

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
struct Graph {
    objects: HashMap<i32, Object>,
    classes: HashMap<i32, (Vec<String>, Shape)>,
    /// The class of each object, and where its members start.
    kinds: HashMap<i32, (i32, usize)>,
    /// The lists of objects: where their length is written, and where they end.
    lists: HashMap<i32, (usize, usize)>,
    /// The lists of texts: where their length is written, where they end, and each text.
    texts: HashMap<i32, (usize, usize, Vec<(usize, usize)>)>,
}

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
        self.graph.kinds.insert(id, (class, self.at));
        let mut items = Vec::new();
        for (kind, number) in shape { items.push(if kind == 0 { self.number(number)? } else { self.record()?.unwrap_or(Item::None) }) }
        self.graph.objects.insert(id, Object { names, items });
        Ok(Item::Object(id))
    }

    fn list(&mut self, id: i32, count: usize) -> Result<Item> {
        let (mut items, length, mut places) = (Vec::new(), self.at - 4, Vec::new());
        while items.len() < count {
            let start = self.at;
            // A record can stand for several empty places.
            let empty = match self.data.byte(self.at)? { 13 => { self.at += 1; usize::from(self.byte()?) } 14 => { self.at += 1; self.count()? } _ => 0 };
            if empty > 0 { items.extend(std::iter::repeat_n(Item::None, empty)) } else {
                items.push(self.record()?.unwrap_or(Item::None));
                places.push((start, self.at));
            }
        }
        self.graph.texts.insert(id, (length, self.at, places));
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
                let length = self.at;
                let mut count = 1;
                for _ in 0..ranks { count *= self.count()?; }
                if shape > 2 { for _ in 0..ranks { self.int()?; } }
                let kind = self.byte()?;
                let number = self.more(kind)?;
                if kind == 0 { self.numbers(id, count, number)? } else {
                    let list = self.list(id, count)?;
                    if shape == 0 && ranks == 1 { self.graph.lists.insert(id, (length, self.at)); }
                    list
                }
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

    /// The text of an item, written there or somewhere else in the save.
    fn text(&self, item: &Item) -> String {
        match item {
            Item::Text(text) => text.clone(),
            Item::Object(id) => match self.objects.get(id).and_then(|object| object.items.first()) { Some(Item::Text(text)) => text.clone(), _ => String::new() },
            _ => String::new(),
        }
    }

    fn texts(&self, data: &[u8], name: &str) -> Vec<String> {
        let Some(list) = self.inner(ROOT, name) else { return Vec::new() };
        let size = whole(data, self.get(list, "_size")).unwrap_or(0) as usize;
        let items = self.inner(list, "_items").and_then(|items| self.objects.get(&items)).map_or(&[][..], |object| &object.items);
        items.iter().take(size).map(|item| self.text(item)).collect()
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

// ---- The stages ----

struct Stage { name: String, level: i64, object: i32, perfect: bool }

fn stages(data: &[u8], graph: &Graph) -> Vec<Stage> {
    graph.things(data, RECORDS).into_iter().map(|object| Stage {
        name: name_of(graph, object, "stageName"),
        level: graph.inner(object, "difficulty").and_then(|level| whole(data, graph.get(level, "value__"))).unwrap_or(-1),
        object,
        perfect: whole(data, graph.get(object, "perfect")) == Some(1),
    }).collect()
}

const RECORDS: &str = "loadedRecords";

const STAGES_OPEN: &str = "unlockedStages";
const FIRST: &str = "3d_stage_001";

fn stage_id(number: u32) -> String { format!("3d_stage_{number:03}") }

/// "3d_stage_004" is the stage 4. The stages of the Encore Pack have other names.
fn stage_label(name: &str) -> String {
    match name.strip_prefix("3d_stage_").and_then(|number| number.parse::<u32>().ok()) { Some(number) => format!("Stage {number}"), None => name.replace('_', " ") }
}

/// A stage that was never finished gets its line: in the first empty place of the list, or in one
/// more place at its end. The places of everything after it move, so the save is read again.
fn finish_stage(save: &mut Vec<u8>, name: &str, level: usize, perfect: bool) -> Result<()> {
    let graph = Graph::read(save)?;
    let known = stages(save, &graph);
    let Some(model) = known.first() else { bail!("Finish one stage in the game first: the save has no list of stages yet.") };
    let score = known.iter().find(|stage| stage.name == name).and_then(|stage| whole(save, graph.get(stage.object, "bestScore"))).unwrap_or(SCORE);
    let list = graph.inner(ROOT, RECORDS).ok_or_else(odd)?;
    let places = graph.inner(list, "_items").ok_or_else(odd)?;
    let (class, _) = *graph.kinds.get(&model.object).ok_or_else(odd)?;
    let difficulty = graph.inner(model.object, "difficulty").and_then(|level| graph.kinds.get(&level)).ok_or_else(odd)?.0;
    if graph.classes.get(&class).map(|class| class.0.join(",")).as_deref() != Some("stageName,difficulty,bestScore,perfect") { return Err(odd()) }
    let free = graph.objects.keys().max().copied().unwrap_or(0) + 1;
    let mut text = vec![6];
    text.extend(free.to_le_bytes());
    text.push(name.len() as u8);
    text.extend(name.as_bytes());
    if name.len() > 127 { return Err(odd()) }
    put(save, graph.get(list, "_size"), known.len() as i64 + 1)?;
    match graph.objects[&places].items.get(known.len()) {
        Some(Item::Object(empty)) => {
            let start = graph.kinds.get(empty).ok_or_else(odd)?.1;
            // An empty place has no name.
            if save.byte(start)? != 10 { return Err(odd()) }
            let inner = graph.inner(*empty, "difficulty").ok_or_else(odd)?;
            put(save, graph.get(inner, "value__"), level as i64)?;
            put(save, graph.get(*empty, "bestScore"), score)?;
            put(save, graph.get(*empty, "perfect"), perfect.into())?;
            save.splice(start..=start, text);
        }
        Some(_) => return Err(odd()),
        None => {
            let (length, end) = *graph.lists.get(&places).ok_or_else(odd)?;
            let mut line = vec![1];
            line.extend((free + 1).to_le_bytes());
            line.extend(class.to_le_bytes());
            line.extend(text);
            line.push(1);
            line.extend((free + 2).to_le_bytes());
            line.extend(difficulty.to_le_bytes());
            line.extend((level as i32).to_le_bytes());
            line.extend((score as i32).to_le_bytes());
            line.push(perfect.into());
            save.put32(length, known.len() as i64 + 1)?;
            save.splice(end..end, line);
        }
    }
    Ok(())
}

/// New texts at the end of a list of texts. What follows it moves, so the save is read again.
fn add_texts(save: &mut Vec<u8>, name: &str, new: &[String]) -> Result<()> {
    let graph = Graph::read(save)?;
    let list = graph.inner(ROOT, name).ok_or_else(odd)?;
    let size = whole(save, graph.get(list, "_size")).ok_or_else(odd)? as usize;
    let (length, end, places) = graph.inner(list, "_items").and_then(|items| graph.texts.get(&items)).ok_or_else(odd)?;
    let room = save.u32(*length)? as usize;
    if places.len() < size || *length + 4 != places.first().map_or(*length + 4, |place| place.0) { return Err(odd()) }
    let mut free = graph.objects.keys().max().copied().unwrap_or(0);
    let mut lines: Vec<u8> = places[..size].iter().flat_map(|(start, end)| save[*start..*end].to_vec()).collect();
    for text in new {
        free += 1;
        lines.push(6);
        lines.extend(free.to_le_bytes());
        lines.push(u8::try_from(text.len()).ok().filter(|size| *size < 0x80).ok_or_else(odd)?);
        lines.extend(text.as_bytes());
    }
    let total = size + new.len();
    let room = room.max(total);
    match room - total { 0 => {} left @ 1..256 => lines.extend([13, left as u8]), left => { lines.push(14); lines.extend((left as u32).to_le_bytes()) } }
    let (length, end) = (*length, *end);
    put(save, graph.get(list, "_size"), total as i64)?;
    save.put32(length, room as i64)?;
    save.splice(length + 4..end, lines);
    Graph::read(save).map(|_| ())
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
/// What the button gives: a finished save has 99 medals.
const PLENTY: i64 = 99;
/// The stages of the game itself, and what the stages of a finished save have unlocked.
const STAGES: std::ops::RangeInclusive<u32> = 1..=15;
const UNLOCKED: &str = "unlockedItems";
const TOWERS: [(&str, &str); 8] = [("tower_002", "Tower 2"), ("tower_004", "Tower 4"), ("tower_006", "Tower 6"), ("tower_009", "Tower 9"), ("fruit_001", "Fruit 1"), ("fruit_002", "Fruit 2"), ("fruit_006", "Fruit 6"), ("fruit_007", "Fruit 7")];
const FLAGS: [(&str, &str); 3] = [("hasUnlockedHard", "Mayhem difficulty"), ("hasSeenFirstGameClear", "Game finished once"), ("hasSeenPerfectClear", "Every stage perfect")];

/// "tl_costume_name_02_08" is the eighth shell.
fn clothing(name: &str) -> Option<(&'static str, String)> {
    let (kind, number) = name.strip_prefix("tl_costume_name_")?.split_once('_')?;
    let number = number.parse::<u32>().ok()? + 1;
    match kind { "01" => Some(("masks", format!("Mask {number}"))), "02" => Some(("shells", format!("Shell {number}"))), _ => None }
}

fn name_of(graph: &Graph, object: i32, field: &str) -> String {
    graph.text(graph.get(object, field))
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
    let done = stages(&save, &graph);
    let owned = graph.texts(&save, UNLOCKED);
    if graph.inner(ROOT, UNLOCKED).is_some() {
        sheet.panels.push(panel("towers", "Towers and fruits", TOWERS.iter().map(|(key, label)| toggle(key, label, owned.iter().any(|one| one == key))).collect(), "The ones a finished save has. The game gives them stage after stage: one that is unlocked stays."));
    }
    let shown = graph.texts(&save, STAGES_OPEN);
    if graph.inner(ROOT, STAGES_OPEN).is_some() {
        sheet.panels.push(panel("open", "Stages open on the map", STAGES.map(stage_id).map(|name| toggle(&name, &stage_label(&name), name == FIRST || shown.contains(&name) || done.iter().any(|stage| stage.name == name))).collect(), "Open every stage first, save, then the pages of Fun, Tricky and Mayhem list them all."));
    }
    let mut open: Vec<String> = shown.into_iter().chain(done.iter().map(|stage| stage.name.clone())).filter(|name| !name.is_empty()).collect();
    open.sort();
    open.dedup();
    let mut every = serde_json::Map::new();
    for (level, (id, label)) in LEVELS.iter().enumerate().filter(|_| !done.is_empty()) {
        let mut left = serde_json::Map::new();
        let lines: Vec<Value> = open.iter().map(|name| {
            let state = done.iter().find(|stage| stage.name == *name && stage.level == level as i64).map_or(0, |stage| 1 + usize::from(stage.perfect));
            if state < 2 { left.insert(name.clone(), 2.into()); }
            choice(name, &stage_label(name), Some(state), &STATES)
        }).collect();
        let perfect = lines.iter().filter(|line| line["value"] == 2).count();
        sheet.panels.push(panel(id, &format!("Stages in {label}"), lines, &format!("Perfect: no baby was lost. {perfect} of {} are perfect. A stage you finished cannot go back to \"Not finished\".", open.len())));
        if !left.is_empty() {
            sheet.button(id, &format!("Every stage perfect in {label}"), "star", "The stages open in your game, in this difficulty only. The others stay as they are.", json!({ "panels": { *id: left.clone() } }));
            every.insert(id.to_string(), left.into());
        }
    }
    let flags: Vec<Value> = FLAGS.iter().filter_map(|(key, label)| Some(toggle(key, label, whole(&save, graph.get(ROOT, key))? == 1))).collect();
    if !flags.is_empty() { sheet.panels.push(panel("unlocks", "Unlocks", flags, "")) }
    let rich = sheet.below(&NUMBERS.map(|number| (number.0, PLENTY)));
    sheet.button("money", "Medals and rainbows", "coin", "99 of each, as a finished save has, for the shop and the random stages.", json!({ "fields": rich }));
    let towers = sheet.unticked(&["towers"]);
    sheet.button("towers", "Every tower and fruit", "hammer", "Build all of them from the first stage.", json!({ "panels": towers }));
    let map = sheet.unticked(&["open"]);
    sheet.button("map", "Every stage open", "map", "The fifteen stages of the game on the map.", json!({ "panels": map }));
    let wear = sheet.unticked(&["masks", "shells"]);
    sheet.button("outfits", "Every mask and shell", "head", "All those the shop shows you are yours.", json!({ "panels": wear }));
    let mut all = sheet.unticked(&["unlocks"]);
    all.extend(every);
    sheet.button("trophies", "Trophies: every stage in Fun, Tricky and Mayhem", "trophy", "Every stage open in your game becomes perfect in the three difficulties. A new save opens its stages first. Finish one more stage for the trophies to come.", json!({ "panels": all }));
    sheet.warnings.push("Close the game before you send the save, and load it before you play: a game that is open writes its own save over yours. This game has no health in its save, so there is no god mode.".into());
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
    for (key, value) in each(panels, "unlocks") {
        let Some((_, label)) = FLAGS.iter().find(|flag| flag.0 == key) else { bail!("Unknown value {key}.") };
        put(save, graph.get(ROOT, key), i64::from(on(value)))?;
        done.push(format!("{label}: {}", yes(on(value))));
    }
    // Last: a new line moves what follows it.
    let mut new = Vec::new();
    for (id, name, known) in [("towers", UNLOCKED, TOWERS.map(|tower| tower.0.to_string()).to_vec()), ("open", STAGES_OPEN, STAGES.map(stage_id).collect())] {
        let owned = graph.texts(save, name);
        for (key, value) in each(panels, id) {
            if !known.iter().any(|one| one == key) { bail!("Unknown value {key}.") }
            if on(value) && key != FIRST && !owned.iter().any(|one| one == key) { new.push((name, key.to_string())); }
        }
    }
    let shown: Vec<String> = graph.texts(save, STAGES_OPEN).into_iter().chain(stages(save, graph).into_iter().map(|stage| stage.name)).collect();
    for (name, title) in [(UNLOCKED, "Towers and fruits"), (STAGES_OPEN, "Stages open")] {
        let names: Vec<String> = new.iter().filter(|one| one.0 == name).map(|one| one.1.clone()).collect();
        if names.is_empty() { continue }
        add_texts(save, name, &names)?;
        done.push(format!("{title}: {} more", names.len()));
    }
    for (level, (id, label)) in LEVELS.iter().enumerate() {
        let mut changed = Vec::new();
        for (name, value) in each(panels, id) {
            if !shown.iter().any(|other| other == name) { bail!("Unknown stage {name}."); }
            let state = clamp(value, 0, 2, "Stage")?;
            let graph = Graph::read(save)?;
            match stages(save, &graph).iter().find(|stage| stage.name == name && stage.level == level as i64) {
                Some(_) if state == 0 => bail!("{} is already finished in {label}: the save keeps it.", stage_label(name)),
                Some(stage) => put(save, graph.get(stage.object, "perfect"), (state == 2).into())?,
                None if state == 0 => continue,
                None => finish_stage(save, name, level, state == 2)?,
            }
            changed.push(format!("{} in {label}: {}", stage_label(name), STATES[state as usize].to_lowercase()));
        }
        counted(&mut done, &format!("Stages in {label}"), changed);
    }
    opened.graph = Graph::read(&opened.save)?;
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
        class(&mut out, 1, "Q4.SaveData+DataBlob", &[("medalsInTheBank", 0, 8), ("hasUnlockedHard", 0, 1), ("clothingUnlocks", 2, 0), ("loadedRecords", 2, 0), ("unlockedStages", 2, 0)]);
        out.extend(12i32.to_le_bytes());
        out.push(0);
        for list in [3i32, 20, 30] { out.push(9); out.extend(list.to_le_bytes()); }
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
        out.extend([13, 2]);
        // One stage finished in Fun, and one empty place after it.
        let number = |out: &mut Vec<u8>, value: i32| out.extend(value.to_le_bytes());
        class(&mut out, 20, "Records", &[("_items", 2, 0), ("_size", 0, 8)]);
        out.push(9);
        number(&mut out, 21);
        number(&mut out, 1);
        out.push(7);
        number(&mut out, 21);
        out.push(0);
        number(&mut out, 1);
        number(&mut out, 2);
        out.push(4);
        text(&mut out, "Q4.SaveData+StageRecord");
        number(&mut out, 2);
        class(&mut out, 22, "Q4.SaveData+StageRecord", &[("stageName", 1, 0), ("difficulty", 2, 0), ("bestScore", 0, 8), ("perfect", 0, 1)]);
        out.push(6);
        number(&mut out, 23);
        text(&mut out, "3d_stage_001");
        class(&mut out, 24, "Difficulty", &[("value__", 0, 8)]);
        number(&mut out, 0);
        number(&mut out, 777);
        out.push(0);
        out.push(1);
        for value in [25, 22] { number(&mut out, value) }
        out.extend([10, 1]);
        for value in [26, 24, 0, 0] { number(&mut out, value) }
        out.push(0);
        class(&mut out, 30, "Names", &[("_items", 2, 0), ("_size", 0, 8)]);
        out.push(9);
        number(&mut out, 31);
        number(&mut out, 2);
        out.push(17);
        for value in [31, 2] { number(&mut out, value) }
        out.push(9);
        number(&mut out, 23);
        out.push(6);
        number(&mut out, 32);
        text(&mut out, "3d_stage_002");
        out.push(11);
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
        assert!(crate::js::list(&sheet["panels"]).iter().filter(|panel| ["masks", "unlocks"].contains(&panel["id"].as_str().unwrap())).flat_map(|panel| crate::js::list(&panel["entries"])).all(|entry| entry["value"] == 1));
        assert_eq!(files::read(folder.join("memory.dat")).unwrap().len(), made.len());
        // Stage by stage, and one difficulty at a time: into the empty place, then into new ones.
        let states = || -> Vec<Vec<i64>> {
            let sheet = inspect(&folder).unwrap()["characters"][0].clone();
            LEVELS.iter().map(|level| crate::js::list(&crate::js::list(&sheet["panels"]).iter().find(|panel| panel["id"] == level.0).unwrap()["entries"]).iter().map(|entry| entry["value"].as_i64().unwrap()).collect()).collect()
        };
        assert_eq!(states(), [[1, 0], [0, 0], [0, 0]]);
        apply(&folder, &json!({ "panels": { "mayhem": { "3d_stage_002": 2 } } })).unwrap();
        assert_eq!(states(), [[1, 0], [0, 0], [0, 2]]);
        apply(&folder, &json!({ "panels": { "fun": { "3d_stage_001": 2 }, "tricky": { "3d_stage_002": 1, "3d_stage_001": 0 }, "mayhem": { "3d_stage_001": 1 } } })).unwrap();
        assert_eq!(states(), [[2, 0], [0, 1], [1, 2]]);
        assert!(apply(&folder, &json!({ "panels": { "fun": { "3d_stage_001": 0 } } })).is_err());
        assert!(apply(&folder, &json!({ "panels": { "fun": { "3d_stage_009": 1 } } })).is_err());
        let opened = read(&folder).unwrap();
        let score = stages(&opened.save, &opened.graph).iter().find(|stage| stage.level == 2 && stage.name == "3d_stage_001").and_then(|stage| whole(&opened.save, opened.graph.get(stage.object, "bestScore")));
        assert_eq!((score, whole(&opened.save, opened.graph.get(ROOT, "medalsInTheBank"))), (Some(777), Some(500)));
        // More stages than the list has room for: they open, then they can be finished.
        let map = crate::js::list(&inspect(&folder).unwrap()["characters"][0]["presets"]).iter().find(|preset| preset["id"] == "map").unwrap()["changes"].clone();
        apply(&folder, &map).unwrap();
        assert_eq!(states()[0].len(), 15);
        apply(&folder, &json!({ "panels": { "fun": { "3d_stage_015": 2 } } })).unwrap();
        assert_eq!(states()[0][14], 2);
    }
}
