//! Black Myth: Wukong (PS5 saves, ue4savegame.dpx.sav).
//!
//! The save is a message of Protocol Buffers: a header with a checksum, and the
//! archive, mixed with a fixed key of eight bytes. The format, the limits and the
//! names come from ltkien0105/black-myth-wukong-save-editor (MIT), and were
//! checked again on real PS5 saves. A field that is not known stays as it is.
use super::common::*;
use super::proto::{pack, packed, Message, Value as Field};
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use md5::{Digest, Md5};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const KEY: [u8; 8] = [0x7B, 0x5C, 0xDA, 0x91, 0x3E, 0xFC, 0xDA, 0x37];
const SALT: &[u8] = b"lhx2tkh6lj1wj8jmrgs3k1xb2brusehx";

const BASE: [u32; 3] = [1, 1, 1];
const HELD: [u32; 3] = [1, 1, 2];
const LOADOUT: [u32; 4] = [1, 1, 3, 1];
const GROWTH: [u32; 4] = [1, 1, 3, 2];
const PROGRESS: [u32; 3] = [1, 1, 3];
const CLOCK: [u32; 4] = [1, 2, 1, 1];
// Lists of the bag.
const MONEY: u32 = 1;
const ITEMS: u32 = 2;
const GEAR: u32 = 3;
const PILLS: u32 = 4;
const DRINKS: u32 = 5;
const COUNTERS: u32 = 6;
const SPIRITS: u32 = 7;
// A piece of equipment: its ID, its number in this save, the weapons made along the way.
const ID: u32 = 1;
const SERIAL: u32 = 4;
const BUILDS: u32 = 5;
const COUNTER_BUILDS: u32 = 3;
const COUNTER_DRINKS: u32 = 6;
/// A weapon left by the developers, that no player can get.
const TEST_WEAPON: u64 = 19998;
/// The armour and the staff of the opening fight: they are not for the rest of the game.
const PROLOGUE: [u64; 5] = [10501, 10502, 10503, 10504, 15999];

const LEVEL_MAX: i64 = 342;
const SPARKS_MAX: i64 = 9999;
const CYCLES_MAX: i64 = 99;
const CURIO_SLOTS: i64 = 5;
const SPIRIT_LEVEL: u32 = 5;
/// A found pill can count once more in each New Game+: these are left alone.
const FOUND_PILLS_MOST: i64 = 15;

const EDITABLE: [&str; 5] = ["Materials", "Ingredients", "Medicines", "Soaks", "Seeds"];
const GEAR_SINGLE: [&str; 10] = ["Weapons", "Headgear", "Armour", "Bracers", "Leg armour", "Gourds", "Vessels", "Curios", "Spirits", "Drinks"];

macro_rules! table {
    ($name:ident, $file:literal) => {
        fn $name() -> &'static Table {
            static TABLE: OnceLock<Table> = OnceLock::new();
            TABLE.get_or_init(|| Table::new(crate::data::text(concat!("save-editors/wukong/", $file))))
        }
    };
}
table!(items, "items.json");
table!(gear, "gear.json");
table!(world, "world.json");

/// The experience needed to leave each level.
fn steps() -> &'static [i64] {
    static STEPS: OnceLock<Vec<i64>> = OnceLock::new();
    STEPS.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/wukong/levels.json")).expect("the levels are valid"))
}

fn rows(name: &str) -> &'static [Value] {
    crate::js::list(&world().0[name])
}

fn row_of(table: &'static Table, id: u64) -> Option<(&'static str, &'static Value)> {
    table.rows().find_map(|(category, rows)| rows.iter().find(|row| row[0] == id).map(|row| (category, row)))
}

fn name_of(table: &'static Table, id: u64) -> String {
    row_of(table, id).map_or_else(|| format!("Item {id}"), |(_, row)| row[1].string())
}

fn gear_name(id: u64) -> String {
    if id == TEST_WEAPON { "Test weapon of the developers".into() } else { name_of(gear(), id) }
}

/// What the game lets you carry of an item.
fn carried(id: u64) -> i64 {
    row_of(items(), id).and_then(|(_, row)| row[2].as_i64()).unwrap_or(999)
}

fn drink_name(id: u64) -> String {
    rows("drinks").iter().find(|row| row[0] == id).map_or_else(|| format!("Drink {id}"), |row| row[1].string())
}

/// The kind of equipment an ID is for, even without a name in the table.
fn gear_category(id: u64) -> &'static str {
    row_of(gear(), id).map(|(category, _)| category).unwrap_or(match id {
        15000..16000 | TEST_WEAPON => "Weapons",
        16000..17000 => "Curios",
        18000..19000 => "Gourds",
        19000.. => "Vessels",
        _ => ["Headgear", "Armour", "Bracers", "Leg armour"][((id % 10).clamp(1, 4) - 1) as usize],
    })
}

/// The most of a pill the game lets you take. Past it, every stat of the
/// character turns into -2,147,483,648, and he no longer deals damage.
fn pill_limit(id: u64) -> i64 {
    rows("pills").iter().find(|row| row[0] == id).and_then(|row| row[4].as_i64()).unwrap_or(1)
}

fn too_many(id: u64, count: i64) -> bool {
    count > if (1003..=1005).contains(&id) { FOUND_PILLS_MOST } else { pill_limit(id) }
}

/// The weapons made from one another: the game keeps one weapon for each tree.
fn tree(id: u64) -> Vec<u64> {
    let ids = |tree: &Value| crate::js::list(tree).iter().filter_map(Value::as_u64).collect::<Vec<_>>();
    rows("trees").iter().map(ids).find(|tree| tree.contains(&id)).unwrap_or_else(|| vec![id])
}

/// 8511 is the spirit 8011 at level 5.
fn spirit(id: u64) -> (u64, u32) {
    (8000 + id % 100, ((id.saturating_sub(8000)) / 100) as u32)
}

fn spirit_name(base: u64) -> String {
    rows("spirits").iter().find(|row| row[0] == base).map_or_else(|| format!("Spirit {base}"), |row| row[1].string())
}

