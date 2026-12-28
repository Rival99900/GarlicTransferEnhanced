//! Resident Evil 2 and Resident Evil 3 (the remakes): the same save, with the
//! names of the classes in "app.ropeway" for the first and "offline" for the second.
use super::*;
use std::sync::OnceLock;

struct Names { base: &'static str, two: bool }

const TWO: Names = Names { base: "app.ropeway", two: true };
const THREE: Names = Names { base: "offline", two: false };

fn names(save: &Save) -> &'static Names {
    if ["gamemastering.MainFlowManager.GameHeaderSaveData", "gamemastering.RecordManager.SystemSaveData"].iter().any(|kind| save.find(&format!("offline.{kind}")).is_some()) { &THREE } else { &TWO }
}

fn table(two: bool) -> &'static Table {
    static TABLES: [OnceLock<Table>; 2] = [const { OnceLock::new() }; 2];
    TABLES[usize::from(two)].get_or_init(|| Table::new(if two { crate::data::text("save-editors/resident-evil/re2.json") } else { crate::data::text("save-editors/resident-evil/re3.json") }))
}

fn part<'a>(save: &'a Save, kind: &str) -> Option<&'a Class> {
    save.find(&format!("{}.{kind}", names(save).base))
}

fn part_mut<'a>(save: &'a mut Save, kind: &str) -> Option<&'a mut Class> {
    let kind = format!("{}.{kind}", names(save).base);
    save.find_mut(&kind)
}

const HEADER: &str = "gamemastering.MainFlowManager.GameHeaderSaveData";
const CLOCK: &str = "GameClock.GameSaveData";
const PLAYER: &str = "PlayerManager.GameSaveData";
const RECORD: &str = "gamemastering.RecordManager.GameSaveData";
const RECORDS: &str = "gamemastering.RecordManager.SystemSaveData";
const RANK: &str = "GameRankSystem.GameSaveData";
const INVENTORY: &str = "gamemastering.InventoryManager.SaveData";
const LOCKER: &str = "gamemastering.ItemLockerManager.GameSaveData";
const DIFFICULTIES_TWO: &[(&str, i64)] = &[("Assisted", 0), ("Standard", 1), ("Hardcore", 2)];
const DIFFICULTIES_THREE: &[(&str, i64)] = &[("Assisted", 0), ("Standard", 1), ("Hardcore", 2), ("Nightmare", 3), ("Inferno", 4)];
const PARTS: [&str; 8] = ["No custom part", "Part 1", "Part 2", "Parts 1 and 2", "Part 3", "Parts 1 and 3", "Parts 2 and 3", "Every custom part"];
const NOTHING: i64 = -1;

macro_rules! number {
    ($key:literal, $label:literal, $group:literal, $highest:expr, $kind:expr, $note:expr, $class:expr, $field:literal) => {
        Number { key: $key, label: $label, group: $group, highest: $highest, kind: $kind, note: $note,
            read: |save| part(save, $class)?.get($field).map(Data::int), write: |save, value| if let Some(class) = part_mut(save, $class) { class.set($field, value) } }
    };
}

/// The time the game shows: without the scenes and the pauses.
fn played(save: &Save) -> Option<i64> {
    let clock = part(save, CLOCK)?;
    Some((clock.int("_GameElapsedTime") - clock.int("_DemoSpendingTime") - clock.int("_PauseSpendingTime")).max(0) / SECOND)
}

fn set_played(save: &mut Save, value: i64) {
    if let Some(clock) = part_mut(save, CLOCK) {
        clock.set("_GameElapsedTime", value * SECOND + clock.int("_DemoSpendingTime") + clock.int("_PauseSpendingTime"));
    }
}

fn health(save: &Save, player: usize) -> Option<i64> {
    part(save, PLAYER)?.list("PlayerList").get(player)?.class()?.get("HP").map(Data::int)
}

fn set_health(save: &mut Save, player: usize, value: i64) {
    if let Some(player) = part_mut(save, PLAYER).and_then(|class| class.list_mut("PlayerList")?.get_mut(player)?.class_mut()) {
        player.set("HP", value);
        player.set("Poison", 0);
    }
}

const HEALTH_NOTE: &str = "1200 is the normal maximum.";
const HEALTHIEST: i64 = 999_999_999;

macro_rules! health {
    ($key:literal, $label:literal, $player:literal) => {
        Number { key: $key, label: $label, group: "Health", highest: HEALTHIEST, kind: Kind::Health, note: HEALTH_NOTE, read: |save| health(save, $player), write: |save, value| set_health(save, $player, value) }
    };
}

