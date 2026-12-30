//! The Witcher 3: Wild Hunt, with Hearts of Stone and Blood and Wine: every
//! edition writes the same save (Manual.….sav, AutoSave.0.sav; PC ManualSave_….sav).
//!
//! The format is read by `engine` (awarebayes, MIT or Apache-2.0). Around it: the
//! items by the names the game itself keeps in the save (items.json, taken from
//! the name tables of real saves), and the Gwent collection (gwent.json).
mod cheats;
mod engine;

use super::common::*;
use super::resident_evil_classics::finish;
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use engine::character::{self, ItemForm, NewItem, Points, RecordSpan, Stream};
use engine::container::Container;
use engine::document::Document;
use engine::token::{Block, Kind, Node, Value as Held};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const STACK: i64 = 9999;
/// The highest level of the game's own table, New Game+ included.
const LEVEL: i64 = 100;
/// Uses of a potion, an oil or a bomb: found on real saves, and played with.
const USES: u32 = 99;
const EQUIPPED: u16 = 0x20;
const QUEST: u16 = 0x800;
const WIDE: u16 = 0x2000;
const RECIPES: &str = "Recipes and diagrams";

impl From<engine::error::Error> for Error {
    fn from(error: engine::error::Error) -> Self { Error::new(format!("This save of The Witcher 3 could not be read: {error}.")) }
}

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".sav") && ["manual", "autosave", "quicksave", "checkpoint"].iter().any(|start| name.starts_with(start))
}

fn save_files(path: &Path) -> Result<Vec<PathBuf>> {
    if files::is_file(path) { return Ok(vec![path.into()]) }
    if !path.is_dir() { bail!("{} does not exist.", path.display()) }
    let found: Vec<PathBuf> = files::entries(path)?.into_iter().filter(|entry| entry.file && is_save(&entry.name)).map(|entry| entry.path).collect();
    if found.is_empty() { bail!("No Manual….sav or AutoSave….sav here: choose the decrypted save of the game.") }
    Ok(found)
}

// ── The items the editor can add ──

struct Known { name: &'static str, category: &'static str, kind: &'static str, number: u32 }

fn known() -> &'static [Known] {
    static LIST: OnceLock<Vec<Known>> = OnceLock::new();
    LIST.get_or_init(|| {
        static TABLE: OnceLock<Table> = OnceLock::new();
        TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/witcher-3/items.json"))).rows()
            .flat_map(|(category, rows)| rows.iter().map(move |row| Known { name: row[0].text(), category, kind: row[1].text(), number: number(row, 2) })).collect()
    })
}

fn known_as(name: &str) -> Option<&'static Known> {
    known().iter().find(|item| item.name == name)
}

impl Known {
    /// Weapons and armour are one record each.
    fn single(&self) -> bool { matches!(self.kind, "w" | "a") }

    /// One is enough.
    fn once(&self) -> bool { matches!(self.kind, "h" | "p") || self.category == "Crossbows" }

    fn form(&self) -> ItemForm {
        match self.kind {
            "w" | "a" => ItemForm::Gear { weapon: self.kind == "w", durability: 100.0, slots: self.number as u8 },
            "c" => ItemForm::Charged { charges: self.number },
            "d" => ItemForm::Other { flags: 0x000b, charges: Some(1) },
            "r" => ItemForm::Other { flags: 0x0007, charges: None },
            "p" => ItemForm::Other { flags: 0x100f, charges: None },
            "h" => ItemForm::Other { flags: 0x0008, charges: None },
            _ => ItemForm::Stack,
        }
    }
}

const SCHOOLS: [(&str, &str); 7] = [("Red Wolf", "Manticore"), ("Bear", "Ursine"), ("Gryphon", "Griffin"), ("Lynx", "Feline"), ("Wolf", "Wolven"), ("EP1 Viper", "New Viper"), ("Viper", "Viper")];
const GRADES: [&str; 5] = ["", " (enhanced)", " (superior)", " (mastercrafted)", " (grandmaster)"];

