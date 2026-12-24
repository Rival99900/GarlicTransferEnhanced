//! Resident Evil Village, with The Mercenaries and Shadows of Rose.
//!
//! An item is known by the hash of its code in the game: the names come from
//! MultiPresence by Dekirai (MIT), checked against the saves.
use super::engine::{boolean, list as classes, signed, unsigned};
use super::*;
use std::sync::OnceLock;

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(include_str!("../../../data/save-editors/resident-evil/village.json")))
}

const ROSE: &str = "Shadows of Rose";
const PLAYER: &str = "app.PlayerInfo_SaveSection";
const RECORD: &str = "app.GameRecordManager.SaveData";
const RECORDS: &str = "app.GameRecordManager.SystemSaveData";
const POINTS: &str = "app.CPManager.SystemSaveData";
const TIMER: &str = "app.ContentTimer.SaveDataClass";
const INVENTORY: &str = "app.InventoryManager.SaveData";
const RANK: &str = "app.RankManager.SaveDataClass";
const MERCENARIES: &str = "app.MercenariesSaveDataContainer.SlotSaveData";
const UNIT: &str = "app.InventoryManager.SaveData.Unit";
const DIFFICULTIES: &[(&str, i64)] = &[("Casual", 2_081_395_632), ("Standard", 1_948_795_948), ("Hardcore", 4_054_003_385), ("Village of Shadows", 3_214_231_311)];
/// The clock of the whole game, among the ones of its chapters (milliseconds).
const WHOLE_GAME: i64 = 3_613_960_333;
/// The bag of Ethan and Rose.
const BAG_OF_PLAYER: u32 = 4_156_476_180;
const EXTRA_BAGGAGE: i64 = 269_218_988;
/// A decimal number of the engine holds this one exactly.
const HEALTHIEST: i64 = 1_000_000_000;
/// The abilities of the Duke's Kitchen: (field, dish).
const KITCHEN: [(&str, &str); 6] = [("SaveHealth1Custom", "More health 1"), ("SaveHealth2Custom", "More health 2"), ("SaveHealth3Custom", "More health 3"), ("SaveGuard1Custom", "Better guard 1"), ("SaveGuard2Custom", "Better guard 2"), ("SaveAgility1Custom", "Faster moves")];
const FIGHTERS: [&str; 4] = ["Ethan", "Chris", "Heisenberg", "Lady Dimitrescu"];

// ── Numbers ──

fn clock(save: &Save) -> Option<&Class> {
    save.find(TIMER)?.class("TimerData")?.classes("Table").find(|line| line.int("Key") == WHOLE_GAME)?.class("Value")
}

fn played(save: &Save) -> Option<i64> {
    let clock = clock(save)?;
    Some(((clock.get("Time")?.float() - clock.get("Time_pause")?.float()) / 1000.0).round().max(0.0) as i64)
}

fn set_played(save: &mut Save, value: i64) {
    let clock = save.find_mut(TIMER).and_then(|class| class.class_mut("TimerData")).and_then(|timer| timer.classes_mut("Table").find(|line| line.int("Key") == WHOLE_GAME)).and_then(|line| line.class_mut("Value"));
    let Some(clock) = clock else { return };
    let paused = clock.get("Time_pause").map_or(0.0, Data::float);
    if let Some(time) = clock.get_mut("Time") { time.set_float(value as f64 * 1000.0 + paused) }
}

macro_rules! number {
    ($key:literal, $label:literal, $group:literal, $highest:expr, $kind:expr, $note:expr, $class:expr, $field:literal) => {
        Number { key: $key, label: $label, group: $group, highest: $highest, kind: $kind, note: $note,
            read: |save| save.find($class)?.get($field).map(Data::int), write: |save, value| if let Some(class) = save.find_mut($class) { class.set($field, value) } }
    };
}