fn numbers(two: bool) -> Vec<Number> {
    let mut list = if two {
        vec![health!("HP1", "Leon's health", 1), health!("HP2", "Claire's health", 2), health!("HP3", "Ada's health", 3), health!("HP4", "Sherry's health", 4)]
    } else {
        vec![health!("HP3", "Jill's health", 3), health!("HP1", "Carlos's health", 1)]
    };
    list.extend([
        number!("Difficulty", "Difficulty", "Game", 0, Kind::Choice(if two { DIFFICULTIES_TWO } else { DIFFICULTIES_THREE }), "", HEADER, "CurrentDifficulty"),
        Number { key: "PlayTime", label: "Play time", group: "Game", highest: 0, kind: Kind::Time, note: "", read: played, write: set_played },
        number!("Saves", "Times saved", "Game", 99_999, Kind::Plain, "", HEADER, "SaveTimes"),
        Number { key: "Slots", label: "Inventory slots", group: "Game", highest: 20, kind: Kind::Plain, note: "20 at most.",
            read: |save| part(save, INVENTORY)?.classes("DataLists").next()?.get("CurrentSlotSize").map(Data::int),
            write: |save, value| for data in part_mut(save, INVENTORY).into_iter().flat_map(|class| class.classes_mut("DataLists")) {
                data.set("CurrentSlotSize", value);
                data.set("_CurrentSlotSize", value);
            } },
        number!("GameRank", "Adaptive difficulty", "Game", 11, Kind::Plain, "The game makes it harder when you play well.", RANK, "GameRank"),
        number!("BoxOpened", "Item box opened", "For the records", 99_999, Kind::Plain, "", RECORD, "OpenItemBox"),
        number!("Healed", "Healing items used", "For the records", 99_999, Kind::Plain, "", RECORD, "UseHealItem"),
        number!("Steps", "Steps", "For the records", 9_999_999, Kind::Plain, "", PLAYER, "Pedometer"),
        number!("Hurt", "Times hurt", "For the records", 99_999, Kind::Plain, "", PLAYER, "DamagedNumber"),
        number!("Special", "Bonus weapon used", "For the records", 1, Kind::Choice(&[("No", 0), ("Yes", 1)]), "A run with a bonus weapon does not count for some records.", RECORD, "UseSpecialWeapon"),
    ]);
    if two {
        list.push(number!("Assist", "Aim assist used", "For the records", 1, Kind::Choice(&[("No", 0), ("Yes", 1)]), "", RECORD, "UseAimAssist"));
    } else {
        list.push(number!("Deaths", "Deaths", "For the records", 99_999, Kind::Plain, "", HEADER, "DeadCount"));
        list.push(number!("Points", "Shop points", "Shop", QUANTITY_MAX, Kind::Plain, "To spend in the shop of the main menu.", RECORDS, "TotalShopPoint"));
        list.push(number!("Open", "Difficulties unlocked", "Shop", 0, Kind::Choice(&[("Up to Hardcore", 0), ("Up to Nightmare", 1), ("Up to Inferno", 2)]), "", RECORDS, "difficultyOpenState"));
    }
    list
}

fn listed(two: bool, category: &str, at: usize) -> Option<String> {
    let rows = table(two).0.key(category);
    crate::js::list(rows).iter().find(|row| row[0] == at).map(|row| row[1].string())
}

macro_rules! ticks {
    ($two:expr, $id:literal, $title:literal, $note:expr, $kind:literal, $list:expr, $name:expr) => {
        Ticks { id: $id, title: $title, note: $note, kind: if $two { concat!("app.ropeway.", $kind) } else { concat!("offline.", $kind) }, list: $list, name: $name }
    };
}

