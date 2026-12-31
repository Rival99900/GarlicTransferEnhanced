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

fn numbers() -> [Number; 9] {
    [
        Number { key: "HP1", label: "Grace's health", group: "Health", highest: HEALTHIEST, kind: Kind::Health, note: "800 at the start, 1200 with every Steroid.", read: |save| healths(save, false).map(|points| points.int("_CurrentHP")).max(), write: |save, value| set_health(save, false, value) },
        Number { key: "HP2", label: "Leon's health", group: "Health", highest: HEALTHIEST, kind: Kind::Health, note: "1200 is the normal maximum.", read: |save| healths(save, true).map(|points| points.int("_CurrentHP")).max(), write: |save, value| set_health(save, true, value) },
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
        number!("CP", "Completion Points (CP)", "Bonus shop", QUANTITY_MAX, "To buy the bonuses of the main menu.", CHALLENGES, "ClearPoint"),
        number!("TotalClears", "Times completed", "Bonus shop", 99_999, "", GAMES, "TotalClearCount"),
    ]
}

// ── Items ──

struct Known { category: &'static str, row: &'static Value }

fn known(hash: i64) -> Option<Known> {
    static HASHES: OnceLock<std::collections::HashMap<i64, (&'static str, &'static Value)>> = OnceLock::new();
    let found = HASHES.get_or_init(|| table().rows().flat_map(|(category, rows)| rows.iter().map(move |row| (wide_hash(row[0].text()), (category, row)))).collect()).get(&hash)?;
    Some(Known { category: found.0, row: found.1 })
}

fn plain(name: &str) -> String {
    // The game writes a star in another font: "High-Capacity Mag. <FONT 4>★</FONT> (1)".
    let mut out = String::new();
    let mut inside = false;
    for letter in name.chars() {
        match letter { '<' => inside = true, '>' => inside = false, letter if !inside => out.push(letter), _ => {} }
    }
    out
}

fn name_of(item: &Class) -> String {
    let hash = item.int("_ItemIDHash");
    known(hash).map_or_else(|| format!("Item {hash}"), |known| plain(known.row[1].text()))
}

fn owner(user: &str) -> &'static str {
    match user { "User00" => "Grace", "User01" => "Leon", _ => "Other" }
}

fn rounds(item: &Class) -> Option<&Class> {
    item.classes("_LoadingItems").next()?.class("_AmountSaveData")
}

fn is_worn(board: &Class, line: usize) -> bool {
    board.text("_BoardTypeName") == "Hand" && board.classes("_Equips").any(|slot| slot.int("_ItemIndex") == line as i64)
}