// ---- The file ----

struct Save { outer: Message, mixed: bool, archive: Message }

fn mix(data: &[u8]) -> Vec<u8> {
    data.iter().enumerate().map(|(at, byte)| byte ^ KEY[at % 8]).collect()
}

fn checksum(payload: &[u8]) -> String {
    hex::encode(Md5::new().chain_update(payload).chain_update(SALT).finalize())
}

impl Save {
    fn read(data: &[u8]) -> Result<Self> {
        let other = || Error::new("This is not a Black Myth: Wukong save.");
        let outer = Message::read(data).map_err(|_| other())?;
        let header = Message::read(outer.bytes(1)).map_err(|_| other())?;
        let payload = outer.bytes(2);
        if payload.is_empty() || header.bytes(1).len() != 32 {
            return Err(other());
        }
        if header.bytes(1) != checksum(payload).as_bytes() {
            bail!("The checksum of this save is wrong: it is damaged, or it was changed by another tool.");
        }
        let mixed = header.number(8) == 1;
        let clear = if mixed { mix(payload) } else { payload.to_vec() };
        let archive = Message::read(&clear)?;
        if archive.write() != clear || outer.write() != data {
            bail!("This save cannot be written back as it is: nothing was changed.");
        }
        if archive.at(&BASE)?.0.is_empty() || archive.at(&HELD)?.0.is_empty() {
            bail!("This file has no character: open the save of a slot.");
        }
        Ok(Self { outer, mixed, archive })
    }

    fn write(&mut self) -> Result<Vec<u8>> {
        let clear = self.archive.write();
        let payload = if self.mixed { mix(&clear) } else { clear };
        self.outer.edit(&[1], |header| { header.set(1, Field::Bytes(checksum(&payload).into_bytes())); Ok(()) })?;
        self.outer.set(2, Field::Bytes(payload));
        Ok(self.outer.write())
    }

    fn bag(&self) -> Result<Message> {
        self.archive.at(&HELD)
    }
}

fn save_file(path: &Path) -> Result<PathBuf> {
    if !path.is_dir() {
        return if files::is_file(path) { Ok(path.into()) } else { bail!("{} does not exist.", path.display()) };
    }
    let mut found: Vec<PathBuf> = files::entries(path)?.into_iter().filter(|entry| entry.file && entry.name.to_lowercase().ends_with(".sav")).map(|entry| entry.path).collect();
    found.sort();
    found.into_iter().next().ok_or_else(|| Error::new("No ue4savegame.dpx.sav here: choose the decrypted save of the game."))
}

// ---- What the interface shows ----

/// The worn equipment, by its number in this save.
fn worn_gear(loadout: &Message) -> Result<Vec<u64>> {
    let mut found: Vec<u64> = loadout.list(1)?.iter().map(|worn| worn.number(3)).collect();
    if let Some(curios) = loadout.list(10)?.first() {
        found.extend(curios.list(2)?.iter().map(|curio| curio.number(2)));
    }
    found.retain(|serial| *serial > 0);
    Ok(found)
}

fn inventory(save: &Save) -> Result<Vec<Value>> {
    let (bag, loadout) = (save.bag()?, save.archive.at(&LOADOUT)?);
    let (worn, spirit_worn) = (worn_gear(&loadout)?, loadout.list(9)?.first().map(|spirit| spirit.number(1)));
    let mut found = Vec::new();
    for entry in bag.list(GEAR)? {
        let (id, serial) = (entry.number(ID), entry.number(SERIAL));
        let on = worn.contains(&serial);
        let mut item = json!({ "ref": format!("gear:{serial}"), "id": id, "name": gear_name(id), "category": gear_category(id), "quantity": 1, "max": 1, "editable": false, "removable": !on });
        if on {
            item["worn"] = true.into();
            item["note"] = "Worn".into();
        }
        found.push(item);
    }
    for entry in bag.list(SPIRITS)? {
        let id = entry.number(1);
        let (base, level) = spirit(id);
        let mut item = json!({ "ref": format!("spirit:{base}"), "id": base, "name": spirit_name(base), "category": "Spirits", "quantity": 1, "max": 1, "editable": false,
            "removable": false, "level": level, "levelMax": level.max(SPIRIT_LEVEL) });
        if spirit_worn == Some(id) {
            item["worn"] = true.into();
            item["note"] = "Worn".into();
        }
        found.push(item);
    }
    let poured = loadout.number(6);
    for entry in bag.list(DRINKS)? {
        let id = entry.number(1);
        let mut item = json!({ "ref": format!("drink:{id}"), "id": id, "name": drink_name(id), "category": "Drinks", "quantity": 1, "max": 1, "editable": false, "removable": false });
        if poured == id {
            item["worn"] = true.into();
            item["note"] = "Worn".into();
        }
        found.push(item);
    }
    for entry in bag.list(ITEMS)? {
        let (id, quantity) = (entry.number(1), entry.number(2) as i64);
        let category = row_of(items(), id).map(|(category, _)| category);
        let editable = category.is_some_and(|category| EDITABLE.contains(&category));
        found.push(json!({ "ref": format!("item:{id}"), "id": id, "name": name_of(items(), id), "category": category.unwrap_or("Quest items"), "quantity": quantity,
            "max": if editable { quantity.max(QUANTITY_MAX) } else { quantity.max(1) }, "editable": editable, "stack": editable, "removable": editable }));
    }
    Ok(found)
}


