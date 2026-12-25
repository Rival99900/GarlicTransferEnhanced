//! Resident Evil 5 (savedata.bin): one profile, with the item box and the
//! treasures.
//!
//! The PC format was described by shinneider's editor (MIT), RE5CabbyCodes
//! (SirCabby) and UniversalSaveEditor (DanCarrillo11); the checksum of the PS4 by
//! hzhreal. The PS4 file is not mixed, and its numbers are 0x30 bytes further.
use super::*;
use std::sync::OnceLock;

pub const FILE: &str = "savedata.bin";
const SIZE: usize = 0x52D8;
/// The first bytes of the profile, which say the version of the game.
const VERSION: [u8; 8] = [0x00, 0x21, 0x11, 0x08, 0xC0, 0x4B, 0, 0];
const VERSION_AT: usize = 0x28;
const SUM: usize = 0x30;
const FROM: usize = 0x38;

/// The item box: the item, how many, then one byte for each upgrade.
const CHEST: usize = 0x387C;
const CHEST_LINES: usize = 54;
const LINE: usize = 12;
const TREASURES: usize = 0x3B04;
/// What each of them carries: 24 lines, and the first nine are the places.
const CASES: usize = 0x3DB8;
const CASE: usize = 0x480;
const PLACE: usize = 0x30;
/// The upgrades of a carried weapon, in the order of the box.
const CARRIED_LEVELS: [usize; 7] = [0, 2, 3, 5, 6, 7, 8];
const NAMES: [&str; 2] = ["Chris", "Sheva"];
const UPGRADES: [&str; 7] = ["Firepower", "Reload speed", "Capacity", "Critical", "Piercing", "Attack range", "Scope"];
const OFFERED: [&str; 6] = ["Weapons", "Throwables", "Ammo", "Healing", "Vests", "Treasures"];
const CHAPTERS: [&str; 16] = ["1-1", "1-2", "2-1", "2-2", "2-3", "3-1", "3-2", "3-3", "4-1", "4-2", "5-1", "5-2", "5-3", "6-1", "6-2", "6-3"];
const DIFFICULTIES: [&str; 4] = ["Amateur", "Normal", "Veteran", "Professional"];
const RANKS: [&str; 5] = ["Not finished", "S", "A", "B", "C"];
/// Finished, the time in milliseconds, the rank.
const RECORDS: usize = 0x9BC;
const FINISHED: usize = 0x1EC;
/// The time of a chapter that was never played: half an hour.
const USUAL_TIME: i64 = 1_800_000;

const NUMBERS: [Number; 3] = [
    stat("Gold", "Gold", "Money", 0x1C4, Size::Word, 99_999_999, ""),
    stat("Points", "Exchange points", "Money", 0x1C8, Size::Word, 9_999_999, "For the bonus features: infinite ammo, costumes, figures."),
    stat("PlayTime", "Play time", "Game", 0x1BC, Size::Time, 0, ""),
];