/// "mh107_fiend_dung", "sq701_geralt_boots": the number of the quest, then the item.
fn after_quest(name: &str) -> Option<&str> {
    let (code, rest) = name.strip_prefix("item_name_").unwrap_or(name).split_once(['_', ' '])?;
    let digits = code.trim_start_matches(|letter: char| letter.is_ascii_lowercase());
    let known = code.len() > digits.len() && digits.len() >= 3 && digits.bytes().all(|byte| byte.is_ascii_digit());
    if known { Some(rest) } else { ["cg_", "lore_", "ngu_"].iter().find_map(|start| name.strip_prefix(start)) }
}

/// The name the game shows, or close to it, from the name in its files.
fn shown(name: &str) -> String {
    if let Some(rest) = name.strip_prefix("NGP ") { return format!("{} (New Game+)", shown(rest)) }
    let name = after_quest(name).or_else(|| name.strip_prefix("Loot_")).or_else(|| name.strip_prefix("W_")).unwrap_or(name);
    let number = name.rsplit_once(' ').and_then(|(start, end)| Some((start, end.parse::<usize>().ok()?)));
    for (school, title) in SCHOOLS {
        let Some(rest) = name.strip_prefix(school).and_then(|rest| rest.strip_prefix(' ')) else { continue };
        let (piece, grade) = match rest.rsplit_once(' ').and_then(|(piece, grade)| Some((piece, grade.parse::<usize>().ok()?))) {
            Some((piece @ ("Boots" | "Gloves" | "Pants"), grade)) => (piece, grade.wrapping_sub(1)),
            Some(found) => found,
            None => (rest, 0),
        };
        let piece = match piece { "School silver sword" => "silver sword", "School steel sword" => "steel sword", "School Crossbow" => "crossbow", "Armor" => "armor", "Boots" => "boots", "Gloves" => "gauntlets", "Pants" => "trousers", _ => continue };
        if let Some(grade) = GRADES.get(grade) { return format!("{title} {piece}{grade}") }
    }
    if let Some((start, tier)) = number {
        let tiers = ["", "", " (enhanced)", " (superior)"];
        if start == "Mutagen" { return format!("Mutagen decoction {tier}") }
        if let (Some(tier), Some(item)) = (tiers.get(tier).filter(|_| tier > 0), known_as(name)) {
            if item.kind == "c" { return format!("{}{tier}", start.replace("Magicals", "Elementa").replace("Devils", "Devil's").replace("Dragons", "Dragon's").replace("Raffards", "Raffard's")) }
        }
    }
    let name = name.strip_prefix("DLC1 ").or_else(|| name.strip_prefix("DLC5 ")).or_else(|| name.strip_prefix("DLC14 ")).or_else(|| name.strip_prefix("EP1 ")).unwrap_or(name);
    let name = name.strip_suffix(" EP2").unwrap_or(name).replace('_', " ");
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

// ── One save ──

struct Save { container: Container, document: Document }

struct Line { index: usize, name: String, record: RecordSpan }

impl Save {
    fn open(path: &Path) -> Result<Self> {
        Self::from(&files::read(path)?)
    }

    fn from(data: &[u8]) -> Result<Self> {
        let container = Container::read(data)?;
        let document = Document::parse(&container.payload, container.data_start)?;
        Ok(Self { container, document })
    }

    fn bytes(mut self) -> Result<Vec<u8>> {
        self.container.payload = self.document.to_bytes();
        Ok(self.container.write()?)
    }

    fn lines(&self) -> Result<Vec<Line>> {
        let stream = character::player_stream(&self.document)?;
        let (_, records) = character::parse_records(&stream.tail, stream.version)?;
        Ok(records.into_iter().enumerate().map(|(index, record)| Line { index, name: self.document.name(record.name).unwrap_or("?").to_owned(), record }).collect())
    }
}

/// Where the extras of a record start, and how many there are: name, number, 2.
fn extras(tail: &[u8], record: &RecordSpan) -> Result<(usize, usize)> {
    let at = record.qty_at + if record.qty_wide { 4 } else { 2 } + 4;
    Ok((at + 1, usize::from(tail.byte(at)?)))
}

/// Where the uses left of a potion are.
fn uses_at(document: &Document, tail: &[u8], record: &RecordSpan) -> Result<Option<usize>> {
    let (start, count) = extras(tail, record)?;
    for line in 0..count {
        if document.name(tail.u16(start + line * 7)?) == Some("ammo_current") { return Ok(Some(start + line * 7 + 2)) }
    }
    Ok(None)
}

fn category(line: &Line) -> &'static str {
    if line.record.flags & QUEST != 0 { return "Quest items" }
    if let Some(item) = known_as(&line.name) { return item.category }
    let name = line.name.to_lowercase();
    match name.as_str() {
        "crowns" | "orens" | "florens" => "Money",
        _ if name.contains("schematic") || name.starts_with("recipe") => RECIPES,
        _ if name.contains("horse") || name.contains("saddle") => "Horse gear",
        _ if name.starts_with("gwint") => "Gwent cards",
        _ if line.record.durability >= 0.0 => if line.record.flags & 2 == 0 { "Weapons" } else { "Armour" },
        _ if name.contains("scabbard") || name.contains("hairstyle") || ["body ", "head ", "head_", "geralt ", "fists", "underwear"].iter().any(|start| name.starts_with(start)) => "Appearance",
        _ if name.contains("crossbow") => "Crossbows",
        _ if name.contains("mutagen") => "Mutagens",
        "preview hair" => "Appearance",
        _ if name.ends_with("_trophy") => "Trophies",
        _ if after_quest(&line.name).is_some() || name == "note" => "Letters and quest finds",
        _ => "Other",
    }
}

