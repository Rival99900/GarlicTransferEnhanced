//! Silent Hill f: SaveSlot1.sav (a game) and SaveSlotSystem.sav (what every
//! game shares). Unreal Engine 5.4; the parts of the game keep their own
//! values in lists of bytes.
use super::super::common::*;
use super::super::gvas::{Data, Prop, Props, Save};
use super::super::simple::*;
use super::WHOLE;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const GAME: &str = "/Script/GameNoce.NoceSaveGame";
const SYSTEM: &str = "/Script/GameNoce.NoceSystemSaveGame";
const FAITH: i64 = 999_999_999;
/// The highest level of the health, the stamina and the sanity.
const LEVEL: i64 = 6;
const TOUGH: i64 = 10_000;
const DURABLE: i64 = 999_999;
const FULL: i64 = 99;
const EMPTY: i64 = -1;
/// The kinds of objects a slot of the bag can hold.
const KINDS: usize = 16;

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.strip_prefix("saveslot").and_then(|rest| rest.strip_suffix(".sav")).is_some_and(|rest| rest == "system" || rest.parse::<u32>().is_ok())
}

/// The parts of a game that change: where their bytes are, by names.
const BAG: &str = "/Script/GameNoce.NocePlayerInventoryComponent";
const TROPHIES: &str = "/Script/GameNoce.NoceAchievementSubsystem";

/// The values kept in the bytes of a record, and what surrounds them.
struct Inner { first: u8, props: Props, rest: Vec<u8> }

fn open(record: &Props) -> Result<Inner> {
    let Some(Data::Bytes(raw)) = record.get("Data") else { return Err(odd()) };
    let (props, rest) = Save::inside_whole(raw)?;
    Ok(Inner { first: raw[0], props, rest })
}

fn close(record: &mut Props, inner: &Inner) { record.set("Data", Data::Bytes([&[inner.first][..], &Save::pack(&inner.props, &inner.rest)].concat())); }

/// The record of a part: the player, the bag, the trophies.
fn record<'a>(save: &'a mut Props, class: &str) -> Result<&'a mut Props> {
    let of = |props: &&mut Props| props.text("Class") == class;
    if class == TROPHIES { return save.structs_mut("SubsystemRecord").find(of).ok_or_else(odd) }
    let player = save.props_mut("PlayerStateRecord").ok_or_else(odd)?;
    if class == BAG { player.structs_mut("ComponentRecords").find(of).ok_or_else(odd) } else { Ok(player) }
}

fn inner(save: &Props, class: &str) -> Result<Inner> { open(record(&mut save.clone(), class)?) }

/// Changes what is in a record.
fn change<T>(save: &mut Props, class: &str, with: impl FnOnce(&mut Props) -> Result<T>) -> Result<T> {
    let record = record(save, class)?;
    let mut inner = open(record)?;
    let result = with(&mut inner.props)?;
    close(record, &inner);
    Ok(result)
}

const PLAYER: &str = "player";
/// (name in the save, label, group, highest)
const LEVELS: [(&str, &str); 3] = [("MaxHealthLevel", "Health level"), ("MaxStaminaLevel", "Stamina level"), ("MaxSanityLevel", "Sanity level")];
const BOUGHT: [&str; 3] = ["BuyHealthLevel", "BuyStaminaLevel", "BuySanityLevel"];
const RATIOS: [(&str, &str); 4] = [("HealthRatio", "Health (%)"), ("StaminaRatio", "Stamina (%)"), ("SanityRatio", "Sanity (%)"), ("ClawTransformRatio", "Beast arm (%)")];
/// (list of the bag, id of the panel, title)
const LISTS: [(&str, &str, &str); 7] = [
    ("Letters", "letters", "Letters and documents"), ("NotebookCharacterIDs", "characters", "Journal: characters"), ("NotebookEnemyIDs", "enemies", "Journal: monsters"),
    ("NotebookInfoIDs", "info", "Journal: information"), ("NotebookPuzzleIDs", "puzzles", "Journal: puzzles"), ("NotebookTutorialIDs", "lessons", "Journal: tutorials"), ("KeyItems", "keys", "Key items"),
];
/// What a story can lose if everything is given.
const STORY: &str = "keys";
const DIFFICULTIES: [(&str, &str, &str); 2] = [("ActionLevel", "ENoceActionLevel", "Action"), ("RiddleLevel", "ENoceRiddleLevel", "Puzzles")];
const HARD: [&str; 3] = ["Easy", "Normal", "Hard"];
const HARD_NAMES: [&str; 3] = ["Story", "Hard", "Lost in the Fog"];
/// The records that are something to do, not something to avoid.
const TO_DO: [&str; 9] = ["Beat", "Kill", "Get", "Use", "ReachEnd", "OpenPin", "Max", "FindTree", "Exorcist"];