/// What the game cannot hold by itself, and the values to go back to.
fn repairs(save: &Save, inventory: &[Value]) -> Result<Option<(Vec<&'static str>, Value)>> {
    let (bag, growth) = (save.bag()?, save.archive.at(&GROWTH)?);
    let level = save.archive.at(&BASE)?.number(4) as i64;
    let (mut found, mut fields, mut quantities) = (Vec::new(), Map::new(), Map::new());
    let start: i64 = steps().iter().take(level.clamp(1, LEVEL_MAX) as usize - 1).sum();
    if level > LEVEL_MAX {
        found.push("a level over 342");
        fields.insert("Level".into(), LEVEL_MAX.into());
    }
    let exp = growth.number(1) as i64;
    if level > LEVEL_MAX || exp < 0 || steps().get(level.max(1) as usize - 1).is_some_and(|step| exp >= *step) || growth.number(7) as i64 != start + exp {
        found.push("an experience total that does not match the level");
        fields.insert("Exp".into(), 0.into());
    }
    for pill in bag.list(PILLS)? {
        let id = pill.number(1);
        if rows("pills").iter().any(|row| row[0] == id) && too_many(id, pill.number(2) as i64) {
            fields.insert(format!("Pill{id}"), pill_limit(id).into());
        }
    }
    if fields.keys().any(|key| key.starts_with("Pill")) {
        found.push("more pills than the game lets you take, which turns the stats negative (no damage, no health)");
    }
    for item in inventory.iter().filter(|item| item["editable"] == true) {
        let most = carried(item["id"].as_u64().unwrap_or(0));
        if item["quantity"].as_i64().is_some_and(|quantity| quantity > most) {
            quantities.insert(item["ref"].string(), most.into());
        }
    }
    if !quantities.is_empty() {
        found.push("stacks larger than the game allows");
    }
    // The same curio or armour several times: the worn one stays, or the first.
    let mut remove: Vec<Value> = Vec::new();
    let mut kept: Vec<&Value> = Vec::new();
    let equipment = || inventory.iter().filter(|item| item["ref"].text().starts_with("gear:"));
    for item in equipment().filter(|item| item["worn"] == true).chain(equipment().filter(|item| item["worn"] != true)) {
        if !kept.contains(&&item["id"]) { kept.push(&item["id"]) } else if item["worn"] != true { remove.push(item["ref"].clone()) }
    }
    if !remove.is_empty() {
        found.push("equipment owned twice");
    }
    if let Some(test) = equipment().find(|item| item["id"] == TEST_WEAPON && item["worn"] != true) {
        found.push("a test weapon of the developers");
        remove.push(test["ref"].clone());
    }
    let counters = bag.list(COUNTERS)?.first().cloned().unwrap_or_default();
    let highest = |list: u32, field: u32| -> Result<u64> { Ok(bag.list(list)?.iter().map(|entry| entry.number(field)).max().unwrap_or(0)) };
    if counters.number(1) < highest(GEAR, SERIAL)? || counters.number(2) < highest(SPIRITS, 2)? {
        found.push("counters behind the equipment");
        fields.entry("Exp").or_insert_with(|| exp.max(0).into());
    }
    let changes = json!({ "fields": fields, "quantities": quantities, "remove": remove });
    Ok((!found.is_empty()).then_some((found, changes)))
}

fn presets(save: &Save, inventory: &[Value], fields: &[Value], relics: &[Value]) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    let below = |key: &str, most: i64| fields.iter().any(|field| field["key"] == key && field["value"].as_i64().is_some_and(|value| value < most));
    if let Some((_, changes)) = repairs(save, inventory)? {
        found.push(preset("repair", "Repair the save", "heart", "Puts back every value the game cannot reach: they can make it crash, for example when a chapter loads.", changes));
    }
    if below("Will", MOST) {
        found.push(preset("money", "All the Will", "soul", "The highest number the save can hold.", json!({ "fields": { "Will": MOST } })));
    }
    if below("Level", LEVEL_MAX) || below("Sparks", 999) {
        found.push(preset("level", "Highest level", "level", "Level 342 and 999 Sparks to spend on talents.", json!({ "fields": { "Level": LEVEL_MAX, "Exp": 0, "Sparks": 999 } })));
    }
    let pills: Map<String, Value> = rows("pills").iter().filter_map(|row| Some((format!("Pill{}", row[0]), row[4].as_i64()?))).filter(|(key, most)| below(key, *most)).map(|(key, most)| (key, most.into())).collect();
    if !pills.is_empty() {
        found.push(preset("pills", "Highest stats", "heart", "Every pill, as many as the game lets you take: more would turn the stats negative.", json!({ "fields": pills })));
    }
    let stacks: Map<String, Value> = inventory.iter().filter(|item| item["editable"] == true).filter_map(|item| {
        let most = carried(item["id"].as_u64()?);
        (item["quantity"].as_i64()? < most).then(|| (item["ref"].string(), most.into()))
    }).collect();
    if !stacks.is_empty() {
        found.push(preset("stacks", "Fill every stack", "bag", "As many of each as the game lets you carry.", json!({ "quantities": stacks })));
    }
    let levels: Map<String, Value> = inventory.iter().filter(|item| item["level"].as_i64() < item["levelMax"].as_i64()).map(|item| (item["ref"].string(), item["levelMax"].clone())).collect();
    if !levels.is_empty() {
        found.push(preset("upgrades", "Every spirit at level 5", "ore", "The spirits you own, at their highest level.", json!({ "levels": levels })));
    }
    let left: Map<String, Value> = relics.iter().filter(|entry| entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect();
    if !left.is_empty() {
        found.push(preset("relics", "Every relic power", "star", "The three powers of each relic you own.", json!({ "panels": { "relics": left } })));
    }
    let owned = |category: &str, id: u64| inventory.iter().any(|item| item["id"] == id && item["category"] == category);
    let builds = built(&save.bag()?)?;
    let missing = |categories: &[&str], wanted: &dyn Fn(u64) -> bool| -> Vec<Value> {
        let table = catalog();
        categories.iter().flat_map(|category| crate::js::list(&table[*category]).iter().filter(|entry| entry["id"].as_u64().is_some_and(|id| wanted(id) && !owned(category, id) && !builds.contains(&id)))
            .map(|entry| merge(entry, json!({ "category": category, "copies": 1 }))).collect::<Vec<_>>()).collect()
    };
    let lowest = |id: u64| !gear().rows().flat_map(|(_, rows)| rows).any(|row| row[0].as_u64().is_some_and(|other| other < id && other / 100 == id / 100 && other % 10 == id % 10));
    let first = |id: u64| id >= 17000 || lowest(id);
    // One armour of each set: the better versions are the same piece.
    let armour = |id: u64| first(id) && !inventory.iter().any(|item| item["id"].as_u64().is_some_and(|other| other < 13000 && id < 13000 && other / 100 == id / 100 && other % 10 == id % 10));
    // The old gourd becomes the next ones, up to the sixth.
    let gourd = |id: u64| id > 18006 || id == 18001 && !(18001..=18006).any(|id| owned("Gourds", id));
    for (id, name, note, add) in [
        ("trophy-spirits", "Trophy: every spirit", "With Full Spirit.", missing(&["Spirits"], &|_| true)),
        ("trophy-curios", "Trophy: every curio", "A Curious Collection.", missing(&["Curios"], &|_| true)),
        ("trophy-armour", "Trophy: every armour", "Mantled with Might.", missing(&["Headgear", "Armour", "Bracers", "Leg armour"], &armour)),
        ("trophy-weapons", "Trophy: every weapon", "Staffs and Spears.", missing(&["Weapons"], &|_| true)),
        ("trophy-gourds", "Trophy: every gourd", "Gourds Gathered.", missing(&["Gourds"], &gourd)),
        ("trophy-drinks", "Trophy: every drink", "Brews and Barrels.", missing(&["Drinks"], &|id| !(2001..=2005).contains(&id))),
        ("trophy-soaks", "Trophy: every soak", "Brewer's Bounty.", missing(&["Soaks"], &|_| true)),
        ("trophy-vessels", "Trophy: every vessel", "Treasure Trove.", missing(&["Vessels"], &|_| true)),
    ] {
        if !add.is_empty() {
            found.push(preset(id, name, "trophy", note, json!({ "add": add })));
        }
    }
    Ok(found)
}

