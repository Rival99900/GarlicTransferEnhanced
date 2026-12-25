//! Resident Evil Code: Veronica X (VMC0.card): the PlayStation 2 game, played on a
//! PS4. The memory card holds fifteen saves and the bonuses.
//!
//! The layout of a save comes from recvx-decomp (AshfordFamily, MIT), the
//! decompiled game, and the names of the items from BioRand (IntelOrca, MIT). The
//! rules are the ones of the game: large weapons first in a bag, no gap, and which
//! place is in hand.
use super::ps2_card::{Card, File};
use super::*;
use std::sync::OnceLock;

/// The second card is empty most of the time.
pub const FILES: [&str; 2] = ["VMC0.card", "VMC1.card"];
const SAVES_IN_CARD: usize = 15;
const SIZE: usize = 0x838;
const SUM: usize = 0x834;
const SETTINGS_SIZE: usize = 0x34;
const SETTINGS_SUM: usize = 0x30;

const TIMES_SAVED: usize = 0x4;
const PLAYER: usize = 0x8;
const MODE: usize = 0x10;
/// In the order of the numbers of the game.
const MODES: [&str; 3] = ["Normal", "Easy", "Very Easy"];
const EVENTS: usize = 0x14;
/// The event "has the Side Pack", for each character.
const SIDE_PACK: usize = 6;
const ITEMS: usize = 0x1F4;
const STATE: usize = 0x7F4;
const POISON: u32 = 0x28_0000;
const HEALTH: usize = 0x818;
/// Sixtieths of a second.
const TIME: usize = 0x824;
const TICKS: i64 = 60;
const PEOPLE: [&str; 4] = ["Claire", "Chris", "Steve", "Wesker"];
/// A bag has sixteen numbers: which place is in hand, the personal item, ten places.
const BAG_SIZE: usize = 16;
const PERSONAL: usize = 1;
const FIRST: usize = 2;
const MOST_PLACES: usize = 10;
const CHEST: usize = 64;
const CHEST_PLACES: usize = 128;
const FILES_READ: usize = 383;
const FILE_COUNT: usize = 24;
/// The game never takes a round from an item with this mark.
const ENDLESS: u32 = 0x0800_0000;
/// How an endless item is typed and shown.
const INFINITE: i64 = 65_535;
/// The rounds of a grenade launcher or a bow gun are part of what it is.
const KIND: u32 = 0x70FF;
const TOUGH: i64 = 30_000;
const OFFERED: [&str; 5] = ["Weapons", "Ammo", "Healing", "Supplies", "Key items"];
const BONUSES: &str = "bonuses";
/// The best time of the Battle Game, in the order of the game.
const FIGHTERS: [(&str, &str); 5] = [("Best0", "Claire"), ("Best1", "Chris"), ("Best2", "Steve"), ("Best3", "Wesker"), ("Best4", "Claire, other costume")];

const NUMBERS: [Number; 3] = [
    stat("Saves", "Times saved", "Rank", TIMES_SAVED, Size::Word, 99, "0 for the best rank."),
    stat("Retries", "Retries", "Rank", 0x82E, Size::Short, 99, "0 for the best rank."),
    stat("Sprays", "First Aid Sprays used", "Rank", 0x82C, Size::Short, 99, "0 for the best rank."),
];
const UNLOCKED: Bits = Bits { id: "unlocked", title: "Unlocked", note: "They count for every new game of this memory card.", at: 4, names: &["Battle Game", "Infinite rocket launcher in a new Normal game (rank A)", "", "", "Steve in the Battle Game", "Claire's other costume in the Battle Game", "Wesker in the Battle Game",
    "Battle Game, rank A: Claire", "Battle Game, rank A: Chris", "Battle Game, rank A: Steve", "Battle Game, rank A: Claire, other costume", "Battle Game, rank A: Wesker", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "Linear Launcher in the Battle Game"] };
/// The game writes these two with the Battle Game.
const WITH_BATTLE: u32 = 0xC;

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/resident-evil-classics/veronica.json")))
}

fn sum(data: &[u8]) -> u32 {
    data.iter().map(|byte| u32::from(*byte)).sum()
}

// ── The card ──