fn items(lines: &[Line]) -> Vec<Value> {
    lines.iter().filter(|line| !matches!(category(line), "Money" | "Appearance")).map(|line| {
        let (record, gear, quest) = (&line.record, line.record.durability >= 0.0, line.record.flags & QUEST != 0);
        let equipped = record.flags & EQUIPPED != 0;
        let single = gear || quest || matches!(category(line), "Horse gear" | "Crossbows" | "Trophies" | "Letters and quest finds" | RECIPES);
        let note = if quest { "Quest item" } else if equipped { "Equipped" } else if gear && record.durability < 100.0 { "Worn out" } else { "" };
        json!({ "ref": line.index.to_string(), "id": line.name, "name": shown(&line.name), "category": category(line), "quantity": record.quantity, "max": STACK.max(record.quantity.into()), "editable": !single, "stack": !single, "worn": equipped, "removable": !equipped && !quest, "movable": false, "replaceable": false, "note": note })
    }).collect()
}

// ── Gwent ──

fn gwent_table() -> &'static Value {
    static TABLE: OnceLock<Value> = OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/witcher-3/gwent.json")).expect("the list of the Gwent cards is valid"))
}

fn block<'a>(document: &Document, node: &'a Node) -> Option<(String, &'a Block)> {
    match &node.kind { Kind::Block(block) => Some((document.name(block.name)?.to_owned(), block)), _ => None }
}

fn held(document: &Document, block: &Block, name: &str) -> Option<i64> {
    block.children.iter().find_map(|child| match &child.kind {
        Kind::Var(var) if document.name(var.name) == Some(name) => match var.value { Held::I32(value) => Some(value.into()), Held::U32(value) => Some(value.into()), Held::Bool(value) => Some(value.into()), _ => None },
        _ => None,
    })
}

/// (block of the save, block of one card, the cards of the whole game: [number, copies])
fn collections() -> [(&'static str, &'static str, Vec<(i64, i64)>); 2] {
    let pairs = |name: &str| crate::js::list(&gwent_table()[name]).iter().map(|row| (row[0].as_i64().or(row.as_i64()).unwrap_or(0), row[1].as_i64().unwrap_or(1).min(3))).collect();
    [("SBCollectionCardSize", "SBCollectionCard", pairs("cards")), ("SBLeaderCollectionCardSize", "SBLeaderCollectionCard", pairs("leaders"))]
}

