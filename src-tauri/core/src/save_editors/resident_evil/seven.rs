//! Resident Evil 7 biohazard, with Not a Hero and End of Zoe.
//!
//! The names of the items come from BioRand for Resident Evil 7 (MIT), the way
//! the lists are stored from save-editor-resident-evil-7 by unknownv2 (GPL-3.0).
//! The records of the game are "global variables", saved under a hash of their
//! name: the names of the engine give these hashes back.
use super::engine::{boolean, enumeration, list as classes, murmur3, signed, text};
use super::*;
use std::sync::OnceLock;

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(include_str!("../../../data/save-editors/resident-evil/re7.json")))
}

const SAVE: &str = "app.SaveData";
const SYSTEM: &str = "app.SystemData";
const HERO: &str = "app.CH8SaveManager.CH8GameData";
const HERO_SYSTEM: &str = "app.CH8SaveManager.CH8SystemSaveData";
const ZOE_SYSTEM: &str = "app.CH9SystemSaveDataPS4";
const ITEM: &str = "app.InventoryItemInfo";
const GUN: &str = "app.WeaponGun.WeaponGunSaveData";
const DIFFICULTIES: &[(&str, i64)] = &[("Easy", 0), ("Normal", 1), ("Madhouse", 2)];
const COLUMNS: i64 = 4;
const SLOTS: i64 = 12;

/// The ammunition of each weapon: (weapon, [(ammunition, magazine)]). The first one is loaded.
const MAGAZINES: &[(&str, &[(i64, i64)])] = &[
    ("Burner", &[(78, 150)]), ("GrenadeLauncher", &[(79, 1), (81, 1)]), ("Handgun_Albert_C", &[(154, 9), (74, 0), (155, 9)]), ("Handgun_Albert", &[(73, 3), (74, 0)]), ("Handgun_Albert_Reward", &[(73, 3), (74, 0)]),
    ("Handgun_G17", &[(73, 10), (74, 0)]), ("Handgun_M19", &[(73, 7), (74, 0)]), ("Handgun_MPM", &[(73, 9), (74, 0)]), ("MachineGun", &[(76, 64)]), ("Magnum", &[(77, 7)]),
    ("Shotgun_Albert", &[(156, 12)]), ("Shotgun_DB", &[(75, 2)]), ("Shotgun_M37", &[(75, 4)]),
];

// ── The player and the global variables ──

/// The value of the current player in one of the dictionaries of the save.
fn mine<'a>(save: &'a Save, dictionary: &str) -> Option<&'a Class> {
    let save = save.find(SAVE)?;
    let player = save.int("SavePlayerID");
    save.class(dictionary)?.classes("Table").find(|line| line.int("Key") == player)?.class("Value")
}

fn mine_mut<'a>(save: &'a mut Save, dictionary: &str) -> Option<&'a mut Class> {
    let save = save.find_mut(SAVE)?;
    let player = save.int("SavePlayerID");
    save.class_mut(dictionary)?.classes_mut("Table").find(|line| line.int("Key") == player)?.class_mut("Value")
}

const PLAYER: &str = "PlayerSaveDataDicList";
const INVENTORY: &str = "InventorySaveDataDicList";
const WHOLE: (&str, &str) = ("GlobalValiablesIntSaveDataList", "intFlag");
const FLAG: (&str, &str) = ("GlobalValiablesBoolSaveDataList", "boolFlag");

/// The hash the engine gives to the name of a variable or of an item.
pub fn wide_hash(name: &str) -> i64 {
    murmur3(&name.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>()).into()
}

fn variable(save: &Save, (list, field): (&str, &str), name: &str) -> Option<i64> {
    let hash = wide_hash(name);
    [SAVE, SYSTEM].iter().find_map(|kind| save.find(kind))?.classes(list).find(|line| line.int("NameHash") == hash)?.get(field).map(Data::int)
}

/// Some names are there twice, in two groups.
fn set_variable(save: &mut Save, (list, field): (&str, &str), name: &str, value: i64) {
    let hash = wide_hash(name);
    let kind = if save.find(SAVE).is_some() { SAVE } else { SYSTEM };
    if let Some(class) = save.find_mut(kind) {
        class.classes_mut(list).filter(|line| line.int("NameHash") == hash).for_each(|line| line.set(field, value));
    }
}

