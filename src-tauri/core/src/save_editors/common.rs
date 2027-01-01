//! What the save editors share: reading and writing numbers in a save, the
//! description of fields and panels, and the checks of what was typed.
//!
//! `changes`, from the interface (everything is optional but "character"):
//!     fields {key: value}, quantities / levels / infusions {ref: number},
//!     remove [ref], repair [ref], move {ref: "bag" or "box"},
//!     replace {ref: {id, category, level, infusion}},
//!     add [{id, category, quantity, copies, level, infusion, to: "box"}],
//!     panels {panel: {key: value}}, effects {ref: {key: effect}}
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The most the interface lets type. A value the save keeps on fewer bytes is
/// brought down to the highest one it can hold (see `held`).
pub const MOST: i64 = 999_999_999;
pub const QUANTITY_MAX: i64 = MOST;
pub const COPIES_MAX: i64 = 999;

/// Numbers of a save, low byte first; an error past the end.
pub trait Raw {
    fn at<const N: usize>(&self, at: usize) -> Result<[u8; N]>;
    fn set(&mut self, at: usize, bytes: &[u8]) -> Result<()>;

    fn u16(&self, at: usize) -> Result<u16> { self.at(at).map(u16::from_le_bytes) }
    fn u32(&self, at: usize) -> Result<u32> { self.at(at).map(u32::from_le_bytes) }
    fn i32(&self, at: usize) -> Result<i32> { self.at(at).map(i32::from_le_bytes) }
    fn u64(&self, at: usize) -> Result<u64> { self.at(at).map(u64::from_le_bytes) }
    fn f32(&self, at: usize) -> Result<f32> { self.at(at).map(f32::from_le_bytes) }
    fn byte(&self, at: usize) -> Result<u8> { self.at::<1>(at).map(|[byte]| byte) }
    fn put16(&mut self, at: usize, value: i64) -> Result<()> { self.set(at, &(value as u16).to_le_bytes()) }
    fn put32(&mut self, at: usize, value: i64) -> Result<()> { self.set(at, &(value as u32).to_le_bytes()) }

    /// Several numbers of four bytes in a row.
    fn put_all(&mut self, at: usize, values: &[u32]) -> Result<()> {
        values.iter().enumerate().try_for_each(|(index, value)| self.set(at + index * 4, &value.to_le_bytes()))
    }
}

impl Raw for [u8] {
    fn at<const N: usize>(&self, at: usize) -> Result<[u8; N]> {
        at.checked_add(N).and_then(|end| self.get(at..end)).and_then(|bytes| bytes.try_into().ok()).ok_or_else(|| Error::new("This save ends too early."))
    }

    fn set(&mut self, at: usize, bytes: &[u8]) -> Result<()> {
        let end = at.checked_add(bytes.len());
        let place = end.and_then(|end| self.get_mut(at..end)).ok_or_else(|| Error::new("This save ends too early."))?;
        place.copy_from_slice(bytes);
        Ok(())
    }
}

pub fn find(data: &[u8], pattern: &[u8], from: usize) -> Option<usize> {
    data.get(from..)?.windows(pattern.len()).position(|part| part == pattern).map(|at| at + from)
}

pub fn write(path: &Path, data: &[u8]) -> Result<()> {
    files::write_atomic(path, data)
}

// ---- Names ----

/// A name of 16 characters at most, up to its first zero.
pub fn name_at(data: &[u8], at: usize) -> Result<String> {
    let units: Vec<u16> = data.at::<32>(at)?.chunks(2).map(|unit| u16::from_le_bytes([unit[0], unit[1]])).take_while(|unit| *unit != 0).collect();
    Ok(String::from_utf16(&units).unwrap_or_default())
}