/// (cards still missing, decks still locked); nothing when the save has no Gwent yet.
fn gwent(document: &Document) -> Option<(usize, usize)> {
    let manager = document.top_nodes().filter_map(|node| block(document, node)).find(|(name, _)| name == "CR4GwintManager")?.1;
    let (mut missing, mut locked) = (0, 0);
    for (list, _, cards) in collections() {
        let owned: Vec<i64> = manager.children.iter().filter_map(|node| block(document, node)).filter(|(name, _)| name == list).flat_map(|(_, list)| &list.children)
            .filter_map(|node| held(document, block(document, node)?.1, "cardIndex")).collect();
        if owned.is_empty() { return None }
        missing += cards.iter().filter(|(card, _)| !owned.contains(card)).count();
    }
    for (name, decks) in manager.children.iter().filter_map(|node| block(document, node)) {
        if name == "GwintDecks" { locked = decks.children.iter().filter_map(|node| held(document, block(document, node)?.1, "DeckUnlocked")).filter(|open| *open == 0).count() }
    }
    Some((missing, locked))
}

/// Puts the missing cards in the collection, or unlocks the decks.
fn change_gwent(document: &mut Document, cards: bool, decks: bool) -> Result<usize> {
    let names = ["CR4GwintManager", "GwintDecks", "DeckUnlocked", "cardIndex", "numCopies", "Size"].map(|name| document.name_index(name).unwrap_or(0));
    let wanted = collections().map(|(list, card, all)| (document.name_index(list).unwrap_or(0), document.name_index(card).unwrap_or(0), all));
    let mut changed = 0;
    let set = |block: &mut Block, name: u16, value: Held| for child in &mut block.children {
        if let Kind::Var(var) = &mut child.kind { if var.name == name { var.value = value.clone() } }
    };
    for node in document.top_nodes_mut() {
        let Kind::Block(manager) = &mut node.kind else { continue };
        if manager.name != names[0] { continue }
        for child in &mut manager.children {
            let Kind::Block(list) = &mut child.kind else { continue };
            if decks && list.name == names[1] {
                for deck in &mut list.children {
                    if let Kind::Block(deck) = &mut deck.kind { set(deck, names[2], Held::Bool(true)) }
                }
            }
            let Some((_, card, all)) = wanted.iter().find(|(name, ..)| cards && *name == list.name) else { continue };
            let index = |node: &Node| match &node.kind {
                Kind::Block(block) if block.name == *card => block.children.iter().find_map(|child| match &child.kind { Kind::Var(var) if var.name == names[3] => match var.value { Held::I32(value) => Some(i64::from(value)), _ => None }, _ => None }),
                _ => None,
            };
            let owned: Vec<i64> = list.children.iter().filter_map(index).collect();
            let Some(model) = list.children.iter().rfind(|node| index(node).is_some()).cloned() else { continue };
            for (number, copies) in all.iter().filter(|(number, _)| !owned.contains(number)) {
                let mut new = model.clone();
                if let Kind::Block(block) = &mut new.kind {
                    set(block, names[3], Held::I32(*number as i32));
                    set(block, names[4], Held::I32(*copies as i32));
                }
                list.children.push(new);
                changed += 1;
            }
            let count = list.children.iter().filter(|node| index(node).is_some()).count() as u32;
            set(list, names[5], Held::U32(count));
        }
    }
    document.renumber_post_order();
    document.rebase()?;
    Ok(changed)
}

// ── What the page shows ──