macro_rules! number {
    ($key:literal, $label:literal, $highest:expr, $kind:expr, $note:expr, $class:expr, $field:literal) => {
        Number { key: $key, label: $label, group: "Game", highest: $highest, kind: $kind, note: $note,
            read: |save| save.find($class)?.get($field).map(Data::int), write: |save, value| if let Some(class) = save.find_mut($class) { class.set($field, value) } }
    };
}

/// A counter of the game, kept in the slot. Not a Hero has its own.
macro_rules! counter {
    ($key:literal, $label:literal, $name:literal, $note:expr) => {
        Number { key: $key, label: $label, group: "For the trophies", highest: 99_999, kind: Kind::Plain, note: $note,
            read: |save| if save.find(HERO).is_some() { None } else { variable(save, WHOLE, $name) }, write: |save, value| set_variable(save, WHOLE, $name, value) }
    };
}

fn hero_record(save: &Save, field: &str) -> Option<i64> {
    save.find(HERO)?.class("_recordData")?.get(field).map(Data::int)
}

fn set_hero_record(save: &mut Save, field: &str, value: i64) {
    if let Some(record) = save.find_mut(HERO).and_then(|class| class.class_mut("_recordData")) { record.set(field, value) }
}

macro_rules! hero {
    ($key:literal, $label:literal, $field:literal) => {
        Number { key: $key, label: $label, group: "For the trophies", highest: 99_999, kind: Kind::Plain, note: "", read: |save| hero_record(save, $field), write: |save, value| set_hero_record(save, $field, value) }
    };
}

fn numbers() -> [Number; 26] {
    [
        Number { key: "HP", label: "Health", group: "Health", highest: 1_000_000_000, kind: Kind::Health, note: "1000 is the normal maximum.",
            read: |save| mine(save, PLAYER)?.get("Health").map(Data::int), write: |save, value| if let Some(player) = mine_mut(save, PLAYER) { player.set("Health", value) } },
        Number { key: "Steroids", label: "Steroids taken", group: "Health", highest: 99, kind: Kind::Plain, note: "Each one raises the maximum health.",
            read: |save| mine(save, PLAYER)?.get("StimulantLevel").map(Data::int), write: |save, value| if let Some(player) = mine_mut(save, PLAYER) { player.set("StimulantLevel", value) } },
        Number { key: "Stabilizers", label: "Stabilizers taken", group: "Health", highest: 99, kind: Kind::Plain, note: "Each one makes the reload faster.",
            read: |save| mine(save, PLAYER)?.get("DepressantLevel").map(Data::int), write: |save, value| if let Some(player) = mine_mut(save, PLAYER) { player.set("DepressantLevel", value) } },
        number!("Difficulty", "Difficulty", 0, Kind::Choice(DIFFICULTIES), "", SAVE, "GameDifficulty"),
        number!("PlayTime", "Play time", 0, Kind::Time, "", SAVE, "PlayTime"),
        number!("Restarts", "Restarts", 99_999, Kind::Plain, "", SAVE, "RestartCount"),
        Number { key: "Slots", label: "Backpacks", group: "Game", highest: 2, kind: Kind::Plain, note: "Each one gives 4 more slots.",
            read: |save| mine(save, INVENTORY)?.get("InventoryExtendLv").map(Data::int), write: |save, value| if let Some(inventory) = mine_mut(save, INVENTORY) { inventory.set("InventoryExtendLv", value) } },
        counter!("BoxOpened", "Item box opened", "Achievement_CountOfOpenItemBox", "One trophy asks for 3 times at most."),
        counter!("Healed", "First aid used", "Achievement_CountOfUsedCure", "One trophy asks for 3 times at most."),
        counter!("Drops", "Psychostimulants used", "Achievement_CountOfUsedEyeLotion", ""),
        counter!("Coins", "Antique coins (Easy, Normal)", "Achievement_CountOfCoins", "18 in all."),
        counter!("HardCoins", "Antique coins (Madhouse)", "Achievement_CountOfCoinsForHard", "33 in all."),
        counter!("FilesRead", "Files found", "Achievement_CountOfFiles", "32 in all."),
        counter!("Locks", "Locks picked", "Achievement_CountOfPicking", ""),
        counter!("Guards", "Attacks guarded", "Achievement_CountOfSucceededGuards", ""),
        counter!("Ducked", "Attacks dodged by crouching", "Achievement_CountOfAvoidBySquat", ""),
        counter!("Doors", "Doors closed", "Achievement_CountOfCloseDoors", ""),
        counter!("KnifeKills", "Enemies killed with the knife", "Achievement_CountOfKilledByKnife", ""),
        counter!("BombKills", "Enemies killed with a stuck bomb", "Achievement_CountOfKilledByAttachBomb", ""),
        counter!("DoubleKills", "Two enemies killed in one shot", "Achievement_CountOfTwoKilledAtOneShot", ""),
        counter!("AirKills", "Enemies hit in the air", "Achievement_CountOfRepulsedInTheAir", ""),
        hero!("BoxOpened8", "Item box opened", "_openedItemBoxCount"),
        hero!("Healed8", "Healing items used", "_useHealingCount"),
        hero!("Coins8", "Antique coins", "_antiqueCoinCount"),
        hero!("Guards8", "Just guards", "_successJustGuardCount"),
        hero!("Steroids8", "Steroids used", "_useSteroidsCount"),
    ]
}