const PANELS: [Bits; 6] = [
    Bits { id: "ammo", title: "Infinite ammo", note: "Turn it on in the special settings of the game. The weapon has to be yours.", at: 0x160, names: &["M92F", "H&K P8", "SIG P226", "M93R", "Ithaca M37", "Jail Breaker", "M3", "Hydra", "VZ61", "AK-74", "H&K MP5", "SIG 556", "S75", "Dragunov SVD", "H&K PSG-1", "S&W M29", "L. Hawk", "S&W M500", "Rocket launcher"] },
    Bits { id: "chris", title: "Costumes of Chris", note: "The last ones need their downloadable content, included in the PS4 game.", at: 0x154, names: &["BSAA", "Safari", "S.T.A.R.S.", "Warrior", "Heavy Metal"] },
    Bits { id: "sheva", title: "Costumes of Sheva", note: "The last ones need their downloadable content, included in the PS4 game.", at: 0x158, names: &["BSAA", "Clubbin'", "Tribal", "Business", "Fairy Tale"] },
    Bits { id: "filters", title: "Screen filters", note: "", at: 0x15C, names: &["Default", "Classic Horror", "Retro", "Noise"] },
    Bits { id: "figures", title: "Figures", note: "", at: 0x168, names: &["Chris (BSAA)", "Sheva (BSAA)", "Josh", "Jill (Brainwashed)", "Wesker", "Excella", "Irving", "Spencer", "DeChant", "Dave", "Kirk", "Reynard", "Majini (Town A)", "Majini (Town B)", "Majini (Town C)", "Majini (Town D)",
        "Majini (Cephalo)", "Majini (Agitator)", "Majini (Wetlands A)", "Majini (Wetlands B)", "Majini (Wetlands C)", "Giant Majini", "Majini (Base A)", "Majini (Base B)", "Majini (Duvalia)", "Reaper", "Big Man Majini", "Executioner Majini", "Chainsaw Majini", "Gatling Gun Majini", "Motorcycle Majini", "Uroboros",
        "Licker β", "Kipepeo", "Bui Kichwa", "Adjule", "Crocodile", "Uroboros Aheri", "U-8", "Popokarimu", "Ndesu", "Irving (Transformed)", "Chris (Rare)", "Sheva (Rare)", "Jill (Rare)", "Figure 46"] },
    Bits { id: "files", title: "Library", note: "", at: 0x164, names: &["History of Resident Evil", "BSAA", "Majini", "Chris Redfield", "Sheva Alomar", "Ricardo Irving", "Ndipaya Tribe", "U-8", "Tricell", "Jill Valentine", "Excella Gionne", "Albert Wesker"] },
];
/// (key, name, place, how many bits, note): groups we have no name for each line of.
const GROUPS: [(&str, &str, usize, usize, &str); 3] = [
    ("shop", "Every weapon on sale", 0x178, 33, "The shop sells them from the first chapter."),
    ("cutscenes", "Every cutscene in the viewer", 0x170, 53, ""),
    ("emblems", "The 30 BSAA emblems", 0x1FC, 30, "Found by comparing saves: tell us if the game does not count them."),
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil-classics/re5.json")))
}

fn sum(data: &[u8]) -> Result<u32> {
    (FROM..SIZE).step_by(4).try_fold(0u32, |sum, at| Ok(sum.wrapping_add(data.u32(at)?)))
}

fn check(data: &[u8]) -> Result<()> {
    if data.len() < SIZE || data[VERSION_AT..VERSION_AT + 8] != VERSION { bail!("This is not a save of Resident Evil 5 (PS4).") }
    if data.u32(SUM)? != sum(data)? { bail!("The checksum of this save is wrong: it is damaged, or it was changed by another tool.") }
    Ok(())
}

fn upgradable(id: u32) -> Option<Vec<i64>> {
    limits(row_of(table(), id)?.1, 3)
}

/// The rounds a weapon holds at its level.
fn capacity(id: u32, level: i64) -> Option<i64> {
    let steps = crate::js::list(&row_of(table(), id)?.1[4]);
    steps.get(level.max(0) as usize).or(steps.last()).and_then(Value::as_i64)
}

/// The place of the number, of the count and of each upgrade of an item.
struct Place { id: usize, count: usize, levels: [usize; 7] }

fn place_at(at: &str) -> Result<Place> {
    let (kind, line) = at_ref(at)?;
    let carried = |person: usize| {
        let base = CASES + person * CASE + line * PLACE;
        Place { id: base, count: base + 4, levels: CARRIED_LEVELS.map(|level| base + 0x1C + level) }
    };
    Ok(match kind {
        "box" if line < CHEST_LINES => { let base = CHEST + line * LINE; Place { id: base, count: base + 2, levels: std::array::from_fn(|level| base + 4 + level) } }
        "chris" if line < 9 => carried(0),
        "sheva" if line < 9 => carried(1),
        _ => return gone(),
    })
}

fn levels(data: &[u8], place: &Place) -> Result<Vec<i64>> {
    place.levels.iter().map(|at| Ok(i64::from(data.byte(*at)?))).collect()
}

