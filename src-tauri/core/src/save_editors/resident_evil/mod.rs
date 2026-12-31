//! The Resident Evil games made with the RE Engine: 2, 3, 4, 7, Village and
//! Requiem (PS4 and PS5 saves, with their downloadable content).
//!
//! GarlicTransfer Enhanced's own editors, on top of engine.rs. Each slot of a
//! game is a file of its own (data003Slot.bin), often in a folder of its own on
//! a PS5: a slot is shown as a character, and so is the system file
//! (data00-1.bin), which holds the records, the bonuses and the points.
mod classic;
pub mod engine;
mod four;
mod requiem;
mod seven;
#[cfg(test)]
mod tests;
mod village;

use super::common::*;
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use engine::{cipher, Class, Data, Save};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Folders looked through under the one that was chosen: a save folder of the
/// PS5 holds one slot, and a folder of these is easier to open at once.
const DEPTH: usize = 3;
const MOST_FILES: usize = 80;
/// What "infinite ammo" puts in a magazine.
const ENDLESS: i64 = MOST;
const PLENTY: i64 = 999;

pub struct Game {
    pub id: &'static str,
    sheet: fn(&Slot, &mut Sheet) -> Result<()>,
    edit: fn(&mut Save, &Value, &mut Vec<String>) -> Result<()>,
    pub catalog: fn() -> Value,
}

pub const RE2: Game = Game { id: "resident-evil-2", sheet: classic::sheet, edit: classic::edit_two, catalog: classic::catalog_two };
pub const RE3: Game = Game { id: "resident-evil-3", sheet: classic::sheet, edit: classic::edit_three, catalog: classic::catalog_three };
pub const RE4: Game = Game { id: "resident-evil-4", sheet: four::sheet, edit: four::edit, catalog: four::catalog };
pub const RE7: Game = Game { id: "resident-evil-7", sheet: seven::sheet, edit: seven::edit, catalog: seven::catalog };
pub const VILLAGE: Game = Game { id: "resident-evil-village", sheet: village::sheet, edit: village::edit, catalog: village::catalog };
pub const REQUIEM: Game = Game { id: "resident-evil-requiem", sheet: requiem::sheet, edit: requiem::edit, catalog: requiem::catalog };

/// A file of the save: its place under the folder that was opened, its number.
struct Slot { id: String, number: i64, save: Save }

/// data003Slot.bin is 3, data000.bin 0 (automatic) and data00-1.bin -1 (system).
pub fn slot_number(name: &str) -> Option<i64> {
    let name = name.to_lowercase();
    let number = name.strip_prefix("data")?.strip_suffix(".bin")?;
    let number = number.strip_suffix("slot").unwrap_or(number);
    if number.len() < 3 {
        return None;
    }
    number.strip_prefix("00").filter(|rest| rest.starts_with('-')).unwrap_or(number).parse().ok()
}

/// The save files under a folder, or the file itself.
pub fn data_files(target: &Path) -> Result<Vec<PathBuf>> {
    if files::is_file(target) {
        return Ok(vec![target.into()]);
    }
    let mut level = vec![target.to_path_buf()];
    let mut found = Vec::new();
    for _ in 0..DEPTH {
        let mut next = Vec::new();
        for folder in level {
            for entry in files::entries(&folder)? {
                if entry.folder { next.push(entry.path) } else if let Some(number) = slot_number(&entry.name) { found.push((folder.clone(), number, entry.path)) }
            }
        }
        level = next;
    }
    found.sort_by_key(|(_, number, _)| *number);
    if found.is_empty() {
        bail!("No save file of the game in this folder (data000.bin, data001Slot.bin...).");
    }
    if found.len() > MOST_FILES {
        bail!("There are {} saves in this folder: open the folder of one save.", found.len());
    }
    Ok(found.into_iter().map(|(.., path)| path).collect())
}

fn id_of(target: &Path, file: &Path) -> String {
    file.strip_prefix(target).ok().map(files::text).filter(|id| !id.is_empty()).unwrap_or_else(|| files::name_of(file))
}

// ── What the interface shows ──