fn sheet(path: &Path, save: &Save) -> Result<Value> {
    let read = character::read(&save.document)?;
    let lines = save.lines()?;
    let (level, highest) = (i64::from(read.level.level), i64::from(read.level.last_custom_level).min(LEVEL));
    let crowns = i64::from(read.crowns().unwrap_or(0));
    let mut fields = vec![
        if level > highest { merge(&noted(field("Level", level, "Geralt", 1, level), "Above the table of the game: only the game can change it."), json!({ "editable": false })) }
        else { noted(field("Level", level, "Geralt", 1, highest), "The experience, the skill points and the vitality of each level come with it.") },
        noted(labeled(field("SkillPoints", read.level.skill.free, "Geralt", 0, 999), "Skill points to spend"), &format!("{} are already spent.", read.level.skill.used)),
    ];
    if read.crowns().is_some() { fields.push(field("Crowns", crowns, "Money", 0, MOST)) }
    let items = items(&lines);
    let stream = character::player_stream(&save.document)?;
    let worn = lines.iter().filter(|line| (0.0..100.0).contains(&line.record.durability)).count();
    let mut potions = 0;
    for line in &lines {
        if let Some(at) = uses_at(&save.document, &stream.tail, &line.record)? { if stream.tail.u32(at)? < USES { potions += 1 } }
    }
    let care = vec![
        noted(toggle("repair", "Repair every weapon and armour", worn == 0), &if worn == 0 { "Everything is in perfect condition.".into() } else { format!("{worn} to repair.") }),
        noted(toggle("refill", "99 uses for every potion, oil, bomb and decoction", potions == 0), &if potions == 0 { "Everything is full.".into() } else { format!("{potions} to fill.") }),
    ];
    let mut panels: Vec<Value> = cheats::shown(&save.document).into_iter().collect();
    panels.push(panel("care", "Equipment", care, ""));
    let mut trophies = Map::new();
    if let Some((missing, locked)) = gwent(&save.document) {
        panels.push(panel("gwent", "Gwent", vec![
            noted(toggle("cards", "The whole Gwent collection", missing == 0), &if missing == 0 { "Every card is there.".into() } else { format!("{missing} cards missing, Skellige deck included.") }),
            noted(toggle("decks", "Every deck unlocked", locked == 0), &if locked == 0 { "All five decks are open.".into() } else { format!("{locked} locked.") }),
        ], "The deck of Skellige needs Blood and Wine."));
        if missing > 0 { trophies.insert("cards".into(), 1.into()); }
        if locked > 0 { trophies.insert("decks".into(), 1.into()); }
    }
    let mut presets = Vec::new();
    let off = |some: &[&str]| -> Map<String, Value> { cheats::read(&save.document).into_iter().filter(|(key, on)| !on && some.contains(key)).map(|(key, _)| (key.into(), 1.into())).collect() };
    for (id, title, icon, note, keys) in [
        ("god", "God mode", "heart", "Geralt cannot be hurt, and his stamina never runs out.", &["god", "stamina"][..]),
        ("horse", "Roach never gets tired", "level", "Gallop for as long as you like.", &["horse"]),
        ("ammo", "Infinite bombs and bolts", "ammo", "Every bomb and every crossbow bolt.", &["bombs", "bolts"]),
    ] {
        let missing = off(keys);
        if !missing.is_empty() { presets.push(preset(id, title, icon, note, json!({ "panels": { "cheats": missing } }))) }
    }
    if crowns < 1_000_000 && read.crowns().is_some() { presets.push(preset("money", "1,000,000 crowns", "soul", "Enough for the grandmaster gear, the runewright and Corvo Bianco.", json!({ "fields": { "Crowns": 1_000_000 } }))) }
    let ready: Map<String, Value> = [("repair", worn), ("refill", potions)].into_iter().filter(|(_, left)| *left > 0).map(|(key, _)| (key.into(), 1.into())).collect();
    if !ready.is_empty() { presets.push(preset("ready", "Ready for a fight", "heart", "Repairs everything and gives 99 uses to every potion, oil, bomb and decoction.", json!({ "panels": { "care": ready } }))) }
    if read.level.skill.free < 100 { presets.push(preset("skills", "100 skill points", "star", "To spend in the game, on the skills you want.", json!({ "fields": { "SkillPoints": 100 } }))) }
    if !trophies.is_empty() { presets.push(preset("gwent", "Trophy: Collect 'em All", "trophy", "Every Gwent card. The game gives the trophy the next time you win or buy a card.", json!({ "panels": { "gwent": trophies } }))) }
    let brews: Vec<Value> = known().iter().enumerate().filter(|(_, item)| matches!(item.kind, "c" | "d") && (item.kind == "d" || item.name.ends_with(" 3")) && !lines.iter().any(|line| line.name == item.name))
        .map(|(index, item)| json!({ "id": index, "name": shown(item.name), "category": item.category, "quantity": 1 })).collect();
    if !brews.is_empty() { presets.push(preset("brews", "Every superior potion, oil and bomb", "potion", "Adds the ones you do not have, decoctions included.", json!({ "add": brews }))) }
    let recipes: Vec<Value> = known().iter().enumerate().filter(|(_, item)| item.name.starts_with("Recipe for") && !lines.iter().any(|line| line.name == item.name))
        .map(|(index, item)| json!({ "id": index, "name": shown(item.name), "category": item.category, "quantity": 1 })).collect();
    if !recipes.is_empty() { presets.push(preset("recipes", "Every alchemy recipe", "book", "Adds the ones you do not have in the bag. Read them in the game.", json!({ "add": recipes }))) }
    let name = files::name_of(path);
    let kind = if name.to_lowercase().starts_with("auto") { "Autosave" } else if name.to_lowercase().starts_with("quick") { "Quick save" } else if name.to_lowercase().starts_with("check") { "Checkpoint" } else { "Manual save" };
    let singles: Vec<&str> = known().iter().filter(|item| item.single()).map(|item| item.category).fold(Vec::new(), |mut found, category| { if !found.contains(&category) { found.push(category) } found });
    Ok(json!({ "id": name, "file": name, "panelsName": "Cheats and gear", "name": "Geralt", "place": kind, "level": level, "fields": fields, "inventory": items, "canAdd": categories(), "separateCopies": singles, "panels": panels, "places": [], "groups": [], "presets": presets, "warnings": [],
        "about": [["Save", kind], ["Level", level.to_string()], ["Items", items.len().to_string()]] }))
}