macro_rules! unit {
    ($key:literal, $label:literal, $group:literal, $kind:expr, $note:expr, $field:literal) => {
        Number { key: $key, label: $label, group: $group, highest: 99_999, kind: $kind, note: $note,
            read: |save| save.find(RECORD)?.class("PlayUnit")?.get($field).map(Data::int), write: |save, value| if let Some(unit) = save.find_mut(RECORD).and_then(|class| class.class_mut("PlayUnit")) { unit.set($field, value) } }
    };
}

fn numbers() -> [Number; 12] {
    [
        number!("HP", "Health", "Health", HEALTHIEST, Kind::Health, "1000 is the maximum at the start, 1600 with every dish.", PLAYER, "SaveHealth"),
        number!("Lei", "Lei", "Game", QUANTITY_MAX, Kind::Plain, "", INVENTORY, "money"),
        unit!("Difficulty", "Difficulty", "Game", Kind::Choice(DIFFICULTIES), "", "Difficulty"),
        Number { key: "PlayTime", label: "Play time", group: "Game", highest: 0, kind: Kind::Time, note: "", read: played, write: set_played },
        unit!("Clears", "Times completed", "Game", Kind::Plain, "", "CountOfGameClears"),
        number!("Rank", "Adaptive difficulty", "Game", 99_999, Kind::Plain, "The game makes it harder when you play well.", RANK, "rankPoint"),
        unit!("Deaths", "Deaths", "For the trophies", Kind::Plain, "", "CountOfDead"),
        unit!("Spent", "Lei spent", "For the trophies", Kind::Plain, "", "UsedMoney"),
        unit!("Crafted", "Items crafted", "For the trophies", Kind::Plain, "", "CountOfCompound"),
        number!("CP", "Completion Points (CP)", "Extra content shop", QUANTITY_MAX, Kind::Plain, "To buy infinite ammo and the bonuses.", POINTS, "CP"),
        number!("TotalClears", "Times completed", "Extra content shop", 99_999, Kind::Plain, "", RECORDS, "CountOfGameClears"),
        number!("TotalTime", "Total play time", "Extra content shop", 0, Kind::Time, "", RECORDS, "TotalPlayTime"),
    ]
}

// ── Items ──

fn known(id: i64) -> Option<(&'static str, &'static Value)> {
    row_of(table(), &id.into())
}

/// The kinds of item of the game: (hash, first category of the table with it).
fn kind_of(category: &str, row: &Value) -> u32 {
    let name = row[1].text();
    let of = |category: &str| match category {
        "Weapons" => 778_879_675,
        "Ammo" => 1_053_957_234,
        "Healing" => 2_936_421_236,
        "Food" => 1_585_764_422,
        "Crafting" => 963_607_484,
        "Recipes" => 2_490_353_024,
        "Maps" => 1_925_398_288,
        "Treasures" => 1_364_981_942,
        "Weapon parts" => 1_917_607_544,
        _ if name == "Lockpick" => 1_862_605_807,
        _ => 290_592_539,
    };
    if category != ROSE {
        return of(category);
    }
    of(match name {
        _ if row[5].is_array() => "Weapons",
        "Handgun Ammo" | "Shotgun Ammo" => "Ammo",
        "First Aid Med" | "Sprig of White Sage" | "Bunch of White Sage" => "Healing",
        "Chem Fluid" | "Gunpowder" | "Herb" | "Rusted Scrap" => "Crafting",
        "High-Capacity Mag." | "Compensator" => "Weapon parts",
        _ => "Key items",
    })
}

fn is_gun(row: &Value) -> bool {
    number(row, 4) > 0
}

fn is_hidden(row: &Value) -> bool {
    number(row, 3) == 1
}

fn most_levels(row: &Value) -> Vec<i64> {
    crate::js::list(&row[5]).iter().filter_map(Value::as_i64).collect()
}

fn work(unit: &Class) -> Option<&Class> {
    unit.class("work")
}