pub fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// A new name and its bytes, filled with zeros up to `size`.
pub fn new_name(value: &Value, highest: usize, size: usize) -> Result<(String, Vec<u8>)> {
    let name = value.string().trim().to_string();
    let mut bytes = utf16(&name);
    if name.is_empty() || bytes.len() > highest * 2 {
        bail!("The name must have 1 to {highest} characters.");
    }
    bytes.resize(size, 0);
    Ok((name, bytes))
}

pub fn printable(text: &str) -> bool {
    text.chars().all(|c| c == ' ' || !(c.is_control() || c.is_whitespace() || matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{200b}'..='\u{200f}' | '\u{feff}' | '\u{fffd}'..='\u{ffff}')))
}

// ---- Values typed in the interface ----

fn whole(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64().or_else(|| number.as_f64().map(|number| number.trunc() as i64)),
        Value::String(text) => text.trim().parse().ok(),
        Value::Bool(value) => Some(i64::from(*value)),
        _ => None,
    }
}

pub fn clamp(value: &Value, lowest: i64, highest: i64, name: &str) -> Result<i64> {
    let number = whole(value).ok_or_else(|| Error::new(format!("{name} must be a whole number.")))?;
    if !(lowest..=highest).contains(&number) {
        bail!("{name} must be between {lowest} and {highest} (got {number}).");
    }
    Ok(number)
}

/// `clamp`, with a value to use when nothing was typed.
pub fn clamp_or(value: &Value, standard: i64, lowest: i64, highest: i64, name: &str) -> Result<i64> {
    if value.is_null() { clamp(&standard.into(), lowest, highest, name) } else { clamp(value, lowest, highest, name) }
}

pub fn on(value: &Value) -> bool {
    whole(value).is_some_and(|value| value != 0)
}

pub fn yes(on: bool) -> &'static str {
    if on { "yes" } else { "no" }
}

/// The number of an item, sent by the interface.
pub fn id(value: &Value) -> Result<u32> {
    whole(value).and_then(|id| u32::try_from(id).ok()).ok_or_else(|| Error::new(format!("Unknown item {}.", value.string())))
}

/// Quantity of a stack after adding to it (never less than what it holds).
pub fn more(held: i64, added: i64) -> i64 {
    held.max((held + added).min(QUANTITY_MAX))
}

/// The entries of a part of the changes, in their order.
pub fn each<'a>(changes: &'a Value, name: &str) -> impl Iterator<Item = (&'a str, &'a Value)> {
    changes.key(name).as_object().into_iter().flatten().map(|(key, value)| (key.as_str(), value))
}

pub fn list<'a>(changes: &'a Value, name: &str) -> &'a [Value] {
    crate::js::list(changes.key(name))
}

pub fn touches(changes: &Value, names: &[&str]) -> bool {
    names.iter().any(|name| match changes.key(name) {
        Value::Object(values) => !values.is_empty(),
        Value::Array(values) => !values.is_empty(),
        _ => false,
    })
}

pub const ITEM_CHANGES: [&str; 8] = ["quantities", "levels", "infusions", "replace", "repair", "move", "remove", "add"];

/// The two places of the items: what the character carries, and the storage
/// box of the game (bottomless box, item box, chest, hotel storage...).
pub const BAG: &str = "bag";
pub const BOX: &str = "box";

/// A place, as the interface shows it: its name and how many slots it has.
pub fn place(id: &str, name: &str, slots: usize) -> Value {
    json!({ "id": id, "name": name, "slots": slots })
}

/// (ref, to the box) of each item that changes place.
pub fn moves(changes: &Value) -> Result<Vec<(&str, bool)>> {
    each(changes, "move").map(|(at, to)| match to.text() {
        BAG => Ok((at, false)),
        BOX => Ok((at, true)),
        other => bail!("Unknown place {other}."),
    }).collect()
}

pub fn moved(name: &str, to_box: bool, storage: &str) -> String {
    if to_box { format!("{name} put in the {storage}") } else { format!("{name} taken out of the {storage}") }
}