fn categories() -> Vec<&'static str> {
    known().iter().map(|item| item.category).fold(Vec::new(), |mut found, category| { if found.last() != Some(&category) { found.push(category) } found })
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failure) = (Vec::new(), None);
    for file in save_files(path)? {
        match Save::open(&file).and_then(|save| sheet(&file, &save)) {
            Ok(character) => characters.push(character),
            Err(error) => { failure.get_or_insert(error); }
        }
    }
    if characters.is_empty() { return Err(failure.unwrap_or_else(|| Error::new("No save of The Witcher 3 here."))) }
    Ok(json!({ "editor": "witcher-3", "characters": characters }))
}

pub fn catalog() -> Value {
    let mut found = Map::new();
    for category in categories() {
        found.insert(category.into(), known().iter().enumerate().filter(|(_, item)| item.category == category).map(|(index, item)| offer(index, &shown(item.name), 0, false)).collect());
    }
    found.into()
}

// ── Changes ──

fn put_quantity(tail: &mut Vec<u8>, record: &RecordSpan, quantity: u32) -> Result<()> {
    if record.qty_wide { return tail.set(record.qty_at, &quantity.to_le_bytes()) }
    if let Ok(quantity) = u16::try_from(quantity) { return tail.set(record.qty_at, &quantity.to_le_bytes()) }
    tail.set(record.start + 4, &(record.flags | WIDE).to_le_bytes())?;
    tail.splice(record.qty_at..record.qty_at + 2, quantity.to_le_bytes());
    Ok(())
}

fn records(stream: &Stream) -> Result<Vec<RecordSpan>> {
    Ok(character::parse_records(&stream.tail, stream.version)?.1)
}

/// Runs a change on the item list. The engine's own errors stay the engine's.
fn on_items(document: &mut Document, change: impl FnOnce(&Document, &mut Stream) -> Result<()>) -> Result<()> {
    let mut problem = None;
    character::edit_stream(document, |document, stream| {
        if let Err(error) = change(document, stream) { problem = Some(error) }
        Ok(())
    })?;
    problem.map_or(Ok(()), Err)
}

