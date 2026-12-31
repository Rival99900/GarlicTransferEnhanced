//! Monster Hunter Rise and Sunbreak (data001Slot.bin and the next ones, PS4 and PS5).
//!
//! GarlicTransfer Enhanced's own editor, on the RE Engine reader of the app. The
//! names of the classes come from mhrise-save-editor by ChevalGrand (MIT), and
//! the numbers of the items, the weapons and the armors from the tables of the
//! game listed by MHR-Editor (Synthlight). The rarities come from the game data
//! of mhrice (wwylele, Apache-2.0), read in MHRice_Wrangler (NoswalDev, MIT).
use super::common::*;
use super::resident_evil::engine::{Cipher, Class, Data, Save};
use super::resident_evil::{data_files, slot_number};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MONEY: &str = "snow.data.HandMoney";
const POINTS: &str = "snow.data.VillagePoint";
const ITEMS: &str = "snow.data.ItemBox";
const EQUIPMENT: &str = "snow.data.EquipBox";
const PROGRESS: &str = "snow.progress.ProgressSaveData";
const CARD: &str = "snow.data.GuildCardData";
const BOX_ITEMS: &str = "_InventoryList";
const BOX_EQUIPMENT: &str = "_WeaponArmorInventoryList";
/// What an empty line of the item box holds.
const NOTHING: i64 = 0x0400_0000;
/// The name on the guild card.
const NAME: u32 = 0x02bb_0110;
const RICH: i64 = 99_999_999;
/// The most of an item, and what the buttons leave: the hunter can still pick some up.
const EVERY: i64 = 9_999;
const FULL: i64 = 9_500;
const LINES: &str = "Items";
/// What the item box never holds: the creatures of the maps, the ammunition of the forts, the
/// supplies and the items of the account. The game stops at its start when one is there.
const FOREIGN: &str = "Not for the box";
const WEAPONS: [&str; 14] = ["Great Swords", "Sword and Shields", "Hammers", "Lances", "Long Swords", "Switch Axes", "Gunlances", "Dual Blades", "Hunting Horns", "Insect Glaives", "Charge Blades", "Light Bowguns", "Heavy Bowguns", "Bows"];
const ARMORS: [&str; 5] = ["Head armor", "Chest armor", "Arm armor", "Waist armor", "Leg armor"];

/// (name in the save, label, highest, copy on the guild card)
const RANKS: [(&str, &str, i64, &str); 3] = [("_HunterRank", "Hunter Rank", 999, "HunterRank"), ("_MasterRank", "Master Rank", 999, "_MasterRank"), ("_MysteryResearchLevel", "Anomaly Research Level", 300, "LaboLv")];

/// The steps of the story: (class, its lists of bits). The caps of the ranks come from there: the
/// Master Rank stays at 1 while the quests that open Sunbreak are not done.
const QUESTS: &str = "snow.progress.quest.ProgressQuestSaveData";
const QUEST_LISTS: [&str; 3] = ["_QuestOpenFlag", "_QuestClearFlag", "_QuestCheckFlag"];
const EVENTS: &str = "snow.progress.ProgressEventFlagSaveData";
/// What the guild card says is open.
const OPENED: [&str; 8] = ["isMRRelease", "isMRDisp", "isServantQuestUnlocked", "isMysteryQuestUnlocked", "isSpecialMysteryUnlocked", "isEndContentsUnlocked", "isCustomWeaponEditUnlocked", "isOtomoSecretUnlocked"];
/// The names and the ranks on the list of the hunters.
const LISTED: u32 = 0x3b65_d999;

/// The things a hunter runs out of first, by their names.
const HUNT: [&str; 22] = ["Mega Potion", "Max Potion", "Ancient Potion", "Mega Nutrients", "Energy Drink", "Dash Juice", "Mega Demondrug", "Mega Armorskin", "Might Seed", "Adamant Seed", "Demon Powder", "Hardshell Powder", "Lifepowder", "Large Barrel Bomb", "Mega Barrel Bomb", "Shock Trap", "Pitfall Trap", "Tranq Bomb", "Farcaster", "Flash Bomb", "Whetfish Fin+", "Honey"];

