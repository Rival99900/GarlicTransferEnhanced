//! Elden Ring Nightreign (PS4 and PS5 saves, memory.dat).
//!
//! Layout, relic and effect tables from alfizari's Nightreign Relic Editor
//! (https://github.com/alfizari/Elden-Ring-Nightreign-Save-Editor, MIT),
//! rewritten.
//!
//! memory.dat: a 0x80-byte header starting with 4B 01 34 1B, ten character
//! slots of 0x100000 bytes, then the regulation. A slot starts with 5120 item
//! states (weapon, armor and relic states are longer than the empty ones), then
//! the body: player name, Murks, Sigs and the 3065 inventory entries. Sizes and
//! places changed with a game update; the ones that give the right number of
//! inventory entries are used.
//!
//! A relic keeps its effects in its state. The game checks them: every effect
//! must belong to the lists of this relic, two effects of the same family
//! exclude each other, and they are written in a fixed order. The editor
//! follows the same rules, so an edited relic stays one the game can give.
use super::common::*;
use super::er::memory_file;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MAGIC: [u8; 4] = [0x4B, 1, 0x34, 0x1B];
const HEADER: usize = 0x80;
const SLOT: usize = 0x10_0000;
const SLOTS: usize = 10;
const STATES: usize = 5120;
const KEPT_STATES: usize = 84; // the first states always stay empty
const ENTRIES: usize = 3065;
const ENTRY: usize = 14; // handle, quantity, order, favorite, new
const WEAPON: u32 = 0x8000_0000;
const ARMOR: u32 = 0x9000_0000;
const GOODS: u32 = 0xB000_0000;
const RELIC: u32 = 0xC000_0000;
/// (start of the states, size of a weapon and of a relic, place of the entry count after the name)
const LAYOUTS: [(usize, usize, usize, usize); 3] = [(0x10, 80, 72, 0x594), (0x14, 88, 80, 0x5B8), (0x10, 88, 80, 0x5B8)];
const FREE_STATE: [u8; 8] = [0, 0, 0, 0, 255, 255, 255, 255];
const NAME: usize = 0x94;
const MURKS: usize = NAME + 52;
const SIGS: usize = NAME - 64;
const EFFECTS: usize = 16; // in a relic state, three numbers
const CURSES: usize = 56;
const NONE: u32 = u32::MAX;
const TAIL_KEPT: usize = 0x1C; // last bytes of a slot, never moved

fn memory(path: &Path) -> Result<(PathBuf, Vec<u8>)> {
    let path = memory_file(path, "Nightreign")?;
    let data = files::read(&path)?;
    if !data.starts_with(&MAGIC) || data.len() < HEADER + SLOT * SLOTS {
        bail!("This memory.dat is not a Nightreign save.");
    }
    Ok((path, data))
}

fn slot_range(index: usize) -> std::ops::Range<usize> {
    HEADER + index * SLOT..HEADER + (index + 1) * SLOT
}

/// One character slot: its item states and its body.
struct Slot { head: Vec<u8>, states: Vec<Vec<u8>>, body: Vec<u8>, deep: bool, count: usize, name: String, index: HashMap<u32, usize>, worn: HashSet<u32> }

impl Slot {
    fn new(data: &[u8]) -> Result<Self> {
        LAYOUTS.into_iter().find_map(|layout| Self::read(data, layout).ok().flatten()).ok_or_else(|| Error::new("This slot does not look like a Nightreign character."))
    }

