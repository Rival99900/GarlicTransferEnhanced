//! The Assassin's Creed games (PS4 and PS5 saves), from the Ezio Collection to
//! Black Flag Resynced, and Immortals Fenyx Rising: one engine, so one editor
//! with a sheet for each game.
//!
//! stream.rs opens the file, tree.rs reads its values, titles.rs says what
//! changes between two games, bags.rs and items.rs what the hero carries.
mod bags;
mod items;
mod stream;
mod titles;
mod tree;

use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use titles::{Era, Title, TITLES};
use tree::{key, Edits, Kind, Tree};

pub use titles::TITLES as GAMES;

const PROGRESS: u32 = key("PlayerProgSaveData");
const SNAPSHOT: u32 = key("SnapshotPlayerProgSaveData");
const LATER_PROGRESS: u32 = key("ProgressionSaveData");
const MISSIONS: [(u32, &str); 2] = [(key("NarrativeMissionHistory"), "Main story"), (key("SideMissionHistory"), "Side missions")];
const CHALLENGES: u32 = key("AccomplishmentManagerData");
const OBJECTS: u32 = key("SaveGameDataObjects");
const PLAY_TIME: u32 = key("TimePlayed");
const GROUPS: u32 = key("GroupSaveData");
const GROUP: u32 = key("Group");
const LIST: u32 = key("MissionSaveData");
const MISSION: u32 = key("Mission");
const SYNC: u32 = key("HighestSynchronization");
const ENTRIES: u32 = key("AccomplishmentEntries");
const HEALTH: i64 = 99_999;

pub fn title(id: &str) -> Option<&'static Title> {
    TITLES.iter().find(|title| title.id == id)
}

// ---- The file ----

/// AC20.SAV, ACB1.SAV, ManualSave01.sav...: not the options, not the copies.
fn is_game(name: &str) -> bool {
    let name = name.to_lowercase();
    let Some(stem) = name.strip_suffix(".sav") else { return false };
    let short = stem.strip_prefix("ac").is_some_and(|rest| rest.len() == 2 && rest.as_bytes()[1].is_ascii_digit() && (rest.as_bytes()[0].is_ascii_digit() || matches!(rest.as_bytes()[0], b'b' | b'r' | b'l')));
    let long = ["manualsave", "autosave", "quicksave", "episodesave"].iter().any(|start| stem.strip_prefix(start).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())));
    short || long
}

/// The copy the game keeps next to a save.
fn is_copy(name: &str) -> bool {
    let name = name.to_lowercase();
    name.strip_prefix("bk").and_then(|rest| rest.strip_suffix(".sav")).is_some_and(|rest| rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit()) || name.strip_suffix(".bck").is_some_and(|stem| is_game(&format!("{stem}.sav")))
}

pub fn is_save(name: &str) -> bool {
    is_game(name) || is_copy(name)
}

fn games_in(path: &Path) -> Result<Vec<PathBuf>> {
    saves_under(path, &|name| is_game(name) || name.eq_ignore_ascii_case("memory.dat"), "No save of the game here: choose its decrypted save folder.")
}

pub fn files_of(path: &Path) -> Result<Vec<PathBuf>> {
    let mut found = games_in(path)?;
    let copies: Vec<PathBuf> = found.iter().flat_map(|file| copies_of(file)).collect();
    found.extend(copies);
    Ok(found)
}

fn copies_of(file: &Path) -> Vec<PathBuf> {
    let name = files::name_of(file);
    let Some(number) = name.to_lowercase().strip_suffix(".sav").and_then(|stem| stem.chars().last()) else { return Vec::new() };
    if name.len() != 8 { return Vec::new(); }
    [format!("BK{number}.SAV"), format!("{}.BCK", &name[..4])].iter().map(|copy| file.with_file_name(copy)).filter(|copy| files::is_file(copy)).collect()
}

/// One game of a file, with the parts the editor uses.
struct Save { title: &'static Title, data: Vec<u8>, game: stream::Game, parts: Vec<(usize, Tree)> }

/// A place in a save: its part, and the item in it.
type Spot = (usize, u32);

impl Save {
    fn read(title: &'static Title, data: &[u8], game: stream::Game) -> Result<Self> {
        let version = data.u32(game_start(data, &game))?;
        if !title.version.contains(&version) {
            return Err(TITLES.iter().find(|title| title.version.contains(&version)).map_or_else(|| Error::new("This save is not one of a game this editor knows."), wrong));
        }
        let mut parts = Vec::new();
        if stream::plain(data, &game) {
            parts.push((0, Tree::read(data.to_vec(), 44, true)));
        }
        for (index, container) in game.containers.iter().enumerate() {
            let raw = container.open(data)?;
            if index == 0 || wanted(&raw) { parts.push((index, Tree::read(raw, 26, title.first))); }
        }
        Ok(Self { title, data: data.to_vec(), game, parts })
    }