fn name_of(work: &Class) -> String {
    let id = work.int("ItemID");
    known(id).map_or_else(|| format!("Item {id}"), |(_, row)| row[1].string())
}

/// The lowest upgrade of the four, among the ones the weapon has.
fn level(work: &Class, most: &[i64]) -> Option<i64> {
    most.iter().zip(work.classes("CustomParameterWorks")).filter(|(most, _)| **most > 0).map(|(_, line)| line.int("CustomizedLevel")).min()
}

fn set_level(work: &mut Class, most: &[i64], value: i64) {
    for (most, line) in most.iter().zip(work.classes_mut("CustomParameterWorks")) {
        line.set("CustomizedLevel", value.min(*most));
    }
}

fn shown_item(line: usize, unit: &Class) -> Option<Value> {
    let work = work(unit)?;
    let (category, row) = known(work.int("ItemID")).unwrap_or(("Key items", &Value::Null));
    let gun = is_gun(row);
    let weapon = kind_of(category, row) == 778_879_675;
    let most = most_levels(row);
    let slot = work.int("QuickSlotHash") != 0;
    let quantity = if gun { work.int("IncludeStackSize") } else { work.int("StackSize") };
    let mut shown = json!({ "ref": format!("{BAG}:{line}"), "name": name_of(work), "category": category, "quantity": quantity, "max": QUANTITY_MAX,
        "editable": !matches!(category, "Key items" | "Maps" | "Recipes" | "Weapon parts") || row[1] == "Lockpick", "removable": !slot, "replaceable": row.is_array(), "place": BAG, "worn": false,
        "note": if slot { "In a quick slot" } else { "" }, "gun": gun, "stack": !gun && !weapon && !matches!(category, "Key items" | "Maps" | "Recipes" | "Weapon parts"),
        "quantityLabel": if gun { "Rounds in the magazine" } else { "Quantity" } });
    if let (Some(value), Some(highest)) = (level(work, &most), most.iter().max().filter(|most| **most > 0)) {
        // A weapon whose upgrades stop at 5 and 4 counts as complete at 5.
        let complete = most.iter().zip(work.classes("CustomParameterWorks")).all(|(most, line)| line.int("CustomizedLevel") >= *most);
        shown["level"] = if complete { *highest } else { value }.into();
        shown["levelMax"] = (*highest).into();
    }
    Some(shown)
}

fn new_work(category: &str, row: &Value, count: i64, slot: i64, flat: bool) -> Class {
    let gun = is_gun(row);
    let parameters = (0..if row[5].is_array() { 4 } else { 5 }).map(|_| Class::new("app.ItemCore.InstanceWork.CustomParameterWork", vec![("CustomizedLevel", signed(0))])).collect();
    Class::new("app.ItemCore.InstanceWork", vec![
        ("ItemID", unsigned(number(row, 0))), ("ItemCategoryHash", unsigned(kind_of(category, row))), ("SlotNo", signed(slot)), ("QuickSlotHash", unsigned(0)), ("StackSize", signed(if gun { 1 } else { count })), ("IsHorizontal", boolean(flat)),
        ("IncludeItemID", unsigned(number(row, 4))), ("IncludeStackSize", signed(if gun { count.max(1) } else { 0 })), ("IncludeItemIDSub", unsigned(0)), ("IncludeStackSizeSub", signed(0)), ("IsHidden", boolean(is_hidden(row))),
        ("IsUsed", boolean(false)), ("IsReserveOnPickup", boolean(false)), ("LastUpdatedTime", Data::Number(12, 8, 0)), ("ObtainTiming", signed(0)), ("CustomParameterWorks", classes(parameters)), ("CustomPrice", signed(0)),
        ("CustomPartsWorks", classes(Vec::new())),
    ])
}

