//! Resident Evil Requiem.
//!
//! An item is known by the hash of its code: the names were
//! compared with RE-Editor by Synthlight, and checked against the saves.
use super::engine::{boolean, list as classes, signed, text, unsigned};
use super::seven::wide_hash;
use super::*;
use std::sync::OnceLock;

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil/requiem.json")))
}

const HEADER: &str = "app.GameSaveSlotHeader";
const DIFFICULTY: &str = "app.GameDifficultyManager.GameSavedata";
const CLOCK: &str = "app.GameClock.SaveData";
const GAME: &str = "app.GameDataManager.GameSavedata";
const CHARACTERS: &str = "app.CharacterManager.SlotSaveObject";
const INVENTORY: &str = "app.InventoryManager.SaveData";
const CHALLENGES: &str = "app.AchievementManager.SystemSavedata";
/// What a run counts for the challenges.
const RUN: &str = "app.AchievementManager.GameSavedata";
const BONUSES: &str = "app.BonusManager.SaveData";
const SHOP: &str = "app.EXShopManager.Savedata";
const GAMES: &str = "app.GameDataManager.SystemSavedata";
const POINTS: &str = "app.structure.CharacterHitPointData";
/// The hashes of ID0010 to ID0040.
const DIFFICULTIES: &[(&str, i64)] = &[("Casual", 3_326_958_550), ("Standard (Modern)", 1_449_966_879), ("Standard (Classic)", 203_173_698), ("Insanity", 1_155_280_123)];
const HEALTHIEST: i64 = 999_999_999;
const NOTHING: i64 = -1;
/// The melee weapons wear out: their "ammunition" is their durability.
const WEAR: u32 = 2_408_676_768;

/// The most a stack keeps: 99 coins stay in the item box, 999 of them were gone at the next load.
const SAFE: i64 = 99;
const STACK_MAX: i64 = 999;
/// Leon's case, next to Grace's pockets ("bag") and her item box.
const CASE: &str = "case";
/// Enough for the longest game, in stacks the box keeps.
const RESERVE: i64 = 5;
/// A bar above this belongs to someone who cannot be hurt.
const STRONGEST: i64 = 100_000;
const RANKS: &str = "app.RankManager.SlotSaveObject";

// ── Numbers ──

fn timer(save: &Save, name: &str) -> Option<i64> {
    save.find(CLOCK)?.classes("_Backups").find(|timer| timer.text("_TimerTypeName") == name).map(|timer| timer.int("_TimeCount"))
}

/// Without the pauses, the scenes and the loadings, as the best times of the game.
fn played(save: &Save) -> Option<i64> {
    Some((timer(save, "GameElapsedTime")? - timer(save, "GameSystemElapsedTime").unwrap_or(0)).max(0) / SECOND)
}

fn set_played(save: &mut Save, value: i64) {
    let paused = timer(save, "GameSystemElapsedTime").unwrap_or(0);
    if let Some(timer) = save.find_mut(CLOCK).and_then(|class| class.classes_mut("_Backups").find(|timer| timer.text("_TimerTypeName") == "GameElapsedTime")) {
        timer.set("_TimeCount", value * SECOND + paused);
    }
}

/// The health of the characters you play: Leon has a part of his own.
fn healths(save: &Save, leon: bool) -> impl Iterator<Item = &Class> {
    save.find(CHARACTERS).into_iter().flat_map(|class| class.classes("_CharacterSaves")).filter_map(move |character| {
        let has = |kind: &str| character.classes("_StructureDatas").any(|part| part.is(kind));
        (has("app.structure.PlayerAbilityStructureData") && is_leon(character) == leon).then(|| character.classes("_StructureDatas").find(|part| part.is(POINTS)))?
    })
}

fn is_leon(character: &Class) -> bool {
    character.classes("_StructureDatas").any(|part| part.is("app.structure.Cp_A0Data"))
}

fn set_health(save: &mut Save, leon: bool, value: i64) {
    for character in save.find_mut(CHARACTERS).into_iter().flat_map(|class| class.classes_mut("_CharacterSaves")) {
        if is_leon(character) != leon || !character.classes("_StructureDatas").any(|part| part.is("app.structure.PlayerAbilityStructureData")) {
            continue;
        }
        for points in character.classes_mut("_StructureDatas").filter(|part| part.is(POINTS)) {
            points.set("_CurrentHP", value);
            if value > points.int("_CurrentMaxHP") {
                points.set("_CurrentMaxHP", value);
                points.list_mut("_MaximumHPTable").into_iter().flatten().for_each(|level| if level.int() < value { level.set_int(value) });
            }
        }
    }
}

/// The health bars of the enemies this save has already placed, the bosses included. The people
/// who cannot be hurt have a million.
fn enemies(save: &Save) -> impl Iterator<Item = &Class> {
    save.find(CHARACTERS).into_iter().flat_map(|class| class.classes("_CharacterSaves")).filter(|character| is_enemy(character))
        .flat_map(|character| character.classes("_StructureDatas")).filter(|part| part.is(POINTS) && alive(part))
}

fn is_enemy(character: &Class) -> bool {
    !character.classes("_StructureDatas").any(|part| part.is("app.structure.PlayerAbilityStructureData"))
}

fn alive(points: &Class) -> bool { (1..STRONGEST).contains(&points.int("_CurrentHP")) }

/// One hit is enough, and the game stops making the next ones stronger.
fn weaken(save: &mut Save) -> usize {
    let mut weak = 0;
    for character in save.find_mut(CHARACTERS).into_iter().flat_map(|class| class.classes_mut("_CharacterSaves")).filter(|character| is_enemy(character)) {
        for points in character.classes_mut("_StructureDatas").filter(|part| part.is(POINTS) && alive(part)) {
            points.set("_CurrentHP", 1);
            weak += 1;
        }
    }
    for rank in save.find_mut(RANKS).into_iter().flat_map(|class| class.classes_mut("_RankProfileSaves")) { rank.set("_RankPoints", 0) }
    weak
}

macro_rules! number {
    ($key:literal, $label:literal, $group:literal, $highest:expr, $note:expr, $class:expr, $field:literal) => {
        Number { key: $key, label: $label, group: $group, highest: $highest, kind: Kind::Plain, note: $note,
            read: |save| save.find($class)?.get($field).map(Data::int), write: |save, value| if let Some(class) = save.find_mut($class) { class.set($field, value) } }
    };
}