    fn read(data: &[u8], (start, weapon, relic, count): (usize, usize, usize, usize)) -> Result<Option<Self>> {
        let (mut states, mut at) = (Vec::with_capacity(STATES), start);
        for _ in 0..STATES {
            let size = match data.u32(at)? & 0xF000_0000 { WEAPON => weapon, ARMOR => 16, RELIC => relic, _ => 8 };
            let Some(state) = data.get(at..at + size) else { return Ok(None) };
            states.push(state.to_vec());
            at += size;
        }
        let body = data[at..].to_vec();
        let index = states.iter().enumerate().filter_map(|(index, state)| Some((state.u32(0).ok().filter(|handle| *handle != 0)?, index))).collect();
        let mut slot = Self { head: data[..start].to_vec(), states, deep: relic == 80, count: NAME + count, name: name_at(&body, NAME)?, body, index, worn: HashSet::new() };
        let handles = slot.entries().map(|at| slot.body.u32(at)).collect::<Result<Vec<_>>>()?;
        let used = handles.iter().filter(|handle| **handle != 0).count();
        let mut seen = HashSet::new();
        slot.worn = slot.body.windows(4).filter(|bytes| bytes[3] == (RELIC >> 24) as u8 && bytes[2] & 0x80 != 0).map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            .filter(|handle| slot.index.contains_key(handle) && !seen.insert(*handle)).collect();
        let valid = !slot.name.is_empty() && printable(&slot.name) && used > 0 && slot.body.u32(slot.count)? as usize == used;
        Ok(valid.then_some(slot))
    }

    fn entries(&self) -> impl Iterator<Item = usize> {
        let first = self.count + 4;
        (0..ENTRIES).map(move |index| first + index * ENTRY)
    }

    /// The handles that are more than once in the body: the worn relics.
    fn wears(&self, handle: u32) -> bool {
        self.worn.contains(&handle)
    }

    fn write(&self) -> Vec<u8> {
        let mut out = [self.head.clone(), self.states.concat(), self.body.clone()].concat();
        if out.len() > SLOT {
            // Taken from the unused end of the slot.
            out.drain(SLOT - TAIL_KEPT..out.len() - TAIL_KEPT);
        } else {
            let at = out.len() - TAIL_KEPT;
            out.splice(at..at, vec![0; SLOT - out.len()]);
        }
        out
    }

    fn values(&self, state: &[u8], at: usize) -> Result<[u32; 3]> {
        Ok([state.u32(at)?, state.u32(at + 4)?, state.u32(at + 8)?])
    }

    /// The effects and the curses of a relic.
    fn effects(&self, state: &[u8]) -> Result<([u32; 3], [u32; 3])> {
        Ok((self.values(state, EFFECTS)?, if self.deep { self.values(state, CURSES)? } else { [NONE; 3] }))
    }

    fn write_effects(&self, state: &mut [u8], (effects, curses): ([u32; 3], [u32; 3])) -> Result<()> {
        state.put_all(EFFECTS, &effects)?;
        if self.deep { state.put_all(CURSES, &curses) } else { Ok(()) }
    }
}

struct Relic { name: String, color: String, deep: bool, pools: [String; 6] }

struct Effect { name: String, family: i64, order: i64 }

/// The game's relics, effects and the lists each slot of a relic draws from.
struct Relics { relics: HashMap<u32, Relic>, effects: BTreeMap<u32, Effect>, names: Vec<u32>, pools: HashMap<String, Vec<u32>>, need_curse: HashSet<u32>, data: Value }

fn relics() -> &'static Relics {
    static RELICS: OnceLock<Relics> = OnceLock::new();
    RELICS.get_or_init(|| {
        let data = Table::new(include_str!("../../data/save-editors/nightreign/relics.json")).0;
        let rows = |name: &str| crate::js::list(&data[name]).to_vec();
        let numbers = |value: &Value| -> Vec<u32> { crate::js::list(value).iter().map(|value| value.as_u64().unwrap_or(0) as u32).collect() };
        let relic = |row: &Value| Relic { name: row[1].string(), color: row[2].string(), deep: row[3].truthy(), pools: std::array::from_fn(|index| row[4][index].string()) };
        let effect = |row: &Value| Effect { name: row[1].string(), family: row[2].as_i64().unwrap_or(-1), order: row[3].as_i64().unwrap_or(0) };
        Relics {
            relics: rows("relics").iter().map(|row| (number(row, 0), relic(row))).collect(),
            effects: rows("effects").iter().map(|row| (number(row, 0), effect(row))).collect(),
            names: rows("effects").iter().map(|row| number(row, 0)).collect(),
            pools: data["pools"].as_object().into_iter().flatten().map(|(pool, effects)| (pool.clone(), numbers(effects))).collect(),
            need_curse: numbers(&data["needCurse"]).into_iter().collect(),
            data,
        }
    })
}

