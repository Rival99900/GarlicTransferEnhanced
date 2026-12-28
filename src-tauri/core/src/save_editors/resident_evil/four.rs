//! Resident Evil 4 (the remake) and Separate Ways.
//!
//! The list of items comes from the "Ultimate Item ID List" by kTeo, and the
//! rules of the upgrades and of the attaché case from RE4-Remake-Save-Editor by
//! distrix11 (MIT). "Infinite ammo" uses the rounds that a weapon holds on top
//! of its magazine, found by RE4R-SaveForge (MIT).
use super::engine::{boolean, enumeration, list as classes, signed};
use super::*;
use std::sync::OnceLock;

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil/re4.json")))
}

const INVENTORY: &str = "chainsaw.InventoryManager.GameSaveData";
const SHOP: &str = "chainsaw.InGameShopManager.GameSaveData";
const CAMPAIGN: &str = "chainsaw.CampaignManager.GameData";
const STATS: &str = "chainsaw.GameStatsManager.GameSaveData";
const CHARACTERS: &str = "chainsaw.CharacterManager.GameSaveData";
const RUN_RECORDS: &str = "chainsaw.GameRecordManager.GameSaveData";
const STORAGE: &str = "chainsaw.ArmouryManager.GameSaveData";
const RECORDS: &str = "chainsaw.GameRecordManager.SaveData";
const PLAYER: &str = "chainsaw.PlayerBaseBackup";
pub(super) const WEAPON: &str = "chainsaw.WeaponItem";
const NOTHING: i64 = -1;
/// The most a tool put there without a problem in the game.
const HEALTHIEST: i64 = 16_777_215;
const LEVEL_MAX: i64 = 4; // shown as level 5 in the game
const EXCLUSIVE: [&str; 2] = ["No exclusive upgrade", "Exclusive upgrade"];
const DIFFICULTIES: &[(&str, i64)] = &[("Assisted", 10), ("Standard", 20), ("Hardcore", 30), ("Professional", 40)];
const CASES: &[(&str, i64)] = &[("7 x 10", 0), ("7 x 12", 1), ("8 x 12", 2), ("8 x 13", 3), ("9 x 13", 4)];
const CASE_SIZES: [(i64, i64); 5] = [(7, 10), (7, 12), (8, 12), (8, 13), (9, 13)];
/// The Elite Knife disappears from the case when the slot loads.
const STORED_ONLY: i64 = 278_208_256;
/// Weapons whose reload upgrade loads more rounds at once, and the ones with a second rate of fire.
const RELOAD_COUNT: [i64; 10] = [275_638_656, 275_475_456, 278_217_856, 275_635_456, 274_997_056, 274_998_656, 278_037_056, 275_795_456, 274_995_456, 278_195_456];
const PUMP_RATE: [i64; 4] = [275_475_456, 278_217_856, 278_037_056, 275_795_456];

fn players(save: &Save) -> impl Iterator<Item = &Class> {
    save.find(CHARACTERS).into_iter().flat_map(|class| class.classes("_CharacterSaves")).filter(|class| class.is(PLAYER))
}

/// Ashley is number 5, the others are the character you play.
fn is_ashley(player: &Class) -> bool {
    player.class("_ContextID").is_some_and(|id| id.int("_Index") == 5)
}

fn health(save: &Save, ashley: bool) -> Option<i64> {
    players(save).find(|player| is_ashley(player) == ashley).map(|player| player.int("_HP"))
}

fn set_health(save: &mut Save, ashley: bool, value: i64) {
    for player in save.find_mut(CHARACTERS).into_iter().flat_map(|class| class.classes_mut("_CharacterSaves")).filter(|class| class.is(PLAYER) && is_ashley(class) == ashley) {
        player.set("_HP", value);
        player.set("_MaxHP", value.max(player.int("_MaxHP")));
    }
}

fn played(save: &Save) -> Option<i64> {
    Some(save.find(STATS)?.classes("_CurrentChapterStatsHistorySave").map(|chapter| chapter.int("_ChapterLapTime")).sum::<i64>() / SECOND)
}

/// The time of a game is the sum of its chapters: each one keeps its share.
fn set_played(save: &mut Save, value: i64) {
    let Some(stats) = save.find_mut(STATS) else { return };
    let (mut left, mut chapters) = (value * SECOND, stats.classes("_CurrentChapterStatsHistorySave").count() as i64);
    let mut total: i64 = stats.classes("_CurrentChapterStatsHistorySave").map(|chapter| chapter.int("_ChapterLapTime")).sum();
    for chapter in stats.classes_mut("_CurrentChapterStatsHistorySave") {
        let lap = chapter.int("_ChapterLapTime");
        // What is left is shared among the chapters left, so the sum is exact.
        let share = if total > 0 { (i128::from(left) * i128::from(lap) / i128::from(total)) as i64 } else { left / chapters };
        chapter.set("_ChapterLapTime", share);
        (left, total, chapters) = (left - share, total - lap, chapters - 1);
    }
}