fn board<'a>(save: &'a Save, user: &str, kind: &str) -> Option<&'a Class> {
    save.find(INVENTORY)?.classes("_InventoryData").find(|board| board.text("_UserName") == user && board.text("_BoardTypeName") == kind)
}

fn numbers() -> [Number; 11] {
    [
        Number { key: "HP1", label: "Grace's health", group: "Health", highest: HEALTHIEST, kind: Kind::Health, note: "800 at the start, 1200 with every Steroid. The game makes the character again when the story changes place or character: set it again on your next save.", read: |save| healths(save, false).map(|points| points.int("_CurrentHP")).max(), write: |save, value| set_health(save, false, value) },
        Number { key: "HP2", label: "Leon's health", group: "Health", highest: HEALTHIEST, kind: Kind::Health, note: "1200 is the normal maximum. The game makes Leon again when the story changes place or character: set it again on your next save.", read: |save| healths(save, true).map(|points| points.int("_CurrentHP")).max(), write: |save, value| set_health(save, true, value) },
        Number { key: "Money", label: "Leon's points", group: "Game", highest: QUANTITY_MAX, kind: Kind::Plain, note: "To spend in the weapon shop.", read: |save| Some(board(save, "User01", "Hand")?.int("_Moneys")),
            write: |save, value| for board in save.find_mut(INVENTORY).into_iter().flat_map(|class| class.classes_mut("_InventoryData")).filter(|board| board.text("_UserName") == "User01" && board.text("_BoardTypeName") == "Hand") { board.set("_Moneys", value) } },
        Number { key: "Difficulty", label: "Difficulty", group: "Game", highest: 0, kind: Kind::Choice(DIFFICULTIES), note: "", read: |save| Some(save.find(DIFFICULTY)?.int("DifficultyIDNameHash")),
            write: |save, value| {
                if let Some(class) = save.find_mut(DIFFICULTY) { class.set("DifficultyIDNameHash", value) }
                if let Some(class) = save.find_mut(HEADER) { class.set("_DifficultyHash", value) }
            } },
        Number { key: "PlayTime", label: "Play time", group: "Game", highest: 0, kind: Kind::Time, note: "", read: played, write: set_played },
        number!("Saves", "Times saved", "Game", 99_999, "", HEADER, "_SaveCount"),
        number!("Clears", "Times completed", "Game", 99_999, "", GAME, "ClearCount"),
        Number { key: "Healed", label: "Herbs and injectors used", group: "Trophies of this run", highest: 99_999, kind: Kind::Plain, note: "0 at the end of the story gives Never Touch the Stuff.", read: |save| counted(save, RUN, HEALED), write: |save, value| count(save, RUN, HEALED, value) },
        Number { key: "Drawn", label: "Uses of the blood collector", group: "Trophies of this run", highest: 99_999, kind: Kind::Plain, note: "0 at the end of the story gives Minimalist.", read: |save| counted(save, RUN, DRAWN), write: |save, value| count(save, RUN, DRAWN, value) },
        number!("CP", "Completion Points (CP)", "Bonus shop", QUANTITY_MAX, "To buy the bonuses of the main menu.", CHALLENGES, "ClearPoint"),
        number!("TotalClears", "Times completed", "Bonus shop", 99_999, "", GAMES, "TotalClearCount"),
    ]
}

// ── Items ──

pub struct Known { pub category: &'static str, pub row: &'static Value }

pub fn known(hash: i64) -> Option<Known> {
    static HASHES: OnceLock<std::collections::HashMap<i64, (&'static str, &'static Value)>> = OnceLock::new();
    let found = HASHES.get_or_init(|| table().rows().flat_map(|(category, rows)| rows.iter().map(move |row| (wide_hash(row[0].text()), (category, row)))).collect()).get(&hash)?;
    Some(Known { category: found.0, row: found.1 })
}

/// The line of an item by its code.
pub fn row_by_code(code: &str) -> Option<&'static Value> { known(wide_hash(code)).map(|known| known.row) }

pub fn plain(name: &str) -> String {
    // The game writes a star in another font: "High-Capacity Mag. <FONT 4>★</FONT> (1)".
    let mut out = String::new();
    let mut inside = false;
    for letter in name.chars() {
        match letter { '<' => inside = true, '>' => inside = false, letter if !inside => out.push(letter), _ => {} }
    }
    out
}

pub fn name_of(item: &Class) -> String {
    let hash = item.int("_ItemIDHash");
    known(hash).map_or_else(|| format!("Item {hash}"), |known| plain(known.row[1].text()))
}

pub fn owner(user: &str) -> &'static str {
    match user { "User00" => "Grace", "User01" => "Leon", _ => "Other" }
}

pub fn rounds(item: &Class) -> Option<&Class> {
    item.classes("_LoadingItems").next()?.class("_AmountSaveData")
}

fn is_worn(board: &Class, line: usize) -> bool {
    board.text("_BoardTypeName") == "Hand" && board.classes("_Equips").any(|slot| slot.int("_ItemIndex") == line as i64)
}

/// The most a stack can hold where it is.
fn largest(item: &Class, place: &str) -> i64 {
    (if place == BOX { STACK_MAX } else { carried_max(code_of(item)) }).max(item.int("_Stock"))
}

fn shown_item(at: String, item: &Class, note: &str, place: &str, worn: bool, loose: bool) -> Value {
    let known = known(item.int("_ItemIDHash"));
    let category = known.as_ref().map_or("Key items", |known| known.category);
    let ammo = rounds(item);
    let knife = ammo.is_some_and(|ammo| ammo.int("_ItemIDHash") == i64::from(WEAR));
    let stock = !matches!(category, "Key items" | "Weapon parts and charms" | "Weapons" | "Body armor");
    json!({ "ref": at, "name": name_of(item), "category": category, "quantity": ammo.map_or_else(|| item.int("_Stock"), |ammo| ammo.int("_Stock")), "max": if ammo.is_some() { QUANTITY_MAX } else { largest(item, place) }, "editable": true,
        "removable": !worn && loose, "movable": !worn && loose && note == "Grace", "replaceable": loose, "place": place, "worn": worn, "note": if worn { format!("{note}, equipped") } else { note.into() },
        "gun": ammo.is_some(), "size": known.as_ref().map_or(0, |known| number(known.row, 3)), "stack": ammo.is_none() && stock && category != "Special items", "quantityLabel": if knife { "Durability" } else if ammo.is_some() { "Rounds in the magazine" } else { "Quantity" } })
}