fn shown_item(at: String, item: &Class, note: &str, place: &str, worn: bool, loose: bool) -> Value {
    let known = known(item.int("_ItemIDHash"));
    let category = known.as_ref().map_or("Key items", |known| known.category);
    let ammo = rounds(item);
    let knife = ammo.is_some_and(|ammo| ammo.int("_ItemIDHash") == i64::from(WEAR));
    let stock = !matches!(category, "Key items" | "Weapon parts and charms" | "Weapons" | "Body armor");
    json!({ "ref": at, "name": name_of(item), "category": category, "quantity": ammo.map_or_else(|| item.int("_Stock"), |ammo| ammo.int("_Stock")), "max": if ammo.is_some() { QUANTITY_MAX } else { STACK_MAX.max(item.int("_Stock")) }, "editable": true,
        "removable": !worn && loose, "movable": !worn && loose && place == BAG && note == "Grace", "replaceable": loose, "place": place, "worn": worn, "note": if worn { format!("{note}, equipped") } else { note.into() },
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

fn cell(y: i32) -> Data {
    Data::Raw(0x10, [0_i32.to_le_bytes(), y.to_le_bytes()].concat())
}

/// "bag1:4" is a line of the inventory number 1.
fn board_mut<'a>(save: &'a mut Save, place: &str) -> Result<&'a mut Class> {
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
    let row = |item: &Class| match item.get("_Position") { Some(Data::Raw(_, bytes)) if bytes.len() == 8 => i32::from_le_bytes(bytes[4..].try_into().unwrap()), _ => 0 };
    let next = items.iter().filter_map(Data::class).map(|item| row(item) + 1).max().unwrap_or(0);
    let order = items.iter().filter_map(Data::class).map(|item| item.int("_StoreOrder") + 1).max().unwrap_or(0);
    if let Some(position) = item.get_mut("_Position") { *position = cell(next) }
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
            bail!("This weapon has custom parts: take them off in the game before you replace it.");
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
        let mut new = new_item(category, row, item.int("_Stock").max(1), item.get("_Position").cloned().unwrap_or_else(|| cell(0)));
        new.set("_StoreOrder", item.int("_StoreOrder"));
        if let (Some(turned), Some(now)) = (new.get_mut("_RotateTypeName"), item.get("_RotateTypeName")) { *turned = now.clone() }
        *item = new;
        done.push(replaced(&old, &plain(row[1].text())));
    }
    for (at, value) in each(changes, "quantities") {
        let item = item_at(save, at)?;
        let value = clamp(value, 0, if rounds(item).is_none() { STACK_MAX.max(item.int("_Stock")) } else { QUANTITY_MAX }, "Quantity")?;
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
            bail!("Take {name} out of the item box in the game.");
        }
        if is_worn(board_mut(save, place)?, line) {
            return worn(&name);
        }
        put_away(save, item)?;
        leaving.push((place.into(), line));
        done.push(moved(&name, true, "item box"));
    }
    for at in list(changes, "remove") {
        let name = name_of(item_at(save, at.text())?);
        let (place, line) = at_ref(at.text())?;
        if is_worn(board_mut(save, place)?, line) {
            return worn(&name);
        }
        leaving.push((place.into(), line));
        done.push(format!("{name} removed"));
    }
    leaving.sort_by_key(|(_, line)| std::cmp::Reverse(*line));
    leaving.dedup();
    for (place, line) in leaving {
        take_away(board_mut(save, &place)?, line);
    }
    for change in list(changes, "add") {
        let (category, row) = wanted(change)?;
        let (count, copies) = (quantity(change)?.max(1), copies(change)?);
        for _ in 0..copies {
            put_away(save, new_item(category, row, count, cell(0)))?;
        }
        done.push(added(&plain(row[1].text()), Some(count), copies) + " to Grace's item box");
    }
    Ok(())
}

// ── The system file ──