/// How much of a stack moves to a place that holds `held` of it already: the
/// rest stays where it was, like in the game. Nothing when there is no room.
pub fn fitting(name: &str, quantity: i64, held: i64, most: i64, done: &mut Vec<String>) -> Option<i64> {
    let fitting = quantity.min(most - held);
    if fitting < 1 {
        done.push(format!("{name} stays where it is: {held} are already on the other side"));
        return None;
    }
    Some(fitting)
}

/// An item can only become an item of the same group: a weapon another weapon.
pub fn check_group(groups: &[&[&str]], old: (&str, &str), new: (&str, &str)) -> Result<()> {
    if groups.iter().any(|group| group.contains(&old.1) && group.contains(&new.1)) {
        return Ok(());
    }
    bail!("{} cannot become {}.", old.0, new.0)
}

pub fn replaced(old: &str, new: &str) -> String {
    format!("{old} replaced by {new}")
}

/// The flask and the sign that every character keeps on him: never stored or replaced.
pub fn kept(name: &str) -> bool {
    name == "Darksign" || name.starts_with("Estus Flask") && !name.ends_with("Shard")
}

pub fn worn<T>(name: &str) -> Result<T> {
    bail!("{name} is worn: take it off in the game first.")
}

/// (ref, level, infusion) of each item whose level or infusion changes.
pub fn upgrades(changes: &Value) -> Vec<(&str, &Value, &Value)> {
    let (levels, infusions) = (changes.key("levels"), changes.key("infusions"));
    let both = each(changes, "levels").map(|(at, level)| (at, level, infusions.key(at)));
    both.chain(each(changes, "infusions").filter(|(at, _)| levels.get(at).is_none()).map(|(at, infusion)| (at, &Value::Null, infusion))).collect()
}

/// "Longsword added, 2 copies"
pub fn added(name: &str, quantity: Option<i64>, copies: i64) -> String {
    let quantity = quantity.map_or(String::new(), |quantity| format!(" x{quantity}"));
    format!("{name} added{quantity}{}", if copies > 1 { format!(", {copies} copies") } else { String::new() })
}

pub fn upgraded(name: &str, level: u32, infusion: &str) -> String {
    if infusion.is_empty() { format!("{name} +{level}") } else { format!("{name}: {infusion} +{level}") }
}

pub fn gone<T>() -> Result<T> {
    bail!("This item is no longer in the inventory.")
}

/// The place of a "ref" in a list of slots of `size` bytes.
pub fn slot_in(at: usize, start: usize, end: usize, size: usize) -> bool {
    (start..end).contains(&at) && (at - start).is_multiple_of(size)
}

// ---- What the interface shows ----

pub fn field(key: &str, value: impl Into<Value>, group: &str, lowest: i64, highest: i64) -> Value {
    json!({ "key": key, "label": key, "value": value.into(), "group": group, "min": lowest, "max": highest, "editable": true })
}

pub fn labeled(field: Value, label: &str) -> Value {
    crate::js::merge(&field, json!({ "label": label }))
}

pub fn noted(entry: Value, note: &str) -> Value {
    crate::js::merge(&entry, json!({ "note": note }))
}

/// The New Game+ of a game that does not stop at a number: buttons for the big steps, and a warning.
pub fn endless(field: Value, usual: i64) -> Value {
    crate::js::merge(&field, json!({ "jumps": [1, 100, 1_000, 10_000], "risky": usual,
        "risk": "The enemies can become too strong to be beaten, and the game can crash. Keep the backup the editor makes." }))
}

/// For a number the game works out by itself (HP, stamina...).
pub const COMPUTED: &str = "The game can compute it again from the attributes.";

/// The level is shown but follows the attributes.
pub fn level(value: impl Into<Value>, highest: i64, base: i64) -> Value {
    let level = crate::js::merge(&field("Level", value, "Attributes", 1, highest), json!({ "editable": false, "base": base }));
    noted(level, &format!("Follows the attributes (sum - {base})."))
}