/// The card with the saves of the game: its file, the card, and the files of the game.
fn open(path: &Path) -> Result<(PathBuf, Card, Vec<File>)> {
    let found: Vec<PathBuf> = if files::is_file(path) { vec![path.into()] } else { FILES.iter().filter_map(|name| save_file(path, name).ok()).collect() };
    if found.is_empty() { bail!("No VMC0.card here: choose the decrypted save of the game.") }
    for file in found {
        let card = Card::open(files::read(&file)?)?;
        if let Some(entries) = card.folder_with("SAVEDATA-00")? { return Ok((file, card, entries)) }
    }
    bail!("No save of Resident Evil Code: Veronica X on this memory card.")
}

fn slot_file(entries: &[File], slot: usize) -> Option<&File> {
    entries.iter().find(|file| file.name == format!("SAVEDATA-{slot:02}") && file.size == SIZE)
}

/// The settings and the bonuses have the name of the game.
fn settings_file(entries: &[File]) -> Option<&File> {
    entries.iter().find(|file| file.size == SETTINGS_SIZE)
}

/// The bytes of a save, when a game is saved in it.
fn slot_of(card: &Card, entries: &[File], slot: usize) -> Result<Option<Vec<u8>>> {
    let Some(file) = slot_file(entries, slot) else { return Ok(None) };
    let data = card.read(file)?;
    if data.iter().all(|byte| *byte == 0) { return Ok(None) }
    if data.u32(SUM)? != sum(&data[..SUM]) { bail!("The checksum of slot {} is wrong: it is damaged, or it was changed by another tool.", slot + 1) }
    Ok(Some(data))
}

// ── Items ──

fn at_line(line: usize) -> usize { ITEMS + line * 4 }

fn id_of(word: u32) -> u32 {
    let id = word >> 16 & KIND;
    if row_of(table(), id).is_some() { id } else { id & 0xFF }
}

fn flag(id: u32, column: usize) -> bool {
    row_of(table(), id).is_some_and(|(_, row)| row[column] == 1)
}

fn large(id: u32) -> bool { flag(id, 3) }
fn can_be_endless(id: u32) -> bool { flag(id, 4) }
fn stacks(id: u32) -> bool { flag(id, 5) }

fn places_of(data: &[u8], person: usize) -> Result<usize> {
    let event = SIDE_PACK + person;
    Ok(if person < 3 && data.u32(EVENTS)? & 0x8000_0000 >> event != 0 { MOST_PLACES } else { MOST_PLACES - 2 })
}

/// "bag:3" is the line 3 of the character, "box:5" the line 5 of the box.
fn line_at(person: usize, at: &str) -> Result<usize> {
    match at_ref(at)? { (BAG, line) if (PERSONAL..FIRST + MOST_PLACES).contains(&line) => Ok(person * BAG_SIZE + line), (BOX, line) if line < CHEST_PLACES => Ok(CHEST + line), _ => gone() }
}

fn items(data: &[u8], person: usize, chest: bool) -> Result<Vec<Value>> {
    let hand = data.u32(at_line(person * BAG_SIZE))? as usize;
    let bag = (PERSONAL..FIRST + MOST_PLACES).map(|line| (BAG, line, person * BAG_SIZE + line));
    let boxed = (0..if chest { CHEST_PLACES } else { 0 }).map(|line| (BOX, line, CHEST + line));
    let mut found = Vec::new();
    for (place, line, at) in bag.chain(boxed) {
        let word = data.u32(at_line(at))?;
        if word >> 16 == 0 { continue }
        let (id, row) = (id_of(word), row_of(table(), id_of(word)));
        let (own, equipped) = (place == BAG && line == PERSONAL, place == BAG && hand == line);
        let (gun, endless) = (can_be_endless(id), word & ENDLESS != 0);
        let count = if endless { INFINITE } else { i64::from(word & 0xFFFF) };
        let free = !own && !equipped;
        found.push(json!({ "ref": format!("{place}:{line}"), "id": id, "name": name_of(table(), id), "category": row.map_or("Key items", |(category, _)| if category == "Other" { "Key items" } else { category }), "quantity": count, "max": if gun { INFINITE } else { PLENTY.max(count) },
            "editable": (gun || stacks(id)) && !own, "gun": gun, "stack": stacks(id) && !gun, "quantityLabel": if row.is_some_and(|(category, _)| category == "Weapons") { "Rounds loaded" } else { "Quantity" }, "place": place, "worn": own || equipped, "removable": free, "movable": free && chest, "replaceable": false,
            "note": if own { "Always carried" } else if endless { "Infinite" } else if equipped { "In hand" } else if large(id) { "Takes two places" } else { "" } }));
    }
    Ok(found)
}