fn items(data: &[u8]) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    let refs = (0..9).flat_map(|line| [("chris", line), ("sheva", line)]).chain((0..CHEST_LINES).map(|line| ("box", line)));
    for (kind, line) in refs {
        let at = format!("{kind}:{line}");
        let place = place_at(&at)?;
        let id = u32::from(data.u16(place.id)?);
        // 0x100 is an empty hand.
        if id == 0 || id == 0x100 { continue }
        let count = i64::from(data.u16(place.count)?);
        let category = row_of(table(), id).map_or("Other", |(category, _)| category);
        let carried = kind != "box";
        let gun = category == "Weapons" && !matches!(id, 0x10D | 0x10F | 0x115 | 0x122);
        let mut item = json!({ "ref": at, "id": id, "name": name_of(table(), id), "category": category, "quantity": count, "max": PLENTY.max(count), "editable": gun || matches!(category, "Ammo") || category == "Throwables" && !carried, "gun": gun,
            "stack": matches!(category, "Ammo" | "Throwables"), "quantityLabel": if gun { "Rounds loaded" } else { "Quantity" }, "place": if carried { BAG } else { BOX }, "removable": !carried && category != "Other", "replaceable": !carried && category != "Other", "movable": false, "worn": carried,
            "note": match kind { "chris" => "Carried by Chris", "sheva" => "Carried by Sheva", _ => "" } });
        if let Some(limits) = upgradable(id) {
            item["level"] = common_level(&levels(data, &place)?, &limits).into();
            item["levelMax"] = limits.iter().copied().max().unwrap_or(0).into();
        }
        found.push(item);
    }
    for line in 0..CHEST_LINES {
        let at = TREASURES + line * 4;
        let (id, count) = (u32::from(data.u16(at)?), i64::from(data.u16(at + 2)?));
        // A line without any left only says that the treasure was found once.
        if id == 0 || count == 0 { continue }
        found.push(json!({ "ref": format!("treasure:{line}"), "id": id, "name": name_of(table(), id), "category": "Treasures", "quantity": count, "max": PLENTY.max(count), "editable": true, "stack": true, "place": BOX, "removable": true, "replaceable": false, "movable": false }));
    }
    Ok(found)
}

fn group_on(data: &[u8], at: usize, bits: usize) -> Result<bool> {
    (0..bits).try_fold(true, |all, bit| Ok(all && data.byte(at + bit / 8)? >> (bit % 8) & 1 == 1))
}

fn panels(data: &[u8]) -> Result<Vec<Value>> {
    let mut found = vec![panel("extras", "Shop and extras", GROUPS.iter().map(|(key, label, at, bits, note)| { let line = toggle(key, label, group_on(data, *at, *bits)?); Ok(if note.is_empty() { line } else { noted(line, note) }) }).collect::<Result<_>>()?, "")];
    for bits in &PANELS { found.push(bits.show(data)?) }
    for (difficulty, name) in DIFFICULTIES.iter().enumerate() {
        let entries = CHAPTERS.iter().enumerate().map(|(chapter, label)| {
            let at = RECORDS + (difficulty * CHAPTERS.len() + chapter) * LINE;
            let rank = if data.u32(at)? == 0 { Some(0) } else { Some(data.u32(at + 8)? as usize + 1).filter(|rank| *rank < RANKS.len()) };
            Ok(choice(chapter, &format!("Chapter {label}"), rank, &RANKS))
        }).collect::<Result<_>>()?;
        found.push(panel(&format!("ranks{difficulty}"), &format!("Ranks, {name}"), entries, "A chapter you mark as finished can be chosen from the menu."));
    }
    Ok(found)
}