/// A group of extra values (bonfires, rings, bosses...) under the inventory.
pub fn panel(key: &str, title: &str, entries: Vec<Value>, note: &str) -> Value {
    let mut panel = json!({ "id": key, "title": title, "entries": entries });
    if !note.is_empty() {
        panel["note"] = note.into();
    }
    panel
}

pub fn entry(key: impl ToString, label: &str, value: impl Into<Value>, lowest: i64, highest: i64) -> Value {
    json!({ "key": key.to_string(), "label": label, "value": value.into(), "min": lowest, "max": highest, "step": 1 })
}

pub fn toggle(key: impl ToString, label: &str, on: bool) -> Value {
    crate::js::merge(&entry(key, label, i64::from(on), 0, 1), json!({ "toggle": true }))
}

/// 999 hours, 59 minutes and 59 seconds.
pub const LONGEST: i64 = 3_599_999;

/// A number of seconds, shown as hours, minutes and seconds.
pub fn time_field(key: &str, seconds: i64, group: &str) -> Value {
    crate::js::merge(&field(key, seconds, group, 0, LONGEST.max(seconds)), json!({ "time": true }))
}

pub fn hours(seconds: i64) -> String {
    format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

/// A button that fills several values at once: the page puts them with the
/// other changes, where each can still be undone.
pub fn preset(id: &str, name: &str, icon: &str, note: &str, changes: Value) -> Value {
    json!({ "id": id, "name": name, "icon": icon, "note": note, "changes": changes })
}

/// One value among a few names.
pub fn choice(key: impl ToString, label: &str, value: Option<usize>, names: &[&str]) -> Value {
    json!({ "key": key.to_string(), "label": label, "value": value.map_or(-1, |value| value as i64), "options": names })
}

// ---- The items of a game ----

#[derive(Clone, Default)]
pub struct Item { pub name: String, pub category: String, pub highest: u32, pub infusable: bool }

pub type Items = HashMap<u32, Item>;

/// {category: [[ID, name, highest upgrade, can be infused]...]}
pub struct Table(pub Value);

impl Table {
    pub fn new(text: &str) -> Self {
        Self(serde_json::from_str(text).expect("the tables of the editors are valid"))
    }

    pub fn rows(&self) -> impl Iterator<Item = (&str, &[Value])> {
        self.0.as_object().into_iter().flatten().map(|(category, rows)| (category.as_str(), crate::js::list(rows)))
    }

    pub fn categories(&self) -> Vec<&str> {
        self.rows().map(|(category, _)| category).collect()
    }
}

pub fn number(row: &Value, index: usize) -> u32 {
    row.get(index).and_then(Value::as_u64).unwrap_or(0) as u32
}

pub fn row_item(category: &str, row: &Value) -> Item {
    Item { name: row[1].string(), category: category.into(), highest: number(row, 2), infusable: number(row, 3) != 0 }
}

/// An item offered by "Add an item".
pub fn offer(id: impl Into<Value>, name: &str, highest: u32, infusable: bool) -> Value {
    let mut offer = json!({ "id": id.into(), "name": name });
    if highest > 0 {
        offer["levelMax"] = highest.into();
    }
    if infusable {
        offer["infusable"] = true.into();
    }
    offer
}

// ---- Files of a save ----

pub fn userdata_number(name: &str) -> Option<u32> {
    name.get(..8).filter(|start| start.eq_ignore_ascii_case("userdata"))?;
    Some(&name[8..]).filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))?.parse().ok()
}