macro_rules! number {
    ($key:literal, $label:literal, $group:literal, $highest:expr, $kind:expr, $note:expr, $class:expr, $field:literal) => {
        Number { key: $key, label: $label, group: $group, highest: $highest, kind: $kind, note: $note,
            read: |save| save.find($class)?.get($field).map(Data::int), write: |save, value| if let Some(class) = save.find_mut($class) { class.set($field, value) } }
    };
}

fn main_case(save: &Save) -> Option<&Class> {
    main_inventories(save).map(|(_, class)| class).find(|class| class.is("chainsaw.InventorySaveData"))
}

fn numbers() -> [Number; 9] {
    [
        Number { key: "HP", label: "Health", group: "Health", highest: HEALTHIEST, kind: Kind::Health, note: "", read: |save| health(save, false), write: |save, value| set_health(save, false, value) },
        Number { key: "HP2", label: "Ashley's health", group: "Health", highest: HEALTHIEST, kind: Kind::Health, note: "", read: |save| health(save, true), write: |save, value| set_health(save, true, value) },
        number!("Money", "Pesetas", "Game", QUANTITY_MAX, Kind::Plain, "", INVENTORY, "PTAS"),
        number!("Spinel", "Spinel", "Game", QUANTITY_MAX, Kind::Plain, "", SHOP, "SpinelCount"),
        number!("Difficulty", "Difficulty", "Game", 0, Kind::Choice(DIFFICULTIES), "", CAMPAIGN, "_CurrentDifficulty"),
        Number { key: "PlayTime", label: "Play time", group: "Game", highest: 0, kind: Kind::Time, note: "Of the chapters completed: the current one is added by the game.",
            read: |save| played(save).filter(|_| !save.find(STATS).is_some_and(|stats| stats.list("_CurrentChapterStatsHistorySave").is_empty())), write: set_played },
        number!("Saves", "Times saved", "Game", 99_999, Kind::Plain, "", CAMPAIGN, "_SaveCount"),
        Number { key: "Case", label: "Attaché case", group: "Game", highest: 0, kind: Kind::Choice(CASES), note: "Each size is an upgrade of the Merchant.",
            read: |save| main_case(save)?.class("InventorySize")?.get("CurrInventorySize").map(Data::int),
            write: |save, value| {
                let Some(at) = main_inventories(save).find(|(_, class)| class.is("chainsaw.InventorySaveData")).map(|(at, _)| at) else { return };
                if let Some(size) = inventory_mut(save, at).and_then(|class| class.class_mut("InventorySize")) { size.set("CurrInventorySize", value) }
            } },
        number!("CP", "Completion Points (CP)", "Extra content shop", QUANTITY_MAX, Kind::Plain, "", RECORDS, "_ExPoint"),
    ]
}

// ── Inventories ──

/// The inventories of the character of this slot: Leon's are number 4000, Ada's
/// 4200. The others belong to a part of the story (Ashley, the minecart).
fn main_inventories(save: &Save) -> impl Iterator<Item = (usize, &Class)> {
    let all = || save.find(INVENTORY).into_iter().flat_map(|class| class.classes("InventorySaveDatas")).enumerate();
    let owner = |class: &Class| class.class("ContextID").map_or(0, |id| id.int("_Index"));
    let main = all().map(|(_, class)| owner(class)).find(|owner| matches!(owner, 4000 | 4200)).unwrap_or(4000);
    all().filter(move |(_, class)| owner(class) == main)
}

fn inventory_mut(save: &mut Save, at: usize) -> Option<&mut Class> {
    save.find_mut(INVENTORY)?.list_mut("InventorySaveDatas")?.get_mut(at)?.class_mut()
}

fn list_name(inventory: &Class) -> &'static str {
    if inventory.is("chainsaw.InventorySaveData") { "InventoryItems" } else { "Items" }
}

/// The inventory where the game puts a kind of item.
fn home(category: &str) -> &'static str {
    match category {
        "Key items" => "chainsaw.KeyItemInventorySaveData",
        "Treasures" => "chainsaw.TreasureInventorySaveData",
        "Recipes and cases" | "Charms" => "chainsaw.UniqueInventorySaveData",
        _ => "chainsaw.InventorySaveData",
    }
}

fn guid(item: &Class) -> Option<&Data> {
    item.get("_ID")
}

fn used(inventory: &Class, item: &Class) -> bool {
    guid(item).is_some_and(|id| inventory.classes("EquipInfos").any(|slot| slot.get("ID") == Some(id)))
}