    fn tree(&self, spot: Spot) -> &Tree { &self.parts[spot.0].1 }

    /// An item of the first level, wherever it is. When there are several (an
    /// empty one for the menu, the other worlds...), the first big one.
    fn top(&self, name: u32) -> Option<Spot> {
        let found = self.parts.iter().enumerate().filter_map(|(part, (_, tree))| {
            let inner = tree.root(OBJECTS).and_then(|list| tree.node(list).children.first().and_then(|first| tree.child(*first, name)));
            tree.root(name).or(inner).map(|id| (part, id))
        });
        let size = |spot: &Spot| { let node = self.tree(*spot).node(spot.1); node.to - node.from };
        found.reduce(|best, next| if size(&best) < 1000 && size(&next) > size(&best) { next } else { best })
    }

    fn child(&self, spot: Spot, name: u32) -> Option<Spot> {
        self.tree(spot).child(spot.1, name).map(|id| (spot.0, id))
    }

    fn value(&self, spot: Spot, name: u32) -> Option<u64> { self.tree(spot).value(spot.1, name) }

    fn play_time(&self) -> Vec<Spot> {
        let (mut found, mut value) = (Vec::new(), None);
        for (part, (_, tree)) in self.parts.iter().enumerate() {
            let inner = [key("PlaythroughSaveData"), key("GameStatsSaveData"), key("GameStatsManagerSaveData")].into_iter().filter_map(|name| tree.root(name)).filter_map(|id| tree.child(id, PLAY_TIME));
            for id in tree.root(PLAY_TIME).into_iter().chain(inner) {
                if tree.node(id).kind != Kind::Leaf || tree.node(id).size != 4 { continue; }
                let now = tree.number(id);
                if now > 0 && *value.get_or_insert(now) == now { found.push((part, id)); }
            }
        }
        found
    }

    fn write(mut self, edits: Vec<Edits>) -> Result<Vec<u8>> {
        let mut changed = Vec::new();
        for ((index, tree), edits) in std::mem::take(&mut self.parts).into_iter().zip(edits) {
            if edits.is_empty() { continue; }
            changed.push((index, tree.finish(edits)?.data));
        }
        if stream::plain(&self.data, &self.game) {
            let data = changed.pop().map_or(self.data, |(_, data)| data);
            return stream::resealed(data);
        }
        stream::rebuilt(&self.data, &self.game, &changed)
    }
}

fn wrong(title: &Title) -> Error {
    Error::new(format!("This is a save of {}: open it with its own editor.", title.name))
}

/// Two games can share a version: the name of the file tells which one it is...
fn other_title(title: &Title, name: &str) -> Option<&'static Title> {
    let of = |title: &Title| title.files.iter().any(|start| start.starts_with("AC") && name.to_uppercase().starts_with(start));
    if of(title) { None } else { TITLES.iter().find(|other| of(other)) }
}

/// ... or its heroes.
fn stranger(save: &Save) -> Option<&'static Title> {
    let numbers = |title: &Title| title.heroes.iter().any(|(number, _)| *number > 255 && if title.era == Era::Bags { bags::has(save, *number) } else { items::has(save, *number) });
    if numbers(save.title) { return None; }
    TITLES.iter().find(|other| other.id != save.title.id && other.version == save.title.version && numbers(other))
}

fn game_start(data: &[u8], game: &stream::Game) -> usize {
    let start = game.start();
    // Shadows and Resynced: the magic comes before the version.
    if data.get(start..start + 4) == Some(&[0xac, 0xdb, 0xfe, 0]) { start + 4 } else { start }
}

/// Only the parts with something to change are read whole.
fn wanted(raw: &[u8]) -> bool {
    let mut at = 26;
    while let Ok(length) = raw.u32(at) {
        if length == 0 { at += 1; continue; }
        let name = raw.u32(at + 4).unwrap_or(0);
        if [PROGRESS, LATER_PROGRESS, MISSIONS[0].0, MISSIONS[1].0, CHALLENGES, PLAY_TIME].contains(&name) { return true; }
        at += 4 + length as usize;
    }
    false
}