fn curio_slots(loadout: &Message) -> Result<i64> {
    Ok(match loadout.list(10)?.first() { Some(curios) => curios.list(2)?.len() as i64, None => 0 })
}

fn fields(save: &Save) -> Result<Vec<Value>> {
    let (bag, growth, loadout) = (save.bag()?, save.archive.at(&GROWTH)?, save.archive.at(&LOADOUT)?);
    let money = bag.list(MONEY)?.iter().find(|money| money.number(1) == 1).map_or(0, |money| money.number(2)) as i64;
    let level = save.archive.at(&BASE)?.number(4) as i64;
    let show = |key: &str, label: &str, value: i64, group: &str, highest: i64| labeled(field(key, value, group, value.min(0), highest.max(value)), label);
    let mut found = vec![
        noted(field("Level", level, "Character", 1, LEVEL_MAX.max(level)), "The game stops at 342. The Sparks do not change with it."),
        noted(show("Exp", "Experience in this level", growth.number(1) as i64, "Character", steps().iter().copied().max().unwrap_or(0)), "Below what the next level asks for."),
        show("Sparks", "Sparks", growth.number(2) as i64, "Character", SPARKS_MAX),
        show("Will", "Will", money, "Character", MOST),
        noted(show("Cycle", "Cycle", save.archive.at(&PROGRESS)?.number(3) as i64, "Character", CYCLES_MAX), "0 for the first game, 1 for New Game+."),
        labeled(time_field("PlayTime", save.archive.at(&CLOCK)?.float(2) as i64, "Character"), "Play time"),
    ];
    let slots = curio_slots(&loadout)?;
    if slots > 0 {
        found.push(show("CurioSlots", "Curio slots", slots, "Character", CURIO_SLOTS));
    }
    let taken = bag.list(PILLS)?;
    for row in rows("pills") {
        let (id, each) = (row[0].as_u64().unwrap_or(0), row[3].as_i64());
        let most = pill_limit(id);
        let count = taken.iter().find(|pill| pill.number(1) == id).map_or(0, |pill| pill.number(2)) as i64;
        let shown = show(&format!("Pill{id}"), row[1].text(), count, "Pills taken", most);
        found.push(noted(shown, &each.map_or_else(|| format!("{}. The game gives {most}.", row[2].text()), |each| format!("+{each} {} for each one, up to {most}.", row[2].text()))));
    }
    Ok(found)
}

/// The powers of the relics the character has, on or off.
fn relics(growth: &Message) -> Result<Vec<Value>> {
    let slots = growth.list(8)?;
    let mut found = Vec::new();
    for row in rows("relics") {
        let Some(slot) = slots.iter().find(|slot| slot.number(1) == row[1]) else { continue };
        let on = slot.list(4)?.iter().any(|node| node.number(1) == row[0] && node.number(2) == 1);
        found.push(toggle(&row[0], &format!("{}: {}", row[2].text(), row[3].text()), on));
    }
    Ok(found)
}

pub fn inspect(path: &Path) -> Result {
    let path = save_file(path)?;
    let save = Save::read(&files::read(&path)?)?;
    let (base, inventory, fields, relics) = (save.archive.at(&BASE)?, inventory(&save)?, fields(&save)?, relics(&save.archive.at(&GROWTH)?)?);
    let presets = presets(&save, &inventory, &fields, &relics)?;
    let mut warnings: Vec<String> = Vec::new();
    if let Some((found, _)) = repairs(&save, &inventory)? {
        warnings.push(format!("This save holds values the game cannot reach: {}. They can make it crash, for example when a chapter loads. \"Repair the save\", in the quick changes, puts them back.", found.join(", ")));
    }
    let played = save.archive.at(&CLOCK)?.float(2) as i64;
    let catalog = catalog();
    let categories: Vec<&String> = catalog.as_object().unwrap().keys().collect();
    Ok(json!({ "editor": "black-myth-wukong", "characters": [{ "id": "0", "file": files::name_of(&path), "name": String::from_utf8_lossy(base.bytes(2)), "place": "",
        "fields": fields, "inventory": inventory, "canAdd": categories, "separateCopies": GEAR_SINGLE, "panels": if relics.is_empty() { vec![] } else { vec![panel("relics", "Relic powers", relics, "The game lets you choose one power for each relic, and one more in each New Game+.")] },
        "panelsName": "Relics", "places": [place(BAG, "Inventory", 0)], "groups": [], "presets": presets, "about": [["Play time", hours(played)]], "warnings": warnings }] }))
}