/// (variable, what it unlocks) in the system file.
const BONUSES: [(&str, &str); 14] = [
    ("Hard_Unlocked", "Madhouse difficulty"), ("ClearCasualOrNormal_Unlocked", "Reward: game completed"), ("ClearNormal_Unlocked", "Reward: Normal completed"), ("ClearHard_Unlocked", "Reward: Madhouse completed"),
    ("ClearTimeAttack_Unlocked", "Reward: completed in less than 4 hours"), ("DestoryMrEveryWhere_Unlocked", "Reward: every Mr. Everywhere destroyed"), ("Birthday_ALL_S_Unlocked", "Reward: every rank of the Birthday modes"),
    ("ClearTU2_Unlocked", "Reward: Not a Hero completed"), ("DlcEpisode1_Got", "Bonus 1 of the downloadable content"), ("DlcEpisode2_Got", "Bonus 2 of the downloadable content"),
    ("DlcEpisode3_Got", "Bonus 3 of the downloadable content"), ("DlcEpisode4_Got", "Bonus 4 of the downloadable content"), ("DlcEpisode5_Got", "Bonus 5 of the downloadable content"), ("DlcEpisode6_Got", "Bonus 6 of the downloadable content"),
];
const HERO_BONUSES: [(&str, &str); 2] = [("_itemEasyBoots", "Walking Shoes"), ("_itemGokui", "The Essence of Just Guard")];
const ZOE_LISTS: [(&str, &str); 2] = [("ClearFlagArray", "Stage"), ("ClearFlagArrayHard", "Stage (Hard)")];

fn bonus_panels(save: &Save) -> Vec<Value> {
    let mut panels = Vec::new();
    if save.find(SYSTEM).is_some() {
        let lines: Vec<Value> = BONUSES.iter().filter_map(|(name, label)| Some(toggle(name, label, variable(save, FLAG, name)? != 0))).collect();
        panels.push(panel("bonuses", "Bonuses unlocked", lines, "A new game puts the rewards in the item box."));
    }
    if let Some(hero) = save.find(HERO_SYSTEM) {
        panels.push(panel("hero", "Not a Hero", HERO_BONUSES.iter().map(|(name, label)| toggle(name, label, hero.int(name) != 0)).collect(), ""));
        let counts = hero.class("_gameData").map_or(&[][..], |data| data.list("_clearCount"));
        panels.push(panel("heroes", "Not a Hero completed", counts.iter().enumerate().map(|(at, count)| entry(at, ["Easy", "Normal", "Professional"].get(at).unwrap_or(&"Other"), count.int(), 0, 99_999)).collect(), ""));
    }
    if let Some(zoe) = save.find(ZOE_SYSTEM).and_then(|class| class.class("EverywhereData")) {
        let lines = ZOE_LISTS.iter().flat_map(|(list, label)| zoe.list(list).iter().enumerate().map(move |(at, value)| toggle(format!("{list}:{at}"), &format!("{label} {}", at + 1), value.int() != 0))).collect();
        panels.push(panel("zoe", "End of Zoe: Mr. Everywhere", lines, "The statuettes found."));
    }
    panels
}