/// The upgrades of each weapon of the box, one by one.
fn upgrades_panel(data: &[u8], items: &[Value]) -> Result<Option<Value>> {
    let mut entries = Vec::new();
    for item in items {
        let Some(limits) = upgradable(item["id"].as_u64().unwrap_or(0) as u32) else { continue };
        let at = item["ref"].text();
        for (upgrade, (now, most)) in levels(data, &place_at(at)?)?.into_iter().zip(limits).enumerate().filter(|(_, (_, most))| *most > 0) {
            entries.push(entry(format!("{at}:{upgrade}"), &format!("{}: {}", item["name"].text(), UPGRADES[upgrade]), now, 0, most.max(now)));
        }
    }
    Ok((!entries.is_empty()).then(|| panel("upgrades", "Weapon upgrades", entries, "0 is the weapon as the shop sells it.")))
}

fn presets(fields: &[Value], items: &[Value], panels: &[Value]) -> Vec<Value> {
    let mut found = Vec::new();
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64()).unwrap_or(0);
    if value("Gold") < 99_999_999 || value("Points") < 9_999_999 { found.push(preset("money", "All the gold and points", "soul", "99,999,999 gold and 9,999,999 exchange points.", json!({ "fields": { "Gold": 99_999_999, "Points": 9_999_999 } }))) }
    found.extend(tick_all("ammo", "Infinite ammo for every weapon", "ammo", "The bonus feature of the game: turn it on in the special settings.", panels, &["ammo"]));
    let stacks = values(items, |item| item["stack"] == true && item["category"] != "Treasures" && item["place"] == BOX, |_| PLENTY);
    if !stacks.is_empty() { found.push(preset("stacks", "Fill every stack", "bag", "999 of each ammunition and grenade of the box.", json!({ "quantities": stacks }))) }
    found.extend(upgrades_preset(items, "Trophy: Take It to the Max. Every upgrade of the weapons you own."));
    let missing = |wanted: &[&str]| -> Vec<Value> {
        table().rows().filter(|(category, _)| wanted.contains(category)).flat_map(|(category, rows)| rows.iter().map(move |row| (category, row))).filter(|(_, row)| !items.iter().any(|item| item["id"] == row[0]))
            .map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "copies": 1, "quantity": row[2].as_i64().unwrap_or(1) })).collect()
    };
    let free = CHEST_LINES - items.iter().filter(|item| item["ref"].text().starts_with("box:")).count();
    let weapons = missing(&["Weapons"]);
    if !weapons.is_empty() && weapons.len() <= free { found.push(preset("trophy-weapons", "Trophy: every weapon", "trophy", "Stockpile. The ones you do not have, in the item box.", json!({ "add": weapons }))) }
    let treasures = missing(&["Treasures"]);
    if !treasures.is_empty() { found.push(preset("trophy-treasures", "Trophy: every treasure", "trophy", "Fortune Hunter. One of each of the 50 treasures.", json!({ "add": treasures }))) }
    found.extend(tick_all("trophy-figures", "Trophy: every figure", "trophy", "They're ACTION Figures!", panels, &["figures"]));
    found.extend(tick_all("costumes", "Costumes, filters and library", "star", "Everything the bonus features sell.", panels, &["chris", "sheva", "filters", "files"]));
    found.extend(tick_all("extras", "Shop, cutscenes and emblems", "star", "Every weapon on sale, every cutscene, and the 30 emblems.", panels, &["extras"]));
    let ranks: Map<String, Value> = panels.iter().filter(|panel| panel["id"].text().starts_with("ranks")).filter_map(|panel| {
        let left: Map<String, Value> = crate::js::list(&panel["entries"]).iter().filter(|entry| entry["value"] != 1).map(|entry| (entry["key"].string(), 1.into())).collect();
        (!left.is_empty()).then(|| (panel["id"].string(), left.into()))
    }).collect();
    if !ranks.is_empty() { found.push(preset("ranks", "S rank everywhere", "level", "Every chapter finished with an S, in each difficulty.", json!({ "panels": ranks }))) }
    found
}