fn levels(item: &Class) -> Option<i64> {
    let levels = item.class("_CustomLevelInWeapon")?;
    let all = levels.classes("_CommonLevelInWeapon").chain(levels.classes("_IndividualLevelInWeapon"));
    // Two categories of the knives (4 and 5) are never upgraded.
    all.filter(|level| !matches!(level.int("_IndividualCustomCategory"), 4 | 5) || level.get("_CommonCustomCategory").is_some()).map(|level| level.int("_NowLevel")).min()
}

fn exclusive(item: &Class) -> Option<i64> {
    item.class("_CustomLevelInWeapon")?.classes("_LimitBreakLevelInWeapon").next().map(|level| level.int("_NowLevel").min(1))
}

/// An item we have no name for is still a weapon when the game keeps it as one.
fn category_of(item: &Class) -> &'static str {
    row_of(table(), &item.int("_ItemId").into()).map_or(if item.is(WEAPON) { "Weapons" } else { "Key items" }, |(category, _)| category)
}

pub(super) fn shown_item(at: String, item: &Class, place: &str, worn: bool) -> Value {
    let weapon = item.is(WEAPON);
    let (category, name) = (category_of(item), name_of(item));
    // An item without a name can belong to the story: its values change, not its place.
    let known = row_of(table(), &item.int("_ItemId").into()).is_some();
    let gun = weapon && item.int("_CurrentAmmo") > 0;
    let knife = weapon && !gun && category == "Weapons";
    let quantity = if gun { item.int("_CurrentAmmoCount") + item.int("_CurrentTacticalAmmoCount") } else if knife { item.int("_CurrentDurability") } else { item.int("_CurrentItemCount") };
    let mut shown = json!({ "ref": at, "name": name, "category": category, "quantity": quantity, "max": QUANTITY_MAX.max(quantity), "editable": !matches!(category, "Key items" | "Recipes and cases" | "Charms" | "Attachments"),
        "removable": known && !worn, "movable": known && weapon && category == "Weapons" && !worn, "replaceable": known && (weapon && category == "Weapons" || !weapon), "place": place, "worn": worn, "note": if worn { "Equipped" } else { "" },
        "gun": gun || knife, "stack": matches!(category, "Ammo and crafting" | "Treasures") });
    if gun || knife {
        shown["quantityLabel"] = if gun { "Rounds in the magazine" } else { "Durability" }.into();
        if quantity > 1_000_000 { shown["note"] = "Infinite".into(); }
        if let Some(level) = levels(item) {
            shown["level"] = level.into();
            shown["levelMax"] = LEVEL_MAX.into();
        }
        if let Some(value) = exclusive(item) {
            shown["infusion"] = value.into();
        }
    }
    shown
}

/// "case3:12" is a line of the inventory number 3, "box:4" a line of the storage.
fn holder<'a>(save: &'a mut Save, at: &str) -> Result<(&'a mut Vec<Data>, usize)> {
    let (place, line) = at_ref(at)?;
    let found = if place == "box" {
        save.find_mut(STORAGE).and_then(|class| class.list_mut("ArmouryItems"))
    } else {
        let number = place.strip_prefix("case").and_then(|number| number.parse().ok()).ok_or_else(|| Error::new("Unknown place."))?;
        inventory_mut(save, number).and_then(|class| { let name = list_name(class); class.list_mut(name) })
    };
    found.filter(|list| line < list.len()).map_or_else(gone, |list| Ok((list, line)))
}

fn item_at<'a>(save: &'a mut Save, at: &str) -> Result<&'a mut Class> {
    let (list, line) = holder(save, at)?;
    list[line].class_mut().and_then(|entry| entry.class_mut("Item")).map_or_else(gone, Ok)
}

fn name_of(item: &Class) -> String {
    row_of(table(), &item.int("_ItemId").into()).map_or_else(|| format!("Item {}", item.int("_ItemId")), |(_, row)| row[1].string())
}

pub(super) fn set_quantity(item: &mut Class, value: i64) {
    if item.is(WEAPON) && item.int("_CurrentAmmo") > 0 {
        // The magazine keeps what it holds, the rest waits on top of it.
        let loaded = item.int("_CurrentAmmoCount").clamp(0, value);
        item.set("_CurrentAmmoCount", loaded);
        item.set("_CurrentTacticalAmmoCount", value - loaded);
    } else {
        item.set(if item.is(WEAPON) && category_of(item) == "Weapons" { "_CurrentDurability" } else { "_CurrentItemCount" }, value);
    }
}