/// How many rounds a typed quantity is: everything above 999 never runs out.
fn counted(word: u32, quantity: i64) -> u32 {
    let word = word & !ENDLESS & 0xFFFF_0000;
    if quantity > PLENTY { word | ENDLESS | 1 } else { word | quantity as u32 }
}

/// The bag as the game sorts it. The place in hand follows its weapon.
fn arrange(data: &mut [u8], person: usize) -> Result<()> {
    let start = person * BAG_SIZE;
    let hand = data.u32(at_line(start))? as usize;
    let mut held = (FIRST..FIRST + MOST_PLACES).map(|line| Ok((line, data.u32(at_line(start + line))?))).collect::<Result<Vec<_>>>()?;
    held.retain(|(_, word)| word >> 16 != 0);
    held.sort_by_key(|(_, word)| !large(id_of(*word)));
    let (taken, room) = (held.iter().map(|(_, word)| 1 + usize::from(large(id_of(*word)))).sum::<usize>(), places_of(data, person)?);
    if taken > room { bail!("{} has {room} places, and this takes {taken}: put something in the item box first.", PEOPLE[person]) }
    if hand >= FIRST {
        let now = held.iter().position(|(line, _)| *line == hand).map_or(0, |at| at + FIRST);
        data.put32(at_line(start), now as i64)?;
    }
    (0..MOST_PLACES).try_for_each(|at| data.put32(at_line(start + FIRST + at), held.get(at).map_or(0, |(_, word)| i64::from(*word))))
}

fn free_line(data: &[u8], mut lines: std::ops::Range<usize>) -> Result<Option<usize>> {
    lines.try_fold(None, |found, line| Ok(match found { None if data.u32(at_line(line))? == 0 => Some(line), found => found }))
}

/// A bag can hold too much until it is arranged: only its ten lines count here.
fn put_in(data: &mut [u8], person: usize, to_box: bool, word: u32) -> Result<()> {
    let (lines, place) = if to_box { (CHEST..CHEST + CHEST_PLACES, "The item box".to_string()) } else { (person * BAG_SIZE + FIRST..person * BAG_SIZE + FIRST + MOST_PLACES, format!("The bag of {}", PEOPLE[person])) };
    let line = free_line(data, lines)?.ok_or_else(|| Error::new(format!("{place} is full.")))?;
    data.put32(at_line(line), word.into())
}