// ---- Missions ----

/// (group of a complete game, its missions, those the save has finished)
struct Chapter { side: usize, at: u32, id: u64, missions: Vec<(u32, u64, u64)>, done: usize }

fn finished(save: &Save, history: u32) -> std::collections::HashMap<u64, (Spot, u64)> {
    let Some(list) = save.top(history).and_then(|spot| save.child(spot, GROUPS)) else { return Default::default() };
    let tree = save.tree(list);
    tree.node(list.1).children.iter().filter_map(|group| tree.child(*group, LIST)).flat_map(|list| tree.node(list).children.iter())
        .filter_map(|mission| Some((tree.value(*mission, MISSION)?, ((list.0, *mission), tree.value(*mission, SYNC)?)))).collect()
}

fn chapters(save: &Save) -> Vec<Chapter> {
    let whole = save.title.complete();
    let mut found = Vec::new();
    for (side, (history, _)) in MISSIONS.iter().enumerate() {
        let Some(groups) = whole.root(*history).and_then(|id| whole.child(id, GROUPS)) else { continue };
        if save.top(*history).is_none() { continue; }
        let known = finished(save, *history);
        for group in &whole.node(groups).children {
            let (Some(id), Some(list)) = (whole.value(*group, GROUP), whole.child(*group, LIST)) else { continue };
            let missions: Vec<(u32, u64, u64)> = whole.node(list).children.iter().filter_map(|mission| Some((*mission, whole.value(*mission, MISSION)?, whole.value(*mission, SYNC)?))).collect();
            let done = missions.iter().filter(|(_, id, _)| known.get(id).is_some_and(|(_, sync)| *sync > 0)).count();
            found.push(Chapter { side, at: *group, id, missions, done });
        }
    }
    found
}

fn chapter_key(chapter: &Chapter) -> String {
    format!("{}:{:x}", chapter.side, chapter.id)
}

fn finish_chapter(save: &Save, chapter: &Chapter, edits: &mut [Edits]) {
    let (whole, history) = (save.title.complete(), MISSIONS[chapter.side].0);
    let Some(groups) = save.top(history).and_then(|spot| save.child(spot, GROUPS)) else { return };
    let tree = save.tree(groups);
    let edits = &mut edits[groups.0];
    let known = finished(save, history);
    let mut missing = Vec::new();
    for (at, id, sync) in &chapter.missions {
        match known.get(id) {
            Some((spot, now)) if *now == 0 => { edits.put(tree, spot.1, SYNC, *sync); }
            Some(_) => {}
            None => missing.push(whole.inside(*at).to_vec()),
        }
    }
    let group = tree.node(groups.1).children.iter().copied().find(|group| tree.value(*group, GROUP) == Some(chapter.id));
    match group.and_then(|group| tree.child(group, LIST)) {
        Some(list) => edits.append(tree, list, LIST, &missing),
        None => edits.append(tree, groups.1, whole.node(chapter.at).key, &[whole.inside(chapter.at).to_vec()]),
    }
}

// ---- Challenges ----

/// What the game counts, one step before its end: (place of the count, how many)
fn nearly(save: &Save) -> Vec<(Spot, u64)> {
    let whole = save.title.complete();
    let (Some(goals), Some(list)) = (whole.root(CHALLENGES).and_then(|id| whole.child(id, ENTRIES)), save.top(CHALLENGES).and_then(|spot| save.child(spot, ENTRIES))) else { return Vec::new() };
    let (id, count) = (key("ObjectID"), key("CurrentCount"));
    let goals: std::collections::HashMap<u64, u64> = whole.node(goals).children.iter().filter_map(|entry| Some((whole.value(*entry, id)?, whole.value(*entry, count)?))).collect();
    let tree = save.tree(list);
    tree.node(list.1).children.iter().filter(|entry| tree.value(**entry, key("Completed")) == Some(0)).filter_map(|entry| {
        let goal = *goals.get(&tree.value(*entry, id)?)?;
        (goal > 1 && tree.value(*entry, count)? < goal - 1).then(|| ((list.0, *entry), goal - 1))
    }).collect()
}

// ---- What the page shows ----

/// A number of the hero, in every place where the game keeps it.
struct Number { key: String, label: String, group: &'static str, note: &'static str, highest: i64, float: bool, places: Vec<Spot> }