fn set_level(item: &mut Class, value: i64) {
    let id = item.int("_ItemId");
    let Some(levels) = item.class_mut("_CustomLevelInWeapon") else { return };
    for (list, key) in [("_CommonLevelInWeapon", "_CommonCustomCategory"), ("_IndividualLevelInWeapon", "_IndividualCustomCategory")] {
        for level in levels.classes_mut(list) {
            let category = level.int(key);
            let usual: &[&str] = match (key, category) {
                ("_CommonCustomCategory", 0) => &["_DamageRateLevel", "_WinceRateLevel", "_BreakRateLevel", "_StoppingRateLevel"],
                ("_CommonCustomCategory", 2) => &["_AmmoMaxLevel"],
                ("_IndividualCustomCategory", 6) => &["_DurabilityMaxLevel"],
                ("_IndividualCustomCategory", 7) if RELOAD_COUNT.contains(&id) => &["_ReloadNumLevel"],
                ("_IndividualCustomCategory", 7) => &["_ReloadSpeedRateLevel"],
                ("_IndividualCustomCategory", 8) if PUMP_RATE.contains(&id) => &["_RapidSpeedLevel", "_PumpActionRapidSpeedLevel"],
                ("_IndividualCustomCategory", 8) => &["_RapidSpeedLevel"],
                _ => continue,
            };
            usual.iter().for_each(|field| level.set(field, value));
            level.set("_NowLevel", value);
        }
    }
}

/// The exclusive upgrade needs all the others, and the game marks the weapon.
fn set_exclusive(item: &mut Class, on: bool) {
    if on { set_level(item, LEVEL_MAX) }
    if let Some(level) = item.class_mut("_CustomLevelInWeapon").and_then(|levels| levels.classes_mut("_LimitBreakLevelInWeapon").next()) {
        level.set("_NowLevel", on.into());
    }
    for field in ["_CurrentCondition", "_LimitBreakCustomPattern"] {
        if !on || item.int(field) == 0 { item.set(field, if on { 2 } else { 0 }) }
    }
}

// ── New items ──

fn new_levels(row: &Value) -> Class {
    let common = |category: &Value| {
        let mut fields = vec![("_CommonCustomCategory", enumeration(category.as_i64().unwrap_or(0)))];
        fields.extend(["_DamageRateLevel", "_WinceRateLevel", "_BreakRateLevel", "_StoppingRateLevel", "_ExplosionRadiusLevel", "_ExplosionSensorRadiusLevel", "_RandomRadiusLevel", "_RandomRadius_FitLevel",
            "_ReticleFitParamLevel", "_CameraRecoilParamLevel", "_CameraShakeParamLevel", "_WeaponHandShakeParamLevel", "_ReticleGuiTypeLevel", "_AmmoMaxLevel", "_ReloadNumLevel", "_NowLevel"].map(|name| (name, signed(0))));
        Class::new("chainsaw.CommonLevelInWeapon", fields)
    };
    let individual = |category: &Value| {
        let mut fields = vec![("_IndividualCustomCategory", enumeration(category.as_i64().unwrap_or(0)))];
        fields.extend(["_CriticalRate_NormalLevel", "_CriticalRate_FitLevel", "_ThroughNum_NormalLevel", "_ThroughNum_FitLevel", "_ReloadNumLevel", "_ReloadSpeedRateLevel", "_DurabilityMaxLevel", "_RapidSpeedLevel",
            "_PumpActionRapidSpeedLevel", "_AmmoCostLevel", "_FlameDistanceLevel", "_NowLevel"].map(|name| (name, signed(0))));
        Class::new("chainsaw.IndividualLevelInWeapon", fields)
    };
    let limit = |category: &Value| Class::new("chainsaw.LimitBreakLevelInWeapon", vec![("_LimitBreakCustomCategory", enumeration(category.as_i64().unwrap_or(0))), ("_NowLevel", signed(0))]);
    let all = |at: usize| crate::js::list(&row[at]);
    Class::new("chainsaw.CustomLevelInWeapon", vec![("_IsReflect", boolean(true)), ("_IsReticleFit", boolean(false)), ("_CommonLevelInWeapon", classes(all(2).iter().map(common).collect())),
        ("_IndividualLevelInWeapon", classes(all(3).iter().map(individual).collect())), ("_LimitBreakLevelInWeapon", classes(all(4).iter().map(limit).collect()))])
}

/// The treasures with places for gems, and the shape of each place: round or
/// rectangular. A new one comes with its gems, the ones that are worth the most.
const SETTINGS: [(i64, &[usize]); 10] = [
    (122_400_000, &[0, 0, 0]), (122_401_600, &[0, 0]), (122_403_200, &[0, 0, 0]), (122_404_800, &[1, 0, 1, 0, 1]), (122_406_400, &[0, 1, 0]),
    (122_408_000, &[0, 1]), (122_409_600, &[1, 1]), (122_411_200, &[1, 1, 1]), (122_412_800, &[1, 0, 0, 1]), (122_416_000, &[0, 0]),
];
/// Yellow Diamond, Red Beryl.
const GEMS: [i64; 2] = [120_835_200, 120_857_600];