fn plural(count: usize) -> &'static str {
    if count > 1 { "s" } else { "" }
}

impl Relics {
    fn label(&self, relic: &Relic) -> String {
        let (effects, curses) = relic.pools.split_at(3);
        let lists: Vec<&Vec<u32>> = effects.iter().filter(|pool| !pool.is_empty()).map(|pool| &self.pools[pool]).collect();
        let about = if lists.iter().all(|list| list.len() == 1) {
            lists.iter().map(|list| self.effects[&list[0]].name.as_str()).collect::<Vec<_>>().join(" / ")
        } else {
            let curses = curses.iter().filter(|pool| !pool.is_empty()).count();
            format!("{} effect{} to choose{}", lists.len(), plural(lists.len()), if curses > 0 { format!(", {curses} curse{}", plural(curses)) } else { String::new() })
        };
        format!("{} ({}) - {about}", relic.name, relic.color)
    }

    /// Puts the lists in the order of the effects (the save sorts the
    /// effects): (list of effects, list of curses) for each one.
    fn matching<'a>(&self, relic: &'a Relic, effects: &[u32; 3]) -> Option<[(&'a str, &'a str); 3]> {
        const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
        let fits = |effect: &u32, pool: &str| if pool.is_empty() { *effect == NONE } else { self.pools[pool].contains(effect) };
        let order = ORDERS.into_iter().find(|order| effects.iter().zip(order).all(|(effect, at)| fits(effect, &relic.pools[*at])))?;
        Some(order.map(|at| (relic.pools[at].as_str(), relic.pools[at + 3].as_str())))
    }

    /// The effects and curses in the order the game writes them.
    fn check(&self, relic: &Relic, effects: [u32; 3], curses: [u32; 3]) -> Result<([u32; 3], [u32; 3])> {
        let name = &relic.name;
        if self.matching(relic, &effects).is_none() {
            bail!("{name}: these effects cannot be together on this relic.");
        }
        let families: Vec<i64> = effects.iter().filter(|effect| **effect != NONE).map(|effect| self.effects[effect].family).filter(|family| *family != -1).collect();
        if families.iter().collect::<HashSet<_>>().len() != families.len() {
            bail!("{name}: two effects of the same family exclude each other.");
        }
        // Curses go with the effects that need one, in the order they were chosen.
        let mut chosen = curses.into_iter().filter(|curse| *curse != NONE);
        let mut rows = [(0, 0, 0); 3];
        for (row, effect) in rows.iter_mut().zip(effects) {
            let mut curse = NONE;
            if self.need_curse.contains(&effect) {
                curse = chosen.next().ok_or_else(|| Error::new(format!("{name}: \"{}\" needs a curse.", self.effects[&effect].name)))?;
                if !relic.pools[3..].iter().any(|pool| !pool.is_empty() && self.pools[pool].contains(&curse)) {
                    bail!("{name}: this curse is not one of this relic.");
                }
            }
            *row = (if effect == NONE { 1 << 40 } else { self.effects[&effect].order }, effect, curse);
        }
        rows.sort_unstable();
        Ok((rows.map(|row| row.1), rows.map(|row| row.2)))
    }

    /// First effects that fit together, for a relic just added.
    fn standard(&self, relic: &Relic) -> Result<([u32; 3], [u32; 3])> {
        let (mut effects, mut families) = ([NONE; 3], HashSet::new());
        for (effect, pool) in effects.iter_mut().zip(&relic.pools).filter(|(_, pool)| !pool.is_empty()) {
            let free = |family: i64| family == -1 || !families.contains(&family);
            *effect = *self.pools[pool].iter().find(|effect| free(self.effects[effect].family)).ok_or_else(|| Error::new(format!("{}: these effects cannot be together on this relic.", relic.name)))?;
            families.insert(self.effects[effect].family);
        }
        let curse = relic.pools[3..].iter().find(|pool| !pool.is_empty()).map_or(NONE, |pool| self.pools[pool][0]);
        self.check(relic, effects, [curse; 3])
    }
}