fn all_ticks(two: bool) -> Vec<Ticks> {
    let mut list = vec![
        ticks!(two, "records", "Records", "The challenges of the Records menu.", "gamemastering.RecordManager.SystemSaveData", "IsClearedRecord",
            if two { |at| listed(true, "Records", at) } else { |at| (at > 0).then(|| format!("Record {at}")) }),
        ticks!(two, "rewards", "Bonuses unlocked", "Costumes, infinite weapons, models and concept art.", "gamemastering.RecordManager.SystemSaveData", "IsOpenedReward",
            if two { |at| listed(true, "Rewards", at).or_else(|| Some(format!("Bonus {at}"))) } else { |at| Some(format!("Bonus {at}")) }),
        ticks!(two, "cleared", "Games completed", "One line for each story and difficulty. They unlock the 2nd run and the extra modes.", "gamemastering.RecordManager.SystemSaveData", "IsClearedGame",
            |at| Some(format!("Completion {}", at + 1))),
        ticks!(two, "seen", "Weapons found once", "", "gamemastering.ItemManager.SystemSaveData", "GetWeaponList", if two { |at| listed(true, "Weapons", at) } else { |at| listed(false, "Weapons", at) }),
        ticks!(two, "files", "Files read", "", "gamemastering.UIFileManager.SystemSaveData", "GetFileList", |at| (at > 0).then(|| format!("File {at}"))),
    ];
    if two {
        list.push(Ticks { id: "raccoons", title: "Mr. Raccoons", note: "", kind: "app.ropeway.GimmickRaccoonFigureManager.SystemSaveData", list: "", name: |_| None });
    } else {
        list.push(Ticks { id: "shop", title: "Shop items owned", note: "Infinite weapons, coins and books of the shop.", kind: "offline.gamemastering.RecordManager.SystemSaveData", list: "IsShopItemPossessionFlag", name: |at| Some(format!("Shop item {}", at + 1)) });
        list.push(Ticks { id: "dolls", title: "Charlie Dolls", note: "", kind: "offline.EsGimmickBobbingHeadManager.SystemSaveData", list: "BobbingHeadDataList", name: |at| Some(format!("Charlie Doll {}", at + 1)) });
    }
    list
}

// ── Items ──

fn is_empty(item: &Class) -> bool {
    item.int("ItemId") == 0 && item.int("WeaponId") <= 0
}

/// The lists of the box: the second one is Carlos's in Resident Evil 3.
const BOXES: [(&str, &str); 2] = [("box", "_Items"), ("second", "_Items2nd")];

fn survivor(two: bool, kind: i64) -> &'static str {
    match (two, kind) {
        (true, 0) => "Leon", (true, 1) => "Claire", (true, 2) => "Ada", (true, 3) => "Sherry", (true, 4) => "Hunk", (true, 5) => "Tofu",
        (false, 0) => "Carlos", (false, 2) => "Jill", _ => "Other character",
    }
}

fn shown_item(two: bool, at: String, item: &Class, place: &str, note: &str, worn: bool) -> Option<Value> {
    let item = item.class("DefaultItem")?;
    if is_empty(item) {
        return None;
    }
    let weapon = item.int("WeaponId") > 0;
    let id = if weapon { item.int("WeaponId") } else { item.int("ItemId") };
    let known = table(two).rows().filter(|(category, _)| !["Records", "Rewards"].contains(category) && (*category == "Weapons") == weapon)
        .find_map(|(category, rows)| rows.iter().find(|row| row[0] == id).map(|row| (category, row)));
    let (category, name) = known.map_or((if weapon { "Weapons" } else { "Key items" }, format!("{} {id}", if weapon { "Weapon" } else { "Item" })), |(category, row)| (category, row[1].string()));
    let count = item.int("Count");
    let ammo = known.map_or(0, |(_, row)| number(row, 2));
    let mut shown = json!({ "ref": at, "name": name, "category": category, "quantity": count, "max": QUANTITY_MAX, "editable": count >= 0 && category != "Key items" && category != "Maps",
        "removable": !worn, "movable": !worn && (place == BAG || !weapon), "replaceable": true, "place": place, "worn": worn, "note": if worn { "Equipped" } else { note } });
    if weapon {
        shown["gun"] = (ammo > 0 || (count > 0 && !matches!(id, 65 | 66))).into();
        shown["quantityLabel"] = if ammo > 0 { "Rounds in the magazine" } else if matches!(id, 46..=48) { "Durability" } else { "Quantity" }.into();
        if count == NOTHING { shown["note"] = "Infinite".into(); }
        let parts = known.map_or(0, |(_, row)| number(row, 3));
        if parts > 0 {
            shown["infusion"] = item.int("WeaponParts").into();
            shown["infusions"] = (0..8u32).filter(|mask| mask & !parts == 0).collect();
        }
    } else {
        shown["stack"] = matches!(category, "Healing" | "Ammo" | "Crafting").into();
    }
    Some(shown)
}