fn change_items(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let lines = save.lines()?;
    let line = |at: &str| at.parse::<usize>().ok().and_then(|index| lines.get(index)).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    let shown_items = items(&lines);
    let mut quantities = Vec::new();
    for (at, quantity) in each(changes, "quantities") {
        let line = line(at)?;
        let item = shown_items.iter().find(|item| item["ref"] == at).filter(|item| item["editable"] == true).ok_or_else(|| Error::new(format!("The quantity of {} cannot change.", shown(&line.name))))?;
        quantities.push((line.index, clamp(quantity, 1, item["max"].as_i64().unwrap_or(STACK), item["name"].text())? as u32, item["name"].string()));
    }
    let mut leaving = Vec::new();
    for at in list(changes, "remove") {
        let line = line(at.text())?;
        if line.record.flags & (EQUIPPED | QUEST) != 0 || line.name == "Crowns" { return worn(&shown(&line.name)) }
        leaving.push((line.index, shown(&line.name)));
    }
    leaving.sort();
    leaving.dedup();
    if !quantities.is_empty() || !leaving.is_empty() {
        on_items(&mut save.document, |_, stream| {
            // From the last record to the first: the ones before keep their place.
            quantities.sort_by_key(|change| std::cmp::Reverse(change.0));
            for (index, quantity, name) in &quantities {
                let record = records(stream)?.swap_remove(*index);
                put_quantity(&mut stream.tail, &record, *quantity)?;
                done.push(format!("{name} x{quantity}"));
            }
            for (index, name) in leaving.iter().rev() {
                let record = records(stream)?.swap_remove(*index);
                stream.tail.drain(record.start..record.end);
                let count = stream.tail.u16(11)?;
                stream.tail.set(11, &(count - 1).to_le_bytes())?;
                done.push(format!("{name} removed"));
            }
            Ok(())
        })?;
    }
    let (carried, mut new, mut raised) = (save.lines()?, Vec::new(), Vec::new());
    for change in list(changes, "add") {
        let item = known().get(id(change.key("id"))? as usize).ok_or_else(|| Error::new("Unknown item."))?;
        let name = shown(item.name);
        let (copies, quantity) = (clamp_or(change.key("copies"), 1, 1, COPIES_MAX.min(20), "Copies")?, clamp_or(change.key("quantity"), 1, 1, STACK, "Quantity")?);
        if item.single() {
            for _ in 0..copies { new.push(NewItem { name: item.name.into(), quantity: 1, form: item.form() }) }
            done.push(added(&name, None, copies));
            continue;
        }
        if item.once() {
            if carried.iter().any(|line| line.name == item.name) || new.iter().any(|other: &NewItem| other.name == item.name) { continue }
            new.push(NewItem { name: item.name.into(), quantity: 1, form: item.form() });
            done.push(added(&name, None, 1));
            continue;
        }
        if let Some(line) = carried.iter().find(|line| line.name == item.name) {
            raised.push((line.index, more(line.record.quantity.into(), quantity).min(STACK.max(line.record.quantity.into())) as u32));
        } else if let Some(twice) = new.iter_mut().find(|other: &&mut NewItem| other.name == item.name) {
            twice.quantity = more(twice.quantity.into(), quantity).min(STACK) as u16;
        } else {
            new.push(NewItem { name: item.name.into(), quantity: quantity as u16, form: item.form() });
        }
        done.push(added(&name, Some(quantity), 1));
    }
    if !raised.is_empty() {
        raised.sort_unstable();
        on_items(&mut save.document, |_, stream| {
            for (index, total) in raised.iter().rev() {
                let record = records(stream)?.swap_remove(*index);
                put_quantity(&mut stream.tail, &record, *total)?;
            }
            Ok(())
        })?;
    }
    if !new.is_empty() { character::add_items(&mut save.document, &new)? }
    Ok(())
}