/// How wide and high the case is: it grows with the "Extra Baggage" bought.
/// Without any, its size in the story is not known: nothing is added there.
fn grid(save: &Save) -> Option<(i64, i64)> {
    let units = || save.find(INVENTORY).into_iter().flat_map(|class| class.classes("datas")).filter_map(work);
    if units().any(|work| known(work.int("ItemID")).is_some_and(|(category, _)| category == ROSE)) {
        return Some((7, 6));
    }
    let bags: i64 = units().filter(|work| work.int("ItemID") == EXTRA_BAGGAGE).map(|work| work.int("StackSize").max(1)).sum();
    [None, Some((11, 7)), Some((13, 8)), Some((14, 9))][bags.clamp(0, 3) as usize]
}

/// A free place of the case: (slot, laid flat).
fn free_place(save: &Save, row: &Value) -> Option<(i64, bool)> {
    let (columns, rows) = grid(save)?;
    let size = |row: &Value, flat: bool| { let (long, short) = (row[2][0].as_i64().unwrap_or(2), row[2][1].as_i64().unwrap_or(1)); if flat { (long, short) } else { (short, long) } };
    let taken: Vec<(i64, i64, i64, i64)> = save.find(INVENTORY)?.classes("datas").filter_map(work).filter(|work| work.int("IsHidden") == 0).map(|work| {
        let (width, height) = known(work.int("ItemID")).map_or((2, 2), |(_, row)| size(row, work.int("IsHorizontal") != 0));
        let slot = work.int("SlotNo");
        (slot % columns, slot / columns, width, height)
    }).collect();
    [true, false].into_iter().find_map(|flat| {
        let (width, height) = size(row, flat);
        (0..=rows - height).flat_map(|y| (0..=columns - width).map(move |x| (x, y)))
            .find(|(x, y)| taken.iter().all(|(left, top, wide, high)| x + width <= *left || left + wide <= *x || y + height <= *top || top + high <= *y)).map(|(x, y)| (y * columns + x, flat))
    })
}

fn units_mut(save: &mut Save) -> Result<&mut Vec<Data>> {
    save.find_mut(INVENTORY).and_then(|class| class.list_mut("datas")).ok_or_else(|| Error::new("This save has no inventory."))
}

fn unit_at<'a>(save: &'a mut Save, at: &str) -> Result<&'a mut Class> {
    let line = at_ref(at)?.1;
    units_mut(save)?.get_mut(line).and_then(Data::class_mut).map_or_else(gone, Ok)
}

fn work_at<'a>(save: &'a mut Save, at: &str) -> Result<&'a mut Class> {
    unit_at(save, at)?.class_mut("work").map_or_else(gone, Ok)
}

fn wanted(change: &Value) -> Result<(&'static str, &'static Value)> {
    change.key("id").as_i64().and_then(known).ok_or_else(|| Error::new("Unknown item."))
}