fn new_item(category: &str, row: &Value, count: i64, position: Data) -> Class {
    let ammo = number(row, 2);
    let loaded = if ammo == 0 { Vec::new() } else {
        let amount = Class::new("app.ItemStockData.SaveData", vec![("_Stock", signed(number(row, 3).into())), ("_ItemIDHash", unsigned(ammo)), ("_Version", Data::Number(10, 8, 0))]);
        vec![Class::new("app.Inventory.ContainItemSaveData", vec![("_AmountSaveData", Data::Class(amount)), ("_ChamberStock", signed(0)), ("_ItemIDHash", unsigned(0)), ("_Stock", signed(0)), ("_Version", Data::Number(10, 8, 1))])]
    };
    Class::new("app.Inventory.PanelItemSaveData", vec![
        ("_IsDynamicInternalPanel", boolean(false)), ("_ItemIDHash", unsigned(wide_hash(row[0].text()) as u32)), ("_Stock", signed(if matches!(category, "Weapons" | "Body armor") { 1 } else { count })), ("_LoadingTypeName", text(if ammo == 0 { "None" } else { "TypeA" })),
        ("_LoadingItems", classes(loaded)), ("_StorageItems", classes(Vec::new())), ("_StoreOrder", signed(0)), ("_Position", position), ("_RotateTypeName", text("None")), ("_DisplayTypeBits", unsigned(0)),
    ])
}

pub fn cell(x: i32, y: i32) -> Data {
    Data::Raw(0x10, [x.to_le_bytes(), y.to_le_bytes()].concat())
}

fn cell_of(item: &Class) -> (i32, i32) {
    match item.get("_Position") {
        Some(Data::Raw(_, bytes)) if bytes.len() == 8 => (i32::from_le_bytes(bytes[..4].try_into().unwrap()), i32::from_le_bytes(bytes[4..].try_into().unwrap())),
        _ => (0, 0),
    }
}

// ── What they carry ──

/// How many of a thing the game keeps together in the pockets: the rest of a bigger stack is gone
/// at the next load. Everything else is carried one by one.
const CARRIED: &[(&str, i64)] = &[
    ("it40_00_000", 35), ("it40_01_000", 15), ("it40_02_000", 4), ("it40_03_000", 100), ("it40_05_000", 10),
    ("it00_01_000", 3), ("it20_00_000", 3), ("it20_00_002", 3), ("it20_00_004", 3), ("it20_00_005", 2), ("it99_50_001", 3),
];
/// (the start of the code, columns, rows) in Leon's case, upright. Seen in his cases, never too small.
const FOOTPRINTS: &[(&str, i32, i32)] = &[
    ("it40_00_000", 2, 1), ("it40_01_000", 2, 1), ("it40_02_000", 2, 1), ("it40_03_000", 1, 2), ("it40_05_000", 1, 2),
    ("it00_00", 2, 1), ("it00_01_000", 2, 1), ("it20_00", 2, 1), ("it50_00_001", 1, 2), ("it50_00_002", 1, 2), ("it50_00_014", 1, 2),
    ("it10_00_006", 2, 2), ("it10_01_000", 4, 2), ("it10_01_002", 4, 2), ("it10_01_003", 4, 2), ("it10_02_000", 3, 2), ("it10_03_000", 3, 2), ("it10_04_000", 8, 2),
    ("it10_05_000", 6, 2), ("it10_05_001", 6, 2), ("it10_00", 3, 2), ("it10_01", 4, 2), ("it10_20_001", 3, 1), ("it10_20_006", 1, 4), ("it30_00_401", 2, 1), ("it30", 2, 2),
    ("it99_50_007", 2, 1), ("it99_50_008", 1, 1), ("it99_50_009", 2, 3),
];
/// What is not in the list keeps this room free around it.
const UNKNOWN: (i32, i32) = (4, 2);

fn carried_max(code: &str) -> i64 {
    CARRIED.iter().find(|(known, _)| *known == code).map_or(1, |(_, most)| *most)
}

fn footprint(code: &str) -> Option<(i32, i32)> {
    FOOTPRINTS.iter().find(|(start, ..)| code.starts_with(start)).map(|(_, wide, high)| (*wide, *high))
}

pub fn code_of(item: &Class) -> &'static str {
    known(item.int("_ItemIDHash")).map_or("", |known| known.row[0].as_str().unwrap_or(""))
}

fn is_fixed(item: &Class) -> bool { item.int("_IsDynamicInternalPanel") != 0 }

/// The first free place of a carried inventory: one slot for anything with Grace, a part of the case with Leon.
fn free_cell(board: &Class, code: &str) -> Option<(i32, i32)> {
    let level = board.int("_UnlockLevel").max(0) as i32;
    let items = || board.classes("_PanelItems").filter(|item| !is_fixed(item));
    if board.text("_UserName") == "User00" {
        // Eight slots, and two more with each Hip Pouch.
        let taken: Vec<(i32, i32)> = items().map(cell_of).collect();
        return (0..(8 + 2 * level).min(16)).map(|slot| (slot % 4, slot / 4)).find(|slot| !taken.contains(slot));
    }
    let (wide, high) = footprint(code)?;
    let (columns, rows) = if level > 0 { (13, 8) } else { (11, 7) };
    let taken: Vec<(i32, i32, i32, i32)> = items().map(|item| {
        let ((x, y), (wide, high)) = (cell_of(item), footprint(code_of(item)).unwrap_or(UNKNOWN));
        if item.text("_RotateTypeName").ends_with("90") || item.text("_RotateTypeName").ends_with("270") { (x, y, high, wide) } else { (x, y, wide, high) }
    }).collect();
    (0..=rows - high).flat_map(|y| (0..=columns - wide).map(move |x| (x, y)))
        .find(|(x, y)| taken.iter().all(|(left, top, width, height)| x + wide <= *left || left + width <= *x || y + high <= *top || top + height <= *y))
}

fn hand<'a>(save: &'a mut Save, user: &str) -> Option<&'a mut Class> {
    save.find_mut(INVENTORY)?.classes_mut("_InventoryData").find(|board| board.text("_UserName") == user && board.text("_BoardTypeName") == "Hand")
}