fn care(document: &mut Document, repair: bool, refill: bool, done: &mut Vec<String>) -> Result<()> {
    let (mut repaired, mut filled) = (0, 0);
    on_items(document, |document, stream| {
        for record in records(stream)? {
            let durability = record.qty_at + if record.qty_wide { 4 } else { 2 };
            if repair && (0.0..100.0).contains(&record.durability) {
                stream.tail.set(durability, &100f32.to_le_bytes())?;
                repaired += 1;
            }
            if !refill { continue }
            if let Some(at) = uses_at(document, &stream.tail, &record)? {
                if stream.tail.u32(at)? < USES { stream.tail.set(at, &USES.to_le_bytes())?; filled += 1 }
            }
        }
        Ok(())
    })?;
    if repaired > 0 { done.push(format!("{repaired} pieces repaired")) }
    if filled > 0 { done.push(format!("{filled} potions, oils, bombs and decoctions filled")) }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let files = save_files(path)?;
    let wanted = changes.key("character").text();
    let file = files.iter().find(|file| files::name_of(file) == wanted).or(files.first().filter(|_| wanted.is_empty())).ok_or_else(|| Error::new("This save is no longer in the folder."))?;
    let mut save = Save::open(file)?;
    let mut done = Vec::new();
    change_items(&mut save, changes, &mut done)?;
    let fields = changes.key("fields");
    let now = character::read(&save.document)?.level;
    if !fields.key("Level").is_null() {
        let highest = i64::from(now.last_custom_level).min(LEVEL);
        let level = clamp(fields.key("Level"), 1, highest.max(now.level.into()), "Level")?;
        if level != i64::from(now.level) {
            character::set_level(&mut save.document, level as i32)?;
            done.push(format!("Level = {level}"));
        }
    }
    if !fields.key("SkillPoints").is_null() {
        let free = clamp(fields.key("SkillPoints"), 0, 999, "Skill points")? as i32;
        let Points { used, .. } = character::read(&save.document)?.level.skill;
        character::set_skill_points(&mut save.document, free + used)?;
        done.push(format!("Skill points to spend = {free}"));
    }
    if !fields.key("Crowns").is_null() {
        let crowns = clamp(fields.key("Crowns"), 0, MOST, "Crowns")?;
        character::set_crowns(&mut save.document, crowns as u32)?;
        done.push(format!("Crowns = {crowns}"));
    }
    cheats::change(&mut save.document, changes.key("panels").key("cheats"), &mut done)?;
    let asked = |panel: &str, key: &str| on(changes.key("panels").key(panel).key(key));
    if asked("care", "repair") || asked("care", "refill") { care(&mut save.document, asked("care", "repair"), asked("care", "refill"), &mut done)? }
    if asked("gwent", "cards") || asked("gwent", "decks") {
        let cards = change_gwent(&mut save.document, asked("gwent", "cards"), asked("gwent", "decks"))?;
        if cards > 0 { done.push(format!("{cards} Gwent cards added")) }
        if asked("gwent", "decks") { done.push("Every Gwent deck unlocked".into()) }
    }
    let data = save.bytes()?;
    finish(file, &data, |data| {
        let again = Save::from(data)?;
        if again.document.to_bytes() != again.container.payload || again.document.table() != again.document.map.variables { bail!("The table of the values does not match.") }
        sheet(file, &again).map(|_| ())
    }, done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_of_the_files_become_names_of_the_game() {
        for (name, title) in [("Gryphon Boots 5", "Griffin boots (grandmaster)"), ("NGP Lynx Armor 4", "Feline armor (grandmaster) (New Game+)"), ("Swallow 3", "Swallow (superior)"), ("mh107_fiend_dung", "Fiend dung"), ("Aerondight EP2", "Aerondight")] { assert_eq!(shown(name), title) }
    }

    #[test]
    fn every_item_is_listed_once() {
        let mut names: Vec<_> = known().iter().map(|item| item.name).collect();
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert!(all > 1200 && names.len() == all, "{all} items, {} names", names.len());
    }

    #[test]
    fn only_a_save_of_the_game_opens() {
        assert!(is_save("Manual.53db9.7e65c000.4d69f86.sav") && is_save("AutoSave.0.sav") && !is_save("ue4savegame.ps4.sav"));
        assert!(Save::from(b"not a save").is_err());
    }
}