fn names() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| table("monster-hunter-rise"))
}

fn gear() -> Vec<&'static str> { WEAPONS.into_iter().chain(ARMORS).collect() }

/// The slots of the hunters: 1 to 3. The other files hold the settings and the pictures.
fn hunters(path: &Path) -> Result<Vec<PathBuf>> {
    let found: Vec<PathBuf> = data_files(path)?.into_iter().filter(|file| slot_number(&files::name_of(file)).is_some_and(|number| number > 0)).collect();
    if found.is_empty() { bail!("No hunter here: choose the save with data001Slot.bin, data002Slot.bin or data003Slot.bin."); }
    Ok(found)
}

fn read(file: &Path) -> Result<Save> {
    let save = Save::read(&files::read(file)?, Cipher::Plain)?;
    if save.find(ITEMS).is_none() { bail!("This is not a hunter of Monster Hunter Rise."); }
    Ok(save)
}

/// The bits of the story: every quest, then every scene.
fn story(save: &mut Save, change: &mut dyn FnMut(&mut Data)) -> bool {
    let mut found = false;
    if let Some(quests) = save.find_mut(QUESTS) {
        for name in QUEST_LISTS {
            for word in quests.class_mut(name).and_then(|bits| bits.list_mut("_Flag")).into_iter().flatten() { found = true; change(word) }
        }
    }
    for word in save.find_mut(EVENTS).and_then(|events| events.list_mut("_Flag")).into_iter().flatten() { change(word) }
    found
}

/// Everything that can be done is done.
fn finished(save: &Save) -> Option<bool> {
    let words = save.find(QUESTS)?.class("_QuestClearFlag")?.list("_Flag");
    (!words.is_empty()).then(|| words.iter().all(|word| word.int() as u32 == u32::MAX))
}

/// The number and the quantity of a line of the item box.
fn line(item: &Class) -> Option<(i64, i64)> {
    let count = item.class("_ItemCount")?;
    Some((count.int("_Id"), count.int("_Num")))
}