/// What a new item holds: (item, weapon, ammunition, rounds).
fn new_item(two: bool, change: &Value) -> Result<(i64, i64, i64, i64, String)> {
    let id = i64::from(id(change.key("id"))?);
    let weapon = change.key("category").text() == "Weapons";
    let row = table(two).rows().filter(|(category, _)| (*category == "Weapons") == weapon && !["Records", "Rewards"].contains(category)).flat_map(|(_, rows)| rows).find(|row| row[0] == id)
        .ok_or_else(|| Error::new("Unknown item."))?;
    Ok(if weapon { (0, id, row[2].as_i64().unwrap_or(0), row[4].as_i64().unwrap_or(1), row[1].string()) } else { (id, NOTHING, 0, 1, row[1].string()) })
}

fn put(item: &mut Class, (id, weapon, ammo, count): (i64, i64, i64, i64)) {
    for (field, value) in [("ItemId", id), ("WeaponId", weapon), ("WeaponParts", 0), ("BulletId", ammo), ("Count", count)] {
        item.set(field, value);
    }
}

/// The two parts of an entry become `new`; the second one is always emptied.
fn fill(entry: &mut Class, new: (i64, i64, i64, i64)) {
    if let Some(item) = entry.class_mut("DefaultItem") { put(item, new) }
    if let Some(item) = entry.class_mut("AdditionalItem") { put(item, (0, NOTHING, 0, 1)) }
}

const EMPTY: (i64, i64, i64, i64) = (0, NOTHING, 0, 1);

/// "bag0:4" is the fifth slot of the first character, "box:12" a line of the box.
fn entry<'a>(save: &'a mut Save, at: &str) -> Result<&'a mut Class> {
    let (place, line) = at_ref(at)?;
    let found = if let Some(owner) = place.strip_prefix("bag") {
        let owner: usize = owner.parse().map_err(|_| Error::new("Unknown place."))?;
        part_mut(save, INVENTORY).and_then(|class| class.list_mut("DataLists")?.get_mut(owner)?.class_mut()?.list_mut("Stocks")?.get_mut(line)?.class_mut())
    } else {
        let list = BOXES.iter().find(|other| other.0 == place).ok_or_else(|| Error::new("Unknown place."))?.1;
        part_mut(save, LOCKER).and_then(|class| class.class_mut("SaveData")?.list_mut(list)?.get_mut(line)?.class_mut())
    };
    found.filter(|entry| entry.class("DefaultItem").is_some_and(|item| !is_empty(item))).map_or_else(gone, Ok)
}

/// The first empty line of the box.
fn free_line(save: &mut Save) -> Result<&mut Class> {
    let lines = part_mut(save, LOCKER).and_then(|class| class.class_mut("SaveData")?.list_mut("_Items"));
    lines.into_iter().flatten().filter_map(Data::class_mut).find(|entry| entry.class("DefaultItem").is_some_and(is_empty)).ok_or_else(|| Error::new("The item box is full (400 items)."))
}

fn free_slot(save: &mut Save, owner: usize) -> Result<&mut Class> {
    let data = part_mut(save, INVENTORY).and_then(|class| class.list_mut("DataLists")?.get_mut(owner)?.class_mut()).ok_or_else(|| Error::new("This save has no inventory."))?;
    let size = data.int("CurrentSlotSize");
    data.classes_mut("Stocks").filter(|entry| (0..size).contains(&entry.int("Index"))).find(|entry| entry.class("DefaultItem").is_some_and(is_empty)).ok_or_else(|| Error::new("The inventory is full."))
}

fn title(two: bool, entry: &Class) -> String {
    shown_item(two, String::new(), entry, BAG, "", false).map_or("Item".into(), |item| item["name"].string())
}