/// Puts an item in the pockets, in stacks the game keeps. Answers what did not fit.
fn carry(save: &mut Save, user: &str, mut item: Class, mut count: i64) -> Result<i64> {
    let who = owner(user);
    let board = hand(save, user).ok_or_else(|| Error::new(format!("{who} has no inventory in this save yet.")))?;
    let code = code_of(&item);
    if user != "User00" && footprint(code).is_none() {
        bail!("The room {} takes in Leon's case is not known: put it in the item box.", name_of(&item));
    }
    let most = carried_max(code);
    if rounds(&item).is_none() {
        for other in board.classes_mut("_PanelItems").filter(|other| other.int("_ItemIDHash") == item.int("_ItemIDHash") && !is_fixed(other)) {
            let more = (most - other.int("_Stock")).clamp(0, count);
            other.set("_Stock", other.int("_Stock") + more);
            count -= more;
        }
    }
    while count > 0 {
        let Some((x, y)) = free_cell(board, code) else { break };
        let order = board.classes("_PanelItems").map(|item| item.int("_StoreOrder") + 1).max().unwrap_or(0);
        if let Some(position) = item.get_mut("_Position") { *position = cell(x, y) }
        if let Some(turned) = item.get_mut("_RotateTypeName") { *turned = text("None") }
        item.set("_StoreOrder", order);
        item.set("_Stock", count.min(most));
        board.list_mut("_PanelItems").ok_or_else(|| Error::new(format!("{who} has no inventory in this save yet.")))?.push(Data::Class(item.clone()));
        count -= count.min(most);
    }
    Ok(count)
}

/// "bag1:4" is a line of the inventory number 1.
pub fn board_mut<'a>(save: &'a mut Save, place: &str) -> Result<&'a mut Class> {
    let number = place.trim_start_matches(|letter: char| letter.is_ascii_alphabetic()).parse::<usize>().ok();
    number.and_then(|number| save.find_mut(INVENTORY)?.list_mut("_InventoryData")?.get_mut(number)?.class_mut()).ok_or_else(|| Error::new("Unknown place."))
}

fn item_at<'a>(save: &'a mut Save, at: &str) -> Result<&'a mut Class> {
    let (place, line) = at_ref(at)?;
    board_mut(save, place)?.list_mut("_PanelItems").and_then(|items| items.get_mut(line)?.class_mut()).map_or_else(gone, Ok)
}

/// Taking a line away moves the ones after it: the lists that point at them follow.
fn take_away(board: &mut Class, line: usize) {
    if let Some(items) = board.list_mut("_PanelItems") { items.remove(line); }
    let line = line as i64;
    let follow = |entry: &mut Class, field: &str| {
        let now = entry.int(field);
        if now == line { entry.set(field, NOTHING) } else if now > line { entry.set(field, now - 1) }
    };
    for list in ["_Equips", "_Shortcuts"] {
        for entry in board.classes_mut(list) {
            follow(entry, "_ItemIndex");
            if entry.int("_ItemIndex") == NOTHING {
                if let Some(name) = entry.get_mut("_ItemIDName") { *name = text("") }
            }
        }
    }
    for entry in board.classes_mut("_PanelAttachments") {
        follow(entry, "_ItemIndex");
        follow(entry, "_AttachTargetItemIndex");
    }
    if let Some(parts) = board.list_mut("_PanelAttachments") {
        parts.retain(|part| part.class().is_none_or(|part| part.int("_ItemIndex") != NOTHING && part.int("_AttachTargetItemIndex") != NOTHING));
    }
}

/// The item box of Grace is one long column.
fn put_away(save: &mut Save, mut item: Class) -> Result<()> {
    let board = save.find_mut(INVENTORY).and_then(|class| class.classes_mut("_InventoryData").find(|board| board.text("_UserName") == "User00" && board.text("_BoardTypeName") == "ItemBox")).ok_or_else(|| Error::new("This slot has no item box yet."))?;
    let items = board.list_mut("_PanelItems").ok_or_else(|| Error::new("This slot has no item box yet."))?;
    let next = items.iter().filter_map(Data::class).map(|item| cell_of(item).1 + 1).max().unwrap_or(0);
    let order = items.iter().filter_map(Data::class).map(|item| item.int("_StoreOrder") + 1).max().unwrap_or(0);
    if let Some(position) = item.get_mut("_Position") { *position = cell(0, next) }
    if let Some(turned) = item.get_mut("_RotateTypeName") { *turned = text("None") }
    item.set("_StoreOrder", order);
    items.push(Data::Class(item));
    Ok(())
}

fn wanted(change: &Value) -> Result<(&'static str, &'static Value)> {
    row_of(table(), change.key("id")).ok_or_else(|| Error::new("Unknown item."))
}

const PARTS: &str = "Weapon parts and charms";
const GROUPS: [&[&str]; 4] = [&["Weapons"], &["Healing", "Ammo", "Throwables", "Crafting", "Special items", "Key items"], &[PARTS], &["Body armor"]];