fn change_bonuses(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (id, title) in [("bonuses", "Bonuses"), ("hero", "Not a Hero bonuses"), ("heroes", "Not a Hero completed"), ("zoe", "End of Zoe")] {
        let Some(panel) = panel_changes(changes, id) else { continue };
        for (key, value) in panel.as_object().into_iter().flatten() {
            match id {
                "bonuses" if BONUSES.iter().any(|bonus| bonus.0 == key) => set_variable(save, FLAG, key, on(value).into()),
                "hero" if HERO_BONUSES.iter().any(|bonus| bonus.0 == key) => if let Some(hero) = save.find_mut(HERO_SYSTEM) { hero.set(key, on(value).into()) },
                "heroes" => {
                    let value = clamp(value, 0, 99_999, title)?;
                    let line = key.parse::<usize>().ok().and_then(|at| save.find_mut(HERO_SYSTEM)?.class_mut("_gameData")?.list_mut("_clearCount")?.get_mut(at));
                    if let Some(line) = line { line.set_int(value) }
                }
                "zoe" => {
                    let (list, at) = at_ref(key)?;
                    let line = save.find_mut(ZOE_SYSTEM).and_then(|class| class.class_mut("EverywhereData")?.list_mut(list)?.get_mut(at));
                    if let Some(line) = line { line.set_int(on(value).into()) }
                }
                _ => bail!("{title} has no line {key}."),
            }
        }
        done.push(format!("{title} changed"));
    }
    Ok(())
}

// ── Items ──

/// (place, the list of the save)
const LISTS: [(&str, &str); 2] = [(BAG, "Items"), (BOX, "ItemBoxItems")];

fn code(item: &Class) -> String {
    item.text("ItemDataID")
}

fn known(code: &str) -> Option<(&'static str, &'static Value)> {
    row_of(table(), &code.into())
}

fn name_of(item: &Class) -> String {
    let code = code(item);
    known(&code).map_or(code.clone(), |(_, row)| row[1].string())
}

/// The rounds of the ammunition that is loaded.
fn rounds(item: &Class) -> Option<i64> {
    let gun = item.class("WeaponGunSaveData")?;
    let ammo = gun.get("BulletItemID")?.int();
    gun.classes("BulletInfoList").find(|line| line.int("BulletItemID") == ammo).map(|line| line.int("LoadNum"))
}

fn set_rounds(item: &mut Class, value: i64) {
    let Some(gun) = item.class_mut("WeaponGunSaveData") else { return };
    let ammo = gun.int("BulletItemID");
    gun.classes_mut("BulletInfoList").filter(|line| line.int("BulletItemID") == ammo).for_each(|line| line.set("LoadNum", value));
}

fn shown_item(place: &str, line: usize, item: &Class, worn: bool) -> Value {
    let code = code(item);
    let (category, stack) = known(&code).map_or(("Key items", 1), |(category, row)| (category, number(row, 3)));
    let gun = rounds(item);
    json!({ "ref": format!("{place}:{line}"), "name": name_of(item), "category": category, "quantity": gun.unwrap_or_else(|| item.int("Num")), "max": QUANTITY_MAX, "editable": gun.is_some() || stack > 1,
        "removable": !worn, "movable": !worn, "replaceable": !worn, "place": place, "worn": worn, "note": if worn { "Equipped" } else { "" }, "gun": gun.is_some(), "stack": gun.is_none() && stack > 1,
        "quantityLabel": if gun.is_some() { "Rounds in the magazine" } else { "Quantity" } })
}

fn new_item(code: &str, count: i64) -> Class {
    let gun = MAGAZINES.iter().find(|gun| gun.0 == code).map_or(Class { kind: 0, fields: Vec::new() }, |(_, ammo)| {
        let lines = ammo.iter().map(|(id, rounds)| Class::new("app.WeaponGun.BulletInfo", vec![("BulletItemID", enumeration(*id)), ("LoadNum", signed(*rounds))])).collect();
        Class::new(GUN, vec![("IsValid", boolean(true)), ("BulletInfoList", classes(lines)), ("BulletItemID", enumeration(ammo[0].0))])
    });
    Class::new(ITEM, vec![("ItemDataID", text(code)), ("Num", signed(count)), ("SlotNo", signed(0)), ("SlotRotation", Data::Number(11, 4, 0)), ("WeaponGunSaveData", Data::Class(gun)), ("isAdditional", boolean(false))])
}

fn wanted(change: &Value) -> Result<(&'static str, &'static Value)> {
    known(change.key("id").text()).ok_or_else(|| Error::new("Unknown item."))
}