/// "GetLetter_Doctor" is "Get letter Doctor".
fn title(name: &str) -> String {
    let mut out = String::new();
    let mut last = ' ';
    for letter in name.chars() {
        if letter == '_' { out.push(' ') } else {
            if (letter.is_ascii_uppercase() || letter.is_ascii_digit()) && (last.is_ascii_lowercase()) { out.push(' ') }
            out.push(letter);
        }
        last = letter;
    }
    out
}

fn flags(props: &Props, name: &str) -> Vec<bool> {
    match props.get(name) { Some(Data::List(list)) => list.iter().map(|one| matches!(one, Data::Bool(true))).collect(), _ => Vec::new() }
}

fn percent(props: &Props, name: &str) -> i64 { (props.number(name) * WHOLE as f64).round() as i64 }

fn put_real(props: &mut Props, name: &str, value: f32) -> Result<()> {
    match props.get_mut(name) { Some(Data::Number(raw)) if raw.len() == 4 => { *raw = value.to_le_bytes().to_vec(); Ok(()) } _ => Err(odd()) }
}

/// (what is in the hands or in the back, its list)
const WEAPONS: [(&str, &str); 2] = [("FogWeapons", "Weapon of the town"), ("DarkWeapons", "Weapon of the shrine")];

fn records(props: &Props) -> impl Iterator<Item = (&str, i64, i64, bool)> {
    props.structs("GameRecord").map(|one| (one.text("RecordName"), one.number("CurrentCount") as i64, one.number("TargetCount") as i64, one.flag("IsCompleted"))).filter(|one| TO_DO.iter().any(|start| one.0.starts_with(start)) && one.2 > 0)
}