fn change_items(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (at, change) in each(changes, "replace") {
        let (category, row) = wanted(change)?;
        let line = at_ref(at)?.1;
        let board = board_mut(save, at_ref(at)?.0)?;
        if board.classes("_PanelAttachments").any(|part| part.int("_AttachTargetItemIndex") == line as i64) {
            bail!("This weapon has custom parts: take them off in the Workshop before you replace it.");
        }
        // The slots and the shortcuts also write the code of the item.
        for list in ["_Equips", "_Shortcuts"] {
            for slot in board.classes_mut(list).filter(|slot| slot.int("_ItemIndex") == line as i64) {
                if let Some(name) = slot.get_mut("_ItemIDName") { *name = text(row[0].text()) }
            }
        }
        let item = item_at(save, at)?;
        let old = name_of(item);
        let was = known(item.int("_ItemIDHash")).map_or(category, |known| known.category);
        check_group(&GROUPS, (&old, was), (row[1].text(), category))?;
        let mut new = new_item(category, row, item.int("_Stock").max(1), item.get("_Position").cloned().unwrap_or_else(|| cell(0, 0)));
        new.set("_StoreOrder", item.int("_StoreOrder"));
        if let (Some(turned), Some(now)) = (new.get_mut("_RotateTypeName"), item.get("_RotateTypeName")) { *turned = now.clone() }
        *item = new;
        done.push(replaced(&old, &plain(row[1].text())));
    }
    for (at, value) in each(changes, "quantities") {
        let place = at_ref(at)?.0.trim_end_matches(|letter: char| letter.is_ascii_digit()).to_string();
        let item = item_at(save, at)?;
        let value = clamp(value, 0, if rounds(item).is_none() { largest(item, &place) } else { QUANTITY_MAX }, "Quantity")?;
        if rounds(item).is_none() {
            item.set("_Stock", value);
        } else if let Some(ammo) = item.classes_mut("_LoadingItems").next().and_then(|loaded| loaded.class_mut("_AmountSaveData")) {
            ammo.set("_Stock", value);
        }
        done.push(format!("{} x{value}", name_of(item)));
    }
    let mut leaving: Vec<(String, usize)> = Vec::new();
    for (at, to_box) in moves(changes)? {
        let item = item_at(save, at)?.clone();
        let name = name_of(&item);
        let (place, line) = at_ref(at)?;
        if !to_box {
            let count = item.int("_Stock").max(1);
            let left = carry(save, "User00", item, count)?;
            if left == count { bail!("Grace has no free slot for {name}.") }
            if left > 0 { item_at(save, at)?.set("_Stock", left) } else { leaving.push((place.into(), line)) }
            done.push(moved(&name, false, "item box"));
            continue;
        }
        if is_worn(board_mut(save, place)?, line) {
            return worn(&name);
        }
        put_away(save, item)?;
        leaving.push((place.into(), line));
        done.push(moved(&name, true, "item box"));
    }
    for at in list(changes, "remove") {
        let item = item_at(save, at.text())?;
        let (name, part) = (name_of(item), is_fixed(item));
        let (place, line) = at_ref(at.text())?;
        if is_worn(board_mut(save, place)?, line) {
            return worn(&name);
        }
        leaving.push((place.into(), line));
        // The workshop already said it.
        if !part { done.push(format!("{name} removed")) }
    }
    leaving.sort_by_key(|(_, line)| std::cmp::Reverse(*line));
    leaving.dedup();
    for (place, line) in leaving {
        take_away(board_mut(save, &place)?, line);
    }
    for change in list(changes, "add") {
        let (category, row) = wanted(change)?;
        let (count, copies) = (quantity(change)?.max(1), copies(change)?);
        let name = plain(row[1].text());
        let user = match change.key("to").text() { BAG => "User00", CASE => "User01", _ => "" };
        if user.is_empty() {
            for _ in 0..copies {
                put_away(save, new_item(category, row, count, cell(0, 0)))?;
            }
            done.push(added(&name, Some(count), copies) + " to Grace's item box");
            continue;
        }
        let wanted = count * copies;
        let left = carry(save, user, new_item(category, row, 1, cell(0, 0)), wanted)?;
        let who = owner(user);
        if left == wanted { bail!("There is no free room for {name} in {who}'s inventory: take something out first.") }
        done.push(format!("{} to {who}'s inventory{}", added(&name, Some(wanted - left), 1), if left > 0 { format!(" ({left} did not fit)") } else { String::new() }));
    }
    Ok(())
}

// ── The system file ──

/// (panel, title, the class, its list, the fields that are ticked, a note)
type Records = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static str);
const RECORDS: [Records; 5] = [
    ("challenges", "Challenges", CHALLENGES, "AchievementSystemData", &["Completed"], "Each one gives Completion Points. The game gives a trophy when you do the thing yourself: a line ticked here is done for the game, its trophy may not come. For a trophy, use “One step from the trophy” or a run prepared with “A run for the hard trophies”."),
    ("shop", "Bonus shop", SHOP, "ItemData", &["PurchaseUnlocked", "AcquisitionUnlocked"], "Infinite ammo, weapons that do not break, bonus weapons and charms: they wait for you in the shop."),
    ("artworks", "Concept art", BONUSES, "ArtworksSavedata", &["PurchaseUnlocked", "Purchased"], ""),
    ("figures", "Models", BONUSES, "FigureSavedata", &["PurchaseUnlocked", "Purchased"], ""),
    ("modes", "Special content", BONUSES, "BonusContentsSavedata", &["Completed", "Unlocked"], ""),
];

fn best_times(save: &Save) -> Vec<Value> {
    save.find(GAMES).into_iter().flat_map(|class| class.classes("BestTimeBackup")).enumerate().map(|(at, best)| {
        let name = DIFFICULTIES.iter().find(|difficulty| difficulty.1 == best.int("IDHash")).map_or("Other", |difficulty| difficulty.0);
        merge(&entry(at, name, best.int("Time").max(0), 0, LONGEST), json!({ "time": true }))
    }).collect()
}