fn sheet(save: &Save, file: &str, place: i64) -> Sheet {
    let mut sheet = Sheet { id: file.into(), file: file.into(), place: format!("Slot {place}"), apart: gear(), panels_name: "Unlocks", ..Sheet::default() };
    sheet.add = [LINES].into_iter().chain(gear()).collect();
    let card = save.find(CARD);
    sheet.name = card.and_then(|card| card.at(NAME)).map(Data::text).filter(|name| !name.is_empty()).unwrap_or_else(|| "Hunter".into());
    for (class, key, id, label) in [(MONEY, "_Value", "zenny", "Zenny"), (POINTS, "_Point", "points", "Kamura Points")] {
        if let Some(value) = save.find(class).map(|class| class.int(key)) { sheet.fields.push(labeled(field(id, value, "Money", 0, RICH.max(value)), label)) }
    }
    if let Some(progress) = save.find(PROGRESS) {
        for (key, label, high, _) in RANKS {
            let value = progress.int(key);
            sheet.fields.push(noted(labeled(field(key, value, "Ranks", 1.min(value), high.max(value)), label), "The game keeps it at its cap until the urgent quests before it are done: turn on Every quest done in Unlocks too. The Master Rank and the Anomaly levels need the Sunbreak expansion."));
        }
    }
    if let Some(done) = finished(save) {
        sheet.panels.push(panel("story", "Quests and story", vec![toggle("quests", "Every quest done, with the scenes and the urgent quests (it cannot be undone)", done)], "It lifts the caps of the Hunter Rank, the Master Rank and the Anomaly level. New in this version and not tried in the game yet: keep the backup."));
    }
    let (table, mut foreign) = (names(), Vec::new());
    if let Some(items) = save.find(ITEMS) {
        for (at, item) in items.classes(BOX_ITEMS).enumerate() {
            let Some((id, quantity)) = line(item).filter(|(id, quantity)| *id != NOTHING && *quantity > 0) else { continue };
            if let Some(name) = name_in(table, FOREIGN, id) {
                foreign.push(format!("item:{at}"));
                sheet.items.push(stack(format!("item:{at}"), id, &format!("{name} (not for the box)"), LINES, quantity, quantity));
            } else {
                sheet.items.push(stack(format!("item:{at}"), id, &name_in(table, LINES, id).unwrap_or_else(|| format!("Item {id:x}")), LINES, quantity, EVERY));
            }
        }
    }
    if let Some(equipment) = save.find(EQUIPMENT) {
        for (at, piece) in equipment.classes(BOX_EQUIPMENT).enumerate() {
            let id = piece.int("_IdVal");
            // Talismans and petalaces have no name of their own here.
            let Some((category, name)) = matches!(piece.int("_IdType"), 1 | 2).then(|| named(table, id)).flatten() else { continue };
            // The loadouts point at a line of the box: nothing is taken out of it.
            let mut piece = single(format!("gear:{at}"), id, &name, category);
            piece["removable"] = false.into();
            sheet.items.push(piece);
        }
    }
    let rich = sheet.below(&[("zenny", RICH), ("points", RICH)]);
    sheet.button("money", "Zenny and points", "coin", "99,999,999 Zenny and Kamura Points.", json!({ "fields": rich }));
    if !foreign.is_empty() {
        sheet.warnings.push(format!("{} things in the item box are not made for it: the game stops at its start. Use \"Repair the item box\".", foreign.len()));
        sheet.button("repair", "Repair the item box", "shield", "Takes out the creatures, the fort ammunition, the supplies and the account items that the box cannot hold.", json!({ "remove": foreign.clone() }));
    }
    let full: serde_json::Map<String, Value> = sheet.items.iter().filter(|item| item["editable"] == true && item["max"] == EVERY && item["quantity"].as_i64() < Some(FULL)).map(|item| (item["ref"].string(), FULL.into())).collect();
    sheet.button("stacks", "Fill every stack", "bag", "9,500 of each item in the box: there is still room for what you pick up.", json!({ "quantities": full.clone() }));
    let owned: Vec<i64> = sheet.items.iter().filter(|item| item["category"] == LINES).filter_map(|item| item["id"].as_i64()).collect();
    let rows = crate::js::list(&table.0[LINES]);
    let missing = |wanted: &dyn Fn(&str) -> bool| -> Vec<Value> {
        rows.iter().filter(|row| wanted(row[1].text()) && !owned.contains(&row[0].as_i64().unwrap_or(0))).map(|row| json!({ "id": row[0], "name": row[1], "category": LINES, "quantity": FULL, "copies": 1 })).collect()
    };
    let hunt = missing(&|name| HUNT.contains(&name));
    sheet.button("god", "Never run out in a hunt", "shield", "9,500 of the best healing, stamina, attack and defense items, traps and bombs. The game has no health in the save: this is the closest to a god mode.", json!({ "add": hunt }));
    let all = missing(&|_| true);
    sheet.button("items", "Every item and material", "ore", "9,500 of everything the box can hold, what you own included: each weapon and armor can then be made. Some are for events.", json!({ "add": all, "quantities": full }));
    let armory = |rarity: i64, categories: &[&str]| -> Vec<Value> {
        table.rows().filter(|(category, _)| categories.contains(category)).flat_map(|(category, rows)| rows.iter().map(move |row| (category, row)))
            .filter(|(_, row)| row[2] == rarity).map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "copies": 1 })).collect()
    };
    let free = save.find(EQUIPMENT).map_or(0, |equipment| equipment.classes(BOX_EQUIPMENT).filter(|piece| piece.int("_IdType") == 0).count());
    for (id, name, icon, rarity, categories) in [("weapons", "Every rarity 10 weapon", "sword", 10, &WEAPONS[..]), ("armors", "Every rarity 10 armor", "shield", 10, &ARMORS), ("weapons7", "Every rarity 7 weapon", "sword", 7, &WEAPONS)] {
        let add = armory(rarity, categories);
        if add.len() >= free { continue }
        let expansion = if rarity > 7 { "They need the Sunbreak expansion." } else { "The best ones of the game without Sunbreak." };
        sheet.button(id, name, icon, &format!("{} pieces in the equipment box, which still has room for {free}. {expansion} For another rarity, use Add items.", add.len()), json!({ "add": add }));
    }
    let ranks = sheet.below(&RANKS.map(|(key, _, high, _)| (key, high)));
    if finished(save) == Some(false) {
        sheet.button("everything", "Highest ranks and every quest", "trophy", "Hunter Rank 999, Master Rank 999, Anomaly level 300, and every quest done so that the game keeps them. Not tried in the game yet.", json!({ "fields": ranks, "panels": { "story": { "quests": 1 } } }));
    }
    sheet
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in hunters(path)? {
        let name = files::name_of(&file);
        match read(&file) {
            Ok(save) => characters.push(sheet(&save, &name, slot_number(&name).unwrap_or(1)).json()),
            Err(error) => { failed.get_or_insert(error); }
        }
    }
    match failed { Some(error) if characters.is_empty() => Err(error), _ => Ok(json!({ "editor": "monster-hunter-rise", "characters": characters })) }
}