struct Sheet {
    name: String,
    fields: Vec<Value>,
    items: Vec<Value>,
    panels: Vec<Value>,
    presets: Vec<Value>,
    about: Vec<(String, String)>,
    warnings: Vec<String>,
    /// More about the slot: places, infusions, canAdd...
    more: Value,
}

/// A number of the save, and how to read and write it.
struct Number {
    key: &'static str,
    label: &'static str,
    group: &'static str,
    highest: i64,
    kind: Kind,
    note: &'static str,
    read: fn(&Save) -> Option<i64>,
    write: fn(&mut Save, i64),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    /// Seconds, shown as hours, minutes and seconds.
    Time,
    /// "God mode" gives the highest value.
    Health,
    /// One value among a few: (name, value in the save).
    Choice(&'static [(&'static str, i64)]),
}

impl Number {
    fn show(&self, save: &Save) -> Option<Value> {
        let value = (self.read)(save)?;
        let shown = match self.kind {
            Kind::Choice(choices) => {
                let mut names: Vec<String> = choices.iter().map(|choice| choice.0.into()).collect();
                let at = choices.iter().position(|choice| choice.1 == value).unwrap_or_else(|| { names.push(format!("Unknown ({value})")); names.len() - 1 });
                merge(&field(self.key, at, self.group, 0, names.len() as i64 - 1), json!({ "options": names }))
            }
            Kind::Time => time_field(self.key, value, self.group),
            _ => field(self.key, value, self.group, value.min(0), self.highest.max(value)),
        };
        let shown = labeled(shown, self.label);
        Some(if self.note.is_empty() { shown } else { noted(shown, self.note) })
    }

    fn edit(&self, save: &mut Save, value: &Value, done: &mut Vec<String>) -> Result<()> {
        let Some(now) = (self.read)(save) else { return Ok(()) };
        if let Kind::Choice(choices) = self.kind {
            let at = clamp(value, 0, choices.len() as i64, self.label)? as usize;
            if let Some((name, value)) = choices.get(at) {
                (self.write)(save, *value);
                done.push(format!("{} = {name}", self.label));
            }
            return Ok(());
        }
        let value = clamp(value, now.min(0), if self.kind == Kind::Time { LONGEST } else { self.highest.max(now) }, self.label)?;
        (self.write)(save, value);
        done.push(if self.kind == Kind::Time { format!("{} = {}", self.label, hours(value)) } else { format!("{} = {value}", self.label) });
        Ok(())
    }
}

fn edit_numbers(numbers: &[Number], save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    each(changes, "fields").try_for_each(|(key, value)| match numbers.iter().find(|number| number.key == key) {
        Some(number) => number.edit(save, value, done),
        None => bail!("Unknown value {key}."),
    })
}

/// A list of yes and no in the save, shown as ticks.
struct Ticks {
    id: &'static str,
    title: &'static str,
    note: &'static str,
    kind: &'static str,
    list: &'static str,
    /// The name of a line, nothing to leave it out.
    name: fn(usize) -> Option<String>,
}

impl Ticks {
    fn show(&self, save: &Save) -> Option<Value> {
        let values = save.find(self.kind)?.list(self.list);
        let lines: Vec<Value> = values.iter().enumerate().filter_map(|(at, value)| Some(toggle(at, &(self.name)(at)?, value.int() != 0))).collect();
        (!lines.is_empty()).then(|| panel(self.id, self.title, lines, self.note))
    }

    fn edit(&self, save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        let Some(values) = save.find_mut(self.kind).and_then(|class| class.list_mut(self.list)) else { return Ok(()) };
        let mut count = 0;
        for (at, value) in changes.as_object().into_iter().flatten() {
            let Some(line) = at.parse::<usize>().ok().and_then(|at| values.get_mut(at)) else { bail!("{} has no line {at}.", self.title) };
            line.set_int(on(value).into());
            count += 1;
        }
        if count > 0 {
            done.push(format!("{}: {count} changed", self.title));
        }
        Ok(())
    }
}