/// (the code of the challenge, its name, how to do it, how many times the save counts). Found with what each
/// one counts in several saves, and with the codes of kvasszn's ree-save-editor (GPL-3.0).
type Challenge = (&'static str, &'static str, &'static str, i64);
const LMDF: &str = "Leon Must Die Forever: ";
const CHALLENGE_LIST: [Challenge; 61] = [
    ("bo60_00_010", "Remarkable Agent", "finish the story on Insanity", 0),
    ("bo60_00_020", "Resolute Agent", "finish the story on Standard (Classic)", 0),
    ("bo60_00_030", "Rising Agent", "finish the story on Standard (Modern)", 0),
    ("bo60_00_040", "Rookie Agent", "finish the story on Casual", 0),
    ("bo60_00_050", "Never Touch the Stuff", "finish the story without herbs or injectors", 0),
    ("bo60_00_060", "Minimalist", "finish the story without the blood collector", 0),
    ("bo60_00_070", "Speed Demon", "finish the story in less than 4 hours", 0),
    ("bo60_00_080", "Credit Where Credit Is Due", "earn 200,000 credits", 200_000),
    ("bo60_00_090", "Bloodlust", "collect 5,000 microsamples", 5_000),
    ("bo60_00_100", "Model Mania", "view the 44 models", 0),
    ("bo60_00_110", "Curator", "view the 56 pieces of concept art", 0),
    ("bo60_00_120", "Deja Vu", "see the outbreak in Wrenwood", 0),
    ("bo60_00_130", "Descent Into Darkness", "reach the Care Center basement", 0),
    ("bo60_00_140", "It's Been a Long Night", "reach the Care Center courtyard", 0),
    ("bo60_00_150", "A Harsh Reality", "escape the Care Center", 0),
    ("bo60_00_160", "Going Down?", "ride the suspended platform down", 0),
    ("bo60_00_170", "The Hero Returns", "arrive at the R.P.D.", 0),
    ("bo60_00_180", "I Remember That, Too", "defeat the Super Tyrant", 0),
    ("bo60_00_190", "Umbrella's Legacy", "find the ARK", 0),
    ("bo60_00_200", "The Final Mission", "explore the lower levels of the ARK", 0),
    ("bo60_00_210", "Not Today, Buds!", "defeat the 9 Plant 43 seedlings", 0),
    ("bo60_00_220", "Hope and Requiem", "finish the story", 0),
    ("bo60_00_230", "Case Closed", "read the 75 files", 0),
    ("bo60_00_240", "The Power of Blood", "craft with the blood collector", 0),
    ("bo60_00_250", "Blood! More Blood!", "use 300 microsamples", 300),
    ("bo60_00_260", "", "", 0),
    ("bo60_00_270", "Can I Borrow This?", "throw a weapon an enemy dropped", 0),
    ("bo60_00_280", "Out of Sight, Out of Mind", "put an item in the item box", 0),
    ("bo60_00_290", "No Safe Is Safe", "open the 5 safes", 0),
    ("bo60_00_300", "", "", 0),
    ("bo60_00_310", "Order Up!", "defeat the chef", 0),
    ("bo60_00_320", "Deadly Duet", "defeat the two singers", 0),
    ("bo60_00_330", "Grace and Goliath", "defeat Chunk with Grace", 0),
    ("bo60_00_340", "Internal Dispute", "make a zombie attack another one", 0),
    ("bo60_00_350", "", "", 0),
    ("bo60_00_360", "Master Craftsman", "craft every item with Leon", 0),
    ("bo60_00_370", "Bang For Your Buck", "3 enemies with one shot of the Requiem", 0),
    ("bo60_00_380", "Like Mother, Like Daughter", "open a drawer with a lockpick", 0),
    ("bo60_00_390", "Untouchable", "parry an attack", 0),
    ("bo60_00_400", "Seasoned Pro", "defeat 300 enemies", 300),
    ("bo60_00_410", "Chop Chop", "3 hatchet finishers", 3),
    ("bo60_00_420", "Retail Therapy", "buy from a supply box", 0),
    ("bo60_00_430", "Tailor Made", "upgrade a weapon", 0),
    ("bo60_00_440", "Crate Expectations", "open the BSAA containers", 0),
    ("bo60_00_450", "", "", 0),
    ("bo60_00_460", "", "", 0),
    ("bo60_00_470", "", "", 0),
    ("bo60_00_480", "The Hunt Begins", "destroy a Mr. Raccoon", 0),
    ("bo60_00_490", "You Little Rascal!", "destroy the 25 Mr. Raccoons", 0),
    ("bo60_00_500", "The Final Puzzle", "let the sweet pair hear the voice", 0),
    ("bo60_10_050", LMDF, "Ready to Die, fail 3 times", 0),
    ("bo60_10_040", LMDF, "Farewell to Arms, throw a weapon away", 0),
    ("bo60_10_010", LMDF, "Just Say... Yes?, refine 50 enhancers", 0),
    ("bo60_10_090", LMDF, "The Exterminator, 30 golden spiders", 0),
    ("bo60_10_060", LMDF, "Going Door-to-Door, use every glowing door", 0),
    ("bo60_10_080", LMDF, "Same City, Different Tyrant, the Super Tyrant on rank 2", 0),
    ("bo60_10_070", LMDF, "Leon's ARK, the commander on rank 2", 0),
    ("bo60_10_030", LMDF, "Victor Must Die Now, Victor on rank 3", 0),
    ("bo60_10_020", LMDF, "Leon's Limbo, 40 minutes and 110 enemies on rank 3", 0),
    ("bo60_10_000", LMDF, "Leon's Purgatory, Victor without slot expansions on rank 3", 0),
    ("bo60_10_100", LMDF, "Leon's Inferno, 5,000 damage in one hit on rank 3", 0),
];
/// Six of them happen in a run without anything in the save that tells them apart.
const UNSURE: &str = "One of these: Science!, Fatal Dose, The Ol' Fashioned Way, Bring Out the Big Guns, Road Rage, Cat Got Your Tongue?";
/// What these two count must stay at 0 until the end of a run.
const HEALED: &str = "bo60_00_050";
const DRAWN: &str = "bo60_00_060";

fn challenge(hash: i64) -> Option<&'static Challenge> {
    CHALLENGE_LIST.iter().find(|(code, ..)| wide_hash(code) == hash)
}

fn challenge_name(hash: i64) -> String {
    match challenge(hash) {
        Some((_, "", ..)) => UNSURE.into(),
        Some((_, LMDF, how, _)) => format!("{LMDF}{how}"),
        Some((_, name, how, _)) => format!("{name}: {how}"),
        None => format!("Challenge {hash}"),
    }
}

/// What a challenge has counted, in the records or in a run.
fn counted(save: &Save, kind: &str, code: &str) -> Option<i64> {
    let hash = wide_hash(code);
    save.find(kind)?.classes("AchievementProgressData").find(|line| line.int("BonusIDHash") == hash).map(|line| line.int("ProgressCount"))
}

fn count(save: &mut Save, kind: &str, code: &str, value: i64) {
    let hash = wide_hash(code);
    for line in save.find_mut(kind).into_iter().flat_map(|class| class.classes_mut("AchievementProgressData")).filter(|line| line.int("BonusIDHash") == hash) {
        line.set("ProgressCount", value);
    }
}

fn is_done(save: &Save, code: &str) -> bool {
    let hash = wide_hash(code);
    save.find(CHALLENGES).is_some_and(|class| class.classes("AchievementSystemData").any(|line| line.int("BonusIDHash") == hash && line.int("Completed") != 0))
}

/// The challenges that count: one more in the game gives them, and their trophy with them.
fn almost(save: &Save) -> Vec<Value> {
    CHALLENGE_LIST.iter().filter(|(code, .., goal)| *goal > 0 && !is_done(save, code)).filter_map(|(code, name, how, goal)| {
        counted(save, CHALLENGES, code).map(|now| toggle(code, &format!("{name}: {how}"), now >= goal - 1))
    }).collect()
}