fn sheet(data: &[u8]) -> Result<Value> {
    check(data)?;
    let (fields, items, mut panels) = (show_all(&NUMBERS, data, 0)?, items(data)?, panels(data)?);
    let presets = presets(&fields, &items, &panels);
    if let Some(upgrades) = upgrades_panel(data, &items)? { panels.insert(0, upgrades) }
    Ok(json!({ "id": "0", "file": FILE, "name": NAMES.join(" and "), "place": "Profile", "fields": fields, "inventory": items, "canAdd": OFFERED, "separateCopies": ["Weapons", "Healing", "Vests"], "panels": panels, "panelsName": "Bonuses and ranks",
        "places": [place(BAG, "Carried", 0), place(BOX, "Item box", 0)], "addTo": BOX, "addNote": "New items go in the item box: take them in Item Management, before a chapter.", "groups": [OFFERED.split_last().unwrap().1], "presets": presets, "warnings": [], "about": [["Item box", &format!("{} lines", CHEST_LINES)]] }))
}

pub fn inspect(path: &Path) -> Result {
    Ok(json!({ "editor": "resident-evil-5", "characters": [sheet(&files::read(&save_file(path, FILE)?)?)?] }))
}

pub fn catalog() -> Value {
    Value::Object(OFFERED.iter().map(|category| ((*category).into(), crate::js::list(&table().0[*category]).iter().map(|row| offer(row[0].clone(), row[1].text(), limits(row, 3).and_then(|limits| limits.into_iter().max()).unwrap_or(0) as u32, false)).collect())).collect())
}

fn set_levels(data: &mut [u8], place: &Place, id: u32, level: i64) -> Result<()> {
    let Some(limits) = upgradable(id) else { return Ok(()) };
    for (at, most) in place.levels.iter().zip(limits) { data.set(*at, &[level.min(most) as u8])? }
    // A larger magazine comes full, like in the shop.
    if let Some(rounds) = capacity(id, i64::from(data.byte(place.levels[2])?)) {
        if i64::from(data.u16(place.count)?) < rounds { data.put16(place.count, rounds)? }
    }
    Ok(())
}

fn new_line(data: &mut [u8], at: usize, id: u32, count: i64, level: i64) -> Result<()> {
    data.set(at, &[0; LINE])?;
    data.put16(at, id.into())?;
    data.put16(at + 2, count)?;
    let line = (at - CHEST) / LINE;
    set_levels(data, &place_at(&format!("box:{line}"))?, id, level)
}

fn add_treasure(data: &mut [u8], id: u32, count: i64) -> Result<()> {
    let lines: Vec<usize> = (0..CHEST_LINES).map(|line| TREASURES + line * 4).collect();
    let find = |wanted: u32| lines.iter().copied().find(|at| data.u16(*at).is_ok_and(|id| u32::from(id) == wanted));
    let at = find(id).or_else(|| find(0)).ok_or_else(|| Error::new("There is no room for another treasure."))?;
    let held = if u32::from(data.u16(at)?) == id { i64::from(data.u16(at + 2)?) } else { 0 };
    data.put16(at, id.into())?;
    data.put16(at + 2, (held + count).min(PLENTY.max(held)))
}