fn change_items(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (at, change) in each(changes, "replace") {
        let (category, row) = wanted(change)?;
        let unit = unit_at(save, at)?;
        let work = unit.class_mut("work").ok_or_else(|| Error::new("This item is no longer in the inventory."))?;
        let old = name_of(work);
        let now = known(work.int("ItemID")).map(|(_, row)| row);
        let hidden = work.int("IsHidden") != 0;
        if hidden != is_hidden(row) || !hidden && now.is_some_and(|now| now[2] != row[2]) {
            bail!("{old} and {} do not take the same place in the case.", row[1].text());
        }
        let count = if is_gun(row) { work.int("IncludeStackSize").max(1) } else { work.int("StackSize").max(1) };
        let mut new = new_work(category, row, count, work.int("SlotNo"), work.int("IsHorizontal") != 0);
        new.set("QuickSlotHash", if kind_of(category, row) == 778_879_675 { work.int("QuickSlotHash") } else { 0 });
        if let Some(value) = change.key("level").as_i64() { set_level(&mut new, &most_levels(row), value) }
        *work = new;
        unit.set("objectID", number(row, 0).into());
        done.push(replaced(&old, row[1].text()));
    }
    for (at, value) in each(changes, "quantities") {
        let value = clamp(value, 0, QUANTITY_MAX, "Quantity")?;
        let work = work_at(save, at)?;
        let gun = known(work.int("ItemID")).is_some_and(|(_, row)| is_gun(row));
        work.set(if gun { "IncludeStackSize" } else { "StackSize" }, value);
        done.push(format!("{} x{value}", name_of(work)));
    }
    for (at, value) in each(changes, "levels") {
        let work = work_at(save, at)?;
        let most = known(work.int("ItemID")).map(|(_, row)| most_levels(row)).unwrap_or_default();
        let value = clamp(value, 0, most.iter().copied().max().unwrap_or(0), "Upgrade")?;
        set_level(work, &most, value);
        done.push(upgraded(&name_of(work), value as u32, ""));
    }
    let mut leaving = Vec::new();
    for at in list(changes, "remove") {
        done.push(format!("{} removed", name_of(work_at(save, at.text())?)));
        leaving.push(at_ref(at.text())?.1);
    }
    leaving.sort_unstable();
    leaving.dedup();
    for line in leaving.into_iter().rev() {
        units_mut(save)?.remove(line);
    }
    for change in list(changes, "add") {
        let (category, row) = wanted(change)?;
        let (count, copies) = (quantity(change)?.max(1), copies(change)?);
        for _ in 0..copies {
            let (slot, flat) = if is_hidden(row) { (0, true) } else {
                free_place(save, row).ok_or_else(|| Error::new(format!("No room in the case for {}: {}", row[1].text(), if grid(save).is_none() { "buy an Extra Baggage from the Duke first, or replace an item of the same size." } else { "remove something first." })))?
            };
            let mut work = new_work(category, row, count, slot, flat);
            if let Some(value) = change.key("level").as_i64() { set_level(&mut work, &most_levels(row), value) }
            let owner = save.find(INVENTORY).map_or(BAG_OF_PLAYER, |class| class.classes("datas").next().map_or(BAG_OF_PLAYER, |unit| unit.int("inventoryID") as u32));
            let unit = Class::new(UNIT, vec![("inventoryID", unsigned(owner)), ("objectID", unsigned(number(row, 0))), ("work", Data::Class(work))]);
            units_mut(save)?.push(Data::Class(unit));
        }
        done.push(added(row[1].text(), Some(count), copies));
    }
    Ok(())
}

// ── Panels ──

fn lines(list: &[Data], name: impl Fn(usize) -> String) -> Vec<Value> {
    list.iter().enumerate().map(|(at, value)| toggle(at, &name(at), value.int() != 0)).collect()
}

fn panels(save: &Save) -> Vec<Value> {
    let mut panels = Vec::new();
    if let Some(player) = save.find(PLAYER) {
        panels.push(panel("kitchen", "Duke's Kitchen", KITCHEN.iter().filter_map(|(field, dish)| Some(toggle(field, dish, player.get(field)?.int() != 0))).collect(), "What the dishes of the Duke give for good."));
    }
    if let Some(points) = save.find(POINTS) {
        let units = points.classes("Units").enumerate().map(|(at, unit)| toggle(at, &format!("Bonus {}", at + 1), unit.int("Has") != 0 && unit.int("IsUnlocked") != 0)).collect();
        panels.push(panel("bonuses", "Extra content shop", units, "Infinite ammo, bonus weapons, models and concept art. The game does not write their names in the save."));
    }
    if let Some(class) = save.find(MERCENARIES) {
        if let Some(general) = class.class("GEGeneralData") {
            panels.push(panel("fighters", "The Mercenaries: characters", lines(general.list("AvailableCharacter"), |at| FIGHTERS.get(at).map_or_else(|| format!("Character {}", at + 1), |name| (*name).into())), ""));
        }
        if let Some(stages) = class.class("StageGeneralData") {
            panels.push(panel("stages", "The Mercenaries: stages", lines(stages.list("IsAvailableStages"), |at| format!("Stage {}", at + 1)), ""));
        }
        for (id, name, field) in SCORES {
            let Some(scores) = class.class(field) else { continue };
            let stage = scores.classes("Datas").chain(scores.classes("GEStageData")).enumerate().map(|(at, stage)| entry(at, &format!("Stage {}", at + 1), stage.int("HighScore"), 0, 99_999_999)).collect();
            panels.push(panel(id, &format!("The Mercenaries: scores of {name}"), stage, "The rank follows the score."));
        }
    }
    panels
}