impl Number {
    fn now(&self, save: &Save) -> i64 {
        let raw = save.tree(self.places[0]).number(self.places[0].1);
        if self.float { f32::from_bits(raw as u32) as i64 } else if save.tree(self.places[0]).node(self.places[0].1).ty == 6 { i64::from(raw as i32) } else { raw as i64 }
    }

    fn shown(&self, save: &Save) -> Value {
        let now = self.now(save);
        let shown = labeled(field(&self.key, now, self.group, now.min(0), self.highest.max(now)), &self.label);
        if self.note.is_empty() { shown } else { noted(shown, self.note) }
    }

    fn set(&self, save: &Save, value: i64, edits: &mut [Edits]) {
        let raw = if self.float { u64::from((value as f32).to_bits()) } else { value as u64 };
        for (part, id) in &self.places { edits[*part].set(&save.parts[*part].1, *id, raw); }
    }
}

/// Something of a complete game that this save can take: (key, name, what is missing).
struct Unlock { key: String, name: String, missing: usize, whole: usize }

struct Hero { at: usize, name: String, spot: Spot }

fn heroes(save: &Save) -> Vec<Hero> {
    match save.title.era { Era::Bags => bags::heroes(save), _ => items::heroes(save) }
}

fn numbers(save: &Save, hero: &Hero) -> Vec<Number> {
    match save.title.era { Era::Bags => bags::numbers(save, hero), _ => items::numbers(save, hero) }
}

fn unlocks(save: &Save, hero: &Hero) -> Vec<Unlock> {
    match save.title.era { Era::Bags => bags::unlocks(save, hero), _ => items::unlocks(save, hero) }
}

fn places_of(name: &str, room: usize, several: bool) -> String {
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let number = stem.trim_start_matches(|letter: char| !letter.is_ascii_digit());
    let count = number.parse::<u32>().unwrap_or(0);
    let lower = stem.to_lowercase();
    for (start, shown) in [("manualsave", "Manual save"), ("autosave", "Autosave"), ("quicksave", "Quick save"), ("episodesave", "Episode save")] {
        if lower.starts_with(start) { return format!("{shown} {count}"); }
    }
    if lower == "memory" || several { return format!("Slot {}", room + 1); }
    format!("Slot {}", stem.chars().last().and_then(|digit| digit.to_digit(10)).map_or(1, |digit| digit + 1))
}

/// The trophies for things to collect: (game, trophy, how the names start, counter of the game, name of one)
const TROPHIES: [(&str, &str, &str, usize, &str); 5] = [
    ("assassins-creed-2", "In Memory of Petruccio", "Feather ", 1, "feather"), ("assassins-creed-brotherhood", "In Memoriam", "Feather ", 1, "feather"),
    ("assassins-creed-brotherhood", "Capture the Flags", "Borgia Flag ", 9, "Borgia flag"), ("assassins-creed-revelations", "Fond Memories", "Data Fragment ", 9, "Animus data fragment"),
    ("assassins-creed-2", "Statuettes of the villa", "Statue Codex", 2, "statuette"),
];