pub fn catalog() -> Value {
    offers(names(), &[LINES].into_iter().chain(gear()).collect::<Vec<_>>())
}

/// A new piece is a copy of a plain one of the same kind, with another number.
fn new_piece(equipment: &mut Class, id: u32, kind: i64) -> Result<()> {
    let model = equipment.classes(BOX_EQUIPMENT).find(|piece| piece.int("_IdType") == 0).cloned();
    let place = equipment.classes_mut(BOX_EQUIPMENT).find(|piece| piece.int("_IdType") == 0);
    let (Some(mut piece), Some(place)) = (model, place) else { bail!("The equipment box is full.") };
    piece.set("_IdType", kind);
    piece.set("_IdVal", id.into());
    *place = piece;
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(hunters(path)?, changes)?;
    let mut save = read(&file)?;
    let (table, mut done) = (names(), Vec::new());
    for (key, value) in each(changes, "fields") {
        let (class, name, label) = match key {
            "zenny" => (MONEY, "_Value", "Zenny"),
            "points" => (POINTS, "_Point", "Kamura Points"),
            _ => match RANKS.iter().find(|rank| rank.0 == key) { Some(rank) => (PROGRESS, rank.0, rank.1), None => bail!("Unknown value {key}.") },
        };
        let Some(place) = save.find_mut(class) else { bail!("Unknown value {key}.") };
        let rank = RANKS.iter().find(|rank| rank.0 == key);
        let value = clamp(value, 0, rank.map_or(RICH, |rank| rank.2).max(place.int(name)), label)?;
        place.set(name, value);
        if let Some(rank) = rank {
            if let Some(card) = save.find_mut(CARD) {
                card.set(rank.3, value);
                if key != "_HunterRank" && value > 1 { for name in &OPENED[..2] { card.set(name, 1) } }
            }
            // The same ranks are on the list of the hunters.
            for root in &mut save.roots {
                if let Some(shown) = root.data.class_mut().and_then(|root| root.at_mut(LISTED)).and_then(Data::class_mut) { shown.set(name, value) }
            }
        }
        done.push(format!("{label} = {value}"));
    }
    if each(changes.key("panels"), "story").any(|(_, value)| on(value)) {
        if !story(&mut save, &mut |word| word.set_int(u32::MAX.into())) { bail!("This hunter has no list of quests.") }
        if let Some(card) = save.find_mut(CARD) { for name in OPENED { card.set(name, 1) } }
        done.push("Every quest and scene done".into());
    }
    let removed: Vec<(String, Value)> = list(changes, "remove").iter().map(|at| (at.string(), 0.into())).collect();
    let quantities: Vec<(String, Value)> = each(changes, "quantities").map(|(at, value)| (at.to_string(), value.clone())).chain(removed).collect();
    let (mut lines, mut news) = (Vec::new(), Vec::new());
    if !quantities.is_empty() || !list(changes, "add").is_empty() {
        let items = save.find_mut(ITEMS).ok_or_else(|| Error::new("This hunter has no item box."))?;
        for (at, value) in &quantities {
            let Some(item) = at.strip_prefix("item:").and_then(|at| at.parse().ok()).and_then(|at| items.classes_mut(BOX_ITEMS).nth(at)).and_then(|item| item.class_mut("_ItemCount")) else { return gone() };
            let name = name_in(table, LINES, item.int("_Id")).or_else(|| name_in(table, FOREIGN, item.int("_Id"))).unwrap_or_else(|| "Item".into());
            let value = clamp(value, 0, EVERY.max(item.int("_Num")), "Quantity")?;
            item.set("_Num", value);
            if value == 0 { item.set("_Id", NOTHING) }
            lines.push(if value == 0 { format!("{name} removed") } else { format!("{name} x{value}") });
        }
        let mut places: std::collections::HashMap<i64, usize> = items.classes(BOX_ITEMS).enumerate().filter_map(|(at, item)| line(item).map(|(id, _)| (id, at))).filter(|(id, _)| *id != NOTHING).collect();
        let mut free: Vec<usize> = items.classes(BOX_ITEMS).enumerate().filter(|(_, item)| line(item).is_some_and(|(id, quantity)| id == NOTHING || quantity == 0)).map(|(at, _)| at).collect();
        free.reverse();
        for one in list(changes, "add").iter().filter(|one| one.key("category").text() == LINES) {
            let (id, _, name) = wanted(table, one)?;
            let quantity = clamp_or(one.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?.min(EVERY);
            let at = match places.get(&i64::from(id)) { Some(at) => *at, None => free.pop().ok_or_else(|| Error::new("The item box is full."))? };
            places.insert(id.into(), at);
            let Some(item) = items.list_mut(BOX_ITEMS).and_then(|list| list.get_mut(at)).and_then(Data::class_mut).and_then(|item| item.class_mut("_ItemCount")) else { return gone() };
            let held = if item.int("_Id") == i64::from(id) { item.int("_Num") } else { 0 };
            item.set("_Id", id.into());
            item.set("_Num", held.max((held + quantity).min(EVERY)));
            news.push(added(&name, Some(quantity), 1));
        }
    }
    for one in list(changes, "add").iter().filter(|one| one.key("category").text() != LINES) {
        let (id, category, name) = wanted(table, one)?;
        let kind = if WEAPONS.contains(&category) { 1 } else if ARMORS.contains(&category) { 2 } else { bail!("Unknown item {id}.") };
        let copies = clamp_or(one.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let equipment = save.find_mut(EQUIPMENT).ok_or_else(|| Error::new("This hunter has no equipment box."))?;
        for _ in 0..copies { new_piece(equipment, id, kind)?; }
        news.push(added(&name, None, copies));
    }
    counted(&mut done, "Items", lines);
    counted(&mut done, "New items", news);
    let data = save.write()?;
    let written = keep(&file, &data, |data| if Save::read(data, Cipher::Plain)?.roots == save.roots { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::resident_evil::engine::{enumeration, list as classes, name, signed, unsigned, Field};
    use super::*;

    fn made() -> Vec<u8> {
        let item = |id: i64, count: i64| Class::new("snow.data.ItemInventoryData", vec![("_ItemCount", Data::Class(Class::new("snow.data.ItemCount", vec![("_Id", unsigned(id as u32)), ("_Num", unsigned(count as u32))])))]);
        let piece = |kind: i64, id: i64| Class::new("snow.data.EquipmentInventoryData", vec![("_IdType", enumeration(kind)), ("_IdVal", unsigned(id as u32))]);
        let boxes = Class::new("boxes", vec![
            ("money", Data::Class(Class::new(MONEY, vec![("_Value", signed(1500))]))),
            ("points", Data::Class(Class::new(POINTS, vec![("_Point", unsigned(20))]))),
            ("items", Data::Class(Class::new(ITEMS, vec![(BOX_ITEMS, classes(vec![item(0x0410_0002, 3), item(NOTHING, 0), item(NOTHING, 0)]))]))),
            ("gear", Data::Class(Class::new(EQUIPMENT, vec![(BOX_EQUIPMENT, classes(vec![piece(1, 0x0810_0000), piece(0, 0)]))]))),
        ]);
        let progress = Class::new(PROGRESS, vec![("_HunterRank", signed(1)), ("_MasterRank", signed(1)), ("_MysteryResearchLevel", signed(1))]);
        let words = |count: usize| Data::List(super::super::resident_evil::engine::List { kind: 8, size: 4, classes: false, hashes: None, items: vec![unsigned(0); count] });
        let quests = Class::new(QUESTS, QUEST_LISTS.map(|list| (list, Data::Class(Class::new("snow.BitSetFlagNoEnum", vec![("_Flag", words(32))])))).into());
        Save::new(Cipher::Plain, vec![Field { name: name("a"), data: Data::Class(Class::new("root", vec![("boxes", Data::Class(boxes))])) }, Field { name: name("b"), data: Data::Class(progress) }, Field { name: name("c"), data: Data::Class(quests) }]).write().unwrap()
    }

    #[test]
    fn a_hunter_gets_items_and_weapons() {
        let folder = tests_folder("monster-hunter-rise");
        std::fs::write(folder.join("data002Slot.bin"), made()).unwrap();
        let hunter = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((hunter["place"].as_str(), hunter["fields"][0]["value"].as_i64()), (Some("Slot 2"), Some(1500)));
        let bow = catalog()["Bows"][0].clone();
        assert_eq!(bow["rarity"], 3);
        let change = |changes: Value| apply(&folder, &crate::js::merge(&changes, json!({ "character": "data002Slot.bin" })));
        change(json!({ "fields": { "zenny": RICH, "_HunterRank": 100 }, "quantities": { "item:0": 50 }, "add": [{ "id": 0x0410_0003, "category": "Items", "quantity": 20 }, { "id": bow["id"], "category": "Bows" }] })).unwrap();
        let hunter = inspect(&folder).unwrap()["characters"][0].clone();
        let bag: Vec<(&str, i64)> = crate::js::list(&hunter["inventory"]).iter().map(|item| (item["name"].as_str().unwrap(), item["quantity"].as_i64().unwrap())).collect();
        assert_eq!(bag, [("Barrel Bomb", 50), ("Large Barrel Bomb", 20), ("Buster Sword I", 1), (bow["name"].as_str().unwrap(), 1)]);
        assert!(change(json!({ "add": [{ "id": bow["id"], "category": "Bows" }] })).is_err(), "the box is full");
        change(json!({ "remove": ["item:0"] })).unwrap();
        assert_eq!(crate::js::list(&inspect(&folder).unwrap()["characters"][0]["inventory"]).len(), 3);
        // A creature of the maps in the box stops the game: it is refused, shown, and taken out.
        assert!(change(json!({ "add": [{ "id": 0x0420_0000, "category": "Items" }] })).is_err());
        let mut save = read(&folder.join("data002Slot.bin")).unwrap();
        save.find_mut(ITEMS).unwrap().classes_mut(BOX_ITEMS).nth(2).unwrap().class_mut("_ItemCount").unwrap().set("_Id", 0x0420_0000);
        save.find_mut(ITEMS).unwrap().classes_mut(BOX_ITEMS).nth(2).unwrap().class_mut("_ItemCount").unwrap().set("_Num", 9_999);
        std::fs::write(folder.join("data002Slot.bin"), save.write().unwrap()).unwrap();
        let shown = inspect(&folder).unwrap()["characters"][0].clone();
        let button = |id: &str| crate::js::list(&shown["presets"]).iter().find(|preset| preset["id"] == id).unwrap()["changes"].clone();
        assert_eq!((button("repair")["remove"].clone(), button("items")["quantities"].clone()), (json!(["item:2"]), json!({ "item:1": FULL })));
        assert!(crate::js::list(&button("items")["add"]).iter().all(|item| item["id"].as_i64().unwrap() >> 16 == 0x410 && item["quantity"] == FULL));
        change(button("repair")).unwrap();
        assert!(crate::js::list(&inspect(&folder).unwrap()["characters"][0]["presets"]).iter().all(|preset| preset["id"] != "repair"));
        // The caps of the ranks go away with the quests.
        let shown = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!(shown["panels"][0]["entries"][0]["value"], 0);
        let every = crate::js::list(&shown["presets"]).iter().find(|preset| preset["id"] == "everything").unwrap()["changes"].clone();
        change(every).unwrap();
        let shown = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!((shown["panels"][0]["entries"][0]["value"].as_i64(), shown["fields"][3]["value"].as_i64()), (Some(1), Some(999)));
    }
}