fn line_name(id: &str, at: usize, line: &Class) -> String {
    if id == "challenges" { return challenge_name(line.int("BonusIDHash")) }
    format!("{} {}", match id { "shop" => "Bonus", "artworks" => "Artwork", "figures" => "Model", _ => "Content" }, at + 1)
}

fn panels(save: &Save) -> Vec<Value> {
    let mut panels: Vec<Value> = RECORDS.iter().filter_map(|(id, title, kind, list, fields, note)| {
        let lines: Vec<Value> = save.find(kind)?.classes(list).enumerate().map(|(at, line)| toggle(at, &line_name(id, at, line), fields.iter().all(|field| line.int(field) != 0))).collect();
        (!lines.is_empty()).then(|| panel(id, title, lines, note))
    }).collect();
    let close = almost(save);
    if !close.is_empty() { panels.insert(0, panel("almost", "One step from the trophy", close, "The counter goes just below its goal: do it once more in the game, and the game itself gives the challenge and its trophy. Do not tick the same line under Challenges.")) }
    let best = best_times(save);
    if !best.is_empty() { panels.push(panel("best", "Best times", best, "0 when the game was not completed on this difficulty.")) }
    panels
}

fn change_panels(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (id, title, kind, list, fields, _) in RECORDS {
        let (Some(panel), Some(class)) = (panel_changes(changes, id), save.find_mut(kind)) else { continue };
        for (at, value) in panel.as_object().into_iter().flatten() {
            let line = at.parse::<usize>().ok().and_then(|at| class.list_mut(list)?.get_mut(at)?.class_mut()).ok_or_else(|| Error::new(format!("{title} has no line {at}.")))?;
            fields.iter().for_each(|field| line.set(field, on(value).into()));
        }
        done.push(format!("{title} changed"));
    }
    if let Some(panel) = panel_changes(changes, "almost") {
        for (code, name, _, goal) in CHALLENGE_LIST.iter().filter(|(code, .., goal)| *goal > 0 && on(panel.key(code))) {
            count(save, CHALLENGES, code, goal - 1);
            done.push(format!("{name}: {} of {goal}", goal - 1));
        }
    }
    if panel_changes(changes, "fight").is_some_and(|panel| on(panel.key("weak"))) {
        done.push(format!("{} enemies fall at the first hit", weaken(save)));
    }
    if let (Some(panel), Some(class)) = (panel_changes(changes, "best"), save.find_mut(GAMES)) {
        for (at, value) in panel.as_object().into_iter().flatten() {
            let value = clamp(value, 0, LONGEST, "Best time")?;
            if let Some(best) = at.parse::<usize>().ok().and_then(|at| class.list_mut("BestTimeBackup")?.get_mut(at)?.class_mut()) { best.set("Time", if value == 0 { NOTHING } else { value }) }
        }
        done.push("Best times changed".into());
    }
    Ok(())
}