fn new_item(category: &str, row: &Value, count: i64) -> Class {
    let id = row[0].as_i64().unwrap_or(0);
    let last = vec![("_ID", new_guid()), ("_ItemId", enumeration(id)), ("_CurrentCondition", enumeration(0)), ("_CurrentDurability", signed(1000)), ("_CurrentItemCount", signed(count))];
    let kind = match category {
        "Weapons" | "Throwables" => {
            let kind = if row[3].is_array() { row[3].clone() } else { json!([NOTHING, 0, [], [], []]) };
            let ammo = kind[0].as_i64().unwrap_or(NOTHING);
            let mut fields = vec![("_CurrentAmmo", enumeration(ammo)), ("_CurrentAmmoCount", signed(if ammo > 0 { kind[1].as_i64().unwrap_or(0).max(1) } else { 0 })), ("_CurrentTacticalAmmoCount", signed(0)),
                ("_CurrentWeaponPartsCustom", Data::Class(Class::new("chainsaw.WeaponPartsCustom", vec![("_Datas", classes(Vec::new()))]))), ("_CustomLevelInWeapon", Data::Class(new_levels(&kind))), ("_LimitBreakCustomPattern", enumeration(0))];
            fields.extend(last);
            return Class::new(WEAPON, fields);
        }
        "Recipes and cases" | "Charms" => "chainsaw.UniqueItem",
        "Treasures" => if let Some((_, shapes)) = SETTINGS.iter().find(|treasure| treasure.0 == id) {
            let places = shapes.iter().enumerate().map(|(at, shape)| Class::new("chainsaw.TreasureCombineInfo.Data", vec![("_Position", enumeration(at as i64)), ("_Shape", enumeration(*shape as i64)), ("_CombinedItemId", enumeration(GEMS[*shape]))])).collect();
            let mut fields = vec![("_TreasureCombineInfo", Data::Class(Class::new("chainsaw.TreasureCombineInfo", vec![("_Datas", classes(places))])))];
            fields.extend(last);
            return Class::new("chainsaw.CombinableTreasureItem", fields);
        } else { "chainsaw.Item" },
        _ => "chainsaw.Item",
    };
    Class::new(kind, last)
}

type Cell = (i64, i64);

fn cell(entry: &Class) -> Option<Cell> {
    match entry.get("SlotIndex")? {
        Data::Raw(_, bytes) if bytes.len() == 8 => Some((i32::from_le_bytes(bytes[..4].try_into().unwrap()).into(), i32::from_le_bytes(bytes[4..].try_into().unwrap()).into())),
        _ => None,
    }
}

fn cell_data((x, y): Cell) -> Data {
    Data::Raw(0x10, [(x as i32).to_le_bytes(), (y as i32).to_le_bytes()].concat())
}

/// How many cells an item takes, turned when `direction` is odd.
fn size(id: i64, direction: i64) -> Cell {
    let (width, height) = row_of(table(), &id.into()).map_or((2, 3), |(_, row)| (row[2][0].as_i64().unwrap_or(1), row[2][1].as_i64().unwrap_or(1)));
    if direction % 2 == 1 { (height, width) } else { (width, height) }
}

/// A free place in the attaché case: (cell, direction).
fn free_place(case: &Class, id: i64) -> Option<(Cell, i64)> {
    let level = case.class("InventorySize").map_or(0, |size| size.int("CurrInventorySize")).clamp(0, 4);
    let (width, height) = CASE_SIZES[level as usize];
    let taken: Vec<(Cell, Cell)> = case.classes("InventoryItems").filter_map(|entry| Some((cell(entry)?, size(entry.class("Item")?.int("_ItemId"), entry.int("CurrDirection"))))).collect();
    [0, 1].into_iter().find_map(|direction| {
        let (w, h) = size(id, direction);
        (0..=height - h).flat_map(|y| (0..=width - w).map(move |x| (x, y)))
            .find(|(x, y)| taken.iter().all(|((left, top), (wide, high))| x + w <= *left || left + wide <= *x || y + h <= *top || top + high <= *y)).map(|cell| (cell, direction))
    })
}

/// The lists of keys and treasures have three columns.
fn next_cell(inventory: &Class) -> Cell {
    let taken: Vec<Cell> = inventory.classes("Items").filter_map(cell).collect();
    (0..).map(|at| (at % 3, at / 3)).find(|cell| !taken.contains(cell)).unwrap()
}