fn change_items(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let shown = items(data)?;
    let item = |at: &str| shown.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    let treasure = |at: &str| at.strip_prefix("treasure:").and_then(|line| line.parse::<usize>().ok()).map(|line| TREASURES + line * 4);
    for (at, change) in each(changes, "replace") {
        let was = item(at)?;
        if was["replaceable"] != true { bail!("{} cannot be replaced.", was["name"].text()) }
        let (id, category, row) = wanted(table(), &OFFERED, change)?;
        if category == "Treasures" { bail!("A treasure does not go in the item box.") }
        new_line(data, CHEST + at_ref(at)?.1 * LINE, id, row[2].as_i64().unwrap_or(1), clamp_or(change.key("level"), 0, 0, 13, "Upgrade")?)?;
        done.push(replaced(was["name"].text(), row[1].text()));
    }
    for (at, level) in each(changes, "levels") {
        let was = item(at)?;
        let level = clamp(level, 0, was["levelMax"].as_i64().unwrap_or(0), "Upgrade")?;
        set_levels(data, &place_at(at)?, was["id"].as_u64().unwrap_or(0) as u32, level)?;
        done.push(upgraded(was["name"].text(), level as u32, ""));
    }
    for (key, value) in each(changes.key("panels"), "upgrades") {
        let (at, upgrade) = key.rsplit_once(':').and_then(|(at, upgrade)| Some((at, upgrade.parse::<usize>().ok().filter(|upgrade| *upgrade < 7)?))).ok_or_else(|| Error::new("Unknown upgrade."))?;
        let (was, place) = (item(at)?, place_at(at)?);
        let most = upgradable(was["id"].as_u64().unwrap_or(0) as u32).map_or(0, |limits| limits[upgrade]);
        let level = clamp(value, 0, most.max(i64::from(data.byte(place.levels[upgrade])?)), UPGRADES[upgrade])?;
        data.set(place.levels[upgrade], &[level as u8])?;
        done.push(format!("{}: {} = {level}", was["name"].text(), UPGRADES[upgrade]));
    }
    for (at, quantity) in each(changes, "quantities") {
        let was = item(at)?;
        let name = was["name"].text();
        if was["editable"] != true { bail!("The quantity of {name} cannot change.") }
        let quantity = clamp(quantity, 0, PLENTY.max(was["max"].as_i64().unwrap_or(0)), name)?;
        data.put16(match treasure(at) { Some(at) => at + 2, None => place_at(at)?.count }, quantity)?;
        done.push(format!("{name} x{quantity}"));
    }
    for at in list(changes, "remove") {
        let was = item(at.text())?;
        if was["removable"] != true { return worn(was["name"].text()) }
        match treasure(at.text()) { Some(at) => data.put16(at + 2, 0)?, None => data.set(CHEST + at_ref(at.text())?.1 * LINE, &[0; LINE])? }
        done.push(format!("{} removed", was["name"].text()));
    }
    for change in list(changes, "add") {
        let (id, category, row) = wanted(table(), &OFFERED, change)?;
        let (copies, stack) = (clamp_or(change.key("copies"), 1, 1, COPIES_MAX, "Copies")?, matches!(category, "Ammo" | "Throwables" | "Treasures"));
        let quantity = if stack { clamp_or(change.key("quantity"), row[2].as_i64().unwrap_or(1), 1, PLENTY, "Quantity")? } else { row[2].as_i64().unwrap_or(1) };
        let level = clamp_or(change.key("level"), 0, 0, 13, "Upgrade")?;
        for _ in 0..copies {
            if category == "Treasures" { add_treasure(data, id, quantity)?; continue }
            let lines = || (0..CHEST_LINES).map(|line| CHEST + line * LINE);
            // The game keeps one line for each ammunition.
            if let Some(at) = lines().find(|at| stack && data.u16(*at).is_ok_and(|held| u32::from(held) == id)) {
                let held = i64::from(data.u16(at + 2)?);
                data.put16(at + 2, (held + quantity).min(PLENTY.max(held)))?;
                continue;
            }
            let at = lines().find(|at| data.u16(*at).is_ok_and(|held| held == 0)).ok_or_else(|| Error::new("The item box is full."))?;
            new_line(data, at, id, quantity, level)?;
        }
        done.push(added(row[1].text(), stack.then_some(quantity), copies));
    }
    Ok(())
}