/// The changes of a panel, when there are some.
fn panel_changes<'a>(changes: &'a Value, id: &str) -> Option<&'a Value> {
    Some(changes.key("panels").key(id)).filter(|panel| panel.as_object().is_some_and(|panel| !panel.is_empty()))
}

impl Sheet {
    fn number(&mut self, numbers: &[Number], save: &Save) {
        self.fields.extend(numbers.iter().filter_map(|number| number.show(save)));
    }

    /// The presets that every game has: health, magazines, stacks, upgrades.
    fn usual_presets(&mut self, numbers: &[Number]) {
        let health: Map<String, Value> = numbers.iter().filter(|number| number.kind == Kind::Health && self.fields.iter().any(|field| field["key"] == number.key && field["value"].as_i64().is_some_and(|now| now < 999_999)))
            .map(|number| (number.key.to_string(), number.highest.into())).collect();
        let mut presets = Vec::new();
        if !health.is_empty() {
            presets.push(preset("god", "God mode", "heart", "Health at the highest value the save can hold.", json!({ "fields": health })));
        }
        let quantities = |wanted: fn(&Value) -> bool, value: i64| -> Map<String, Value> {
            self.items.iter().filter(|item| item["editable"] == true && wanted(item) && item["quantity"].as_i64().is_some_and(|now| (0..value).contains(&now)))
                .map(|item| (item["ref"].string(), value.min(item["max"].as_i64().unwrap_or(value)).into())).collect()
        };
        let guns = quantities(|item| item["gun"] == true, ENDLESS);
        if !guns.is_empty() {
            presets.push(preset("ammo", "Infinite ammo, no reload", "ammo", "999,999,999 rounds in the magazine of every weapon.", json!({ "quantities": guns })));
        }
        let stacks = quantities(|item| item["gun"] != true && item["stack"] == true, PLENTY);
        if !stacks.is_empty() {
            presets.push(preset("stacks", "Fill every stack", "bag", "999 of each ammunition, healing item and material you carry.", json!({ "quantities": stacks })));
        }
        let levels: Map<String, Value> = self.items.iter().filter(|item| item["levelMax"].as_i64() > item["level"].as_i64())
            .map(|item| (item["ref"].string(), item["levelMax"].clone())).collect();
        if !levels.is_empty() {
            presets.push(preset("upgrades", "Upgrade every weapon", "ore", "Every upgrade at its highest level.", json!({ "levels": levels })));
        }
        presets.append(&mut self.presets);
        self.presets = presets;
    }
}