pub fn sheet(slot: &Slot, sheet: &mut Sheet) -> Result<()> {
    let save = &slot.save;
    let numbers = numbers();
    sheet.number(&numbers, save);
    if save.find(CHALLENGES).is_some() {
        sheet.name = "Challenges and bonuses".into();
        sheet.panels = panels(save);
        let left = |ids: &[&str]| -> Map<String, Value> {
            sheet.panels.iter().filter(|panel| ids.contains(&panel["id"].text())).filter_map(|panel| {
                let lines: Map<String, Value> = crate::js::list(&panel["entries"]).iter().filter(|line| line["value"] == 0).map(|line| (line["key"].string(), 1.into())).collect();
                (!lines.is_empty()).then(|| (panel["id"].string(), lines.into()))
            }).collect()
        };
        let close = left(&["almost"]);
        if !close.is_empty() { sheet.presets.push(preset("almost", "One step from the trophies", "trophy", "Credits, microsamples, enemies, finishers: each counter stops just below its goal. Do each thing once more in the game, and the trophy comes.", json!({ "panels": close }))) }
        let (bonuses, all) = (left(&["shop", "artworks", "figures", "modes"]), left(&["challenges"]));
        if !bonuses.is_empty() { sheet.presets.push(preset("bonuses", "Unlock every bonus", "chest", "The whole shop with its outfits (FBI attire of Grace, R.P.D. uniform of Leon), the concept art, the models and the special content.", json!({ "panels": bonuses }))) }
        // The magazines of a slot go back to their size when the game loads them: this is the way the game has.
        let mut fields = Map::new();
        for (key, enough) in [("TotalClears", 1), ("CP", 999_999)] {
            if numbers.iter().find(|number| number.key == key).and_then(|number| (number.read)(save)).is_some_and(|now| now < enough) { fields.insert(key.into(), enough.into()); }
        }
        let shop = left(&["shop"]);
        if !shop.is_empty() || !fields.is_empty() {
            sheet.presets.push(preset("infinite", "Infinite ammo and weapons that do not break", "ammo", "The one of the game itself, for every gun, the Requiem revolver included. Load the save, then Bonuses, Special Content: buy what is not yours yet with the 999,999 CP, and turn it on in the options.", json!({ "fields": fields, "panels": shop })));
        }
        if !all.is_empty() { sheet.presets.push(preset("trophies", "Complete the challenges", "check", "Gives the Completion Points and the rewards. The trophy itself often does not come this way: use “One step from the trophies” for it.", json!({ "panels": all }))) }
        return Ok(());
    }
    let (Some(header), Some(inventory)) = (save.find(HEADER), save.find(INVENTORY)) else { return Ok(()) };
    sheet.name = if header.int("_ControlCharacterKindIdHash") == 524_057_212 { "Leon" } else { "Grace" }.into();
    sheet.about.push(("Play time".into(), hours(played(save).unwrap_or(0))));
    let mut can_store = false;
    let mut carriers = Vec::new();
    let mut arsenal = Vec::new();
    for (number, board) in inventory.classes("_InventoryData").enumerate() {
        let note = owner(&board.text("_UserName"));
        let (place, add) = match board.text("_BoardTypeName").as_str() { "Hand" => (BAG, if note == "Leon" { CASE } else { BAG }), "ItemBox" | "ShareItemBox" => (BOX, BOX), _ => continue };
        can_store |= place == BOX && note == "Grace";
        // The one you play, and the other one as soon as something is there.
        if note == "Grace" && place == BOX || note != "Other" && place == BAG && (note == sheet.name || board.classes("_PanelItems").next().is_some()) { carriers.push(add) }
        arsenal.extend(super::workshop::weapons(board, &format!("{place}{number}")));
        for (line, item) in board.classes("_PanelItems").enumerate() {
            let fixed = item.int("_IsDynamicInternalPanel") != 0;
            sheet.items.push(shown_item(format!("{place}{number}:{line}"), item, note, place, is_worn(board, line), !fixed));
        }
    }
    let mut run = Map::from_iter([("PlayTime".to_string(), 10_800.into()), ("Saves".into(), 1.into()), ("Difficulty".into(), (DIFFICULTIES.len() - 1).into())]);
    for key in ["Healed", "Drawn"] { if numbers.iter().find(|number| number.key == key).and_then(|number| (number.read)(save)).is_some() { run.insert(key.into(), 0.into()); } }
    sheet.presets.push(preset("trophies", "A run for the hard trophies", "trophy", "Insanity, three hours, no herb, no injector, no blood collector: use it on a save just before the end, then finish the story without healing. The game gives Remarkable, Resolute, Rising and Rookie Agent, Speed Demon, Never Touch the Stuff and Minimalist.", json!({ "fields": run })));
    sheet.usual_presets(&numbers);
    // What the game keeps: a full magazine, a knife as new, 99 in a stack.
    sheet.presets.retain(|preset| !["ammo", "stacks"].contains(&preset["id"].text()));
    let (mut full, mut stacks) = (Map::new(), Map::new());
    for item in &sheet.items {
        let now = item["quantity"].as_i64().unwrap_or(0);
        if item["gun"] == true {
            let room = item["size"].as_i64().unwrap_or(0);
            if now < room { full.insert(item["ref"].string(), room.into()); }
        } else if item["stack"] == true {
            let most = if item["place"] == BOX { SAFE } else { item["max"].as_i64().unwrap_or(1) };
            if now < most { stacks.insert(item["ref"].string(), most.into()); }
        }
    }
    if !full.is_empty() { sheet.presets.push(preset("ammo", "Full magazines, knives as new", "ammo", "The game brings a magazine back to its size when it loads. For ammo that never ends, open the save \"Records of the game\" and use \"Infinite ammo and weapons that do not break\".", json!({ "quantities": full }))) }
    if !stacks.is_empty() { sheet.presets.push(preset("stacks", "Fill every stack", "bag", "What the game keeps: 99 of each in the item box, a full stack of each in the pockets.", json!({ "quantities": stacks }))) }
    if can_store {
        let add: Vec<Value> = crate::js::list(&table().0["Ammo"]).iter().filter(|row| wide_hash(row[0].text()) != i64::from(WEAR)).map(|row| json!({ "id": row[0], "name": row[1], "category": "Ammo", "quantity": SAFE, "copies": RESERVE })).collect();
        sheet.presets.push(preset("reserve", "Ammunition for the whole game", "chest", "Five stacks of 99 of each ammunition in Grace's item box, the 12.7x55mm of the Requiem included.", json!({ "add": add })));
    }
    let strong = enemies(save).filter(|points| points.int("_CurrentHP") > 1).count();
    let known = enemies(save).count();
    if known > 0 {
        sheet.panels.push(panel("fight", "Enemies", vec![toggle("weak", &format!("One hit is enough for the {known} enemies of this save, the bosses there included"), strong == 0)], "Only the ones the save has already placed: the enemies of an area you have not opened yet come with their own health. Use it again on a later save."));
    }
    if strong > 0 { sheet.presets.push(preset("weak", "One hit kills", "sword", "For the enemies this save has already placed. The game also stops making the next ones stronger.", json!({ "panels": { "fight": { "weak": 1 } } }))) }
    let categories = table().categories();
    let names = [(BAG, "Grace's inventory"), (CASE, "Leon's case"), (BOX, "Item box")];
    let add_places: Vec<Value> = (if sheet.name == "Leon" { [CASE, BAG, BOX] } else { [BAG, CASE, BOX] }).iter().filter(|place| carriers.contains(place))
        .filter_map(|place| names.iter().find(|(id, _)| id == place)).map(|(id, name)| json!([id, name])).collect();
    let can_add: Vec<&str> = if !add_places.is_empty() { categories.iter().filter(|category| **category != "Body armor").copied().collect() } else { Vec::new() };
    // Every part that was seen on its weapon, at its last level.
    let best: Map<String, Value> = arsenal.iter().filter_map(|gun| {
        let parts: Map<String, Value> = crate::js::list(&gun["sockets"]).iter().filter(|socket| socket["place"] != "N").filter_map(|socket| {
            let wanted = if socket["now"].is_object() { socket["now"]["code"].clone() } else { crate::js::list(&socket["parts"]).iter().find(|part| part["seen"] == true)?["code"].clone() };
            (socket["now"]["level"] != socket["levels"]).then(|| (socket["id"].string(), json!({ "code": wanted, "level": socket["levels"] })))
        }).collect();
        (!parts.is_empty()).then(|| (gun["ref"].string(), parts.into()))
    }).collect();
    if !best.is_empty() { sheet.presets.push(preset("workshop", "Every weapon at its best", "pistol", "The parts seen on each weapon in real saves, at ★. The others are in the Workshop.", json!({ "workshop": best }))) }
    sheet.more = json!({ "workshop": arsenal, "canAdd": can_add, "separateCopies": ["Weapons", "Key items", PARTS, "Body armor"], "addPlaces": add_places, "addNote": "Any quantity is cut into stacks the game keeps, in the free slots of the inventory. In the item box, 99 stay together: the game can lose a stack of 999.", "quantityHint": SAFE,
        "places": [place(BAG, "Inventories", 0), place(BOX, "Item box", 0)], "groups": GROUPS });
    Ok(())
}

pub fn edit(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    edit_numbers(&numbers(), save, changes, done)?;
    change_panels(save, changes, done)?;
    let leaving = super::workshop::edit(save, changes, done)?;
    if !leaving.is_empty() {
        let mut changes = changes.clone();
        let removed: Vec<Value> = list(&changes, "remove").iter().cloned().chain(leaving).collect();
        changes["remove"] = removed.into();
        change_items(save, &changes, done)?;
    } else if touches(changes, &ITEM_CHANGES) {
        change_items(save, changes, done)?;
    }
    Ok(())
}

pub fn catalog() -> Value {
    catalog_of(table(), &[], |_, row| offer(row[0].clone(), &plain(row[1].text()), 0, false))
}