// ---- Changes ----

/// The weapons already made, in the order they were.
fn built(bag: &Message) -> Result<Vec<u64>> {
    bag.list(COUNTERS)?.first().map_or(Ok(Vec::new()), |counters| packed(counters.bytes(COUNTER_BUILDS)))
}

fn counted(bag: &mut Message, list: u32, id: u64, count: i64) -> Result<()> {
    let mut entries = bag.list(list)?;
    match entries.iter().position(|entry| entry.number(1) == id) {
        Some(at) if count <= 0 => { entries.remove(at); }
        Some(at) => entries[at].set_number(2, count as u64),
        None if count > 0 => entries.push(Message(vec![(1, Field::Number(id)), (2, Field::Number(count as u64))])),
        None => {}
    }
    bag.set_list(list, &entries);
    Ok(())
}

fn counter(bag: &mut Message, which: u32, value: u64) -> Result<()> {
    bag.edit(&[COUNTERS], |counters| { counters.set_number(which, value.max(counters.number(which))); Ok(()) })
}

fn add_gear(bag: &mut Message, id: u64, count: i64) -> Result<()> {
    let mut entries = bag.list(GEAR)?;
    let mut serial = entries.iter().map(|entry| entry.number(SERIAL)).chain([bag.list(COUNTERS)?.first().map_or(0, |counters| counters.number(1))]).max().unwrap_or(0);
    let weapon = gear_category(id) == "Weapons";
    // The game makes a weapon out of the one before it in the same tree.
    let before = weapon.then(|| entries.iter().position(|entry| tree(id).contains(&entry.number(ID)))).flatten();
    if let Some(at) = before {
        let mut builds = packed(entries[at].bytes(BUILDS))?;
        if !builds.contains(&id) { builds.push(id) }
        entries[at].set_number(ID, id);
        entries[at].set(BUILDS, Field::Bytes(pack(&builds)));
    } else {
        for _ in 0..if weapon { 1 } else { count } {
            serial += 1;
            let mut entry = Message(vec![(ID, Field::Number(id)), (SERIAL, Field::Number(serial))]);
            if weapon { entry.set(BUILDS, Field::Bytes(pack(&[id]))) }
            entries.push(entry);
        }
    }
    bag.set_list(GEAR, &entries);
    counter(bag, 1, serial)?;
    if weapon {
        let mut builds = built(bag)?;
        if !builds.contains(&id) { builds.push(id) }
        bag.edit(&[COUNTERS], |counters| { counters.set(COUNTER_BUILDS, Field::Bytes(pack(&builds))); Ok(()) })?;
    }
    Ok(())
}

/// A spirit has one ID for each level. The one that is worn changes with it.
fn set_spirit(archive: &mut Message, base: u64, level: u32) -> Result<()> {
    let id = base + 100 * u64::from(level);
    let mut old = None;
    archive.edit(&HELD, |bag| {
        let mut entries = bag.list(SPIRITS)?;
        if let Some(entry) = entries.iter_mut().find(|entry| spirit(entry.number(1)).0 == base) {
            old = Some(entry.number(1));
            entry.set_number(1, id);
        } else {
            let order = entries.iter().map(|entry| entry.number(2)).chain([bag.list(COUNTERS)?.first().map_or(0, |counters| counters.number(2))]).max().unwrap_or(0) + 1;
            entries.push(Message(vec![(1, Field::Number(id)), (2, Field::Number(order))]));
            counter(bag, 2, order)?;
        }
        bag.set_list(SPIRITS, &entries);
        Ok(())
    })?;
    archive.edit(&LOADOUT, |loadout| {
        let mut worn = loadout.list(9)?;
        if let Some(entry) = worn.iter_mut().find(|entry| Some(entry.number(1)) == old) {
            entry.set_number(1, id);
            loadout.set_list(9, &worn);
        }
        Ok(())
    })
}