/// The userdataNNNN files of a decrypted PS4 save folder (or the file itself).
pub fn userdata_files(path: &Path) -> Result<Vec<PathBuf>> {
    let mut folder = path;
    if files::is_file(path) {
        // Any file of the save opens the whole folder; a renamed file opens alone.
        if userdata_number(&files::name_of(path)).is_none() {
            return Ok(vec![path.into()]);
        }
        folder = path.parent().unwrap_or(path);
    }
    if !folder.is_dir() {
        bail!("{} does not exist.", folder.display());
    }
    let mut found: Vec<PathBuf> = files::entries(folder)?.into_iter().filter(|entry| entry.file && userdata_number(&entry.name).is_some()).map(|entry| entry.path).collect();
    found.sort();
    if found.is_empty() {
        bail!("No userdata file in this folder: choose the decrypted save folder of the game.");
    }
    Ok(found)
}

/// The save files under a folder (or the file itself), a few levels down.
pub fn saves_under(path: &Path, is_save: &dyn Fn(&str) -> bool, missing: &str) -> Result<Vec<PathBuf>> {
    const DEPTH: usize = 7;
    if files::is_file(path) {
        return Ok(vec![path.into()]);
    }
    if !path.is_dir() {
        bail!("{} does not exist.", path.display());
    }
    let (mut level, mut found) = (vec![path.to_path_buf()], Vec::new());
    for _ in 0..DEPTH {
        let mut next = Vec::new();
        for entry in level.iter().filter_map(|folder| files::entries(folder).ok()).flatten() {
            if entry.folder { next.push(entry.path); } else if entry.file && is_save(&entry.name) { found.push(entry.path); }
        }
        level = next;
    }
    found.sort();
    if found.is_empty() {
        bail!("{missing}");
    }
    Ok(found)
}

pub fn character_file(found: Vec<PathBuf>, changes: &Value) -> Result<PathBuf> {
    let wanted = changes.key("character").text();
    found.into_iter().find(|file| files::name_of(file) == wanted).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))
}

pub fn backup_twin(path: &Path) -> Option<PathBuf> {
    let name = files::name_of(path);
    userdata_number(&name).map(|_| path.with_file_name(format!("backup{}", &name[8..])))
}

/// Applies the bytes that changed between two versions of a file to its
/// backupNNNN twin (same size), so the game finds the edit whichever copy it
/// loads. A change is copied only where the twin held exactly the same bytes
/// as the original (with some bytes around): where the two copies differ, the
/// same offset can hold something else, and it is left alone. Changes close to
/// each other (one slot of the inventory) are copied together or not at all.
pub fn mirror_to_backup(original: &[u8], edited: &[u8], target: &Path) -> Result<bool> {
    const CONTEXT: usize = 8;
    if !files::is_file(target) {
        return Ok(false);
    }
    let mut twin = files::read(target)?;
    if twin.len() != original.len() {
        return Ok(false);
    }
    let before = twin.clone();
    let mut parts: Vec<(usize, usize)> = Vec::new();
    for index in (0..original.len()).filter(|index| original[*index] != edited[*index]) {
        match parts.last_mut() {
            Some((_, end)) if index <= *end + CONTEXT => *end = index + 1,
            _ => parts.push((index, index + 1)),
        }
    }
    let mut changed = false;
    for (start, end) in parts {
        let around = start.saturating_sub(CONTEXT)..original.len().min(end + CONTEXT);
        if before[around.clone()] == original[around] {
            twin[start..end].copy_from_slice(&edited[start..end]);
            changed = true;
        }
    }
    if changed {
        write(target, &twin)?;
    }
    Ok(changed)
}

pub fn write_with_twin(file: &Path, original: &[u8], data: &[u8], written: &mut Vec<String>) -> Result<()> {
    write(file, data)?;
    written.push(files::name_of(file));
    if let Some(twin) = backup_twin(file) {
        if mirror_to_backup(original, data, &twin)? {
            written.push(files::name_of(&twin));
        }
    }
    Ok(())
}

/// Two random bytes (always the same for the comparison with another version).
pub fn random() -> [u8; 2] {
    let mut bytes = [0x5a; 2];
    if std::env::var_os("GTE_FIXED_RANDOM").is_none() {
        let _ = getrandom::fill(&mut bytes);
    }
    bytes
}