/// (panel, title, the class, its list, the fields that are ticked, a note)
type Records = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static str);
const RECORDS: [Records; 5] = [
    ("challenges", "Challenges", CHALLENGES, "AchievementSystemData", &["Completed"], "Each one gives Completion Points and is also a trophy, except the new ones. The save only names a few."),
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

/// The challenges known by what they count (300 enemies, 75 files...): (line, name)
const KNOWN: [(usize, &str); 7] = [
    (18, "Credit Where Credit Is Due: earn 200,000 credits"), (19, "Bloodlust: collect 5,000 microsamples"), (20, "Model Mania: view the 44 models"), (21, "Curator: view the 56 pieces of concept art"),
    (33, "Case Closed: read the 75 files"), (58, "Seasoned Pro: defeat 300 enemies"), (59, "You Little Rascal!: destroy the 25 Mr. Raccoons"),
];
/// What the updates added comes first.
const ADDED_LATER: usize = 11;

fn line_name(id: &str, at: usize) -> String {
    match id {
        "challenges" if at < ADDED_LATER => format!("New challenge {} (added by an update)", at + 1),
        "challenges" => KNOWN.iter().find(|(line, _)| *line == at).map_or_else(|| format!("Challenge {}", at + 1 - ADDED_LATER), |(_, name)| name.to_string()),
        _ => format!("{} {}", match id { "shop" => "Bonus", "artworks" => "Artwork", "figures" => "Model", _ => "Content" }, at + 1),
    }
}

fn panels(save: &Save) -> Vec<Value> {
    let mut panels: Vec<Value> = RECORDS.iter().filter_map(|(id, title, kind, list, fields, note)| {
        let lines: Vec<Value> = save.find(kind)?.classes(list).enumerate().map(|(at, line)| toggle(at, &line_name(id, at), fields.iter().all(|field| line.int(field) != 0))).collect();
        (!lines.is_empty()).then(|| panel(id, title, lines, note))
    }).collect();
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
        if !all.is_empty() { sheet.presets.push(preset("trophies", "Trophies: complete the challenges", "trophy", "Each challenge is a trophy: open the list to choose them one by one.", json!({ "panels": all }))) }
        return Ok(());
    }
    let (Some(header), Some(inventory)) = (save.find(HEADER), save.find(INVENTORY)) else { return Ok(()) };
    sheet.name = if header.int("_ControlCharacterKindIdHash") == 524_057_212 { "Leon" } else { "Grace" }.into();
    sheet.about.push(("Play time".into(), hours(played(save).unwrap_or(0))));
    let mut can_store = false;
    for (number, board) in inventory.classes("_InventoryData").enumerate() {
        let place = match board.text("_BoardTypeName").as_str() { "Hand" => BAG, "ItemBox" | "ShareItemBox" => BOX, _ => continue };
        let note = owner(&board.text("_UserName"));
        can_store |= place == BOX && note == "Grace";
        for (line, item) in board.classes("_PanelItems").enumerate() {
            let fixed = item.int("_IsDynamicInternalPanel") != 0;
            sheet.items.push(shown_item(format!("{place}{number}:{line}"), item, note, place, is_worn(board, line), !fixed));
        }
    }
    sheet.presets.push(preset("trophies", "Trophies: a perfect run", "trophy", "Three hours and one save.", json!({ "fields": { "PlayTime": 10_800, "Saves": 1 } })));
    sheet.usual_presets(&numbers);
    // What the game keeps: a full magazine, a knife as new, 99 in a stack.
    sheet.presets.retain(|preset| !["ammo", "stacks"].contains(&preset["id"].text()));
    let (mut full, mut stacks) = (Map::new(), Map::new());
    for item in &sheet.items {
        let now = item["quantity"].as_i64().unwrap_or(0);
        if item["gun"] == true {
            let room = item["size"].as_i64().unwrap_or(0);
            if now < room { full.insert(item["ref"].string(), room.into()); }
        } else if item["stack"] == true && now < SAFE { stacks.insert(item["ref"].string(), SAFE.into()); }
    }
    if !full.is_empty() { sheet.presets.push(preset("ammo", "Full magazines, knives as new", "ammo", "The game brings a magazine back to its size when it loads. For ammo that never ends, open the save \"Records of the game\" and use \"Infinite ammo and weapons that do not break\".", json!({ "quantities": full }))) }
    if !stacks.is_empty() { sheet.presets.push(preset("stacks", "Fill every stack", "bag", "99 of each: the game loses a stack of 999.", json!({ "quantities": stacks }))) }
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
    let can_add: Vec<&str> = if can_store { categories.iter().filter(|category| **category != "Body armor").copied().collect() } else { Vec::new() };
    sheet.more = json!({ "canAdd": can_add, "separateCopies": ["Weapons", "Key items", PARTS, "Body armor"], "addTo": BOX, "addNote": "New items go in Grace's item box. Keep 99 in a stack and add several stacks: the game can lose a stack of 999.", "quantityHint": SAFE,
        "places": [place(BAG, "Inventories", 0), place(BOX, "Item box", 0)], "groups": GROUPS });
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
    catalog_of(table(), &[], |_, row| offer(row[0].clone(), &plain(row[1].text()), 0, false))
}