fn goods() -> &'static HashMap<u32, String> {
    static NAMES: OnceLock<HashMap<u32, String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let table = Table::new(include_str!("../../data/save-editors/nightreign/items.json"));
        crate::js::list(&table.0["Names only"]).iter().map(|row| (number(row, 0), row[1].string())).collect()
    })
}

fn relic_id(state: &[u8]) -> Result<u32> {
    Ok(state.u32(4)? & 0xFF_FFFF)
}

fn inventory(slot: &Slot) -> Result<Vec<Value>> {
    let relics = relics();
    let mut inventory = Vec::new();
    for at in slot.entries() {
        let (handle, quantity) = (slot.body.u32(at)?, slot.body.u32(at + 4)?);
        let state = slot.index.get(&handle).map(|index| &slot.states[*index]);
        match (handle & 0xF000_0000, state) {
            (GOODS, _) => {
                let id = handle & 0xFF_FFFF;
                inventory.push(json!({ "ref": at.to_string(), "id": handle, "category": "Items", "quantity": quantity, "max": quantity, "place": BAG,
                    "name": goods().get(&id).cloned().unwrap_or_else(|| format!("Unknown item {id}")), "editable": false, "removable": false }));
            }
            (RELIC, Some(state)) => {
                let id = relic_id(state)?;
                let relic = relics.relics.get(&id);
                let name = relic.map_or_else(|| format!("Unknown relic {id}"), |relic| if relic.color.is_empty() { relic.name.clone() } else { format!("{} ({})", relic.name, relic.color) });
                let mut item = json!({ "ref": at.to_string(), "id": id, "category": "Relics", "name": name, "quantity": 1, "max": 1, "editable": false, "removable": true, "place": BAG });
                if let Some(relic) = relic {
                    item["color"] = relic.color.clone().into();
                    item["replaceable"] = true.into();
                }
                // A handle found anywhere else means that a character wears the relic.
                if slot.wears(handle) {
                    item["worn"] = true.into();
                    item["note"] = "Worn".into();
                    item["removable"] = false.into();
                    item["replaceable"] = false.into();
                }
                let (effects, curses) = slot.effects(state)?;
                let mut entries = Vec::new();
                let unknown = effects == [NONE; 3] && relic.is_none();
                if let Some(lists) = relic.and_then(|relic| relics.matching(relic, &effects)) {
                    for (index, (pool, _)) in lists.iter().enumerate().filter(|(_, lists)| !lists.0.is_empty()) {
                        entries.push(json!({ "key": format!("effect{}", index + 1), "label": format!("Effect {}", index + 1), "value": effects[index], "pool": pool }));
                    }
                    for (index, (_, pool)) in lists.iter().enumerate().filter(|(_, lists)| !lists.1.is_empty() && slot.deep) {
                        entries.push(json!({ "key": format!("curse{}", index + 1), "label": format!("Curse {}", index + 1), "value": curses[index], "pool": pool, "optional": true }));
                    }
                    item["effects"] = entries.into();
                } else if unknown {
                    item["effects"] = json!([]);
                } else {
                    item["warning"] = "Its effects are not ones the game gives on this relic: they are left as they are.".into();
                }
                inventory.push(item);
            }
            _ => {}
        }
    }
    Ok(inventory)
}

fn show(index: usize, data: &[u8]) -> Result {
    let slot = Slot::new(data)?;
    let fields = [field("Name", slot.name.clone(), "Character", 1, 16), field("Murks", slot.body.u32(MURKS)?, "Character", 0, 999_999_999),
        field("Sigs", slot.body.u32(SIGS)?, "Character", 0, 999_999_999)];
    let inventory = inventory(&slot)?;
    let can_add: &[&str] = if inventory.iter().all(|item| item.get("effects").is_none()) { &[] } else if slot.deep { &["Relics", "Deep relics"] } else { &["Relics"] };
    Ok(json!({ "id": index.to_string(), "file": "memory.dat", "slot": index + 1, "name": slot.name, "fields": fields, "inventory": inventory,
        "separateCopies": ["Relics", "Deep relics"], "canAdd": can_add, "places": [place(BAG, "Inventory", ENTRIES)], "groups": [["Relics", "Deep relics"]], "warnings": [] }))
}