fn change_items(two: bool, save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (at, change) in each(changes, "replace") {
        let (id, weapon, ammo, count, name) = new_item(two, change)?;
        let entry = entry(save, at)?;
        let old = title(two, entry);
        fill(entry, (id, weapon, ammo, count));
        if let Some(parts) = change.key("infusion").as_i64() {
            if let Some(item) = entry.class_mut("DefaultItem") { item.set("WeaponParts", parts) }
        }
        done.push(replaced(&old, &name));
    }
    for (at, value) in each(changes, "quantities") {
        let value = clamp(value, 0, QUANTITY_MAX, "Quantity")?;
        let entry = entry(save, at)?;
        if let Some(item) = entry.class_mut("DefaultItem") { item.set("Count", value) }
        done.push(format!("{} x{value}", title(two, entry)));
    }
    for (at, value) in each(changes, "infusions") {
        let value = clamp(value, 0, 7, "Custom parts")?;
        let entry = entry(save, at)?;
        if let Some(item) = entry.class_mut("DefaultItem") { item.set("WeaponParts", value) }
        done.push(format!("{}: {}", title(two, entry), PARTS[value as usize].to_lowercase()));
    }
    for (at, to_box) in moves(changes)? {
        let copy = entry(save, at)?.clone();
        let name = title(two, &copy);
        let (Some(item), Some(second), extra) = (copy.get("DefaultItem"), copy.get("AdditionalItem"), copy.get("ExData")) else { return gone() };
        if !to_box && copy.class("DefaultItem").is_some_and(|item| item.int("WeaponId") > 0) {
            bail!("{name} can take two slots: take it out of the item box in the game.");
        }
        let target = if to_box { free_line(save)? } else { free_slot(save, 0)? };
        for (field, value) in [("DefaultItem", Some(item)), ("AdditionalItem", Some(second)), ("ExData", extra)] {
            if let (Some(place), Some(value)) = (target.get_mut(field), value) { *place = value.clone() }
        }
        fill(entry(save, at)?, EMPTY);
        done.push(moved(&name, to_box, "item box"));
    }
    for at in list(changes, "remove") {
        let entry = entry(save, at.text())?;
        done.push(format!("{} removed", title(two, entry)));
        fill(entry, EMPTY);
    }
    for change in list(changes, "add") {
        let (id, weapon, ammo, count, name) = new_item(two, change)?;
        let copies = copies(change)?;
        let count = if weapon > 0 && !matches!(weapon, 65 | 66) { count } else { quantity(change)?.max(1) };
        for _ in 0..copies {
            let line = free_line(save)?;
            fill(line, (id, weapon, ammo, count));
            if let (Some(item), Some(parts)) = (line.class_mut("DefaultItem"), change.key("infusion").as_i64()) { item.set("WeaponParts", parts) }
        }
        done.push(added(&name, (weapon < 0).then_some(count), copies) + " to the item box");
    }
    // The save keeps the inventory of each character twice.
    for data in part_mut(save, INVENTORY).into_iter().flat_map(|class| class.classes_mut("DataLists")) {
        let copy = data.get("Stocks").cloned();
        if let (Some(place), Some(copy)) = (data.get_mut("_Stocks"), copy) { *place = copy }
    }
    Ok(())
}

// ── The sheet ──

fn raccoons(save: &Save) -> Option<&Vec<Data>> {
    let class = save.find("app.ropeway.GimmickRaccoonFigureManager.SystemSaveData")?;
    class.fields.iter().find_map(|field| match &field.data { Data::List(list) => Some(&list.items), _ => None })
}