fn change_items(data: &mut [u8], person: usize, chest: bool, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let shown = items(data, person, chest)?;
    let item = |at: &str| shown.iter().find(|item| item["ref"] == at).ok_or_else(|| Error::new("This item is no longer in the inventory."));
    for (at, quantity) in each(changes, "quantities") {
        let was = item(at)?;
        let name = was["name"].text();
        if was["editable"] != true { bail!("The quantity of {name} cannot change.") }
        let quantity = clamp(quantity, 0, was["max"].as_i64().unwrap_or(PLENTY), name)?;
        let line = at_line(line_at(person, at)?);
        data.put32(line, counted(data.u32(line)?, quantity).into())?;
        done.push(if quantity > PLENTY { format!("{name}: infinite") } else { format!("{name} x{quantity}") });
    }
    for at in list(changes, "remove") {
        let was = item(at.text())?;
        if was["removable"] != true { return worn(was["name"].text()) }
        data.put32(at_line(line_at(person, at.text())?), 0)?;
        done.push(format!("{} removed", was["name"].text()));
    }
    // Everything leaves its place first: the bag and the box can exchange items.
    let mut moving = Vec::new();
    for (at, to_box) in moves(changes)? {
        let was = item(at)?;
        if was["movable"] != true { return worn(was["name"].text()) }
        let line = at_line(line_at(person, at)?);
        let word = data.u32(line)?;
        if (was["place"] == BOX) == to_box || word == 0 { continue }
        data.put32(line, 0)?;
        moving.push((word, to_box, was["name"].text()));
    }
    for (word, to_box, name) in moving {
        put_in(data, person, to_box, word)?;
        done.push(moved(name, to_box, "item box"));
    }
    for change in list(changes, "add") {
        let (id, _, row) = wanted(table(), &OFFERED, change)?;
        let copies = clamp_or(change.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
        let usual = row[2].as_i64().unwrap_or(1);
        let count = if stacks(id) || usual == INFINITE { clamp_or(change.key("quantity"), usual, 1, INFINITE, "Quantity")? } else { usual };
        let word = counted(id << 16, if usual == INFINITE { INFINITE } else { count });
        for _ in 0..copies { put_in(data, person, chest && change.key("to") != BAG, word)? }
        done.push(added(row[1].text(), stacks(id).then_some(count), copies));
    }
    if touches(changes, &ITEM_CHANGES) { arrange(data, person)? }
    Ok(())
}

// ── What is shown ──

/// Slot 3 is "2" for the character played now, with the item box, and "2:1" for Chris.
fn sheet(data: &[u8], file: &str, slot: usize, person: usize) -> Result<Value> {
    let playing = usize::from(data.byte(PLAYER)?).min(PEOPLE.len() - 1);
    let main = person == playing;
    let health = i64::from(data.u16(HEALTH + person * 2)?);
    let full = if data.u32(MODE)? == 2 { 320 } else { 160 };
    let mut fields = vec![noted(field("Health", health, "Health", 1, TOUGH.max(health)), &format!("{full} is the full bar. Healing brings it back to 160."))];
    let poisoned = data.u32(STATE + person * 4)? & POISON != 0;
    if poisoned { fields.push(choice_field("Poison", "State", "Health", &["Healthy", "Poisoned"], Some(1), 1)) }
    let room = places_of(data, person)?;
    if person < 3 { fields.push(noted(choice_field("SidePack", "Bag", "Items", &["8 places", "10 places (Side Pack)"], Some(usize::from(room == MOST_PLACES)), 0), "The Side Pack is found in the game too: then it adds nothing.")) }
    if main {
        let mode = data.u32(MODE)?;
        fields.push(choice_field("Mode", "Difficulty", "Game", &MODES, Some(mode as usize).filter(|mode| *mode < MODES.len()), mode));
        fields.push(noted(labeled(time_field("PlayTime", i64::from(data.u32(TIME)?) / TICKS, "Rank"), "Play time"), "Under four hours and a half for the best rank."));
        fields.extend(show_all(&NUMBERS, data, 0)?);
    }
    let items = items(data, person, main)?;
    let read = data.u32(at_line(FILES_READ))?;
    let panels: Vec<Value> = if main { vec![panel("files", "Files", (0..FILE_COUNT).map(|file| toggle(file, &format!("File {}", file + 1), read >> file & 1 == 1)).collect(), "In the order of the binder of the game.")] } else { vec![] };
    let mut presets = Vec::new();
    if health < TOUGH { presets.push(preset("god", "God mode", "heart", "30,000 health, when the full bar is 160. Do not heal: the game would bring it back.", json!({ "fields": { "Health": TOUGH } }))) }
    let endless = values(&items, |item| item["gun"] == true, |_| INFINITE);
    if !endless.is_empty() { presets.push(preset("ammo", "Infinite ammo and ribbons", "ammo", "The mark the game itself puts on its infinite weapons.", json!({ "quantities": endless }))) }
    if person < 3 && room < MOST_PLACES { presets.push(preset("pack", "Side Pack", "bag", "Ten places, not eight.", json!({ "fields": { "SidePack": 1 } }))) }
    if main {
        let missing = |category: &str, wanted: &dyn Fn(&Value) -> bool| -> Vec<Value> { crate::js::list(&table().0[category]).iter().filter(|row| wanted(row) && !items.iter().any(|item| item["id"] == row[0])).map(|row| json!({ "id": row[0], "name": row[1], "category": category, "copies": 1, "quantity": row[2], "to": BOX })).collect() };
        let free = CHEST_PLACES - items.iter().filter(|item| item["place"] == BOX).count();
        let weapons = missing("Weapons", &|row| !matches!(row[0].as_u64(), Some(0x1006 | 0x2006 | 0x4006 | 0x2007 | 33)));
        if !weapons.is_empty() && weapons.len() <= free { presets.push(preset("weapons", "Every weapon", "sword", "The ones you do not have, in the item box. Give each character only the weapons they have in the game.", json!({ "add": weapons }))) }
        let healing = missing("Healing", &|row| matches!(row[0].as_u64(), Some(20 | 29)));
        if !healing.is_empty() && healing.len() <= free { presets.push(preset("healing", "Healing items", "heal", "A spray and complete mixed herbs, in the item box.", json!({ "add": healing.iter().map(|item| merge(item, json!({ "copies": (free / healing.len()).min(5) }))).collect::<Vec<_>>() }))) }
        let rank: Map<String, Value> = [("Saves", 0), ("Retries", 0), ("Sprays", 0), ("PlayTime", 3 * 3600)].into_iter().filter(|(key, wanted)| fields.iter().any(|field| field["key"] == *key && field["value"].as_i64() > Some(*wanted))).map(|(key, wanted)| (key.into(), wanted.into())).collect();
        if !rank.is_empty() { presets.push(preset("rank", "Ready for rank A", "trophy", "Three hours, no save, no retry and no spray. The game also counts Rodrigo, Steve and the map.", json!({ "fields": rank }))) }
        presets.extend(tick_all("files", "Every file", "star", "The 24 files of the binder.", &panels, &["files"]));
    }
    let warnings: Vec<&str> = vec![];
    let places = if main { vec![place(BAG, &format!("{}'s bag", PEOPLE[person]), room), place(BOX, "Item box", CHEST_PLACES)] } else { vec![place(BAG, &format!("{}'s bag", PEOPLE[person]), room)] };
    Ok(json!({ "id": if main { slot.to_string() } else { format!("{slot}:{person}") }, "file": file, "name": PEOPLE[person], "place": format!("Slot {}", slot + 1), "slot": slot + 1, "fields": fields, "inventory": items, "canAdd": OFFERED, "separateCopies": ["Weapons", "Healing", "Key items"], "panels": panels, "panelsName": "Files",
        "places": places, "addNote": "A character can only use the weapons they have in the game: another one can stop it.", "groups": [], "presets": presets, "warnings": warnings, "about": [["Played now", PEOPLE[playing]]] }))
}

fn bonuses(data: &[u8], file: &str) -> Result<Value> {
    let fields: Vec<Value> = FIGHTERS.iter().enumerate().map(|(at, (key, name))| Ok(labeled(time_field(key, i64::from(data.u32(0x10 + at * 4)?) / TICKS, "Best times of the Battle Game"), name))).collect::<Result<_>>()?;
    let panels = [UNLOCKED.show(data)?];
    let presets: Vec<Value> = tick_all("unlock", "Unlock everything", "star", "The Battle Game with every character, the infinite rocket launcher and the Linear Launcher.", &panels, &["unlocked"]).into_iter().collect();
    Ok(json!({ "id": BONUSES, "file": file, "name": "Bonuses", "place": "Every save", "tabName": "Overview", "fields": fields, "inventory": [], "canAdd": [], "panels": panels, "panelsName": "Bonuses", "groups": [], "presets": presets, "warnings": [], "about": [] }))
}

/// The settings are only a copy of what the game knows: a wrong one is left alone.
fn settings_of(card: &Card, entries: &[File]) -> Result<Option<Vec<u8>>> {
    let Some(file) = settings_file(entries) else { return Ok(None) };
    let data = card.read(file)?;
    Ok((data.u32(SETTINGS_SUM)? == sum(&data[..SETTINGS_SUM])).then_some(data))
}

fn sheets(card: &Card, entries: &[File], file: &str) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    for slot in 0..SAVES_IN_CARD {
        let Some(data) = slot_of(card, entries, slot)? else { continue };
        let playing = usize::from(data.byte(PLAYER)?).min(PEOPLE.len() - 1);
        found.push(sheet(&data, file, slot, playing)?);
        for person in (0..PEOPLE.len()).filter(|person| *person != playing) {
            // The ones the story has not given anything yet are left out.
            if !items(&data, person, false)?.is_empty() { found.push(sheet(&data, file, slot, person)?) }
        }
    }
    if let Some(data) = settings_of(card, entries)? { found.push(bonuses(&data, file)?) }
    Ok(found)
}