fn insert(save: &mut Save, category: &str, item: Class) -> Result<()> {
    let id = item.int("_ItemId");
    let name = name_of(&item);
    let kind = home(category);
    let at = main_inventories(save).find(|(_, class)| class.is(kind)).map(|(at, _)| at).ok_or_else(|| Error::new("This slot has no inventory for this item yet."))?;
    let inventory = inventory_mut(save, at).unwrap();
    let entry = match kind {
        "chainsaw.InventorySaveData" => {
            let (cell, direction) = free_place(inventory, id).ok_or_else(|| Error::new(format!("No room left in the attaché case for {name}: make the case bigger, or remove something.")))?;
            Class::new("chainsaw.InventoryItemSaveData", vec![("Item", Data::Class(item)), ("SlotType", enumeration(0)), ("SlotIndex", cell_data(cell)), ("CurrDirection", enumeration(direction))])
        }
        "chainsaw.UniqueInventorySaveData" => Class::new("chainsaw.UniqueInventoryItemSaveData", vec![("Item", Data::Class(item))]),
        _ => Class::new(if category == "Treasures" { "chainsaw.TreasureInventoryItemSaveData" } else { "chainsaw.KeyItemInventoryItemSaveData" }, vec![("Item", Data::Class(item)), ("SlotIndex", cell_data(next_cell(inventory)))]),
    };
    let list = list_name(inventory);
    inventory.list_mut(list).map(|items| items.push(Data::Class(entry))).ok_or_else(|| Error::new("This slot has no inventory yet."))
}

fn store(save: &mut Save, item: Class) -> Result<()> {
    let entry = Class::new("chainsaw.ArmouryItemSaveData", vec![("Item", Data::Class(item)), ("CurrVirtualStackCount", signed(1)), ("VirtualStackableCountMax", signed(1))]);
    save.find_mut(STORAGE).and_then(|class| class.list_mut("ArmouryItems")).map(|items| items.push(Data::Class(entry))).ok_or_else(|| Error::new("This slot has no storage."))
}

/// The game keeps the list of what was found once (for the trophy of the weapons).
fn mark_found(save: &mut Save, id: i64) {
    if let Some(line) = save.find_mut(INVENTORY).into_iter().flat_map(|class| class.classes_mut("ItemGetDataList")).find(|line| line.int("ItemID") == id) {
        line.set("IsGet", 1);
    }
}

/// The shortcuts of an item that leaves the case are emptied, as the game does.
fn forget_shortcuts(save: &mut Save, id: &Data) {
    let empty = Data::Raw(0x10, vec![0; 16]);
    for inventory in save.find_mut(INVENTORY).into_iter().flat_map(|class| class.classes_mut("InventorySaveDatas")) {
        for slot in inventory.classes_mut("ShortcutInfos").filter(|slot| slot.get("ID") == Some(id)) {
            if let Some(place) = slot.get_mut("ID") { *place = empty.clone() }
            slot.set("ItemId", NOTHING);
            slot.set("ItemCount", NOTHING);
        }
    }
}

fn wanted(change: &Value) -> Result<(&'static str, &'static Value)> {
    row_of(table(), change.key("id")).filter(|(category, _)| *category != "Bonuses").ok_or_else(|| Error::new("Unknown item."))
}