const SCORES: [(&str, &str, &str); 4] = [("score1", "Ethan", "StageSeparatelyData"), ("score2", "Chris", "StageSeparatelyDataForPl2000"), ("score3", "Heisenberg", "StageSeparatelyDataForPl4000"), ("score4", "Lady Dimitrescu", "StageSeparatelyDataForPl6000")];

fn change_panels(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let edits = |panel: &Value| -> Vec<(usize, Value)> { panel.as_object().into_iter().flatten().filter_map(|(at, value)| Some((at.parse().ok()?, value.clone()))).collect() };
    if let (Some(panel), Some(player)) = (panel_changes(changes, "kitchen"), save.find_mut(PLAYER)) {
        KITCHEN.iter().for_each(|(field, _)| if let Some(value) = panel.get(*field) { player.set(field, on(value).into()) });
        done.push("Duke's Kitchen changed".into());
    }
    if let (Some(panel), Some(points)) = (panel_changes(changes, "bonuses"), save.find_mut(POINTS)) {
        for (at, value) in edits(panel) {
            if let Some(unit) = points.list_mut("Units").and_then(|units| units.get_mut(at)?.class_mut()) {
                ["Has", "IsOpened", "IsUnlocked"].iter().for_each(|field| unit.set(field, on(&value).into()));
            }
        }
        done.push("Extra content shop changed".into());
    }
    let Some(class) = save.find_mut(MERCENARIES) else { return Ok(()) };
    for (id, group, list) in [("fighters", "GEGeneralData", "AvailableCharacter"), ("stages", "StageGeneralData", "IsAvailableStages")] {
        let (Some(panel), Some(lines)) = (panel_changes(changes, id), class.class_mut(group).and_then(|class| class.list_mut(list))) else { continue };
        for (at, value) in edits(panel) {
            if let Some(line) = lines.get_mut(at) { line.set_int(on(&value).into()) }
        }
        done.push(format!("The Mercenaries: {id} changed"));
    }
    for (id, name, field) in SCORES {
        let (Some(panel), Some(scores)) = (panel_changes(changes, id), class.class_mut(field)) else { continue };
        let first = scores.list("Datas").len();
        for (at, value) in edits(panel) {
            let value = clamp(&value, 0, 99_999_999, "Score")?;
            let (list, at) = if at < first { ("Datas", at) } else { ("GEStageData", at - first) };
            if let Some(stage) = scores.list_mut(list).and_then(|list| list.get_mut(at)?.class_mut()) { stage.set("HighScore", value) }
        }
        done.push(format!("The Mercenaries: scores of {name} changed"));
    }
    Ok(())
}