pub fn inspect(path: &Path) -> Result {
    let (file, card, entries) = open(path)?;
    let characters = sheets(&card, &entries, &files::name_of(&file))?;
    if characters.is_empty() { bail!("Every save of this memory card is empty.") }
    Ok(json!({ "editor": "resident-evil-code-veronica", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(OFFERED.iter().map(|category| ((*category).into(), crate::js::list(&table().0[*category]).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

// ── What is changed ──

fn change_bonuses(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        let at = FIGHTERS.iter().position(|(fighter, _)| *fighter == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        let value = clamp(value, 0, LONGEST, FIGHTERS[at].1)?;
        data.put32(0x10 + at * 4, value * TICKS)?;
        done.push(format!("Best time of {} = {}", FIGHTERS[at].1, hours(value)));
    }
    UNLOCKED.edit(data, changes.key("panels"), done)?;
    let now = data.u32(4)?;
    if now & 1 == 1 { data.put32(4, (now | WITH_BATTLE).into())? }
    let sum = sum(&data[..SETTINGS_SUM]);
    data.put32(SETTINGS_SUM, sum.into())
}

fn change_slot(data: &mut [u8], person: usize, chest: bool, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let mut smaller = false;
    for (key, value) in each(changes, "fields") {
        match key {
            "Health" => { let value = clamp(value, 1, TOUGH.max(data.u16(HEALTH + person * 2)?.into()), "Health")?; data.put16(HEALTH + person * 2, value)?; done.push(format!("Health of {} = {value}", PEOPLE[person])) }
            "Poison" => if clamp(value, 0, 1, "State")? == 0 { let at = STATE + person * 4; data.put32(at, (data.u32(at)? & !POISON).into())?; done.push(format!("{} is healthy", PEOPLE[person])) },
            "SidePack" if person < 3 => {
                let (mark, on) = (0x8000_0000u32 >> (SIDE_PACK + person), on(value));
                let events = data.u32(EVENTS)?;
                data.put32(EVENTS, if on { events | mark } else { events & !mark }.into())?;
                smaller = !on;
                done.push(format!("Bag of {}: {} places", PEOPLE[person], if on { MOST_PLACES } else { MOST_PLACES - 2 }));
            }
            "Mode" => if let Some(at) = chosen(value, &MODES, "Difficulty", done)? { data.put32(MODE, at as i64)? },
            "PlayTime" => { let value = clamp(value, 0, LONGEST, "Play time")?; data.put32(TIME, value * TICKS)?; done.push(format!("Play time = {}", hours(value))) }
            _ => NUMBERS.iter().find(|number| number.key == key).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?.edit(data, 0, value, done)?,
        }
    }
    let mut count = 0;
    for (key, value) in each(changes.key("panels"), "files") {
        let mark = 1u32 << key.parse::<usize>().ok().filter(|file| *file < FILE_COUNT).ok_or_else(|| Error::new(format!("Unknown file {key}.")))?;
        let read = data.u32(at_line(FILES_READ))?;
        data.put32(at_line(FILES_READ), if on(value) { read | mark } else { read & !mark }.into())?;
        count += 1;
    }
    if count > 0 { done.push(format!("Files: {count} changed")) }
    change_items(data, person, chest, changes, done)?;
    if smaller { arrange(data, person)? }
    let sum = sum(&data[..SUM]);
    data.put32(SUM, sum.into())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut card, entries) = open(path)?;
    let mut done = Vec::new();
    let character = changes.key("character").text();
    if character == BONUSES {
        let mut data = settings_of(&card, &entries)?.ok_or_else(|| Error::new("The bonuses of this memory card cannot be read."))?;
        change_bonuses(&mut data, changes, &mut done)?;
        card.write(settings_file(&entries).ok_or_else(|| Error::new("The bonuses of this memory card cannot be read."))?, &data)?;
    } else {
        let (slot, person) = character.split_once(':').map_or((character, None), |(slot, person)| (slot, Some(person)));
        let slot = slot.parse::<usize>().ok().filter(|slot| *slot < SAVES_IN_CARD).ok_or_else(|| Error::new("Unknown slot."))?;
        let mut data = slot_of(&card, &entries, slot)?.ok_or_else(|| Error::new("This slot is empty."))?;
        let playing = usize::from(data.byte(PLAYER)?).min(PEOPLE.len() - 1);
        let person = person.map_or(Some(playing), |person| person.parse().ok().filter(|person| *person < PEOPLE.len())).ok_or_else(|| Error::new("Unknown character."))?;
        change_slot(&mut data, person, person == playing, changes, &mut done)?;
        card.write(slot_file(&entries, slot).ok_or_else(|| Error::new("This slot is empty."))?, &data)?;
    }
    let name = files::name_of(&file);
    finish(&file, &card.into_data(), |data| {
        let card = Card::open(data.to_vec())?;
        let entries = card.folder_with("SAVEDATA-00")?.ok_or_else(|| Error::new("The saves are gone."))?;
        sheets(&card, &entries, &name).map(|_| ())
    }, done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card made here: no save of a player is kept with the sources.
    fn synthetic() -> Vec<u8> {
        let mut save = vec![0u8; SIZE];
        save.put32(0, 10).unwrap();
        save[PLAYER] = 0;
        for person in 0..4 { save.put16(HEALTH + person * 2, 160).unwrap(); save.put32(STATE + person * 4, 0x4000_0000).unwrap() }
        // Claire: the lighter, then a handgun in hand, arrows and a spray. Chris: a knife.
        for (line, word) in [(0, 2), (1, 0x37_0001), (2, 0x09_000F), (3, 0x12_001E), (4, 0x14_0001), (18, 0x08_0001), (CHEST, 0x1F_0003), (CHEST + 1, 0x02_012C)] { save.put32(at_line(line), word).unwrap() }
        let total = sum(&save[..SUM]);
        save.put32(SUM, total.into()).unwrap();
        let empty = vec![0u8; SIZE];
        let settings = vec![0u8; SETTINGS_SIZE];
        super::super::ps2_card::tests::synthetic(&[("icon.sys", &[1; 964]), ("BASLUS-20184", &settings), ("SAVEDATA-00", &save), ("SAVEDATA-01", &empty)])
    }

    #[test]
    fn a_save_of_the_card_changes() {
        let folder = std::env::temp_dir().join(format!("gte-recvx-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILES[0]), synthetic()).unwrap();
        let read = || inspect(&folder).unwrap()["characters"].clone();
        let names = |read: &Value| crate::js::list(read).iter().map(|sheet| sheet["name"].string()).collect::<Vec<_>>();
        assert_eq!(names(&read()), ["Claire", "Chris", "Bonuses"]);
        let held = |sheet: &Value| crate::js::list(&sheet["inventory"]).iter().map(|item| (item["ref"].string(), item["name"].string(), item["quantity"].as_i64().unwrap())).collect::<Vec<_>>();
        assert!(apply(&folder, &json!({ "character": "0", "remove": ["bag:2"] })).is_err(), "the weapon in hand stays");
        // The rifle is large: it goes first, and the handgun stays in hand.
        apply(&folder, &json!({ "character": "0", "fields": { "Health": 30000, "SidePack": 1, "Saves": 0, "PlayTime": 3600, "Mode": 1 }, "quantities": { "bag:2": 65535, "bag:3": 500 }, "move": { "box:1": "bag", "bag:4": "box" }, "panels": { "files": { "23": 1 } },
            "add": [{ "id": 0x2007, "category": "Weapons", "to": "bag" }, { "id": 1, "category": "Weapons" }, { "id": 12, "category": "Ammo", "quantity": 200 }] })).unwrap();
        let sheet = read()[0].clone();
        assert_eq!(held(&sheet), [("bag:1".into(), "Lighter".into(), 1), ("bag:2".into(), "Assault Rifle".into(), 300), ("bag:3".into(), "Handgun (M93R)".into(), 65535), ("bag:4".into(), "Bow Gun Arrows".into(), 500), ("bag:5".into(), "Bow Gun (Gunpowder Arrows)".into(), 30),
            ("box:0".into(), "Ink Ribbon".into(), 3), ("box:1".into(), "First Aid Spray".into(), 1), ("box:2".into(), "Rocket Launcher".into(), 65535), ("box:3".into(), "Handgun Bullets".into(), 200)]);
        assert_eq!(sheet["inventory"][2]["note"], "Infinite");
        assert_eq!(sheet["inventory"][2]["worn"], true);
        assert_eq!((sheet["places"][0]["slots"].clone(), sheet["panels"][0]["entries"][23]["value"].clone()), (json!(10), json!(1)));
        // Chris has eight places, and two more rifles do not fit after seven herbs.
        let error = apply(&folder, &json!({ "character": "0:1", "add": [{ "id": 21, "category": "Healing", "copies": 6 }, { "id": 2, "category": "Weapons" }] })).unwrap_err().to_string();
        assert!(error.contains("8 places"), "{error}");
        apply(&folder, &json!({ "character": BONUSES, "fields": { "Best0": 100 }, "panels": { "unlocked": { "0": 1, "31": 1 } } })).unwrap();
        let bonuses = read()[2].clone();
        assert_eq!((bonuses["fields"][0]["value"].clone(), crate::js::list(&bonuses["panels"][0]["entries"]).iter().filter(|entry| entry["value"] == 1).count()), (json!(100), 2));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
