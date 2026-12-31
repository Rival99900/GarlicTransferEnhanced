//! What the newest editors share: a page of a save, its lines and its buttons.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// A character, a slot or a file, as the page shows it.
#[derive(Default)]
pub struct Sheet {
    pub id: String, pub file: String, pub name: String, pub place: String,
    pub fields: Vec<Value>, pub items: Vec<Value>, pub panels: Vec<Value>, pub presets: Vec<Value>, pub warnings: Vec<String>, pub about: Vec<Value>,
    /// The categories that can be added, and those whose copies stay apart.
    pub add: Vec<&'static str>, pub apart: Vec<&'static str>,
    pub panels_name: &'static str,
}

impl Sheet {
    pub fn json(self) -> Value {
        json!({ "id": self.id, "file": self.file, "name": self.name, "place": self.place, "fields": self.fields, "inventory": self.items, "canAdd": self.add, "separateCopies": self.apart, "panels": self.panels,
            "panelsName": if self.panels_name.is_empty() { "World and trophies" } else { self.panels_name }, "places": [], "groups": [], "presets": self.presets, "warnings": self.warnings, "about": self.about })
    }

    /// A button, when it still has something to change.
    pub fn button(&mut self, id: &str, name: &str, icon: &str, note: &str, changes: Value) {
        fn something(value: &Value) -> bool {
            match value { Value::Object(parts) => parts.values().any(something), Value::Array(list) => !list.is_empty(), Value::Null => false, _ => true }
        }
        if something(&changes) {
            self.presets.push(preset(id, name, icon, note, changes));
        }
    }

    /// The fields of these names that are lower than a value: {name: value}
    pub fn below(&self, wanted: &[(&str, i64)]) -> Map<String, Value> {
        wanted.iter().filter(|(key, value)| self.fields.iter().any(|field| field["key"] == *key && field["value"].as_i64().is_some_and(|now| now < *value))).map(|(key, value)| (key.to_string(), (*value).into())).collect()
    }

    /// The stacks that are not full: {ref: most}
    pub fn stacks(&self) -> Map<String, Value> {
        self.items.iter().filter(|item| item["editable"] == true && item["quantity"].as_i64() < item["max"].as_i64()).map(|item| (item["ref"].string(), item["max"].clone())).collect()
    }

    /// The ticks of a panel that are not on: {panel: {key: 1}}
    pub fn unticked(&self, wanted: &[&str]) -> Map<String, Value> {
        self.panels.iter().filter(|panel| wanted.contains(&panel["id"].as_str().unwrap_or(""))).filter_map(|panel| {
            let left: Map<String, Value> = crate::js::list(&panel["entries"]).iter().filter(|entry| entry["toggle"] == true && entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect();
            (!left.is_empty()).then(|| (panel["id"].string(), left.into()))
        }).collect()
    }
}

/// Things that are counted.
pub fn stack(at: impl ToString, id: impl Into<Value>, name: &str, category: &str, quantity: i64, most: i64) -> Value {
    json!({ "ref": at.to_string(), "id": id.into(), "name": name, "category": category, "quantity": quantity, "max": most.max(quantity), "editable": true, "stack": true, "removable": true })
}

/// One thing: owned or not.
pub fn single(at: impl ToString, id: impl Into<Value>, name: &str, category: &str) -> Value {
    json!({ "ref": at.to_string(), "id": id.into(), "name": name, "category": category, "quantity": 1, "max": 1, "editable": false, "stack": false, "removable": true })
}

/// A table of the app: {category: [[number, name]...]}
pub fn table(name: &str) -> Table {
    Table::new(crate::data::text(&format!("save-editors/{name}.json")))
}

/// (category, name) of an item.
pub fn named(table: &Table, id: i64) -> Option<(&str, String)> {
    table.rows().find_map(|(category, rows)| rows.iter().find(|row| row[0] == id).map(|row| (category, row[1].string())))
}

/// The same, for a category that is known.
pub fn name_in(table: &Table, category: &str, id: i64) -> Option<String> {
    crate::js::list(&table.0[category]).iter().find(|row| row[0] == id).map(|row| row[1].string())
}

/// What "Add an item" offers.
pub fn offers(table: &Table, categories: &[&str]) -> Value {
    Value::Object(table.rows().filter(|(category, _)| categories.contains(category)).map(|(category, rows)| (category.to_string(), rows.iter().map(|row| ranked(offer(row[0].clone(), row[1].text(), 0, false), row)).collect())).collect())
}

/// The rarity of a thing, when its table gives it: the list can then show one rarity at a time.
fn ranked(mut offer: Value, row: &Value) -> Value {
    if row[2].is_number() { offer["rarity"] = row[2].clone() }
    offer
}

/// The name of an item to add, checked against its table.
pub fn wanted<'a>(table: &'a Table, one: &'a Value) -> Result<(u32, &'a str, String)> {
    let (id, category) = (id(one.key("id"))?, one.key("category").text());
    let name = name_in(table, category, id.into()).ok_or_else(|| Error::new(format!("Unknown item {id}.")))?;
    Ok((id, category, name))
}

/// The file of a save folder with a name the game gives it.
pub fn file_of(path: &Path, is_save: &dyn Fn(&str) -> bool, missing: &str) -> Result<PathBuf> {
    Ok(saves_under(path, is_save, missing)?.remove(0))
}

/// The edited file, written only when it opens again.
pub fn keep(file: &Path, data: &[u8], check: impl Fn(&[u8]) -> Result<()>) -> Result<Value> {
    if check(data).is_err() { bail!("The edited save could not be checked: nothing was written."); }
    write(file, data)?;
    Ok(json!([files::name_of(file)]))
}

/// "Ammunition: 12 filled", or each one by its name when they are few.
pub fn counted(done: &mut Vec<String>, what: &str, lines: Vec<String>) {
    const FEW: usize = 6;
    if lines.len() > FEW { done.push(format!("{what}: {} changed", lines.len())) } else { done.extend(lines) }
}

/// An empty folder for a test.
#[cfg(test)]
pub fn tests_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("gte-editor-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}