pub fn inspect(path: &Path) -> Result {
    let (_, data) = memory(path)?;
    let characters: Vec<Value> = (0..SLOTS).filter_map(|index| show(index, &data[slot_range(index)]).ok()).collect();
    if characters.is_empty() {
        bail!("No Nightreign character found in this memory.dat.");
    }
    let relics = relics();
    let names: Map<String, Value> = relics.names.iter().map(|id| (id.to_string(), relics.effects[id].name.clone().into())).collect();
    Ok(json!({ "editor": "nightreign", "characters": characters, "effectNames": names, "effectPools": relics.data["pools"] }))
}

// ---- Changes ----

fn entry(slot: &Slot, reference: &str) -> Result<(usize, u32)> {
    let found = reference.parse().ok().filter(|at| slot.entries().any(|entry| entry == *at));
    let found = found.and_then(|at| Some((at, slot.body.u32(at).ok()?))).filter(|(_, handle)| handle & 0xF000_0000 == RELIC && slot.index.contains_key(handle));
    found.ok_or_else(|| Error::new("This relic is no longer in the inventory."))
}

fn add(slot: &mut Slot, item: &Value, done: &mut Vec<String>) -> Result<()> {
    let id = id(item.key("id"))?;
    let Some(relic) = relics().relics.get(&id) else { bail!("Unknown relic {id}.") };
    if relic.deep && !slot.deep {
        bail!("This save comes from a game version without deep relics.");
    }
    let is_relic = |state: &Vec<u8>| state.u32(0).is_ok_and(|handle| handle & 0xF000_0000 == RELIC);
    let model = slot.states.iter().find(|state| is_relic(state)).cloned().ok_or_else(|| Error::new("Get one relic in the game first: the editor copies its format."))?;
    let copies = clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
    for _ in 0..copies {
        let used: Vec<usize> = slot.states.iter().enumerate().filter(|(_, state)| is_relic(state)).map(|(index, _)| index).collect();
        let (first, last) = (used[0], used[used.len() - 1]);
        // Between the other relics, or else as close to them as possible.
        let free = (KEPT_STATES..STATES).filter(|index| slot.states[*index].u32(0).is_ok_and(|handle| handle == 0))
            .min_by_key(|index| (!(first..=last).contains(index), *index > last, index.abs_diff(first).min(index.abs_diff(last))));
        let entry = slot.entries().find(|at| slot.body.u32(*at).is_ok_and(|handle| handle == 0));
        let number = slot.index.keys().map(|handle| handle & 0xFFFF).max().unwrap_or(0) + 1;
        let (Some(free), Some(entry)) = (free, entry.filter(|_| number <= 0xFFFF)) else { bail!("The inventory is full.") };
        let handle = RELIC | 0x80_0000 | number;
        let mut state = model.clone();
        state.put_all(0, &[handle, 0x8000_0000 | id, 0x8000_0000 | id])?;
        slot.write_effects(&mut state, relics().standard(relic)?)?;
        slot.states[free] = state;
        slot.index.insert(handle, free);
        let order = slot.entries().map(|at| slot.body.u32(at + 8)).collect::<Result<Vec<_>>>()?.into_iter().max().unwrap_or(0) + 1;
        slot.body.put_all(entry, &[handle, 1, order])?;
        slot.body.set(entry + 12, &[0, 1])?;
        let count = i64::from(slot.body.u32(slot.count)?) + 1;
        slot.body.put32(slot.count, count)?;
    }
    done.push(added(&relic.name, None, copies));
    Ok(())
}