fn change_panels(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for bits in &PANELS { bits.edit(data, changes, done)? }
    for (key, value) in each(changes, "extras") {
        let (_, label, at, bits, _) = GROUPS.iter().find(|group| group.0 == key).ok_or_else(|| Error::new(format!("Unknown entry {key}.")))?;
        for bit in 0..*bits {
            let (at, mask) = (at + bit / 8, 1u8 << (bit % 8));
            let byte = data.byte(at)?;
            data.set(at, &[if on(value) { byte | mask } else { byte & !mask }])?;
        }
        done.push(format!("{label}: {}", yes(on(value))));
    }
    for (difficulty, name) in DIFFICULTIES.iter().enumerate() {
        let mut count = 0;
        for (key, value) in each(changes, &format!("ranks{difficulty}")) {
            let chapter: usize = key.parse().ok().filter(|chapter| *chapter < CHAPTERS.len()).ok_or_else(|| Error::new(format!("Unknown chapter {key}.")))?;
            let rank = clamp(value, 0, RANKS.len() as i64 - 1, "Rank")?;
            let at = RECORDS + (difficulty * CHAPTERS.len() + chapter) * LINE;
            let (flags, bit) = (data.u32(FINISHED + difficulty * 4)?, 1u32 << chapter);
            data.put32(FINISHED + difficulty * 4, i64::from(if rank > 0 { flags | bit } else { flags & !bit }))?;
            let time = i64::from(data.u32(at + 4)?);
            data.put32(at, i64::from(rank > 0))?;
            data.put32(at + 4, if rank == 0 { 0 } else if time > 0 { time } else { USUAL_TIME })?;
            data.put32(at + 8, (rank - 1).max(0))?;
            count += 1;
        }
        if count > 0 { done.push(format!("Ranks, {name}: {count} changed")) }
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = save_file(path, FILE)?;
    let mut data = files::read(&file)?;
    check(&data)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        NUMBERS.iter().find(|number| number.key == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?.edit(&mut data, 0, value, &mut done)?;
    }
    change_panels(&mut data, changes.key("panels"), &mut done)?;
    change_items(&mut data, changes, &mut done)?;
    let sum = sum(&data)?;
    data.put32(SUM, sum.into())?;
    finish(&file, &data, |data| sheet(data).map(|_| ()), done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save made here: no save of a player is kept with the sources.
    fn synthetic() -> Vec<u8> {
        let mut data = vec![0u8; 25_608];
        data.set(VERSION_AT, &VERSION).unwrap();
        data.put32(0x1C4, 500).unwrap();
        data.put32(0x160, 1).unwrap();
        for (line, id, count) in [(0, 0x102, 10), (1, 0x201, 20)] { data.put16(CHEST + line * LINE, id).unwrap(); data.put16(CHEST + line * LINE + 2, count).unwrap() }
        data.put16(TREASURES, 0x417).unwrap();
        data.put32(CASES + CASE, 0x104).unwrap();
        data.put32(CASES + CASE + 4, 5).unwrap();
        let sum = sum(&data).unwrap();
        data.put32(SUM, sum.into()).unwrap();
        data
    }

    #[test]
    fn the_profile_and_the_box_change() {
        let folder = std::env::temp_dir().join(format!("gte-re5-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILE), synthetic()).unwrap();
        apply(&folder, &json!({ "character": "0", "fields": { "Gold": 99_999_999, "PlayTime": 60 }, "levels": { "box:0": 13 }, "quantities": { "box:1": 999, "sheva:0": 25 }, "panels": { "ammo": { "18": 1 }, "ranks3": { "15": 1 }, "extras": { "shop": 1 } },
            "add": [{ "id": 0x11E, "category": "Weapons", "level": 3 }, { "id": 0x417, "category": "Treasures" }, { "id": 0x201, "category": "Ammo", "quantity": 5 }] })).unwrap();
        let sheet = inspect(&folder).unwrap()["characters"][0].clone();
        let items: Vec<_> = crate::js::list(&sheet["inventory"]).iter().map(|item| (item["name"].string(), item["quantity"].as_i64().unwrap(), item["level"].as_i64())).collect();
        assert_eq!(items, [("Ithaca M37".into(), 25, Some(0)), ("M92F".into(), 100, Some(13)), ("Handgun ammo".into(), 999, None), ("M93R".into(), 16, Some(3)), ("Gold ring".into(), 1, None)]);
        let data = std::fs::read(folder.join(FILE)).unwrap();
        assert_eq!((&data[CHEST + 4..CHEST + 11], data.u32(0x160).unwrap(), data.u32(FINISHED + 12).unwrap(), group_on(&data, 0x178, 33).unwrap()), (&[5u8, 3, 13, 3, 0, 0, 0][..], 1 | 1 << 18, 1 << 15, true));
        assert!(apply(&folder, &json!({ "character": "0", "remove": ["sheva:0"] })).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