fn sheet(save: &Save, file: &str, room: usize, several: bool, hero: &Hero) -> Value {
    let title = save.title;
    let numbers = numbers(save, hero);
    let mut fields: Vec<Value> = numbers.iter().map(|number| number.shown(save)).collect();
    let time = save.play_time();
    if let Some(first) = time.first() {
        fields.push(labeled(time_field("PlayTime", save.tree(*first).number(first.1) as i64, "Game"), "Play time"));
    }
    let inventory = if title.era == Era::Bags { bags::inventory(save, hero) } else { items::inventory(save, hero) };
    let unlocks = unlocks(save, hero);
    let chapters = chapters(save);
    let nearly = nearly(save);
    let mut panels = Vec::new();
    if !unlocks.is_empty() {
        let lines = unlocks.iter().map(|one| noted(toggle(&one.key, &one.name, one.missing == 0), &if one.missing == 0 { format!("All {} are here.", one.whole) } else { format!("Adds {} of {}.", one.missing, one.whole) })).collect();
        panels.push(panel("unlocks", "From a complete game", lines, "Everything found in a complete game, one kind at a time. What is already here stays."));
    }
    for (side, (_, name)) in MISSIONS.iter().enumerate() {
        let lines: Vec<Value> = chapters.iter().filter(|chapter| chapter.side == side).enumerate().map(|(index, chapter)| {
            let label = if side == 0 { format!("Part {}", index + 1) } else { format!("Set {}", index + 1) };
            noted(toggle(chapter_key(chapter), &label, chapter.done == chapter.missions.len()), &format!("{} of {} missions finished.", chapter.done, chapter.missions.len()))
        }).collect();
        if !lines.is_empty() {
            panels.push(panel(if side == 0 { "story" } else { "side" }, name, lines, "In the order of a complete game. A finished part cannot be undone here: put the backup back instead."));
        }
    }
    let presets = presets(save, hero, &numbers, &unlocks, &chapters, nearly.len(), &inventory);
    let done: usize = chapters.iter().map(|chapter| chapter.done).sum();
    let mut about = Vec::new();
    if let Some(first) = time.first() { about.push(json!(["Play time", hours(save.tree(*first).number(first.1) as i64)])); }
    if !chapters.is_empty() { about.push(json!(["Missions finished", done.to_string()])); }
    let categories: Vec<&str> = title.names().iter().map(|(category, _)| category.as_str()).collect();
    json!({ "id": format!("{file}|{room}|{}", hero.at), "file": file, "name": hero.name, "place": places_of(file, room, several), "fields": fields, "inventory": inventory, "canAdd": categories, "separateCopies": categories.iter().filter(|name| **name != "Resources").collect::<Vec<_>>(),
        "panels": panels, "panelsName": "Missions and collections", "places": [place(BAG, "Inventory", 0)], "groups": [], "presets": presets, "about": about,
        "warnings": if title.id == "immortals-fenyx-rising" { vec!["The save does not name the resources of the game: they are sorted by kind. Fill them all, or look at the numbers you have."] } else { Vec::new() } })
}

fn presets(save: &Save, hero: &Hero, numbers: &[Number], unlocks: &[Unlock], chapters: &[Chapter], nearly: usize, inventory: &[Value]) -> Vec<Value> {
    let mut found = Vec::new();
    let low = |filter: &dyn Fn(&Number) -> Option<i64>| -> Map<String, Value> { numbers.iter().filter_map(|number| filter(number).filter(|most| number.now(save) < *most).map(|most| (number.key.clone(), most.into()))).collect() };
    let mut fields = |id: &str, name: &str, icon: &str, note: &str, values: Map<String, Value>| if !values.is_empty() { found.push(preset(id, name, icon, note, json!({ "fields": values }))); };
    fields("god", "God mode", "shield", "99,999 health, and the ship too when there is one.", low(&|number| match number.group { "Health" if number.key == "ShipLife" => Some(9_999_999), "Health" => Some(HEALTH), _ => None }));
    fields("money", "All the money", "soul", "99,999,999 of it, and of what else buys things.", low(&|number| (number.group == "Money").then_some(99_999_999)));
    fields("supplies", "Full pockets", "bag", "999 of each weapon, bomb and material you can count.", low(&|number| (number.group == "Supplies").then_some(999)));
    fields("points", "Skill points", "star", "999 points to spend.", low(&|number| (number.group == "Points").then_some(999)));
    // Without a name, only what is clearly a material: a weapon in 9,999 copies would fill the bag,
    // and the game stops some things at 99.
    let most = |item: &Value| match (item["category"].text(), item["quantity"].as_i64().unwrap_or(0)) { ("Resources", _) => 999_999, (items::NAMELESS, 50..=98 | 100..) => 9_999, _ => 0 };
    let stacks: Map<String, Value> = inventory.iter().filter(|item| item["editable"] == true && item["quantity"].as_i64() < Some(most(item))).map(|item| (item["ref"].string(), most(item).into())).collect();
    if !stacks.is_empty() {
        found.push(preset("stacks", "Fill every resource", "bag", "999,999 of the money and the materials you have, and 9,999 of the others you carry by dozens.", json!({ "quantities": stacks })));
    }
    for one in unlocks.iter().filter(|one| one.missing > 0) {
        let (icon, name, note) = match one.key.as_str() {
            "skills" => ("star", "Every skill".to_string(), "Every skill of a complete game.".to_string()),
            _ => ("sword", format!("Unlock: {}", one.name.to_lowercase()), format!("Adds the {} that are missing.", one.missing)),
        };
        found.push(preset(&format!("unlock-{}", one.key), &name, icon, &note, json!({ "panels": { "unlocks": { &one.key: 1 } } })));
    }
    for (side, id, name) in [(0, "story", "Finish the main story"), (1, "side", "Finish the side missions")] {
        let left: Map<String, Value> = chapters.iter().filter(|chapter| chapter.side == side && chapter.done < chapter.missions.len()).map(|chapter| (chapter_key(chapter), 1.into())).collect();
        if !left.is_empty() {
            let count: usize = chapters.iter().filter(|chapter| chapter.side == side).map(|chapter| chapter.missions.len() - chapter.done).sum();
            found.push(preset(id, name, "map", &format!("Marks {count} missions as finished, as in a complete game. Keep your backup: the world itself is not changed."), json!({ "panels": { id: left } })));
        }
    }
    let catalog = save.title.names();
    for (_, name, start, _, one) in TROPHIES.iter().filter(|(game, ..)| *game == save.title.id) {
        let owned = bags::owned(save, hero);
        let missing: Vec<(&String, &(u64, String))> = catalog.iter().flat_map(|(category, rows)| rows.iter().map(move |row| (category, row))).filter(|(_, (id, name))| name.starts_with(start) && !owned.contains(id)).collect();
        if missing.len() > 1 {
            let add: Vec<Value> = missing[1..].iter().map(|(category, (id, name))| json!({ "id": format!("{id:x}"), "name": name, "category": category, "copies": 1 })).collect();
            found.push(preset(&format!("trophy-{}", name.to_lowercase().replace(' ', "-")), name, "trophy", &format!("Adds every {one} but one: pick up the last one in the game and the trophy comes."), json!({ "add": add })));
        }
    }
    if nearly > 0 {
        found.push(preset("trophy-challenges", "Challenges and trophies that count", "trophy", &format!("{nearly} counters of the game, one step before their end: do each thing once more and it is done."), json!({ "panels": { "challenges": { "all": 1 } } })));
    }
    found
}