fn change_items(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let mut leaving: Vec<(String, usize)> = Vec::new();
    for (at, change) in each(changes, "replace") {
        let (category, row) = wanted(change)?;
        let item = item_at(save, at)?;
        let old = name_of(item);
        let was = row_of(table(), &item.int("_ItemId").into()).map_or(category, |(category, _)| category);
        check_group(&GROUPS, (&old, was), (row[1].text(), category))?;
        let id = guid(item).cloned();
        let count = item.int("_CurrentItemCount").max(1);
        let mut new = new_item(category, row, if category == "Weapons" { 1 } else { count });
        if let (Some(place), Some(id)) = (new.get_mut("_ID"), id) { *place = id }
        if let Some(level) = change.key("level").as_i64() { set_level(&mut new, level.clamp(0, LEVEL_MAX)) }
        if change.key("infusion").as_i64() == Some(1) { set_exclusive(&mut new, true) }
        *item = new;
        done.push(replaced(&old, row[1].text()));
        mark_found(save, row[0].as_i64().unwrap_or(0));
    }
    for (at, value) in each(changes, "quantities") {
        let value = clamp(value, 0, i64::from(i32::MAX), "Quantity")?;
        let item = item_at(save, at)?;
        set_quantity(item, value);
        done.push(format!("{} x{value}", name_of(item)));
    }
    for (at, value) in each(changes, "levels") {
        let value = clamp(value, 0, LEVEL_MAX, "Upgrade")?;
        let item = item_at(save, at)?;
        set_level(item, value);
        if value < LEVEL_MAX && exclusive(item) == Some(1) { set_exclusive(item, false) }
        done.push(upgraded(&name_of(item), value as u32, ""));
    }
    for (at, value) in each(changes, "infusions") {
        let item = item_at(save, at)?;
        set_exclusive(item, on(value));
        done.push(format!("{}: {}", name_of(item), EXCLUSIVE[usize::from(on(value))].to_lowercase()));
    }
    for (at, to_box) in moves(changes)? {
        let item = item_at(save, at)?.clone();
        let name = name_of(&item);
        if to_box {
            if let Some(id) = guid(&item).cloned() { forget_shortcuts(save, &id) }
            store(save, item)?;
        } else {
            if item.int("_ItemId") == STORED_ONLY {
                bail!("The game only keeps {name} in the storage: take it out at a typewriter in the game.");
            }
            insert(save, "Weapons", item)?;
        }
        leaving.push(at_ref(at).map(|(place, line)| (place.to_string(), line))?);
        done.push(moved(&name, to_box, "storage"));
    }
    for at in list(changes, "remove") {
        let item = item_at(save, at.text())?.clone();
        if let Some(id) = guid(&item).cloned() { forget_shortcuts(save, &id) }
        leaving.push(at_ref(at.text()).map(|(place, line)| (place.to_string(), line))?);
        done.push(format!("{} removed", name_of(&item)));
    }
    // From the last line: the ones before keep their place.
    leaving.sort_by_key(|(_, line)| std::cmp::Reverse(*line));
    leaving.dedup();
    for (place, line) in leaving {
        let (list, line) = holder(save, &format!("{place}:{line}"))?;
        list.remove(line);
    }
    for change in list(changes, "add") {
        let (category, row) = wanted(change)?;
        let (count, copies) = (quantity(change)?.max(1), copies(change)?);
        for _ in 0..copies {
            let mut item = new_item(category, row, if category == "Weapons" { 1 } else { count });
            if let Some(level) = change.key("level").as_i64() { set_level(&mut item, level.clamp(0, LEVEL_MAX)) }
            if change.key("infusion").as_i64() == Some(1) { set_exclusive(&mut item, true) }
            // A weapon goes in the storage: it always fits there.
            if category == "Weapons" { store(save, item)? } else { insert(save, category, item)? }
        }
        mark_found(save, row[0].as_i64().unwrap_or(0));
        done.push(added(row[1].text(), (category != "Weapons").then_some(count), copies) + if category == "Weapons" { " to the storage" } else { "" });
    }
    Ok(())
}

const GROUPS: [&[&str]; 7] = [&["Attachments"], &["Key items"], &["Weapons"], &["Throwables"], &["Ammo and crafting", "Healing"], &["Treasures"], &["Recipes and cases", "Charms"]];

// ── Records and bonuses of the system file ──

/// (panel, title, list, field that is ticked)
const LISTS: [(&str, &str, &str); 3] = [("challenges", "Challenges", "SaveRecordList"), ("challenges2", "Challenges of Separate Ways", "SaveRecordList_Cp11"), ("bonuses", "Extra content shop", "SaveRecordExShopList")];

fn record_panels(save: &Save) -> Vec<Value> {
    let Some(records) = save.find(RECORDS) else { return Vec::new() };
    let bought = &table().0["Bonuses"][0];
    LISTS.iter().filter_map(|(id, title, list)| {
        let shop = *id == "bonuses";
        let lines: Vec<Value> = records.classes(list).enumerate().filter_map(|(at, line)| {
            let line = line.class("ElementData")?;
            let number = line.int(if shop { "_BonusID" } else { "_RecordID" });
            let owned = line.int(if shop { "_IsBuy" } else { "_IsUnlock" }) != 0;
            // Most numbers of the shop are not used by the game.
            (!shop || owned || crate::js::list(bought).iter().any(|known| *known == number)).then(|| toggle(at, &format!("{} {number}", if shop { "Bonus" } else { "Challenge" }), owned))
        }).collect();
        (!lines.is_empty()).then(|| panel(id, title, lines, if shop { "Costumes, infinite ammo, bonus weapons, models and concept art. The game does not write their names in the save." } else { "In the order of the game." }))
    }).collect()
}

fn change_records(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (id, title, list) in LISTS {
        let Some(panel) = panel_changes(changes, id) else { continue };
        let Some(lines) = save.find_mut(RECORDS).and_then(|class| class.list_mut(list)) else { bail!("This file has no records.") };
        for (at, value) in panel.as_object().into_iter().flatten() {
            let line = at.parse::<usize>().ok().and_then(|at| lines.get_mut(at)?.class_mut()?.class_mut("ElementData")).ok_or_else(|| Error::new(format!("{title} has no line {at}.")))?;
            line.set("_IsUnlock", i64::from(on(value)));
            if id == "bonuses" { line.set("_IsBuy", i64::from(on(value))) }
        }
        done.push(format!("{title}: {} changed", panel.as_object().map_or(0, Map::len)));
    }
    if let Some(panel) = panel_changes(changes, "run") {
        for line in save.find_mut(RUN_RECORDS).into_iter().flat_map(|class| class.classes_mut("GameSaveRecordList")) {
            if let Some(value) = panel.get(line.int("_RecordParamID").to_string()) { line.set("_Unattainable", i64::from(!on(value))) }
        }
        done.push("Challenges of this run changed".into());
    }
    Ok(())
}