fn ticked(save: &Save, ticks: &[Ticks]) -> Map<String, Value> {
    ticks.iter().filter_map(|ticks| {
        let shown = ticks.show(save)?;
        let left: Map<String, Value> = crate::js::list(&shown["entries"]).iter().filter(|entry| entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect();
        (!left.is_empty()).then(|| (ticks.id.to_string(), left.into()))
    }).collect()
}

fn sheet_json(game: &Game, slot: &Slot, mut sheet: Sheet) -> Value {
    // Two saves for the trophies: a run counts in its slot, the rest in the records.
    if slot.number >= 0 && ["resident-evil-2", "resident-evil-3", "resident-evil-4", "resident-evil-requiem"].contains(&game.id) && sheet.more.is_object() {
        sheet.more["trophyNote"] = "The other trophies are in the save “Records of the game” of your Library: open it to choose them one by one.".into();
    }
    let place = match slot.number { 0 => "Autosave".into(), -1 => "System".into(), number if number < 0 => format!("DLC {}", -number), number => format!("Slot {number}") };
    let about: Vec<Value> = sheet.about.iter().map(|(label, value)| json!([label, value])).collect();
    merge(&json!({ "id": slot.id, "name": sheet.name, "file": files::name_of(Path::new(&slot.id)), "place": place, "fields": sheet.fields, "inventory": sheet.items, "panels": sheet.panels,
        "presets": sheet.presets, "about": about, "warnings": sheet.warnings, "panelsName": "Records and bonuses", "tabName": if slot.number < 0 && sheet.items.is_empty() { "Overview" } else { "Character" }, "splits": true }), sheet.more)
}

pub fn inspect(game: &Game, target: &Path) -> Result {
    let mut characters = Vec::new();
    let mut failed = None;
    for file in data_files(target)? {
        let id = id_of(target, &file);
        let read = files::read(&file).and_then(|data| Save::read(&data, cipher(game.id)));
        let shown = read.and_then(|save| {
            let slot = Slot { number: slot_number(&files::name_of(&file)).unwrap_or(1), id: id.clone(), save };
            let mut sheet = Sheet { name: String::new(), fields: Vec::new(), items: Vec::new(), panels: Vec::new(), presets: Vec::new(), about: Vec::new(), warnings: Vec::new(), more: json!({}) };
            (game.sheet)(&slot, &mut sheet)?;
            Ok(sheet_json(game, &slot, sheet))
        });
        match shown {
            Ok(character) => characters.push(character),
            Err(error) => { failed.get_or_insert(Error::new(format!("{id}: {error}"))); }
        }
    }
    // The settings of the game and the empty files have nothing to show.
    characters.retain(|character| !crate::js::list(&character["fields"]).is_empty() || !crate::js::list(&character["panels"]).is_empty() || !crate::js::list(&character["inventory"]).is_empty());
    match (characters.is_empty(), failed) {
        (true, Some(error)) => Err(error),
        (true, None) => bail!("This file only holds the settings of the game: open a slot (data001Slot.bin...) or the system file with the records."),
        (false, failed) => {
            if let (Some(error), Some(warnings)) = (failed, characters[0]["warnings"].as_array_mut()) {
                warnings.push(format!("One file could not be read. {error}").into());
            }
            Ok(json!({ "editor": game.id, "characters": characters }))
        }
    }
}

pub fn apply(game: &Game, target: &Path, changes: &Value) -> Result {
    let wanted = changes.key("character").text();
    let file = data_files(target)?.into_iter().find(|file| id_of(target, file) == wanted).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))?;
    let mut save = Save::read(&files::read(&file)?, cipher(game.id))?;
    let mut done = Vec::new();
    (game.edit)(&mut save, changes, &mut done)?;
    let data = save.write()?;
    // The edited save must read again, with the same values.
    if Save::read(&data, cipher(game.id))?.roots != save.roots {
        bail!("The edited save could not be checked: nothing was written.");
    }
    write(&file, &data)?;
    Ok(json!({ "written": [files::name_of(&file)], "changes": done }))
}

// ── Items ──

/// The category and the line of an item in the table of a game.
fn row_of<'a>(table: &'a Table, id: &Value) -> Option<(&'a str, &'a Value)> {
    table.rows().find_map(|(category, rows)| rows.iter().find(|row| row[0] == *id).map(|row| (category, row)))
}

/// The categories of the table that hold items.
fn catalog_of(table: &Table, skipped: &[&str], offer: impl Fn(&str, &Value) -> Value) -> Value {
    Value::Object(table.rows().filter(|(category, _)| !skipped.contains(category)).map(|(category, rows)| (category.to_string(), rows.iter().map(|row| offer(category, row)).collect())).collect())
}

/// The line of a "ref" such as "box:12".
fn at_ref(at: &str) -> Result<(&str, usize)> {
    at.split_once(':').and_then(|(place, line)| Some((place, line.parse().ok()?))).ok_or_else(|| Error::new("This item is no longer in the inventory."))
}

/// Sixteen random bytes, for the identifier of a new item.
fn new_guid() -> Data {
    let mut bytes = [0x5a; 16];
    if std::env::var_os("GTE_FIXED_RANDOM").is_none() {
        let _ = getrandom::fill(&mut bytes);
    }
    bytes[7] = bytes[7] & 0x0F | 0x40;
    Data::Raw(0x10, bytes.to_vec())
}

/// Microseconds.
const SECOND: i64 = 1_000_000;

fn copies(change: &Value) -> Result<i64> {
    clamp_or(change.key("copies"), 1, 1, COPIES_MAX, "Copies")
}

fn quantity(change: &Value) -> Result<i64> {
    clamp_or(change.key("quantity"), 1, 0, QUANTITY_MAX, "Quantity")
}
