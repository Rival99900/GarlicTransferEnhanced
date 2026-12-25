//! God of War (2018), God of War Ragnarök with Valhalla, and God of War III.
//!
//! The two Norse games keep what Kratos owns in the same way: a list of
//! `item (8 bytes) | quantity | number` for each bag, after the number of its
//! lines. The numbers of the items come from the lists of the Save Wizard
//! community (see data/save-editors/god-of-war). A line is never inserted: a
//! new item takes the place of one that has no use any more.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::bail;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub mod norse;
pub mod ragnarok;
pub mod third;

/// The main bag of Kratos.
const BAG_OF_KRATOS: [u8; 8] = [0x5F, 0x22, 0x43, 0xC6, 0x95, 0x48, 0, 0];
const HEAD: usize = 20;
const LINE: usize = 16;

/// The items of a game: hexadecimal number -> (category, name, highest quantity)
pub struct Names { pub table: Table, pub index: HashMap<String, (String, String, i64)> }

impl Names {
    pub fn new(text: &str) -> Self {
        let table = Table::new(text);
        let index = table.rows().flat_map(|(category, rows)| rows.iter().filter(|row| row.is_array()).map(move |row| (row[0].string(), (category.to_string(), row[1].string(), row[2].as_i64().unwrap_or(0))))).collect();
        Self { table, index }
    }

    pub fn catalog(&self, categories: &[&str]) -> Value {
        Value::Object(categories.iter().map(|category| ((*category).into(), crate::js::list(&self.table.0[*category]).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
    }
}

#[derive(Clone)]
pub struct Line { pub at: usize, pub id: String, pub quantity: i64 }

pub struct Bag { pub id: [u8; 8], pub lines: Vec<Line>, pub end: usize }

fn hex(bytes: &[u8]) -> String {
    hex::encode_upper(bytes)
}

fn unhex(id: &str) -> Result<[u8; 8]> {
    hex::decode(id).ok().and_then(|bytes| bytes.try_into().ok()).ok_or_else(|| Error::new(format!("Unknown item {id}.")))
}

/// The bag that starts here. `third` is the size of the last kind of entry.
pub fn bag(data: &[u8], at: usize, third: usize) -> Result<Bag> {
    let id = data.at::<8>(at)?;
    let [items, ids, others] = [data.u32(at + 8)? as usize, data.u32(at + 12)? as usize, data.u32(at + 16)? as usize];
    let end = at + HEAD + items * LINE + ids * 8 + others * third;
    if items > 20_000 || ids > 20_000 || others > 20_000 || end > data.len() { bail!("This save is not in a known format."); }
    let lines = (0..items).map(|index| at + HEAD + index * LINE).map(|at| Ok(Line { at, id: hex(&data.at::<8>(at)?), quantity: data.i32(at + 8)?.into() })).collect::<Result<_>>()?;
    Ok(Bag { id, lines, end })
}

/// Yggdrasil's Dew: each one gives two points of a stat.
pub const DEWS: [(&str, &str, &str); 6] = [("Strength", "Strength", "CC1B3E5C878842B3"), ("Runic", "Runic", "623486F325B97A3A"), ("Defense", "Defense", "418F903C792C6B9C"), ("Vitality", "Vitality", "6D92A12B3DC4A427"), ("Luck", "Luck", "F3CBC3D285BFB35D"), ("Cooldown", "Cooldown", "6A13DB1C163C952D")];
pub const HACKSILVER: &str = "9E5240D27406E85A";
pub const EXPERIENCE: &str = "8A9A9B831CF67C9C";
/// The most the games take without trouble.
pub const PLENTY: i64 = 999_999_999;

/// A number of the character that is the quantity of an item.
pub fn counted(lines: &[&Line], key: &str, label: &str, id: &str, group: &str, note: &str) -> Option<Value> {
    let held = lines.iter().find(|line| line.id == id)?.quantity.max(0);
    let shown = labeled(field(key, held, group, 0, PLENTY.max(held)), label);
    Some(if note.is_empty() { shown } else { noted(shown, note) })
}

pub fn stats(lines: &[&Line]) -> Vec<Value> {
    DEWS.iter().filter_map(|(key, label, id)| counted(lines, key, label, id, "Yggdrasil's Dew", "Two points of the stat for each one.")).collect()
}

/// Which item a number of the character is.
pub fn item_of(key: &str) -> Option<(&'static str, &'static str)> {
    match key {
        "Hacksilver" => Some(("Hacksilver", HACKSILVER)),
        "Experience" => Some(("Kratos XP", EXPERIENCE)),
        _ => DEWS.iter().find(|dew| dew.0 == key).map(|dew| (dew.1, dew.2)),
    }
}

/// Every stat of Yggdrasil's Dew that is lower than this.
pub fn stronger(fields: &[Value]) -> Map<String, Value> {
    fields.iter().filter(|field| DEWS.iter().any(|dew| field["key"] == dew.0)).filter_map(|field| {
        let most = if field["key"] == "Vitality" { 5000 } else { 1000 };
        field["value"].as_i64().filter(|now| *now < most).map(|_| (field["key"].string(), most.into()))
    }).collect()
}

pub fn put_quantity(data: &mut [u8], line: &Line, quantity: i64) -> Result<()> {
    data.put32(line.at + 8, quantity)
}

pub fn put_item(data: &mut [u8], line: &Line, id: &str, quantity: i64) -> Result<()> {
    data.set(line.at, &unhex(id)?)?;
    put_quantity(data, line, quantity)
}

/// The changes the two Norse games share: numbers, quantities, replaced and removed items.
pub fn change_lines(data: &mut [u8], names: &Names, all: &[Line], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let find = |at: &str| all.iter().find(|line| line.at.to_string() == at).ok_or_else(|| Error::new("This item is no longer in the save."));
    let known = |id: &str| names.index.get(id).ok_or_else(|| Error::new(format!("Unknown item {id}.")));
    for (key, value) in each(changes, "fields") {
        let Some((label, id)) = item_of(key) else { bail!("Unknown value {key}.") };
        let line = all.iter().find(|line| line.id == id).ok_or_else(|| Error::new(format!("{label} is not in this save yet.")))?;
        let value = clamp(value, 0, PLENTY.max(line.quantity), label)?;
        put_quantity(data, line, value)?;
        done.push(format!("{label} = {value}"));
    }
    for (at, new) in each(changes, "replace") {
        let line = find(at)?;
        let (_, old, _) = known(&line.id)?;
        let id = new.key("id").text();
        let (_, name, most) = known(id)?;
        let quantity = if *most > 0 { line.quantity.clamp(1, *most) } else { line.quantity.max(1) };
        put_item(data, line, id, quantity)?;
        done.push(replaced(old, name));
    }
    for (at, quantity) in each(changes, "quantities") {
        let line = find(at)?;
        let quantity = clamp(quantity, 0, PLENTY.max(line.quantity), "Quantity")?;
        put_quantity(data, line, quantity)?;
        done.push(format!("{} x{quantity}", known(&line.id)?.1));
    }
    for at in list(changes, "remove") {
        let line = find(at.text())?;
        put_quantity(data, line, 0)?;
        done.push(format!("{} removed", known(&line.id)?.1));
    }
    Ok(())
}