pub fn sheet(slot: &Slot, sheet: &mut Sheet) -> Result<()> {
    let save = &slot.save;
    let numbers = numbers();
    sheet.number(&numbers, save);
    if save.find(RECORDS).is_some() {
        sheet.name = "Challenges and bonuses".into();
        sheet.panels = record_panels(save);
        let left = |ids: &[&str]| -> Map<String, Value> {
            sheet.panels.iter().filter(|panel| ids.contains(&panel["id"].text())).filter_map(|panel| {
                let lines: Map<String, Value> = crate::js::list(&panel["entries"]).iter().filter(|line| line["value"] == 0).map(|line| (line["key"].string(), 1.into())).collect();
                (!lines.is_empty()).then(|| (panel["id"].string(), lines.into()))
            }).collect()
        };
        let (bonuses, all) = (left(&["bonuses"]), left(&["challenges", "challenges2"]));
        if !bonuses.is_empty() { sheet.presets.push(preset("bonuses", "Unlock the whole shop", "chest", "Infinite ammo, bonus weapons, costumes, models and concept art.", json!({ "panels": bonuses }))) }
        if !all.is_empty() { sheet.presets.push(preset("trophies", "Trophies: complete the challenges", "trophy", "Most challenges are also a trophy: open the list to choose them one by one.", json!({ "panels": all }))) }
        return Ok(());
    }
    if save.find(INVENTORY).is_none() {
        return Ok(());
    }
    sheet.name = if slot.number >= 100 { "Ada (Separate Ways)" } else { "Leon" }.into();
    sheet.about.push(("Play time".into(), hours(played(save).unwrap_or(0))));
    for (at, inventory) in main_inventories(save) {
        for (line, entry) in inventory.classes(list_name(inventory)).enumerate() {
            let Some(item) = entry.class("Item") else { continue };
            sheet.items.push(shown_item(format!("case{at}:{line}"), item, BAG, used(inventory, item)));
        }
    }
    sheet.items.extend(save.find(STORAGE).into_iter().flat_map(|class| class.classes("ArmouryItems")).enumerate().filter_map(|(line, entry)| Some(shown_item(format!("box:{line}"), entry.class("Item")?, BOX, false))));
    let run: Vec<Value> = save.find(RUN_RECORDS).into_iter().flat_map(|class| class.classes("GameSaveRecordList"))
        .map(|line| toggle(line.int("_RecordParamID"), &format!("Challenge {}", line.int("_RecordParamID")), line.int("_Unattainable") == 0)).collect();
    let lost: Map<String, Value> = run.iter().filter(|line| line["value"] == 0).map(|line| (line["key"].string(), 1.into())).collect();
    if !run.is_empty() {
        sheet.panels.push(panel("run", "Challenges still possible", run, "What the game still allows in this run: knife only, no Merchant, no healing... Tick one that was lost to make it possible again."));
    }
    let mut trophies = json!({ "fields": { "Saves": 1 } });
    if sheet.fields.iter().any(|field| field["key"] == "PlayTime") { trophies["fields"]["PlayTime"] = 7200.into(); }
    if !lost.is_empty() { trophies["panels"] = json!({ "run": lost }); }
    sheet.presets.push(preset("trophies", "Trophies: a perfect run", "trophy", "Two hours, one save, and every challenge of the run possible again.", trophies));
    let categories: Vec<&str> = table().categories().into_iter().filter(|category| *category != "Bonuses").collect();
    sheet.usual_presets(&numbers);
    sheet.more = json!({ "canAdd": categories, "separateCopies": ["Weapons", "Healing", "Throwables", "Attachments", "Recipes and cases", "Charms", "Key items"], "infusions": EXCLUSIVE, "infusionLabel": "Exclusive upgrade",
        "addNote": "Weapons go in the storage of the typewriters, the other items in the attaché case. A treasure with places for gems comes with its gems.", "places": [place(BAG, "Attaché case", 0), place(BOX, "Storage", 0)], "groups": GROUPS });
    Ok(())
}

pub fn edit(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    edit_numbers(&numbers(), save, changes, done)?;
    change_records(save, changes, done)?;
    if touches(changes, &ITEM_CHANGES) {
        change_items(save, changes, done)?;
    }
    Ok(())
}

pub fn catalog() -> Value {
    catalog_of(table(), &["Bonuses"], |category, row| {
        let upgrades = category == "Weapons" && row[3].is_array() && !crate::js::list(&row[3][2]).is_empty();
        offer(row[0].clone(), row[1].text(), if upgrades { LEVEL_MAX as u32 } else { 0 }, upgrades && !crate::js::list(&row[3][4]).is_empty())
    })
}
