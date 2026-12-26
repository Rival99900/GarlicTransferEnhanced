//! The Resident Evil games made before the RE Engine: 0 and HD Remaster, 4
//! (2005), 5, 6 and Code: Veronica X (decrypted PS4 saves, also played on a PS5).
//!
//! GarlicTransfer Enhanced's own editors. Each game keeps everything in one file
//! whose numbers never move. The places come from open-source tools for the PC
//! versions (see data/save-editors/resident-evil-classics), and were found again
//! in real PS4 saves, where each game has another header.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub mod five;
pub mod four;
pub mod hd;
mod ps2_card;
pub mod six;
pub mod veronica;
pub mod zero;

/// What the interface lets type for a stack, and what the presets put there.
const PLENTY: i64 = 999;

pub fn is_save(name: &str) -> bool {
    [zero::FILE, hd::FILE, four::FILE, five::FILE].iter().chain(&veronica::FILES).any(|file| name.eq_ignore_ascii_case(file))
}

/// The editors of this module: their save is one file.
pub fn owns(id: &str) -> bool {
    matches!(id, "resident-evil-0" | "resident-evil-hd" | "resident-evil-4-2005" | "resident-evil-5" | "resident-evil-6" | "resident-evil-code-veronica")
}

/// The save in a folder, or the file itself.
pub(super) fn save_file(path: &Path, name: &str) -> Result<PathBuf> {
    if files::is_file(path) { return Ok(path.into()) }
    if !path.is_dir() { bail!("{} does not exist.", path.display()) }
    files::entries(path)?.into_iter().find(|entry| entry.file && entry.name.eq_ignore_ascii_case(name)).map(|entry| entry.path).ok_or_else(|| Error::new(format!("No {name} here: choose the decrypted save of the game.")))
}

/// Writes the edited save, unless reading it again gives something else.
pub(super) fn finish(file: &Path, data: &[u8], check: impl Fn(&[u8]) -> Result<()>, done: Vec<String>) -> Result {
    check(data).map_err(|error| Error::new(format!("The edited save could not be checked, nothing was written. {error}")))?;
    write(file, data)?;
    Ok(json!({ "written": [files::name_of(file)], "changes": done }))
}

// ── Numbers ──

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Size {
    Short,
    Word,
    /// Seconds, with a decimal point or not.
    Seconds,
    Time,
}

/// A number at a fixed place.
pub(super) struct Number { pub(super) key: &'static str, pub(super) label: &'static str, pub(super) group: &'static str, pub(super) at: usize, pub(super) size: Size, pub(super) highest: i64, pub(super) note: &'static str }

pub(super) const fn stat(key: &'static str, label: &'static str, group: &'static str, at: usize, size: Size, highest: i64, note: &'static str) -> Number {
    Number { key, label, group, at, size, highest, note }
}

impl Number {
    pub(super) fn read(&self, data: &[u8], base: usize) -> Result<i64> {
        let at = base + self.at;
        Ok(match self.size {
            Size::Short => i64::from(data.u16(at)?),
            Size::Word | Size::Time => i64::from(data.u32(at)?),
            Size::Seconds => data.f32(at)? as i64,
        })
    }

    pub(super) fn show(&self, data: &[u8], base: usize) -> Result<Value> {
        let value = self.read(data, base)?;
        let shown = if matches!(self.size, Size::Seconds | Size::Time) { time_field(self.key, value, self.group) } else { field(self.key, value, self.group, 0, self.highest.max(value)) };
        let shown = labeled(shown, self.label);
        Ok(if self.note.is_empty() { shown } else { noted(shown, self.note) })
    }

    pub(super) fn edit(&self, data: &mut [u8], base: usize, value: &Value, done: &mut Vec<String>) -> Result<()> {
        let (at, time) = (base + self.at, matches!(self.size, Size::Seconds | Size::Time));
        let value = clamp(value, 0, if time { LONGEST } else { self.highest.max(self.read(data, base)?) }, self.label)?;
        match self.size {
            Size::Short => data.put16(at, value)?,
            Size::Word | Size::Time => data.put32(at, value)?,
            Size::Seconds => data.set(at, &(value as f32).to_le_bytes())?,
        }
        done.push(format!("{} = {}", self.label, if time { hours(value) } else { value.to_string() }));
        Ok(())
    }
}

pub(super) fn show_all(numbers: &[Number], data: &[u8], base: usize) -> Result<Vec<Value>> {
    numbers.iter().map(|number| number.show(data, base)).collect()
}

/// One value among a few, shown as a list. The place of a name is its value.
pub(super) fn choice_field(key: &str, label: &str, group: &str, names: &[&str], at: Option<usize>, value: u32) -> Value {
    let mut names: Vec<String> = names.iter().map(|name| (*name).into()).collect();
    let at = at.unwrap_or_else(|| { names.push(format!("Unknown ({value})")); names.len() - 1 });
    labeled(merge(&field(key, at, group, 0, names.len() as i64 - 1), json!({ "options": names })), label)
}