fn change_relics(slot: &mut Slot, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let relics = relics();
    for (reference, chosen) in each(changes, "effects") {
        let index = slot.index[&entry(slot, reference)?.1];
        let mut state = slot.states[index].clone();
        let id = relic_id(&state)?;
        let Some(relic) = relics.relics.get(&id) else { bail!("Unknown relic {id}.") };
        let (mut effects, mut curses) = slot.effects(&state)?;
        for (key, value) in chosen.as_object().into_iter().flatten() {
            let place = |name: &str| key.strip_prefix(name).and_then(|number| number.parse::<usize>().ok()).filter(|number| (1..=3).contains(number));
            let value = if value.is_null() || value == "" { NONE } else { self::id(value)? };
            match (place("effect"), place("curse")) {
                (Some(number), _) => effects[number - 1] = value,
                (_, Some(number)) => curses[number - 1] = value,
                _ => bail!("Unknown entry {key}."),
            }
        }
        slot.write_effects(&mut state, relics.check(relic, effects, curses)?)?;
        slot.states[index] = state;
        let names: Vec<&str> = effects.iter().filter(|effect| **effect != NONE).map(|effect| relics.effects[effect].name.as_str()).collect();
        done.push(format!("{}: {}", relic.name, names.join(", ")));
    }
    for (reference, new) in each(changes, "replace") {
        let (_, handle) = entry(slot, reference)?;
        let id = id(new.key("id"))?;
        let Some(relic) = relics.relics.get(&id) else { bail!("Unknown relic {id}.") };
        if slot.wears(handle) {
            bail!("A character wears this relic: take it off in the game first.");
        }
        if relic.deep && !slot.deep {
            bail!("This save comes from a game version without deep relics.");
        }
        let index = slot.index[&handle];
        let mut state = slot.states[index].clone();
        let old = relics.relics.get(&relic_id(&state)?).map_or("Relic", |relic| &relic.name);
        state.put_all(4, &[0x8000_0000 | id, 0x8000_0000 | id])?;
        slot.write_effects(&mut state, relics.standard(relic)?)?;
        slot.states[index] = state;
        done.push(replaced(old, &relic.name));
    }
    for reference in list(changes, "remove") {
        let (at, handle) = entry(slot, &reference.string())?;
        if slot.wears(handle) {
            bail!("A character wears this relic: take it off in the game first.");
        }
        let index = slot.index.remove(&handle).unwrap();
        let id = relic_id(&slot.states[index])?;
        slot.states[index] = FREE_STATE.to_vec();
        slot.body.set(at, &[0; ENTRY])?;
        let count = i64::from(slot.body.u32(slot.count)?) - 1;
        slot.body.put32(slot.count, count)?;
        done.push(format!("{} removed", relics.relics.get(&id).map_or("Relic", |relic| &relic.name)));
    }
    list(changes, "add").iter().try_for_each(|item| add(slot, item, done))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (path, mut data) = memory(path)?;
    let range = slot_range(clamp_or(changes.key("character"), -1, 0, SLOTS as i64 - 1, "Character")? as usize);
    let mut slot = Slot::new(&data[range.clone()])?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        match key {
            "Murks" | "Sigs" => {
                let number = clamp(value, 0, 999_999_999, key)?;
                slot.body.put32(if key == "Murks" { MURKS } else { SIGS }, number)?;
                done.push(format!("{key} = {number}"));
            }
            "Name" => {
                let (name, bytes) = new_name(value, 16, 32)?;
                slot.body.set(NAME, &bytes)?;
                done.push(format!("Name = {name}"));
            }
            _ => {}
        }
    }
    change_relics(&mut slot, changes, &mut done)?;
    let written = slot.write();
    Slot::new(&written)?; // the edited slot must still read
    data[range].copy_from_slice(&written);
    write(&path, &data)?;
    Ok(json!({ "written": [files::name_of(&path)], "changes": done }))
}

pub fn catalog() -> Value {
    let relics = relics();
    let (mut standard, mut deep) = (Vec::new(), Vec::new());
    for id in crate::js::list(&relics.data["offered"]) {
        let relic = &relics.relics[&(id.as_u64().unwrap_or(0) as u32)];
        if relic.deep { &mut deep } else { &mut standard }.push(json!({ "id": id, "name": relics.label(relic) }));
    }
    json!({ "Relics": standard, "Deep relics": deep })
}