fn change_items(archive: &mut Message, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let worn = worn_gear(&archive.at(&LOADOUT)?)?;
    let number_in = |at: &str| at.split_once(':').and_then(|(kind, id)| Some((kind.to_string(), id.parse::<u64>().ok()?))).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    for (at, quantity) in each(changes, "quantities") {
        let (kind, id) = number_in(at)?;
        let name = name_of(items(), id);
        if kind != "item" || !row_of(items(), id).is_some_and(|(category, _)| EDITABLE.contains(&category)) {
            bail!("The quantity of {name} cannot change.");
        }
        let quantity = clamp(quantity, 1, QUANTITY_MAX, "Quantity")?;
        archive.edit(&HELD, |bag| if bag.list(ITEMS)?.iter().any(|entry| entry.number(1) == id) { counted(bag, ITEMS, id, quantity) } else { gone() })?;
        done.push(format!("{name} x{quantity}"));
    }
    for (at, level) in each(changes, "levels") {
        let (kind, base) = number_in(at)?;
        if kind != "spirit" || !archive.at(&HELD)?.list(SPIRITS)?.iter().any(|entry| spirit(entry.number(1)).0 == base) {
            return gone();
        }
        let level = clamp(level, 0, SPIRIT_LEVEL.into(), &format!("Upgrade of {}", spirit_name(base)))? as u32;
        set_spirit(archive, base, level)?;
        done.push(upgraded(&spirit_name(base), level, ""));
    }
    for at in list(changes, "remove") {
        let (kind, id) = number_in(at.text())?;
        let name = archive.edit(&HELD, |bag| match kind.as_str() {
            "gear" => {
                let mut entries = bag.list(GEAR)?;
                let Some(place) = entries.iter().position(|entry| entry.number(SERIAL) == id) else { return gone() };
                let name = gear_name(entries[place].number(ID));
                if worn.contains(&id) { return super::common::worn(&name) }
                let removed = entries.remove(place);
                bag.set_list(GEAR, &entries);
                // The weapons of its tree are to be made again.
                let lost = packed(removed.bytes(BUILDS))?;
                let mut builds = built(bag)?;
                builds.retain(|id| !lost.contains(id) || entries.iter().any(|entry| packed(entry.bytes(BUILDS)).is_ok_and(|kept| kept.contains(id))));
                bag.edit(&[COUNTERS], |counters| { counters.set(COUNTER_BUILDS, Field::Bytes(pack(&builds))); Ok(()) })?;
                Ok(name)
            }
            "item" => {
                let name = name_of(items(), id);
                if !row_of(items(), id).is_some_and(|(category, _)| EDITABLE.contains(&category)) { bail!("{name} cannot be removed.") }
                counted(bag, ITEMS, id, 0)?;
                Ok(name)
            }
            _ => gone(),
        })?;
        done.push(format!("{name} removed"));
    }
    for item in list(changes, "add") {
        let (id, category) = (u64::from(id(item.key("id"))?), item.key("category").text());
        if !crate::js::list(&catalog()[category]).iter().any(|entry| entry["id"] == id) {
            bail!("Unknown item {id}.");
        }
        if category == "Spirits" {
            let held = archive.at(&HELD)?.list(SPIRITS)?.iter().map(|entry| spirit(entry.number(1))).find(|held| held.0 == id).map_or(0, |held| held.1);
            let level = clamp_or(item.key("level"), 0, 0, SPIRIT_LEVEL.into(), &format!("Upgrade of {}", spirit_name(id)))? as u32;
            set_spirit(archive, id, level.max(held))?;
            done.push(upgraded(&spirit_name(id), level.max(held), ""));
        } else if category == "Drinks" {
            archive.edit(&HELD, |bag| {
                let mut entries = bag.list(DRINKS)?;
                if entries.iter().any(|entry| entry.number(1) == id) { return Ok(()) }
                let order = entries.iter().map(|entry| entry.number(3)).max().unwrap_or(0) + 1;
                // Two places for the soaks, like a new drink of the game.
                entries.push(Message(vec![(1, Field::Number(id)), (2, Field::Bytes(Vec::new())), (2, Field::Bytes(pack(&[8, 1]))), (3, Field::Number(order))]));
                bag.set_list(DRINKS, &entries);
                counter(bag, COUNTER_DRINKS, order)
            })?;
            done.push(added(&drink_name(id), None, 1));
        } else if GEAR_SINGLE.contains(&category) {
            let copies = clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
            archive.edit(&HELD, |bag| add_gear(bag, id, copies))?;
            done.push(added(&gear_name(id), None, copies));
        } else {
            let quantity = clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?;
            let held = archive.at(&HELD)?.list(ITEMS)?.iter().find(|entry| entry.number(1) == id).map_or(0, |entry| entry.number(2)) as i64;
            archive.edit(&HELD, |bag| counted(bag, ITEMS, id, more(held, quantity)))?;
            done.push(format!("{} x{}", name_of(items(), id), more(held, quantity)));
        }
    }
    Ok(())
}

fn change_relics(archive: &mut Message, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes.key("panels"), "relics") {
        let Some(row) = rows("relics").iter().find(|row| row[0].string() == key) else { bail!("Unknown entry {key}.") };
        let (node, relic, on) = (row[0].as_u64().unwrap_or(0), row[1].as_u64().unwrap_or(0), on(value));
        archive.edit(&GROWTH, |growth| {
            let mut slots = growth.list(8)?;
            let Some(slot) = slots.iter_mut().find(|slot| slot.number(1) == relic) else { bail!("This relic is not in the save yet.") };
            let mut nodes = slot.list(4)?;
            match nodes.iter_mut().find(|entry| entry.number(1) == node) {
                Some(entry) => entry.set_number(2, on.into()),
                None => nodes.push(Message(vec![(1, Field::Number(node)), (2, Field::Number(on.into()))])),
            }
            slot.set_list(4, &nodes);
            growth.set_list(8, &slots);
            // The power is also a talent the character has.
            let mut talents = growth.list(4)?;
            talents.retain(|talent| talent.number(1) != node);
            if on {
                talents.push(Message(vec![(1, Field::Number(node)), (2, Field::Number(1))]));
            }
            growth.set_list(4, &talents);
            Ok(())
        })?;
        done.push(format!("{}: {}", row[3].text(), if on { "on" } else { "off" }));
    }
    Ok(())
}