pub fn inspect(title: &'static Title, path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in games_in(path)? {
        let name = files::name_of(&file);
        let data = files::read(&file)?;
        let games = match stream::games(&data) { Ok(games) => games, Err(error) => { failed.get_or_insert(error); continue } };
        let several = games.len() > 1;
        for game in games {
            let room = game.room_number();
            if let Some(other) = other_title(title, &name) { failed.get_or_insert_with(|| wrong(other)); continue; }
            let save = match Save::read(title, &data, game) { Ok(save) => save, Err(error) => { failed.get_or_insert(error); continue } };
            if let Some(other) = stranger(&save) { failed.get_or_insert_with(|| wrong(other)); continue; }
            for hero in heroes(&save) { characters.push(sheet(&save, &name, room, several, &hero)); }
        }
    }
    if characters.is_empty() {
        return Err(failed.unwrap_or_else(|| Error::new("This save has no hero yet: play a little and save first.")));
    }
    Ok(json!({ "editor": title.id, "characters": characters }))
}

// ---- Changes ----

/// Number written in the page: "5f12e5763".
fn number_id(value: &Value) -> Result<u64> {
    u64::from_str_radix(value.text(), 16).map_err(|_| Error::new(format!("Unknown item {}.", value.string())))
}

pub fn apply(title: &'static Title, path: &Path, changes: &Value) -> Result {
    let wanted = changes.key("character").text();
    let mut parts = wanted.split('|');
    let (file, room, hero) = (parts.next().unwrap_or(""), parts.next().and_then(|room| room.parse::<usize>().ok()), parts.next().and_then(|hero| hero.parse::<usize>().ok()));
    let file = games_in(path)?.into_iter().find(|found| files::name_of(found) == file).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))?;
    let data = files::read(&file)?;
    let game = stream::games(&data)?.into_iter().find(|game| Some(game.room_number()) == room).ok_or_else(|| Error::new("This slot is no longer in the save."))?;
    let save = Save::read(title, &data, game)?;
    let hero = heroes(&save).into_iter().find(|one| Some(one.at) == hero).ok_or_else(|| Error::new("This hero is no longer in the save."))?;
    let mut edits: Vec<Edits> = save.parts.iter().map(|_| Edits::default()).collect();
    let mut done = Vec::new();
    change_fields(&save, &hero, changes, &mut edits, &mut done)?;
    let panels = changes.key("panels");
    let (mut story, mut asked) = (chapters(&save), HashSet::new());
    for (panel, side) in [("story", 0), ("side", 1)] {
        for (id, value) in each(panels, panel) {
            let Some(chapter) = story.iter_mut().find(|chapter| chapter.side == side && chapter_key(chapter) == id) else { bail!("Unknown part {id}.") };
            let left = chapter.missions.len() - chapter.done;
            if !on(value) && left == 0 { bail!("A finished part of the story cannot be undone here: put the backup back instead."); }
            if on(value) && left > 0 && asked.insert((side, chapter.id)) {
                finish_chapter(&save, chapter, &mut edits);
                done.push(format!("{}: {left} missions finished", MISSIONS[side].1));
            }
        }
    }
    if each(panels, "challenges").any(|(_, value)| on(value)) {
        let nearly = nearly(&save);
        for (spot, count) in &nearly {
            let tree = save.tree(*spot);
            edits[spot.0].put(tree, spot.1, key("CurrentCount"), *count);
            edits[spot.0].put(tree, spot.1, key("Inactive"), 0);
        }
        done.push(format!("{} counters one step before their end", nearly.len()));
    }
    let wanted: Vec<&str> = each(panels, "unlocks").filter(|(_, value)| on(value)).map(|(id, _)| id).collect();
    if save.title.era == Era::Bags { bags::change(&save, &hero, changes, &wanted, &mut edits, &mut done)?; } else { items::change(&save, &hero, changes, &wanted, &mut edits, &mut done)?; }
    let count = save.parts.len();
    let data = save.write(edits)?;
    // The edited save must open again, in the same parts.
    let again = stream::games(&data)?.into_iter().find(|game| Some(game.room_number()) == room).ok_or_else(|| Error::new("The edited save could not be checked: nothing was written."))?;
    if Save::read(title, &data, again)?.parts.len() != count { bail!("The edited save could not be checked: nothing was written."); }
    write(&file, &data)?;
    let mut written = vec![files::name_of(&file)];
    for copy in copies_of(&file) {
        write(&copy, &data)?;
        written.push(files::name_of(&copy));
    }
    Ok(json!({ "written": written, "changes": done }))
}