/// What a list was put on: nothing when it stays on a value we have no name for.
pub(super) fn chosen(value: &Value, names: &[&str], label: &str, done: &mut Vec<String>) -> Result<Option<usize>> {
    let at = clamp(value, 0, names.len() as i64, label)? as usize;
    Ok(names.get(at).map(|name| { done.push(format!("{label} = {name}")); at }))
}

// ── Yes and no ──

/// Names of one bit each, from the lowest bit of the first byte.
pub(super) struct Bits { pub(super) id: &'static str, pub(super) title: &'static str, pub(super) note: &'static str, pub(super) at: usize, pub(super) names: &'static [&'static str] }

impl Bits {
    pub(super) fn show(&self, data: &[u8]) -> Result<Value> {
        let entries = self.names.iter().enumerate().filter(|(_, name)| !name.is_empty()).map(|(bit, name)| Ok(toggle(bit, name, data.byte(self.at + bit / 8)? >> (bit % 8) & 1 == 1))).collect::<Result<_>>()?;
        Ok(panel(self.id, self.title, entries, self.note))
    }

    pub(super) fn edit(&self, data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
        let mut count = 0;
        for (key, value) in each(changes, self.id) {
            let bit = key.parse::<usize>().ok().filter(|bit| self.names.get(*bit).is_some_and(|name| !name.is_empty())).ok_or_else(|| Error::new(format!("{} has no line {key}.", self.title)))?;
            let (at, mask) = (self.at + bit / 8, 1 << (bit % 8));
            let byte = data.byte(at)?;
            data.set(at, &[if on(value) { byte | mask } else { byte & !mask }])?;
            count += 1;
        }
        if count > 0 { done.push(format!("{}: {count} changed", self.title)) }
        Ok(())
    }
}

/// The lines of a panel that are not ticked yet, ready for a preset.
pub(super) fn left_in(panel: &Value) -> Map<String, Value> {
    crate::js::list(&panel["entries"]).iter().filter(|entry| entry["toggle"] == true && entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect()
}

/// A preset that ticks every line left in some panels.
pub(super) fn tick_all(id: &str, name: &str, icon: &str, note: &str, panels: &[Value], wanted: &[&str]) -> Option<Value> {
    let left: Map<String, Value> = panels.iter().filter(|panel| wanted.contains(&panel["id"].text())).filter_map(|panel| Some((panel["id"].string(), left_in(panel))).filter(|(_, left)| !left.is_empty()).map(|(id, left)| (id, left.into()))).collect();
    (!left.is_empty()).then(|| preset(id, name, icon, note, json!({ "panels": left })))
}

// ── Items ──

fn row_of(table: &'static Table, id: u32) -> Option<(&'static str, &'static Value)> {
    table.rows().find_map(|(category, rows)| rows.iter().find(|row| row[0] == id).map(|row| (category, row)))
}

fn name_of(table: &'static Table, id: u32) -> String {
    row_of(table, id).map_or_else(|| format!("Item {id}"), |(_, row)| row[1].string())
}

/// The item of an "add" or a "replace", when the editor offers it.
fn wanted(table: &'static Table, offered: &[&str], change: &Value) -> Result<(u32, &'static str, &'static Value)> {
    let id = id(change.key("id"))?;
    row_of(table, id).filter(|(category, _)| offered.contains(category)).map(|(category, row)| (id, category, row)).ok_or_else(|| Error::new(format!("Unknown item {id}.")))
}

/// "box:12" is the line 12 of the box.
pub(super) fn at_ref(at: &str) -> Result<(&str, usize)> {
    at.split_once(':').and_then(|(place, line)| Some((place, line.parse().ok()?))).ok_or_else(|| Error::new("This item is no longer in the inventory."))
}

/// {ref: value} for the items a preset changes.
pub(super) fn values(items: &[Value], wanted: impl Fn(&Value) -> bool, value: impl Fn(&Value) -> i64) -> Map<String, Value> {
    items.iter().filter(|item| item["editable"] == true && wanted(item) && item["quantity"].as_i64().is_some_and(|now| now < value(item))).map(|item| (item["ref"].string(), value(item).into())).collect()
}

/// The highest value of each upgrade, from a table row.
fn limits(row: &Value, at: usize) -> Option<Vec<i64>> {
    row[at].as_array().map(|limits| limits.iter().filter_map(Value::as_i64).collect())
}

/// One level for a weapon with several upgrades: the last one that all of them
/// have reached, or that they stopped before.
fn common_level(levels: &[i64], limits: &[i64]) -> i64 {
    let highest = limits.iter().copied().max().unwrap_or(0);
    (0..=highest).rev().find(|level| levels.iter().zip(limits).all(|(now, most)| now >= level.min(most))).unwrap_or(0)
}

/// The preset that brings every weapon to its highest level.
fn upgrades_preset(items: &[Value], note: &str) -> Option<Value> {
    let levels: Map<String, Value> = items.iter().filter(|item| item["level"].as_i64() < item["levelMax"].as_i64()).map(|item| (item["ref"].string(), item["levelMax"].clone())).collect();
    (!levels.is_empty()).then(|| preset("upgrades", "Upgrade every weapon", "ore", note, json!({ "levels": levels })))
}