pub fn sheet(slot: &Slot, sheet: &mut Sheet) -> Result<()> {
    let save = &slot.save;
    let numbers = numbers();
    sheet.number(&numbers, save);
    sheet.panels = panels(save);
    let left = |ids: &[&str]| -> Map<String, Value> {
        sheet.panels.iter().filter(|panel| ids.contains(&panel["id"].text())).filter_map(|panel| {
            let lines: Map<String, Value> = crate::js::list(&panel["entries"]).iter().filter(|line| line["value"] == 0).map(|line| (line["key"].string(), 1.into())).collect();
            (!lines.is_empty()).then(|| (panel["id"].string(), lines.into()))
        }).collect()
    };
    if save.find(POINTS).is_some() {
        sheet.name = "Bonuses and points".into();
        let bonuses = left(&["bonuses"]);
        if !bonuses.is_empty() { sheet.presets.push(preset("bonuses", "Unlock the whole shop", "chest", "Infinite ammo, bonus weapons, models and concept art.", json!({ "panels": bonuses }))) }
        return Ok(());
    }
    if let Some(class) = save.find(MERCENARIES) {
        sheet.name = "The Mercenaries".into();
        let open = left(&["fighters", "stages"]);
        if !open.is_empty() { sheet.presets.push(preset("characters", "Unlock every character and stage", "chest", "Chris, Heisenberg and Lady Dimitrescu, on every stage.", json!({ "panels": open }))) }
        let best: Map<String, Value> = SCORES.iter().filter_map(|(id, _, field)| {
            let scores = class.class(field)?;
            let low: Map<String, Value> = scores.classes("Datas").chain(scores.classes("GEStageData")).enumerate().filter(|(_, stage)| stage.int("HighScore") < 5_000_000).map(|(at, _)| (at.to_string(), 5_000_000.into())).collect();
            (!low.is_empty()).then(|| ((*id).to_string(), low.into()))
        }).collect();
        if !best.is_empty() { sheet.presets.push(preset("trophies", "Trophies: the best rank everywhere", "trophy", "Five million points on each stage.", json!({ "panels": best }))) }
        return Ok(());
    }
    let Some(inventory) = save.find(INVENTORY) else { return Ok(()) };
    let units: Vec<&Class> = inventory.classes("datas").collect();
    // The slots of Shadows of Rose are 41 to 59.
    let rose = grid(save) == Some((7, 6)) || (40..60).contains(&slot.number);
    sheet.name = if rose { "Rose (Shadows of Rose)" } else { "Ethan" }.into();
    if let Some(played) = played(save) { sheet.about.push(("Play time".into(), hours(played))) }
    sheet.items = units.iter().enumerate().filter_map(|(line, unit)| shown_item(line, unit)).collect();
    if !rose && grid(save).is_none() {
        sheet.warnings.push("This slot has no Extra Baggage: weapons, ammunition and healing items can only replace others. Materials, treasures, recipes and keys can be added.".into());
    }
    let mut trophies = json!({ "fields": { "Deaths": 0 } });
    if sheet.fields.iter().any(|field| field["key"] == "PlayTime") { trophies["fields"]["PlayTime"] = 7200.into(); }
    if !rose {
        trophies["fields"]["Spent"] = 0.into();
        let kitchen = left(&["kitchen"]);
        if !kitchen.is_empty() { trophies["panels"] = kitchen.into(); }
    }
    sheet.presets.push(preset("trophies", "Trophies: a perfect run", "trophy", &format!("Two hours, no death{}. ", if rose { "" } else { ", at most 10,000 Lei spent and every dish of the Duke" }), trophies));
    sheet.usual_presets(&numbers);
    let categories: Vec<&str> = if rose { vec![ROSE] } else { table().categories().into_iter().filter(|category| *category != ROSE).collect() };
    sheet.more = json!({ "canAdd": categories, "separateCopies": ["Weapons", "Healing", "Key items", "Maps", "Recipes", "Weapon parts"], "groups": [categories] });
    Ok(())
}

pub fn edit(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    edit_numbers(&numbers(), save, changes, done)?;
    change_panels(save, changes, done)?;
    if touches(changes, &ITEM_CHANGES) {
        change_items(save, changes, done)?;
    }
    Ok(())
}

pub fn catalog() -> Value {
    catalog_of(table(), &[], |_, row| offer(row[0].clone(), row[1].text(), most_levels(row).into_iter().max().unwrap_or(0) as u32, false))
}