pub fn sheet(slot: &Slot, sheet: &mut Sheet) -> Result<()> {
    let save = &slot.save;
    let two = names(save).two;
    let numbers = numbers(two);
    sheet.number(&numbers, save);
    let ticks = all_ticks(two);
    if part(save, RECORDS).is_some() {
        sheet.name = "Records and bonuses".into();
        sheet.panels.extend(ticks.iter().filter_map(|ticks| ticks.show(save)));
        if let Some(found) = raccoons(save) {
            sheet.panels.push(panel("raccoons", "Mr. Raccoons destroyed", found.iter().enumerate().map(|(at, value)| toggle(at, &format!("Mr. Raccoon {}", at + 1), value.int() != 0)).collect(), ""));
        }
        let mut panels = ticked(save, &ticks);
        if !panels.is_empty() {
            let rewards = panels.get("rewards").cloned();
            if let Some(rewards) = rewards {
                sheet.presets.push(preset("bonuses", "Unlock every bonus", "chest", "Costumes, infinite weapons, models and concept art.", json!({ "panels": { "rewards": rewards } })));
            }
            panels.remove("files");
            sheet.presets.push(preset("trophies", "Trophies: complete the records", "trophy", "Most records are also a trophy: open the list to choose them one by one.", json!({ "panels": panels })));
        }
        return Ok(());
    }
    let Some(header) = part(save, HEADER) else { return Ok(()) };
    let who = survivor(two, header.int("SurvivorTypeValue"));
    let second = two && matches!(header.int("ScenarioTypeValue"), 2 | 3);
    sheet.name = if second { format!("{who} (2nd run)") } else { who.into() };
    sheet.about.push(("Play time".into(), hours(played(save).unwrap_or(0))));
    if let Some(inventory) = part(save, INVENTORY) {
        let several = inventory.list("DataLists").len() > 1;
        for (owner, data) in inventory.classes("DataLists").enumerate() {
            let note = if several { survivor(two, data.int("_SurvivorType")) } else { "" };
            for (line, entry) in data.classes("Stocks").enumerate() {
                let worn = entry.int("IsWeaponEquip") != 0;
                sheet.items.extend(shown_item(two, format!("bag{owner}:{line}"), entry, BAG, note, worn));
            }
        }
    }
    let locker = part(save, LOCKER).and_then(|class| class.class("SaveData"));
    for (place, list) in BOXES {
        let note = if place == "box" { "" } else { "2nd box" };
        sheet.items.extend(locker.into_iter().flat_map(|class| class.classes(list)).enumerate().filter_map(|(line, entry)| shown_item(two, format!("{place}:{line}"), entry, BOX, note, false)));
    }
    let perfect = json!({ "fields": { "PlayTime": 3600, "Saves": 1, "BoxOpened": 0, "Healed": 0, "Steps": 5000, "Hurt": 0, "Special": 0, "Deaths": 0, "Assist": 0 } });
    let fields: Map<String, Value> = perfect["fields"].as_object().unwrap().iter().filter(|(key, _)| sheet.fields.iter().any(|field| field["key"] == **key)).map(|(key, value)| (key.clone(), value.clone())).collect();
    sheet.presets.push(preset("trophies", "Trophies: a perfect run", "trophy",
        "One hour, one save, no healing item, item box never opened, few steps: what the rank and the hardest trophies look at when the game ends.", json!({ "fields": fields })));
    let categories: Vec<&str> = table(two).categories().into_iter().filter(|category| !["Records", "Rewards"].contains(category)).collect();
    sheet.usual_presets(&numbers);
    sheet.more = json!({ "canAdd": categories, "separateCopies": ["Weapons", "Weapon parts", "Key items", "Maps"], "addTo": BOX, "infusions": PARTS, "infusionLabel": "Custom parts",
        "places": [place(BAG, "Inventory", 0), place(BOX, "Item box", 400)], "groups": [categories] });
    Ok(())
}

fn edit(two: bool, save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    edit_numbers(&numbers(two), save, changes, done)?;
    for ticks in all_ticks(two) {
        let Some(panel) = panel_changes(changes, ticks.id) else { continue };
        if ticks.id == "raccoons" {
            let class = save.find_mut(ticks.kind).ok_or_else(|| Error::new("This save has no Mr. Raccoon."))?;
            let found = class.fields.iter_mut().find_map(|field| match &mut field.data { Data::List(list) => Some(&mut list.items), _ => None });
            if let Some(lines) = found {
                for (at, value) in panel.as_object().into_iter().flatten() {
                    if let Some(line) = at.parse::<usize>().ok().and_then(|at| lines.get_mut(at)) { line.set_int(on(value).into()) }
                }
            }
            done.push("Mr. Raccoons changed".into());
            continue;
        }
        ticks.edit(save, panel, done)?;
        if ticks.id == "records" {
            // The number shown beside a record follows it.
            if let Some(progress) = save.find_mut(ticks.kind).and_then(|class| class.list_mut("RecordProgressNumber")) {
                for at in panel.as_object().into_iter().flatten().filter(|(_, value)| on(value)).filter_map(|(at, _)| at.parse::<usize>().ok()) {
                    if let Some(line) = progress.get_mut(at) { if line.int() < 1 { line.set_int(1) } }
                }
            }
        }
    }
    if touches(changes, &ITEM_CHANGES) {
        change_items(two, save, changes, done)?;
    }
    Ok(())
}

pub fn edit_two(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    edit(true, save, changes, done)
}

pub fn edit_three(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    edit(false, save, changes, done)
}

fn catalog(two: bool) -> Value {
    catalog_of(table(two), &["Records", "Rewards"], |category, row| {
        let mut offer = offer(row[0].clone(), row[1].text(), 0, false);
        if category == "Weapons" && number(row, 3) > 0 {
            offer["infusable"] = true.into();
            offer["infusions"] = (0..8u32).filter(|mask| mask & !number(row, 3) == 0).collect();
        }
        offer
    })
}

pub fn catalog_two() -> Value { catalog(true) }
pub fn catalog_three() -> Value { catalog(false) }