fn change_fields(save: &Save, hero: &Hero, changes: &Value, edits: &mut [Edits], done: &mut Vec<String>) -> Result<()> {
    let known = numbers(save, hero);
    for (name, value) in each(changes, "fields") {
        if name == "PlayTime" {
            let seconds = clamp(value, 0, LONGEST, "Play time")?;
            for (part, id) in save.play_time() { edits[part].set(&save.parts[part].1, id, seconds as u64); }
            done.push(format!("Play time = {}", hours(seconds)));
            continue;
        }
        let Some(number) = known.iter().find(|number| number.key == name) else { bail!("Unknown value {name}.") };
        let now = number.now(save);
        let value = clamp(value, now.min(0), number.highest.max(now), &number.label)?;
        number.set(save, value, edits);
        done.push(format!("{} = {value}", number.label));
    }
    Ok(())
}

pub fn catalog(title: &'static Title) -> Value {
    Value::Object(title.names().iter().map(|(category, rows)| (category.clone(), rows.iter().map(|(id, name)| offer(format!("{id:x}"), name, 0, false)).collect())).collect())
}

#[cfg(test)]
mod tests {
    use super::tree::{leaf, object};
    use super::*;

    /// What stands before the first item of a container.
    fn part(items: Vec<u8>) -> Vec<u8> {
        let mut data = vec![0; 14];
        data.extend(key("Game").to_le_bytes());
        data.extend((items.len() as u32 + 8).to_le_bytes());
        data.extend((items.len() as u32).to_le_bytes());
        data.extend(items);
        data.extend([0; 4]);
        data
    }