fn game_sheet(id: String, save: &Save) -> Result<Sheet> {
    let (player, bag, trophies) = (inner(&save.props, PLAYER)?.props, inner(&save.props, BAG)?.props, inner(&save.props, TROPHIES)?.props);
    let mut sheet = Sheet { id: id.clone(), file: id, name: "Shimizu Hinako".into(), place: title(save.props.text("LocationName")), panels_name: "Bag, journal and trophies", ..Sheet::default() };
    let faith = player.number("FaithValue") as i64;
    sheet.fields.push(labeled(field("FaithValue", faith, "Hinako", 0, FAITH.max(faith)), "Faith"));
    for (key, label) in LEVELS.into_iter().filter(|one| player.get(one.0).is_some()) { let level = player.number(key) as i64; sheet.fields.push(labeled(field(key, level, "Hinako", 0, LEVEL.max(level)), label)) }
    for (key, label) in RATIOS.into_iter().filter(|one| player.get(one.0).is_some()) { let value = percent(&player, key); sheet.fields.push(labeled(field(key, value, "Meters", 0, TOUGH.max(value)), label)) }
    let hard: Vec<Value> = DIFFICULTIES.iter().map(|(key, _, label)| choice(key, label, HARD.iter().position(|one| save.props.text(key).ends_with(&format!("::{one}"))), &HARD_NAMES)).collect();
    sheet.panels.push(panel("difficulty", "Difficulty", hard, ""));
    let slots: Vec<Value> = bag.structs("Consumables").enumerate().flat_map(|(at, slot)| {
        let (kind, count) = (slot.number("IDIndex") as i64, slot.number("Quantity") as i64);
        [choice(format!("{at}.kind"), &format!("Slot {}", at + 1), Some((kind + 1).clamp(0, KINDS as i64) as usize), &KIND_NAMES), entry(format!("{at}.count"), &format!("Slot {}: how many", at + 1), count, 0, FULL.max(count))]
    }).collect();
    let mut bag_full = Map::new();
    for (at, slot) in bag.structs("Consumables").enumerate() {
        let empty = slot.number("IDIndex") as i64 == EMPTY;
        if empty { bag_full.insert(format!("{at}.kind"), (at % KINDS + 1).into()); }
        if (slot.number("Quantity") as i64) < STACK { bag_full.insert(format!("{at}.count"), STACK.into()); }
    }
    if !slots.is_empty() { sheet.panels.push(panel("bag", "Bag", slots, "The save gives numbers, not names, to the objects: look in the game at what each one is.")) }
    let mut worn = Map::new();
    let mut weapons = Vec::new();
    for (list, label) in WEAPONS {
        for (at, one) in bag.structs(list).enumerate().filter(|(_, one)| one.number("IDIndex") as i64 != EMPTY) {
            let value = one.number("Durability") as i64;
            if value < DURABLE { worn.insert(format!("{list}.{at}"), DURABLE.into()); }
            weapons.push(entry(format!("{list}.{at}"), &format!("{label} {}", at + 1), value, 0, DURABLE.max(value)));
        }
    }
    if !weapons.is_empty() { sheet.panels.push(panel("weapons", "Durability of the weapons", weapons, "")) }
    let owned: Vec<i64> = bag.structs("Omamories").map(|one| one.number("IDIndex") as i64).collect();
    let charms: Vec<Value> = (0..flags(&bag, "ViewedOmamories").len() as i64).map(|id| toggle(id, &format!("Omamori {}", id + 1), owned.contains(&id))).collect();
    if !charms.is_empty() { sheet.panels.push(panel("charms", "Omamori", charms, "The charms, by their number in the game.")) }
    for (list, id, title) in LISTS {
        let lines: Vec<Value> = flags(&bag, list).iter().enumerate().map(|(at, on)| toggle(at, &format!("{title} {}", at + 1), *on)).collect();
        if !lines.is_empty() { sheet.panels.push(panel(id, title, lines, if id == STORY { "The story uses them: change only the one you need." } else { "" })) }
    }
    let to_do: Vec<Value> = records(&trophies).map(|(name, now, most, done)| noted(toggle(name, &title(name), done), &format!("{now} / {most}"))).collect();
    if !to_do.is_empty() { sheet.panels.push(panel("trophies", "Trophies", to_do, "Tick what must be done; the game gives the trophies when it reads the save or at the next one it counts.")) }

    let mut god = json!({ "fields": sheet.below(&[("HealthRatio", TOUGH), ("StaminaRatio", TOUGH), ("SanityRatio", TOUGH)]) });
    if !worn.is_empty() { god["panels"] = json!({ "weapons": worn }) }
    sheet.button("god", "God mode (to try)", "shield", "A hundred times the health, the stamina and the sanity, and weapons that do not break: the game may bring them back to normal.", god);
    let strong = sheet.below(&[("FaithValue", FAITH), ("MaxHealthLevel", LEVEL), ("MaxStaminaLevel", LEVEL), ("MaxSanityLevel", LEVEL)]);
    sheet.button("strong", "Faith and highest levels", "star", "999,999,999 Faith, and health, stamina and sanity at level 6.", json!({ "fields": strong }));
    sheet.button("bag", "Fill the bag", "bag", "9 objects of a different kind in each slot.", if bag_full.is_empty() { json!({}) } else { json!({ "panels": { "bag": bag_full } }) });
    let charms = sheet.unticked(&["charms"]);
    sheet.button("charms", "Every omamori", "ring", "All the charms, the hidden and the drawn ones too.", json!({ "panels": charms }));
    let read = sheet.unticked(&["letters", "characters", "enemies", "info", "puzzles", "lessons"]);
    sheet.button("journal", "Every letter and journal page", "book", "The documents, the monsters, the characters and the puzzles.", json!({ "panels": read }));
    let done = sheet.unticked(&["trophies"]);
    sheet.button("trophies", "Trophies: everything done", "trophy", "Each thing the trophies count is done.", json!({ "panels": done }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. Give the trophies one by one if you want them to look natural.".into());
    Ok(sheet)
}

/// What a slot of the bag gets.
const STACK: i64 = 9;
const KIND_NAMES: [&str; KINDS + 1] = ["Empty", "Object 1", "Object 2", "Object 3", "Object 4", "Object 5", "Object 6", "Object 7", "Object 8", "Object 9", "Object 10", "Object 11", "Object 12", "Object 13", "Object 14", "Object 15", "Object 16"];

const ENDINGS: [&str; 5] = ["Ending A: Coming Home to Roost", "Ending B", "Ending C", "Ending D: Ebisugaoka in Silence", "Ending E: The Great Space Invasion!"];

fn system_sheet(id: String, save: &Save) -> Sheet {
    let mut sheet = Sheet { id: id.clone(), file: id, name: "What every game shares".into(), place: "Every save".into(), panels_name: "Endings and extras", ..Sheet::default() };
    let seen = save.props.number("EndingClearedBit") as i64;
    let lines: Vec<Value> = ENDINGS.iter().enumerate().map(|(at, name)| toggle(at, name, seen >> at & 1 == 1)).collect();
    sheet.panels.push(panel("endings", "Endings seen", lines, "Each one opens more in a new game."));
    let left = sheet.unticked(&["endings"]);
    sheet.button("endings", "Every ending seen", "star", "New Game+ with everything it opens.", json!({ "panels": left }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet
}

// ---- The page ----

fn files_of(path: &Path) -> Result<Vec<PathBuf>> { saves_under(path, &is_save, "No SaveSlot1.sav here: choose the decrypted save of Silent Hill f.") }

fn read(file: &Path) -> Result<Save> {
    let save = Save::read(&files::read(file)?)?;
    if save.class.value != GAME && save.class.value != SYSTEM { bail!("This is not a decrypted save of Silent Hill f."); }
    Ok(save)
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in files_of(path)? {
        let id = files::name_of(&file);
        match read(&file).and_then(|save| if save.class.value == GAME { game_sheet(id, &save) } else { Ok(system_sheet(id, &save)) }) { Ok(sheet) => characters.push(sheet.json()), Err(error) => { failed.get_or_insert(error); } }
    }
    if characters.is_empty() { return Err(failed.unwrap_or_else(odd)) }
    Ok(json!({ "editor": "silent-hill-f", "characters": characters }))
}

pub fn catalog() -> Value { json!({}) }

fn change_player(save: &mut Props, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    if each(changes, "fields").next().is_none() { return Ok(()) }
    change(save, PLAYER, |player| {
        for (key, value) in each(changes, "fields") {
            let now = player.number(key) as i64;
            if key == "FaithValue" {
                let faith = clamp(value, 0, FAITH.max(now), "Faith")?;
                player.set(key, faith.into());
                done.push(format!("Faith = {faith}"));
            } else if let Some(at) = LEVELS.iter().position(|one| one.0 == key) {
                let level = clamp(value, 0, LEVEL.max(now), LEVELS[at].1)?;
                player.set(key, level.into());
                player.set(BOUGHT[at], level.into());
                done.push(format!("{} = {level}", LEVELS[at].1));
            } else if let Some((_, label)) = RATIOS.iter().find(|one| one.0 == key) {
                let value = clamp(value, 0, TOUGH.max(percent(player, key)), label)?;
                put_real(player, key, value as f32 / WHOLE as f32)?;
                done.push(format!("{label} = {value}"));
            } else { bail!("Unknown value {key}.") }
        }
        Ok(())
    })
}

fn change_bag(save: &mut Props, panels: &Value, done: &mut Vec<String>) -> Result<()> {
    if !touches(panels, &["bag", "weapons", "charms", "letters", "characters", "enemies", "info", "puzzles", "lessons", "keys"]) { return Ok(()) }
    change(save, BAG, |bag| {
        let mut lines = Vec::new();
        for (key, value) in each(panels, "bag") {
            let (at, what) = key.split_once('.').ok_or_else(odd)?;
            let Some(slot) = at.parse().ok().and_then(|at| bag.structs_mut("Consumables").nth(at)) else { return gone() };
            let (name, value) = if what == "kind" { ("IDIndex", clamp(value, 0, KINDS as i64, "Object")? - 1) } else { ("Quantity", clamp(value, 0, FULL.max(slot.number("Quantity") as i64), "How many")?) };
            slot.set(name, value.into());
            lines.push(format!("Slot {}: {}", at.parse::<i64>().unwrap_or(0) + 1, if what == "kind" { KIND_NAMES[(value + 1) as usize].to_string() } else { value.to_string() }));
        }
        counted(done, "Bag", lines);
        let mut lines = Vec::new();
        for (key, value) in each(panels, "weapons") {
            let (list, at) = key.split_once('.').filter(|one| WEAPONS.iter().any(|list| list.0 == one.0)).ok_or_else(odd)?;
            let Some(weapon) = at.parse().ok().and_then(|at| bag.structs_mut(list).nth(at)) else { return gone() };
            let value = clamp(value, 0, DURABLE.max(weapon.number("Durability") as i64), "Durability")?;
            put_real(weapon, "Durability", value as f32)?;
            lines.push(format!("Durability = {value}"));
        }
        counted(done, "Weapons", lines);
        let (mut lines, many) = (Vec::new(), flags(bag, "ViewedOmamories").len() as i64);
        for (key, value) in each(panels, "charms") {
            let Some(id) = key.parse::<i64>().ok().filter(|id| (0..many).contains(id)) else { bail!("Unknown omamori {key}.") };
            let owned = bag.structs("Omamories").position(|one| one.number("IDIndex") as i64 == id);
            let model = bag.structs("Omamories").next().cloned();
            let list = bag.list_mut("Omamories").ok_or_else(odd)?;
            match (on(value), owned) {
                (true, None) => {
                    let mut one = model.unwrap_or_else(|| Props(vec![Prop::whole_int("IDIndex")]));
                    one.set("IDIndex", id.into());
                    list.push(Data::Props(one));
                }
                (false, Some(at)) => { list.remove(at); }
                _ => continue,
            }
            lines.push(format!("Omamori {}: {}", id + 1, yes(on(value))));
        }
        // The charms Hinako wears are places in this list.
        let left = bag.structs("Omamories").count() as i64;
        if let Some(Data::List(worn)) = bag.get_mut("EquippedOmamories") {
            for one in worn { if let Data::Number(raw) = one { if i64::from(raw.as_slice().i32(0)?) >= left { *raw = (EMPTY as i32).to_le_bytes().to_vec(); } } }
        }
        counted(done, "Omamori", lines);
        for (list, id, title) in LISTS {
            let mut lines = Vec::new();
            for (key, value) in each(panels, id) {
                let Some(Data::List(all)) = bag.get_mut(list) else { return Err(odd()) };
                let Some(one) = key.parse::<usize>().ok().and_then(|at| all.get_mut(at)) else { return gone() };
                *one = Data::Bool(on(value));
                lines.push(format!("{title} {}: {}", key.parse::<i64>().unwrap_or(0) + 1, yes(on(value))));
            }
            counted(done, title, lines);
        }
        Ok(())
    })
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(files_of(path)?, changes)?;
    let mut save = read(&file)?;
    let (panels, mut done) = (changes.key("panels"), Vec::new());
    if save.class.value == SYSTEM {
        let mut seen = save.props.number("EndingClearedBit") as i64;
        for (key, value) in each(panels, "endings") {
            let Some(at) = key.parse::<usize>().ok().filter(|at| *at < ENDINGS.len()) else { bail!("Unknown ending {key}.") };
            seen = if on(value) { seen | 1 << at } else { seen & !(1 << at) };
            done.push(format!("{}: {}", ENDINGS[at], yes(on(value))));
        }
        if !done.is_empty() && !save.props.set("EndingClearedBit", seen.into()) { return Err(odd()) }
    } else {
        change_player(&mut save.props, changes, &mut done)?;
        change_bag(&mut save.props, panels, &mut done)?;
        for (key, value) in each(panels, "difficulty") {
            let Some((name, kind, label)) = DIFFICULTIES.iter().find(|one| one.0 == key) else { bail!("Unknown value {key}.") };
            let at = clamp(value, 0, HARD.len() as i64 - 1, label)? as usize;
            save.props.set(name, Data::Text(format!("{kind}::{}", HARD[at]).as_str().into()));
            done.push(format!("{label}: {}", HARD_NAMES[at]));
        }
        if each(panels, "trophies").next().is_some() {
            let mut lines = Vec::new();
            change(&mut save.props, TROPHIES, |trophies| {
                for (key, value) in each(panels, "trophies") {
                    let Some(one) = trophies.structs_mut("GameRecord").find(|one| one.text("RecordName") == key) else { bail!("Unknown trophy {key}.") };
                    let most = one.number("TargetCount") as i64;
                    one.set("IsCompleted", Data::Bool(on(value)));
                    one.set("HasStarted", Data::Bool(true));
                    one.set("CurrentCount", if on(value) { most } else { 0 }.into());
                    lines.push(format!("{}: {}", title(key), yes(on(value))));
                }
                Ok(())
            })?;
            counted(&mut done, "Trophies", lines);
        }
    }
    let written = keep(&file, &save.write(), |data| if Save::read(data)?.write() == data { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::super::gvas::made;
    use super::*;

    fn part(class: &str, props: &[Prop]) -> [Prop; 2] {
        let inside = [&[0][..], &Save::pack(&made::whole(&made::props(props)), &[0; 4])].concat();
        [made::text("Class", class), made::bytes("Data", inside)]
    }

    #[test]
    fn faith_bag_and_trophies_change() {
        let folder = tests_folder("silent-hill-f");
        let whole = |name: &str, value: i32| made::number(name, "IntProperty", value.to_le_bytes().to_vec());
        let real = |name: &str, value: f32| made::number(name, "FloatProperty", value.to_le_bytes().to_vec());
        let bag = part(BAG, &[
            made::list("FogWeapons", "Weapon", vec![made::props(&[real("Durability", 5.0), whole("IDIndex", 2)]), made::props(&[real("Durability", 5.0), whole("IDIndex", -1)])]),
            made::list("Omamories", "Omamori", vec![made::props(&[whole("IDIndex", 1)])]), made::flags("ViewedOmamories", &[false; 4]),
            made::list("Consumables", "Consumable", vec![made::props(&[whole("Quantity", 0), whole("IDIndex", -1)]); 2]),
            made::flags("Letters", &[true, false, false]), made::flags("KeyItems", &[false; 2]),
        ]);
        let mut player = part("/Script/GameNoce.NocePlayerState", &[whole("FaithValue", 10), whole("MaxHealthLevel", 1), whole("BuyHealthLevel", 1), real("HealthRatio", 0.5)]).to_vec();
        player.push(made::list("ComponentRecords", "Record", vec![made::props(&bag)]));
        let record = |name: &str, most: i32| made::props(&[made::text("RecordName", name), made::flag("IsCompleted", false), made::flag("HasStarted", false), whole("CurrentCount", 0), whole("TargetCount", most)]);
        let trophies = part(TROPHIES, &[made::list("GameRecord", "Record", vec![record("GetLetter_Doctor", 5), record("DamageInEmaArea", 1)])]);
        let game = made::props(&[made::text("LocationName", "WeddingHall"), made::text("ActionLevel", "ENoceActionLevel::Hard"), made::object("PlayerStateRecord", "Record", made::props(&player)), made::list("SubsystemRecord", "Record", vec![made::props(&trophies)])]);
        std::fs::write(folder.join("SaveSlot1.sav"), made::whole_save(GAME, &game)).unwrap();
        std::fs::write(folder.join("SaveSlotSystem.sav"), made::whole_save(SYSTEM, &made::props(&[whole("EndingClearedBit", 1)]))).unwrap();
        let sheets = || inspect(&folder).unwrap()["characters"].clone();
        for sheet in sheets().as_array().unwrap() {
            for preset in sheet["presets"].as_array().unwrap() {
                let mut changes = preset["changes"].clone();
                changes["character"] = sheet["id"].clone();
                apply(&folder, &changes).unwrap();
            }
        }
        for sheet in sheets().as_array().unwrap() { assert!(sheet["presets"].as_array().unwrap().is_empty(), "{}", sheet["presets"]) }
        let save = read(&folder.join("SaveSlot1.sav")).unwrap();
        let (player, bag) = (inner(&save.props, PLAYER).unwrap().props, inner(&save.props, BAG).unwrap().props);
        assert_eq!((player.number("FaithValue") as i64, player.number("BuyHealthLevel") as i64, bag.structs("Omamories").count(), flags(&bag, "KeyItems")), (FAITH, LEVEL, 4, vec![false, false]));
        apply(&folder, &json!({ "character": "SaveSlot1.sav", "panels": { "charms": { "0": 0 }, "difficulty": { "ActionLevel": 0 } } })).unwrap();
        assert_eq!(sheets()[0]["panels"][0]["entries"][0]["value"], 0);
        assert!(apply(&folder, &json!({ "character": "SaveSlot1.sav", "panels": { "charms": { "9": 1 } } })).is_err());
    }
}