/// The slots an item takes: the big ones have a second slot under the first.
fn cells(at: i64, item: &Class) -> Vec<i64> {
    let size = known(&code(item)).map_or(1, |(_, row)| i64::from(number(row, 2)));
    (0..size).map(|row| at + row * COLUMNS).collect()
}

fn free_slot(inventory: &Class, item: &Class) -> Option<i64> {
    let slots = SLOTS + COLUMNS * inventory.int("InventoryExtendLv").clamp(0, 2);
    let taken: Vec<i64> = inventory.classes("Items").flat_map(|item| cells(item.int("SlotNo"), item)).collect();
    (0..slots).find(|at| cells(*at, item).iter().all(|cell| *cell < slots && !taken.contains(cell)))
}

fn items_mut<'a>(save: &'a mut Save, place: &str) -> Result<&'a mut Vec<Data>> {
    let list = LISTS.iter().find(|list| list.0 == place).ok_or_else(|| Error::new("Unknown place."))?.1;
    mine_mut(save, INVENTORY).and_then(|inventory| inventory.list_mut(list)).ok_or_else(|| Error::new("This save has no inventory."))
}

fn item_at<'a>(save: &'a mut Save, at: &str) -> Result<&'a mut Class> {
    let (place, line) = at_ref(at)?;
    items_mut(save, place)?.get_mut(line).and_then(Data::class_mut).map_or_else(gone, Ok)
}

fn change_items(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (at, change) in each(changes, "replace") {
        let row = wanted(change)?.1;
        let item = item_at(save, at)?;
        let (old, slot) = (name_of(item), item.int("SlotNo"));
        let mut new = new_item(row[0].text(), if number(row, 3) > 1 { item.int("Num").max(1) } else { 1 });
        if at.starts_with(BAG) && cells(slot, &new).len() > cells(slot, item).len() {
            bail!("{} takes two slots: put it in the item box, or in the place of an item of the same size.", row[1].text());
        }
        new.set("SlotNo", slot);
        *item = new;
        done.push(replaced(&old, row[1].text()));
    }
    for (at, value) in each(changes, "quantities") {
        let value = clamp(value, 0, QUANTITY_MAX, "Quantity")?;
        let item = item_at(save, at)?;
        if rounds(item).is_some() { set_rounds(item, value) } else { item.set("Num", value) }
        done.push(format!("{} x{value}", name_of(item)));
    }
    let mut leaving: Vec<(String, usize)> = Vec::new();
    let worn = mine(save, INVENTORY).map(|inventory| inventory.text("EquipItemID")).unwrap_or_default();
    for (at, to_box) in moves(changes)? {
        let mut item = item_at(save, at)?.clone();
        let name = name_of(&item);
        if to_box && code(&item) == worn {
            return super::super::common::worn(&name);
        }
        let slot = if to_box { 0 } else { mine(save, INVENTORY).and_then(|inventory| free_slot(inventory, &item)).ok_or_else(|| Error::new(format!("No room in the inventory for {name}.")))? };
        item.set("SlotNo", slot);
        items_mut(save, if to_box { BOX } else { BAG })?.push(Data::Class(item));
        let (place, line) = at_ref(at)?;
        leaving.push((place.into(), line));
        done.push(moved(&name, to_box, "item box"));
    }
    for at in list(changes, "remove") {
        let name = name_of(item_at(save, at.text())?);
        let (place, line) = at_ref(at.text())?;
        leaving.push((place.into(), line));
        done.push(format!("{name} removed"));
    }
    leaving.sort_by_key(|(_, line)| std::cmp::Reverse(*line));
    leaving.dedup();
    for (place, line) in leaving {
        items_mut(save, &place)?.remove(line);
    }
    for change in list(changes, "add") {
        let row = wanted(change)?.1;
        let (count, copies) = (if number(row, 3) > 1 { quantity(change)?.max(1) } else { 1 }, copies(change)?);
        for _ in 0..copies {
            items_mut(save, BOX)?.push(Data::Class(new_item(row[0].text(), count)));
        }
        done.push(added(row[1].text(), (number(row, 3) > 1).then_some(count), copies) + " to the item box");
    }
    Ok(())
}