    /// A save made here, of a hero who has just begun: one mission, one thing
    /// of each kind. No save of a player is kept with the sources.
    fn beginner(title: &'static Title) -> Vec<u8> {
        let whole = title.complete();
        let mut edits = Edits::default();
        let mut left: Vec<u32> = whole.roots.iter().copied().filter(|root| whole.node(*root).key != CHALLENGES).collect();
        while let Some(id) = left.pop() {
            let node = whole.node(id);
            let name = node.key;
            let owned = [key("ItemList"), key("Items"), GROUPS].contains(&name) || (name == key("Data") && node.kind == Kind::Array);
            if owned || node.kind == Kind::Packed && node.size == 8 { edits.shorten(whole, id, 1); } else { left.extend(&node.children); }
        }
        let copy = Tree::read(whole.data.clone(), 26, title.first).finish(edits).unwrap();
        let progress: Vec<u8> = copy.roots.iter().filter(|root| [key("PlayerCharacterData"), key("ProgressionCharacterData"), key("CharacterData"), key("GainedInventoryItems")].contains(&copy.node(**root).key)).flat_map(|root| copy.data[copy.node(*root).at..copy.node(*root).to].to_vec()).collect();
        let mut items = leaf(PLAY_TIME, 7, &60u32.to_le_bytes());
        for (history, _) in MISSIONS {
            if let Some(id) = copy.root(history) { items.extend(&copy.data[copy.node(id).at..copy.node(id).to]); }
        }
        items.extend(object(if title.era == Era::Bags { PROGRESS } else { LATER_PROGRESS }, &progress));
        if title.first && *title.version.start() == 17 {
            // The first game is one block, with its own start.
            let mut data = vec![0; 4];
            data.extend(17u32.to_le_bytes());
            data.extend([0xac, 0xdb, 0xfe, 0]);
            data.resize(44, 0);
            data.extend(items);
            return stream::resealed(data).unwrap();
        }
        stream::tests::file(&[part(leaf(PLAY_TIME, 7, &60u32.to_le_bytes())), part(items)], *title.version.start())
    }

    struct Folder(PathBuf);
    impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn a_beginner_gets_everything_of_a_complete_game() {
        // Nothing of a hero of III is kept with the app: only its missions.
        for title in TITLES.iter().filter(|title| title.id != "assassins-creed-3") {
            let folder = Folder(std::env::temp_dir().join(format!("gte-{}-{}", title.id, std::process::id())));
            std::fs::create_dir_all(&folder.0).unwrap();
            let name = title.files.first().map_or("memory.dat".to_string(), |start| if start.len() == 3 { format!("{start}0.SAV") } else { format!("{start}01.sav") });
            std::fs::write(folder.0.join(&name), beginner(title)).unwrap();
            let sheet = || inspect(title, &folder.0).unwrap_or_else(|error| panic!("{}: {error}", title.id))["characters"][0].clone();
            let before = sheet();
            assert_eq!(before["name"], title.heroes[0].1, "{}", title.id);
            let presets: Vec<Value> = crate::js::list(&before["presets"]).to_vec();
            assert!(presets.iter().any(|preset| preset["id"].text().starts_with("unlock-")), "{}", title.id);
            // Every change at once, then one at a time: nothing is left to do.
            for preset in &presets {
                if !sheet()["presets"].as_array().unwrap().iter().any(|now| now["id"] == preset["id"]) { continue; }
                let mut changes = preset["changes"].clone();
                changes["character"] = before["id"].clone();
                apply(title, &folder.0, &changes).unwrap_or_else(|error| panic!("{} {}: {error}", title.id, preset["id"]));
                let left: Vec<String> = crate::js::list(&sheet()["presets"]).iter().map(|preset| preset["id"].string()).collect();
                assert!(!left.contains(&preset["id"].string()), "{} {} is still there", title.id, preset["id"]);
            }
            let after = sheet();
            for panel in crate::js::list(&after["panels"]) {
                assert!(crate::js::list(&panel["entries"]).iter().all(|entry| entry["value"] == 1), "{} {}", title.id, panel["id"]);
            }
        }
    }

    #[test]
    fn a_save_of_another_game_is_refused() {
        let folder = Folder(std::env::temp_dir().join(format!("gte-ac-other-{}", std::process::id())));
        std::fs::create_dir_all(&folder.0).unwrap();
        std::fs::write(folder.0.join("ManualSave01.sav"), beginner(title("assassins-creed-valhalla").unwrap())).unwrap();
        for other in ["assassins-creed-mirage", "assassins-creed-odyssey"] {
            assert!(inspect(title(other).unwrap(), &folder.0).unwrap_err().to_string().contains("Valhalla"));
        }
    }

    #[test]
    fn the_files_of_a_save() {
        assert!(["AC20.SAV", "ACB1.SAV", "AC62.SAV", "BK0.SAV", "AC62.BCK", "ManualSave01.sav", "AutoSave10.sav"].iter().all(|name| is_save(name)));
        assert!(["OPTIONS.SAV", "ACLAUNCHER.SAV", "AC2OPTIONS.SAV", "AccountSave01.sav", "Options.sav", "ACBOPTIONS.SAV"].iter().all(|name| !is_save(name)));
        assert_eq!((places_of("AC35.SAV", 0, false), places_of("ManualSave04.sav", 0, false), places_of("memory.dat", 1, true)), ("Slot 6".into(), "Manual save 4".into(), "Slot 2".into()));
    }
}