fn change_fields(archive: &mut Message, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let mut progress = false;
    // The level first: the experience depends on it.
    let mut wanted: Vec<(&str, &Value)> = each(changes, "fields").collect();
    wanted.sort_by_key(|(key, _)| *key != "Level");
    for (key, value) in wanted {
        match key {
            "Level" => {
                let level = clamp(value, 1, LEVEL_MAX, "Level")?;
                archive.edit(&BASE, |base| { base.set_number(4, level as u64); Ok(()) })?;
                progress = true;
                done.push(format!("Level = {level}"));
            }
            "Exp" => {
                let level = archive.at(&BASE)?.number(4) as usize;
                let most = steps().get(level.max(1) - 1).map_or(0, |step| step - 1);
                let exp = clamp(value, 0, MOST, "Experience in this level")?.min(most);
                archive.edit(&GROWTH, |growth| { growth.set_number(1, exp as u64); Ok(()) })?;
                progress = true;
                done.push(format!("Experience in this level = {exp}"));
            }
            "Sparks" => {
                let sparks = clamp(value, 0, SPARKS_MAX, "Sparks")?;
                archive.edit(&GROWTH, |growth| { growth.set_number(2, sparks as u64); Ok(()) })?;
                done.push(format!("Sparks = {sparks}"));
            }
            "Will" => {
                let will = clamp(value, 0, MOST, "Will")?;
                archive.edit(&HELD, |bag| counted(bag, MONEY, 1, will))?;
                done.push(format!("Will = {will}"));
            }
            "Cycle" => {
                let cycle = clamp(value, 0, CYCLES_MAX, "Cycle")?;
                archive.edit(&PROGRESS, |progress| { progress.set_number(3, cycle as u64); Ok(()) })?;
                done.push(format!("Cycle = {cycle}"));
            }
            "PlayTime" => {
                let seconds = clamp(value, 0, LONGEST, "Play time")?;
                archive.edit(&CLOCK, |clock| { clock.set(2, Field::Four((seconds as f32).to_le_bytes())); Ok(()) })?;
                done.push(format!("Play time = {}", hours(seconds)));
            }
            "CurioSlots" => {
                let wanted = clamp(value, 1, CURIO_SLOTS, "Curio slots")? as usize;
                archive.edit(&LOADOUT, |loadout| {
                    let mut curios = loadout.list(10)?;
                    let Some(first) = curios.first_mut() else { bail!("Wear one curio in the game first.") };
                    let mut slots = first.list(2)?;
                    // A new slot is empty: only its number.
                    while slots.len() < wanted { let number = slots.iter().map(|slot| slot.number(3)).max().map_or(0, |last| last + 1); slots.push(Message(vec![(3, Field::Number(number))])) }
                    slots.truncate(wanted);
                    first.set_list(2, &slots);
                    loadout.set_list(10, &curios);
                    Ok(())
                })?;
                done.push(format!("Curio slots = {wanted}"));
            }
            _ => {
                let Some(row) = key.strip_prefix("Pill").and_then(|id| rows("pills").iter().find(|row| row[0].string() == id)) else { bail!("Unknown value {key}.") };
                let count = clamp(value, 0, pill_limit(row[0].as_u64().unwrap_or(0)), row[1].text())?;
                archive.edit(&HELD, |bag| counted(bag, PILLS, row[0].as_u64().unwrap_or(0), count))?;
                done.push(format!("{} = {count}", row[1].text()));
            }
        }
    }
    if progress {
        let level = archive.at(&BASE)?.number(4) as usize;
        let start: i64 = steps().iter().take(level.saturating_sub(1)).sum();
        let most = steps().get(level.max(1) - 1).map_or(0, |step| step - 1);
        archive.edit(&GROWTH, |growth| {
            let exp = (growth.number(1) as i64).clamp(0, most);
            growth.set_number(1, exp as u64);
            growth.set_number(7, (start + exp) as u64);
            Ok(())
        })?;
        archive.edit(&HELD, |bag| {
            let (gear, spirits) = (bag.list(GEAR)?.iter().map(|entry| entry.number(SERIAL)).max().unwrap_or(0), bag.list(SPIRITS)?.iter().map(|entry| entry.number(2)).max().unwrap_or(0));
            counter(bag, 1, gear)?;
            counter(bag, 2, spirits)
        })?;
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let path = save_file(path)?;
    let mut save = Save::read(&files::read(&path)?)?;
    let mut done = Vec::new();
    change_fields(&mut save.archive, changes, &mut done)?;
    change_relics(&mut save.archive, changes, &mut done)?;
    change_items(&mut save.archive, changes, &mut done)?;
    let data = save.write()?;
    if Save::read(&data)?.archive != save.archive {
        bail!("The edited save could not be checked: nothing was written.");
    }
    write(&path, &data)?;
    Ok(json!({ "written": [files::name_of(&path)], "changes": done }))
}

pub fn catalog() -> Value {
    let row = |row: &Value| offer(row[0].clone(), row[1].text(), 0, false);
    let given = |rows: &[Value]| rows.iter().filter(|row| !PROLOGUE.iter().any(|id| row[0] == *id)).map(row).collect();
    let mut out: Map<String, Value> = gear().rows().map(|(category, rows)| (category.to_string(), given(rows))).collect();
    out.insert("Drinks".into(), rows("drinks").iter().map(row).collect());
    out.insert("Spirits".into(), rows("spirits").iter().map(|row| offer(row[0].clone(), row[1].text(), SPIRIT_LEVEL, false)).collect());
    for category in EDITABLE {
        out.insert(category.into(), crate::js::list(&items().0[category]).iter().map(row).collect());
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(fields: Vec<(u32, Field)>) -> Message { Message(fields) }
    fn number(value: u64) -> Field { Field::Number(value) }
    fn inner(message: Message) -> Field { Field::Bytes(message.write()) }

    /// A save made here: no save of a player is kept with the sources.
    fn synthetic(level: u64) -> Vec<u8> {
        let base = message(vec![(2, Field::Bytes(b"Tester".to_vec())), (4, number(level))]);
        let pair = |id, count| message(vec![(1, number(id)), (2, number(count))]);
        let staff = message(vec![(1, number(15005)), (4, number(1)), (5, Field::Bytes(pack(&[15005])))]);
        let curio = |serial| message(vec![(1, number(16001)), (4, number(serial))]);
        let counters = message(vec![(1, number(3)), (2, number(1)), (3, Field::Bytes(pack(&[15005])))]);
        let bag = message(vec![(1, inner(pair(1, 500))), (2, inner(pair(2204, 5000))), (2, inner(pair(1104, 1))), (3, inner(staff)), (3, inner(curio(2))), (3, inner(curio(3))),
            (4, inner(pair(1158, 40000))), (6, inner(counters)), (7, inner(pair(8111, 1)))]);
        let worn = message(vec![(1, number(15005)), (2, number(5)), (3, number(1))]);
        let slot = message(vec![(1, number(16001)), (2, number(3))]);
        let loadout = message(vec![(1, inner(worn)), (9, inner(message(vec![(1, number(8111))]))), (10, inner(message(vec![(2, inner(slot))])))]);
        let relic = message(vec![(1, number(4091)), (3, number(1))]);
        let growth = message(vec![(2, number(3)), (7, number(-5_i64 as u64)), (8, inner(relic))]);
        let progress = message(vec![(1, inner(loadout)), (2, inner(growth)), (3, number(1))]);
        let role = message(vec![(1, inner(base)), (2, inner(bag)), (3, inner(progress)), (40, Field::Eight([7; 8]))]);
        let clock = message(vec![(1, inner(message(vec![(1, inner(message(vec![(2, Field::Four(3600_f32.to_le_bytes()))])))])))]);
        let archive = message(vec![(1, inner(message(vec![(1, inner(role)), (2, inner(message(vec![(1, clock.get(1).unwrap().clone())])))]))), (9, Field::Bytes(b"kept".to_vec()))]);
        let header = message(vec![(1, Field::Bytes(vec![b'0'; 32])), (8, number(1)), (12, Field::Bytes(b"account".to_vec()))]);
        Save { outer: message(vec![(1, inner(header)), (2, Field::Bytes(vec![1]))]), mixed: true, archive }.write().unwrap()
    }

    struct File(PathBuf);
    impl File {
        fn new(name: &str, level: u64) -> Self {
            let path = std::env::temp_dir().join(format!("gte-wukong-{}-{name}.sav", std::process::id()));
            std::fs::write(&path, synthetic(level)).unwrap();
            Self(path)
        }
        fn sheet(&self) -> Value { inspect(&self.0).unwrap()["characters"][0].clone() }
        fn field(&self, key: &str) -> Value { crate::js::list(&self.sheet()["fields"]).iter().find(|field| field["key"] == key).unwrap()["value"].clone() }
        fn items(&self, category: &str) -> Vec<Value> { crate::js::list(&self.sheet()["inventory"]).iter().filter(|item| item["category"] == category).cloned().collect() }
    }
    impl Drop for File { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }

    #[test]
    fn a_save_is_written_back_as_it_was() {
        let data = synthetic(10);
        assert_eq!(Save::read(&data).unwrap().write().unwrap(), data);
        let mut damaged = data.clone();
        *damaged.last_mut().unwrap() ^= 1;
        assert!(Save::read(&damaged).is_err());
        assert!(Save::read(b"PBZS\x03\0\0\0").is_err());
    }

    #[test]
    fn fields_items_and_spirits_change() {
        let file = File::new("change", 10);
        assert_eq!((file.field("Will"), file.field("Cycle"), file.field("PlayTime")), (500.into(), 1.into(), 3600.into()));
        apply(&file.0, &json!({ "fields": { "Level": 12, "Exp": 5, "Will": 999_999_999, "Sparks": 40, "PlayTime": 7200, "CurioSlots": 5, "Pill1156": 3 },
            "quantities": { "item:2204": 9 }, "levels": { "spirit:8011": 5 }, "panels": { "relics": { "200101": 1 } }, "remove": ["gear:2"],
            "add": [{ "id": 15015, "category": "Weapons" }, { "id": 15101, "category": "Weapons" }, { "id": 8020, "category": "Spirits", "level": 3 }, { "id": 11601, "category": "Headgear" }, { "id": 3201, "category": "Ingredients", "quantity": 50 }] })).unwrap();
        for (key, value) in [("Level", 12), ("Exp", 5), ("Will", 999_999_999), ("Sparks", 40), ("PlayTime", 7200), ("CurioSlots", 5), ("Pill1156", 3)] {
            assert_eq!(file.field(key), value, "{key}");
        }
        let save = Save::read(&std::fs::read(&file.0).unwrap()).unwrap();
        assert_eq!(save.archive.at(&GROWTH).unwrap().number(7) as i64, steps()[..11].iter().sum::<i64>() + 5);
        assert_eq!(save.archive.at(&LOADOUT).unwrap().list(9).unwrap()[0].number(1), 8511, "the worn spirit follows its level");
        assert_eq!(built(&save.bag().unwrap()).unwrap(), [15005, 15015, 15101]);
        assert_eq!(save.archive.bytes(9), b"kept");
        // The staff became another one of its tree, the spear is new.
        let weapons = file.items("Weapons");
        assert_eq!(weapons.iter().map(|item| (item["id"].as_u64().unwrap(), item["ref"].text())).collect::<Vec<_>>(), [(15015, "gear:1"), (15101, "gear:4")]);
        assert_eq!((file.items("Curios").len(), file.items("Headgear").len(), file.items("Spirits").len()), (1, 1, 2));
    }

    #[test]
    fn a_save_with_impossible_values_is_repaired() {
        let file = File::new("repair", 1000);
        let sheet = file.sheet();
        assert!(sheet["warnings"][0].text().contains("a level over 342, "));
        let repair = crate::js::list(&sheet["presets"]).iter().find(|preset| preset["id"] == "repair").unwrap();
        apply(&file.0, &repair["changes"]).unwrap();
        assert_eq!((file.field("Level"), file.field("Exp"), file.field("Pill1158")), (342.into(), 0.into(), 9.into()));
        assert_eq!((file.items("Medicines")[0]["quantity"].clone(), file.items("Curios").len()), (9.into(), 1));
        assert!(crate::js::list(&file.sheet()["warnings"]).is_empty());
        assert!(!crate::js::list(&file.sheet()["presets"]).iter().any(|preset| preset["id"] == "repair"));
    }

    #[test]
    fn pills_stop_where_the_game_stops() {
        let file = File::new("pills", 10);
        assert!(apply(&file.0, &json!({ "fields": { "Pill1156": 999 } })).is_err());
        let highest = |file: &File| crate::js::list(&file.sheet()["presets"]).iter().find(|preset| preset["id"] == "pills").cloned();
        apply(&file.0, &highest(&file).unwrap()["changes"]).unwrap();
        assert_eq!((file.field("Pill1156"), file.field("Pill1159"), file.field("Pill1169")), (9.into(), 18.into(), 1.into()));
        assert!(highest(&file).is_none());
    }

    #[test]
    fn worn_equipment_and_quest_items_stay() {
        let file = File::new("kept", 10);
        assert!(apply(&file.0, &json!({ "remove": ["gear:1"] })).is_err());
        assert!(apply(&file.0, &json!({ "remove": ["item:1104"] })).is_err());
        assert!(apply(&file.0, &json!({ "add": [{ "id": 4014, "category": "Key items" }] })).is_err());
    }
}