pub fn sheet(slot: &Slot, sheet: &mut Sheet) -> Result<()> {
    let save = &slot.save;
    sheet.panels = bonus_panels(save);
    if !sheet.panels.is_empty() {
        sheet.name = if save.find(HERO_SYSTEM).is_some() { "Not a Hero: bonuses" } else if save.find(ZOE_SYSTEM).is_some() { "End of Zoe: bonuses" } else { "Bonuses" }.into();
        let left: Map<String, Value> = sheet.panels.iter().filter_map(|panel| {
            let lines: Map<String, Value> = crate::js::list(&panel["entries"]).iter().filter(|line| line["value"] == 0).map(|line| (line["key"].string(), 1.into())).collect();
            (!lines.is_empty()).then(|| (panel["id"].string(), lines.into()))
        }).collect();
        if !left.is_empty() { sheet.presets.push(preset("bonuses", "Unlock every bonus", "chest", "Madhouse and every reward of the game.", json!({ "panels": left }))) }
        return Ok(());
    }
    let Some(data) = save.find(SAVE) else { return Ok(()) };
    let numbers = numbers();
    sheet.number(&numbers, save);
    let who = match data.int("SavePlayerID") { 0 => "Ethan", 1 => "Chris (Not a Hero)", 2 => "Mia", 11 => "Joe (End of Zoe)", _ => "Videotape" };
    sheet.name = who.into();
    sheet.about.push(("Play time".into(), hours(data.int("PlayTime"))));
    if let Some(inventory) = mine(save, INVENTORY) {
        let worn = inventory.text("EquipItemID");
        for (place, list) in LISTS {
            sheet.items.extend(inventory.classes(list).enumerate().map(|(line, item)| shown_item(place, line, item, place == BAG && code(item) == worn)));
        }
        let has = |code: &str| LISTS.iter().any(|(_, list)| inventory.classes(list).any(|item| self::code(item) == code));
        let gifts: Vec<Value> = ["UnlimitedAmmo", "AlphaGrass", "BookDefence01", "BookDefence02", "EasyBoots", "CircularSaw", "Handgun_Albert_Reward"].iter().filter(|code| !has(code))
            .map(|code| { let (category, row) = known(code).unwrap(); json!({ "id": code, "name": row[1], "category": category, "quantity": 1 }) }).collect();
        if !gifts.is_empty() {
            sheet.presets.push(preset("rewards", "Every reward of the game", "chest", "Infinite Ammo, X-ray Glasses, Circular Saw, Albert-01R, Walking Shoes and the two defense books, in the item box.", json!({ "add": gifts })));
        }
    }
    let shown = |key: &str| sheet.fields.iter().any(|field| field["key"] == key);
    let hard = data.int("GameDifficulty") == 2;
    let wanted = [("PlayTime", 3600), ("BoxOpened", 0), ("Healed", 0), ("Coins", if hard { 0 } else { 18 }), ("HardCoins", if hard { 33 } else { 0 }), ("FilesRead", 32), ("BoxOpened8", 0), ("Healed8", 0)];
    let fields: Map<String, Value> = wanted.iter().filter(|(key, _)| shown(key)).map(|(key, value)| ((*key).to_string(), (*value).into())).collect();
    sheet.presets.push(preset("trophies", "Trophies: a perfect run", "trophy", "One hour, item box never opened, no first aid, every coin and file counted.", json!({ "fields": fields })));
    sheet.usual_presets(&numbers);
    let categories = table().categories();
    let single: Vec<&str> = categories.iter().filter(|category| !["Healing", "Ammo", "Crafting"].contains(category)).copied().collect();
    sheet.more = json!({ "canAdd": categories, "separateCopies": single, "addTo": BOX, "places": [place(BAG, "Inventory", 0), place(BOX, "Item box", 0)], "groups": [categories] });
    Ok(())
}

pub fn edit(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    edit_numbers(&numbers(), save, changes, done)?;
    // Not a Hero keeps its difficulty in two places.
    if let Some(value) = save.find(SAVE).map(|class| class.int("GameDifficulty")).filter(|_| !changes.key("fields").key("Difficulty").is_null()) {
        if let Some(data) = save.find_mut(HERO).and_then(|class| class.class_mut("_gameData")) { data.set("_difficulty", value) }
    }
    change_bonuses(save, changes, done)?;
    if touches(changes, &ITEM_CHANGES) {
        change_items(save, changes, done)?;
    }
    Ok(())
}

pub fn catalog() -> Value {
    catalog_of(table(), &[], |_, row| offer(row[0].clone(), row[1].text(), 0, false))
}
