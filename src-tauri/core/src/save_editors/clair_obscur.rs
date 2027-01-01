//! Clair Obscur: Expedition 33 (EXPEDITION_0.sav, ue4savegame.dpx.sav): an
//! Unreal Engine 5.4 save. The first page is the expedition, the others are its members.
//! What the save holds comes from universal-save-editor (Lucasifium, GPL-3.0) and
//! CO-E33_Save_editor (Infarctus, GPL-3.0), the skills from E33-Randomizer (MIT).
use super::common::*;
use super::gvas::{Data, Props, Save};
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const PARTY: &str = "expedition";
const INVENTORY: &str = "InventoryItems";
const LEVELS: &str = "WeaponProgressions";
const LEARNED: &str = "PassiveEffectsProgressions";
const HEROES: &str = "CharactersCollection";
const GOLD: i64 = 999_999_999;
const STACK: i64 = 999;
/// The highest level of a weapon or a picto, and of a hero.
const TOP: i64 = 33;
const HERO_LEVEL: i64 = 99;
const POINTS: i64 = 9_999;
/// Four fights teach the Lumina of a picto.
const STEPS: i64 = 4;
const BOND: i64 = 7;
/// The game writes an attribute as a number of its list; 2 is never used.
const ATTRIBUTES: [(u8, &str); 5] = [(0, "Vitality"), (1, "Might"), (3, "Agility"), (4, "Defense"), (5, "Luck")];
/// The highest of an attribute, and the points each level gives: with more of them, the game takes all the points back.
const NATURAL: i64 = 99;
const PER_LEVEL: i64 = 3;
/// (the button, its name, what it is for, the three attributes that get 99 points at level 99)
const BUILDS: [(&str, &str, &str, [u8; 3]); 3] = [
    ("strong", "Level 99, attack", "99 in Might, Agility and Luck: everything the level 99 gives, and 9,999 Lumina points.", [1, 3, 5]),
    ("god", "God mode (to try)", "Level 99 with Vitality, Might and Agility at 99, full health, and the luminas that shield, heal and give turns and AP.", [0, 1, 3]),
    ("tank", "Level 99, defense", "99 in Vitality, Agility and Defense.", [0, 3, 4]),
];
/// How many times the game was finished: the New Game+.
const CYCLE: &str = "FinishedGameCount";
const CYCLES: i64 = 1_000_000;
const FULL: i64 = 99_999;
/// The people a bond is made with: the ones a finished game has at the highest level.
const FRIENDS: [u8; 5] = [1, 2, 4, 5, 7];
const ESQUIE: [&str; 5] = ["Esquie carries the expedition", "Break rocks", "Swim", "Swim through coral", "Fly"];
/// Luminas that only help: some others hurt whoever wears them.
const BEST: [&str; 22] = ["SecondChance", "AutoShell", "AutoRegen", "AutoPowerful", "AutoRush", "Cheater", "DoubleAP", "InitialAp+1A", "InitialAp+1B", "InitialAp+1C", "InitialAp+1D", "AP+1TurnStart", "Recovery",
    "AttackLifesteal", "AugmentedAttack", "Augmented1stStrike", "GreaterPowerful", "GreaterShell", "GreaterSpeed", "Painter", "OverPowered", "HealingParry"];
const LUMINAS: [&str; 3] = ["Pictos", "Pictos not in the game", "Developer pictos not in the game"];

fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

fn data() -> &'static Value {
    static DATA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/clair-obscur.json")).unwrap())
}

fn rows() -> impl Iterator<Item = (&'static str, &'static Value)> {
    data()["items"].as_object().into_iter().flatten().flat_map(|(category, rows)| crate::js::list(rows).iter().map(move |row| (category.as_str(), row)))
}

/// (category, id as the game writes it, name): the save does not always use the same capitals.
fn known(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    rows().find(|(_, row)| row[0].text().eq_ignore_ascii_case(id)).map(|(category, row)| (category, row[0].text(), row[1].text()))
}

/// Weapons and pictos have a level of their own.
fn grows(category: &str) -> bool { category.starts_with("Weapons") || LUMINAS.contains(&category) }

fn counted_one(category: &str) -> bool { !["Materials", "Tints", "Key items"].contains(&category) }

/// The game adds a number and an id to its names: "CurrentLevel_49_97AB…".
fn whole<'a>(props: &'a Props, name: &str) -> &'a str {
    props.0.iter().map(|prop| prop.name.value.as_str()).find(|key| key.strip_prefix(name).is_some_and(|rest| rest.is_empty() || rest.starts_with('_') && rest[1..].starts_with(|letter: char| letter.is_ascii_digit()))).unwrap_or("")
}

fn get<'a>(props: &'a Props, name: &str) -> Option<&'a Data> { props.get(whole(props, name)) }

fn get_mut<'a>(props: &'a mut Props, name: &str) -> Option<&'a mut Data> {
    let key = whole(props, name).to_string();
    props.get_mut(&key)
}

fn int(props: &Props, name: &str) -> i64 { props.number(whole(props, name)) as i64 }

fn set(props: &mut Props, name: &str, value: Data) -> Result<()> {
    let key = whole(props, name).to_string();
    if props.set(&key, value) { Ok(()) } else { Err(odd()) }
}

fn text(data: &Data) -> &str { if let Data::Text(text) = data { &text.value } else { "" } }

fn name(value: &str) -> Data { Data::Text(value.into()) }

fn small(value: i64) -> Data { Data::Number((value as i32).to_le_bytes().to_vec()) }

fn count(data: &Data) -> i64 { if let Data::Number(raw) = data { raw.as_slice().i32(0).unwrap_or(0).into() } else { 0 } }

fn map<'a>(props: &'a Props, name: &str) -> &'a [(Data, Data)] { if let Some(Data::Map(all)) = get(props, name) { all } else { &[] } }

fn map_mut<'a>(props: &'a mut Props, name: &str) -> Result<&'a mut Vec<(Data, Data)>> { if let Some(Data::Map(all)) = get_mut(props, name) { Ok(all) } else { Err(odd()) } }

fn names_in<'a>(props: &'a Props, name: &str) -> Vec<&'a str> { if let Some(Data::List(all)) = get(props, name) { all.iter().map(text).collect() } else { Vec::new() } }

fn put(all: &mut Vec<(Data, Data)>, id: &str, value: i64) {
    match all.iter_mut().find(|one| text(&one.0).eq_ignore_ascii_case(id)) { Some(one) => one.1 = small(value), None => all.push((name(id), small(value))) }
}

/// Adds or removes a name of a list.
fn tick(props: &mut Props, list: &str, id: &str, on: bool) -> Result<()> {
    let Some(Data::List(all)) = get_mut(props, list) else { return Err(odd()) };
    let held = all.iter().any(|one| text(one).eq_ignore_ascii_case(id));
    if on && !held { all.push(name(id)) } else if !on { all.retain(|one| !text(one).eq_ignore_ascii_case(id)) }
    Ok(())
}

fn structs<'a>(save: &'a Props, list: &str) -> Vec<&'a Props> { save.structs(whole(save, list)).collect() }

fn hero<'a>(save: &'a Props, id: &str) -> Option<&'a Props> {
    map(save, HEROES).iter().find(|one| text(&one.0) == id).and_then(|one| if let Data::Props(props) = &one.1 { Some(props) } else { None })
}

fn hero_mut<'a>(save: &'a mut Props, id: &str) -> Result<&'a mut Props> {
    match map_mut(save, HEROES)?.iter_mut().find(|one| text(&one.0) == id) { Some((_, Data::Props(props))) => Ok(props), _ => bail!("{id} is not in this expedition.") }
}

/// The hero is called Frey in the files, Gustave in the game.
fn shown(id: &str) -> &str { if id == "Frey" { "Gustave" } else { id } }

fn attribute(number: u8) -> String { format!("ECharacterAttribute::NewEnumerator{number}") }

/// "Bonus_LostGestrals" is "Bonus Lost Gestrals".
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for letter in name.chars() {
        if letter == '_' { out.push(' ') } else {
            if letter.is_ascii_uppercase() && out.chars().last().is_some_and(|last| last.is_ascii_lowercase()) { out.push(' ') }
            out.push(letter);
        }
    }
    out
}

/// The fights that have a name: the others are only numbers.
fn fights(save: &Props) -> Vec<(&str, bool)> {
    map(save, "BattledEnemies").iter().map(|(id, done)| (text(id), matches!(done, Data::Bool(true)))).filter(|(id, _)| !id.starts_with("ObjectID") && *id != "None").collect()
}

// ---- The page ----

fn party_sheet(save: &Props, file: &str) -> Sheet {
    let mut sheet = Sheet { id: PARTY.into(), file: file.into(), name: "The expedition".into(), place: place_name(save), panels_name: "Travel, luminas and trophies", ..Sheet::default() };
    let gold = int(save, "Gold");
    sheet.fields.push(labeled(field("Gold", gold, "Expedition", 0, GOLD.max(gold)), "Chroma (money)"));
    let cycle = save.number(CYCLE) as i64;
    sheet.fields.push(noted(endless(labeled(field("Cycle", cycle, "Expedition", 0, CYCLES.max(cycle)), "New Game+"), 10), "0 for the first game, 1 for New Game+, 2 for New Game++…"));
    let levels: Vec<(String, i64)> = structs(save, LEVELS).iter().map(|one| (get(one, "DefinitionID").map(text).unwrap_or("").to_lowercase(), int(one, "CurrentLevel"))).collect();
    let level = |id: &str| levels.iter().find(|one| one.0 == id.to_lowercase()).map(|one| one.1);
    let learned: Vec<String> = structs(save, LEARNED).iter().filter(|one| matches!(get(one, "IsLearnt"), Some(Data::Bool(true)))).map(|one| get(one, "PassiveEffectName").map(text).unwrap_or("").to_lowercase()).collect();
    let (mut held, mut grown) = (Vec::new(), Map::new());
    for (id, many) in map(save, INVENTORY) {
        let (id, many) = (text(id), count(many));
        held.push(id.to_lowercase());
        let Some((category, _, name)) = known(id) else { continue };
        if let (true, Some(now)) = (grows(category), level(id)) {
            let mut one = single(id, id, name, category);
            one["level"] = now.into();
            one["levelMax"] = TOP.max(now).into();
            one["editable"] = true.into();
            if now < TOP { grown.insert(id.into(), TOP.into()); }
            sheet.items.push(one);
        } else if counted_one(category) { sheet.items.push(single(id, id, name, category)) } else { sheet.items.push(stack(id, id, name, category, many, STACK)) }
    }
    let can_grow = !levels.is_empty();
    sheet.add = data()["items"].as_object().into_iter().flatten().map(|(category, _)| category.as_str()).filter(|category| can_grow || !grows(category)).collect();
    if !can_grow { sheet.warnings.push("This game has no picto yet: get the first one in the game, then the editor can add the others and the weapons.".into()) }

    let places: Vec<&str> = std::iter::once("Stay where I am").chain(crate::js::list(&data()["places"]).iter().map(|one| one[2].text())).collect();
    sheet.panels.push(panel("travel", "Travel", vec![choice("to", "Start the game at", Some(0), &places)], "The game starts there the next time it loads this save. Places the story has not opened yet can block you: the backup brings you back."));
    let taught: Vec<Value> = rows().filter(|(category, row)| LUMINAS.contains(category) && held.contains(&row[0].text().to_lowercase())).map(|(_, row)| toggle(row[0].text(), row[1].text(), learned.contains(&row[0].text().to_lowercase()))).collect();
    if !taught.is_empty() && !learned.is_empty() { sheet.panels.push(panel("luminas", "Luminas learned", taught, "A learned picto becomes a Lumina that everyone can wear.")) }
    let progress = save.props(whole(save, "ExplorationProgression"));
    let flying = progress.map(|props| names_in(props, "WorldMapCapacities")).unwrap_or_default();
    if progress.is_some_and(|props| get(props, "WorldMapCapacities").is_some()) {
        sheet.panels.push(panel("esquie", "Esquie", ESQUIE.iter().enumerate().map(|(at, name)| toggle(at, name, flying.iter().any(|one| one.ends_with(&format!("NewEnumerator{at}"))))).collect(), "What Esquie can do on the Continent. The story gives them in this order."));
    }
    let bonds: Vec<i64> = map(save, "Relationship_Level").iter().filter(|(who, _)| FRIENDS.iter().any(|friend| text(who).ends_with(&format!("NewEnumerator{friend}")))).map(|(_, level)| count(level)).collect();
    if !bonds.is_empty() { sheet.panels.push(panel("bonds", "Bonds", vec![noted(toggle("all", "Every bond at level 7", bonds.iter().all(|level| *level >= BOND)), &format!("{} of {} done", bonds.iter().filter(|level| **level >= BOND).count(), bonds.len()))], "")) }
    let fought: Vec<Value> = fights(save).into_iter().map(|(id, done)| toggle(id, &spaced(id), done)).collect();
    if !fought.is_empty() { sheet.panels.push(panel("fights", "Fights won", fought, "Untick a fight to have it again.")) }

    let all = |categories: &[&str]| -> Vec<Value> {
        rows().filter(|(category, row)| categories.iter().any(|start| category.starts_with(start) && (*start != "Pictos" || *category == "Pictos")) && !category.ends_with("not in the game") && !held.contains(&row[0].text().to_lowercase()))
            .map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": 1, "copies": 1, "level": if grows(category) { TOP } else { 0 } })).collect()
    };
    let cut: Vec<Value> = rows().filter(|(category, row)| category.ends_with("not in the game") && !held.contains(&row[0].text().to_lowercase())).map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": 1, "copies": 1, "level": TOP })).collect();
    let money = sheet.below(&[("Gold", GOLD)]);
    let stock: Vec<Value> = rows().filter(|(category, row)| ["Materials", "Tints"].contains(category) && row[0] != "Consumable_SkillPoint" && !held.contains(&row[0].text().to_lowercase())).map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": STACK, "copies": 1 })).collect();
    let full: Map<String, Value> = sheet.items.iter().filter(|item| ["Materials", "Tints"].contains(&item["category"].text()) && item["quantity"].as_i64() < Some(STACK)).map(|item| (item["ref"].string(), STACK.into())).collect();
    sheet.button("money", "Infinite chroma", "coin", "999,999,999 chroma.", json!({ "fields": money }));
    sheet.button("materials", "999 of every material and tint", "ore", "Catalysts, Colours of Lumina, Recoats, Shapes and tints.", json!({ "quantities": full, "add": stock }));
    if can_grow {
        sheet.button("weapons", "Every weapon", "sword", "The weapons of everyone, at level 33.", json!({ "add": all(&["Weapons"]) }));
        sheet.button("pictos", "Every picto", "gem", "All the pictos, at level 33.", json!({ "add": all(&["Pictos"]) }));
        sheet.button("levels", "Weapons and pictos at level 33", "star", "The ones you already have.", json!({ "levels": grown }));
    }
    let left = sheet.unticked(&["luminas"]);
    sheet.button("luminas", "Learn every Lumina", "spell", "The Lumina of each picto you have, without the four fights.", json!({ "panels": left }));
    sheet.button("outfits", "Every outfit and hairstyle", "body", "The ones of the editions, of the merchants and of the bosses too.", json!({ "add": all(&["Outfits", "Hairstyles"]) }));
    sheet.button("skills", "Gradient attacks and feet of Monoco", "fist", "Everything that teaches a skill.", json!({ "add": all(&["Skills to unlock"]) }));
    if can_grow { sheet.button("cut", "What nobody can get (to try)", "relic", "The weapons and pictos left in the files of the game but never given, the ones of the developers included (Test, full stats…).", json!({ "add": cut })) }
    let mut trophies = json!({ "add": all(&["Journals", "Music records"]) });
    let bonds = sheet.unticked(&["bonds"]);
    if !bonds.is_empty() { trophies["panels"] = bonds.into() }
    sheet.button("trophies", "Trophies: journals, records and bonds", "trophy", "Every journal, every music record, and the bonds at level 7.", trophies);
    let moves = sheet.unticked(&["esquie"]);
    sheet.button("esquie", "Esquie can do everything", "map", "Swim, dive and fly on the Continent.", json!({ "panels": moves }));
    sheet.about = vec![json!(["Play time", hours(save.number(whole(save, "TimePlayed")) as i64)]), json!(["Members", map(save, HEROES).len().to_string()])];
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet
}

fn place_name(save: &Props) -> String {
    let level = get(save, "MapToLoad").map(text).unwrap_or("");
    crate::js::list(&data()["places"]).iter().find(|one| one[0] == level).map(|one| one[2].string()).unwrap_or_else(|| spaced(level))
}

/// The points put in an attribute.
fn points(props: &Props, number: u8) -> i64 {
    map(props, "AssignedAttributePoints").iter().find(|one| text(&one.0) == attribute(number)).map_or(0, |one| count(&one.1))
}

fn hero_sheet(id: &str, props: &Props, learned: &[String], file: &str) -> Sheet {
    let mut sheet = Sheet { id: id.into(), file: file.into(), name: shown(id).into(), place: format!("Level {}", int(props, "CurrentLevel")), panels_name: "Skills and luminas", ..Sheet::default() };
    let push = |sheet: &mut Sheet, key: &str, label: &str, group: &str, most: i64| if get(props, key).is_some() { let value = int(props, key); sheet.fields.push(labeled(field(key, value, group, 0, most.max(value)), label)) };
    push(&mut sheet, "CurrentLevel", "Level", "Level", HERO_LEVEL);
    push(&mut sheet, "AvailableActionPoints", "Skill points to spend", "Level", STACK);
    push(&mut sheet, "LuminaFromConsumables", "Lumina points (Colours of Lumina)", "Level", POINTS);
    push(&mut sheet, "CurrentHP", "Health now", "Health", FULL);
    push(&mut sheet, "CurrentMP", "AP now", "Health", STACK);
    for (number, label) in ATTRIBUTES {
        let value = points(props, number);
        sheet.fields.push(labeled(field(&format!("a{number}"), value, "Attributes", 0, NATURAL.max(value)), label));
    }
    sheet.warnings.push(format!("A level gives {PER_LEVEL} attribute points: {} at level {}. With more, the game puts them all back to 0, so the editor does not write them.", int(props, "CurrentLevel") * PER_LEVEL, int(props, "CurrentLevel")));
    let skills = names_in(props, "UnlockedSkills");
    let lines: Vec<Value> = crate::js::list(&data()["skills"][id]).iter().map(|row| toggle(row[0].text(), row[1].text(), skills.contains(&row[0].text()))).collect();
    if !lines.is_empty() { sheet.panels.push(panel("skills", "Skills", lines, "")) }
    let worn = names_in(props, "EquippedPassiveEffects");
    let lines: Vec<Value> = rows().filter(|(category, row)| *category == "Pictos" && learned.contains(&row[0].text().to_lowercase())).map(|(_, row)| toggle(row[0].text(), row[1].text(), worn.iter().any(|one| one.eq_ignore_ascii_case(row[0].text())))).collect();
    if !lines.is_empty() { sheet.panels.push(panel("worn", "Luminas worn", lines, "Each one costs Lumina points: give yourself enough of them.")) }

    let wear: Map<String, Value> = BEST.iter().filter(|id| learned.contains(&id.to_lowercase()) && !worn.iter().any(|one| one.eq_ignore_ascii_case(id))).map(|id| (id.to_string(), 1.into())).collect();
    for (button, name, about, best) in BUILDS {
        let mut fields = sheet.below(&[("CurrentLevel", HERO_LEVEL), ("LuminaFromConsumables", POINTS), ("AvailableActionPoints", NATURAL)]);
        if button == "god" { fields.extend(sheet.below(&[("CurrentHP", FULL)])) }
        for (number, _) in ATTRIBUTES {
            fields.insert(format!("a{number}"), if best.contains(&number) { NATURAL } else { 0 }.into());
        }
        let mut changes = json!({ "fields": fields });
        if button == "god" && !wear.is_empty() { changes["panels"] = json!({ "worn": wear }) }
        sheet.button(button, name, match button { "god" => "shield", "tank" => "heart", _ => "star" }, about, changes);
    }
    let skills = sheet.unticked(&["skills"]);
    sheet.button("skills", "Every skill", "spell", "All the skills of this member.", json!({ "panels": skills }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes.".into());
    sheet
}

fn is_file(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".sav") && (name.starts_with("ue4savegame.") || name.starts_with("expedition_"))
}

/// The save of a game: the others of the folder are the list of the slots and the settings.
fn read(path: &Path) -> Result<(PathBuf, Save)> {
    let mut failed = None;
    for file in saves_under(path, &is_file, "No save of the game here: choose the decrypted save whose folder is named EXPEDITION0, EXPEDITION1…")? {
        match files::read(&file).and_then(|data| Save::read(&data)) {
            Ok(save) if save.class.value.contains("BP_SaveGameObject") && get(&save.props, HEROES).is_some() => return Ok((file, save)),
            Ok(_) => {}
            Err(error) => { failed.get_or_insert(error); }
        }
    }
    Err(failed.unwrap_or_else(|| Error::new("This file only holds the settings or the list of the games. Choose the save whose folder is named EXPEDITION0, EXPEDITION1…")))
}

pub fn inspect(path: &Path) -> Result {
    let (file, save) = read(path)?;
    let file = files::name_of(&file);
    let learned: Vec<String> = structs(&save.props, LEARNED).iter().filter(|one| matches!(get(one, "IsLearnt"), Some(Data::Bool(true)))).map(|one| get(one, "PassiveEffectName").map(text).unwrap_or("").to_lowercase()).collect();
    let mut characters = vec![party_sheet(&save.props, &file).json()];
    characters.extend(map(&save.props, HEROES).iter().filter_map(|(id, props)| if let Data::Props(props) = props { Some(hero_sheet(text(id), props, &learned, &file).json()) } else { None }));
    Ok(json!({ "editor": "clair-obscur", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(data()["items"].as_object().into_iter().flatten().map(|(category, rows)| (category.clone(), crate::js::list(rows).iter().map(|row| offer(row[0].clone(), row[1].text(), if grows(category) { TOP as u32 } else { 0 }, false)).collect())).collect())
}

// ---- Changes ----

/// A new entry of a list, made from the first one.
fn like_first(save: &mut Props, list: &str, id: (&str, &str), values: &[(&str, Data)]) -> Result<()> {
    let list = whole(save, list).to_string();
    let mut one = save.structs(&list).next().cloned().ok_or_else(|| Error::new("This game has no picto yet: get the first one in the game."))?;
    set(&mut one, id.0, name(id.1))?;
    for (key, value) in values { set(&mut one, key, value.clone())? }
    save.list_mut(&list).ok_or_else(odd)?.push(Data::Props(one));
    Ok(())
}

fn set_level(save: &mut Props, id: &str, level: i64) -> Result<()> {
    let list = whole(save, LEVELS).to_string();
    let held = save.structs_mut(&list).find(|one| get(one, "DefinitionID").is_some_and(|held| text(held).eq_ignore_ascii_case(id)));
    if let Some(one) = held { return set(one, "CurrentLevel", level.into()) }
    like_first(save, LEVELS, ("DefinitionID", id), &[("CurrentLevel", level.into())])
}

fn learn(save: &mut Props, id: &str, on: bool) -> Result<()> {
    let list = whole(save, LEARNED).to_string();
    let steps = if on { STEPS } else { 0 };
    let held = save.structs_mut(&list).find(|one| get(one, "PassiveEffectName").is_some_and(|held| text(held).eq_ignore_ascii_case(id)));
    if let Some(one) = held {
        set(one, "IsLearnt", Data::Bool(on))?;
        return set(one, "LearntSteps", steps.into());
    }
    if !on { return Ok(()) }
    like_first(save, LEARNED, ("PassiveEffectName", id), &[("IsLearnt", Data::Bool(true)), ("LearntSteps", steps.into())])
}

fn change_party(save: &mut Props, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        if key == "Cycle" {
            let cycle = clamp(value, 0, CYCLES.max(save.number(CYCLE) as i64), "New Game+")?;
            if !save.put_int(CYCLE, "Gold", cycle as i32) { return Err(odd()) }
            done.push(format!("New Game+ = {cycle}"));
            continue;
        }
        if key != "Gold" { bail!("Unknown value {key}.") }
        let gold = clamp(value, 0, GOLD.max(int(save, "Gold")), "Chroma")?;
        set(save, "Gold", gold.into())?;
        done.push(format!("Chroma = {gold}"));
    }
    let mut lines = Vec::new();
    let mut wanted: Map<String, Value> = changes.key("quantities").as_object().cloned().unwrap_or_default();
    for at in list(changes, "remove") { wanted.insert(at.string(), 0.into()); }
    for (id, value) in &wanted {
        let Some((category, _, label)) = known(id) else { bail!("Unknown item {id}.") };
        let bag = map_mut(save, INVENTORY)?;
        let Some(at) = bag.iter().position(|one| text(&one.0).eq_ignore_ascii_case(id)) else { return gone() };
        let value = clamp(value, 0, STACK.max(count(&bag[at].1)), "Quantity")?;
        if value > 0 { bag[at].1 = small(value) } else {
            bag.remove(at);
            if grows(category) {
                if structs(save, LEVELS).len() < 2 { bail!("{label} is the only one left: keep it.") }
                if map(save, HEROES).iter().any(|(_, hero)| matches!(hero, Data::Props(props) if map(props, "EquippedItemsPerSlot").iter().any(|(_, worn)| text(worn).eq_ignore_ascii_case(id)))) { return worn(label) }
                let list = whole(save, LEVELS).to_string();
                save.list_mut(&list).ok_or_else(odd)?.retain(|one| !matches!(one, Data::Props(one) if get(one, "DefinitionID").is_some_and(|held| text(held).eq_ignore_ascii_case(id))));
            }
        }
        lines.push(if value == 0 { format!("{label} removed") } else { format!("{label} x{value}") });
    }
    counted(done, "Items", lines);
    let mut lines = Vec::new();
    for (id, level, _) in upgrades(changes) {
        let Some((category, _, label)) = known(id).filter(|one| grows(one.0)) else { bail!("Unknown item {id}.") };
        let level = clamp(level, 1, TOP, category)?;
        set_level(save, id, level)?;
        lines.push(upgraded(label, level as u32, ""));
    }
    counted(done, "Levels", lines);
    let mut lines = Vec::new();
    for one in list(changes, "add") {
        let Some((category, id, label)) = known(one.key("id").text()) else { bail!("Unknown item {}.", one.key("id").text()) };
        if grows(category) { set_level(save, id, clamp_or(one.key("level"), 1, 0, TOP, "Level")?.max(1))? }
        let most = if counted_one(category) { 1 } else { STACK };
        let quantity = clamp_or(one.key("quantity"), 1, 1, STACK, "Quantity")?;
        let bag = map_mut(save, INVENTORY)?;
        let held = bag.iter().find(|one| text(&one.0).eq_ignore_ascii_case(id)).map_or(0, |one| count(&one.1));
        let total = (held + quantity).min(most).max(held);
        put(bag, id, total);
        lines.push(added(label, (total > 1).then_some(total), 1));
    }
    counted(done, "New items", lines);
    let panels = changes.key("panels");
    for (_, value) in each(panels, "travel") {
        let at = clamp(value, 0, crate::js::list(&data()["places"]).len() as i64, "Place")?;
        if at == 0 { continue }
        let place = &data()["places"][at as usize - 1];
        set(save, "MapToLoad", name(place[0].text()))?;
        let tag = whole(save, "SpawnPointTagToLoadAt").to_string();
        set(save.props_mut(&tag).ok_or_else(odd)?, "TagName", name(place[1].text()))?;
        done.push(format!("Start at: {}", place[2].text()));
    }
    let mut lines = Vec::new();
    for (id, value) in each(panels, "luminas") {
        let Some((_, id, label)) = known(id).filter(|one| LUMINAS.contains(&one.0)) else { bail!("Unknown Lumina {id}.") };
        learn(save, id, on(value))?;
        lines.push(format!("{label}: {}", yes(on(value))));
    }
    counted(done, "Luminas", lines);
    if each(panels, "esquie").next().is_some() {
        let progress = whole(save, "ExplorationProgression").to_string();
        let props = save.props_mut(&progress).ok_or_else(odd)?;
        for (at, value) in each(panels, "esquie") {
            let Some(label) = at.parse::<usize>().ok().and_then(|at| ESQUIE.get(at)) else { bail!("Unknown value {at}.") };
            tick(props, "WorldMapCapacities", &format!("E_WorldMapExplorationCapacity::NewEnumerator{at}"), on(value))?;
            done.push(format!("{label}: {}", yes(on(value))));
        }
    }
    if each(panels, "bonds").any(|(_, value)| on(value)) {
        for (who, level) in map_mut(save, "Relationship_Level")? {
            if FRIENDS.iter().any(|friend| text(who).ends_with(&format!("NewEnumerator{friend}"))) && count(level) < BOND { *level = small(BOND) }
        }
        done.push("Bonds at level 7".into());
    }
    let mut lines = Vec::new();
    for (id, value) in each(panels, "fights") {
        let Some(one) = map_mut(save, "BattledEnemies")?.iter_mut().find(|one| text(&one.0) == id) else { return gone() };
        one.1 = Data::Bool(on(value));
        lines.push(format!("{}: {}", spaced(id), if on(value) { "won" } else { "to fight again" }));
    }
    counted(done, "Fights", lines);
    Ok(())
}

fn change_hero(id: &str, props: &mut Props, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        if let Some((number, label)) = key.strip_prefix('a').and_then(|number| number.parse::<u8>().ok()).and_then(|number| ATTRIBUTES.iter().find(|one| one.0 == number)) {
            let points = map_mut(props, "AssignedAttributePoints")?;
            let value = clamp(value, 0, NATURAL, label)?;
            put(points, &attribute(*number), value);
            done.push(format!("{}: {label} = {value}", shown(id)));
            continue;
        }
        let (label, most) = match key { "CurrentLevel" => ("level", HERO_LEVEL), "AvailableActionPoints" => ("skill points", STACK), "LuminaFromConsumables" => ("Lumina points", POINTS), "CurrentHP" => ("health", FULL), "CurrentMP" => ("AP", STACK), _ => bail!("Unknown value {key}.") };
        let value = clamp(value, i64::from(["CurrentLevel", "CurrentHP"].contains(&key)), most.max(int(props, key)), label)?;
        set(props, key, value.into())?;
        // The experience counts from the level.
        if key == "CurrentLevel" { set(props, "CurrentExperience", 0.into())? }
        done.push(format!("{}: {label} = {value}", shown(id)));
    }
    let (spent, most) = (ATTRIBUTES.iter().map(|(number, _)| points(props, *number)).sum::<i64>(), int(props, "CurrentLevel") * PER_LEVEL);
    if spent > most && each(changes, "fields").any(|(key, _)| key == "CurrentLevel" || key.starts_with('a')) {
        bail!("{} has {spent} attribute points, and level {} gives {most}: the game would put them all back to 0. Lower an attribute, or raise the level.", shown(id), int(props, "CurrentLevel"));
    }
    let mut lines = Vec::new();
    for (skill, value) in each(changes.key("panels"), "skills") {
        let Some(row) = crate::js::list(&data()["skills"][id]).iter().find(|row| row[0] == skill) else { bail!("Unknown skill {skill}.") };
        tick(props, "UnlockedSkills", skill, on(value))?;
        if !on(value) { tick(props, "EquippedSkills", skill, false)? }
        lines.push(format!("{}: {}", row[1].text(), yes(on(value))));
    }
    counted(done, "Skills", lines);
    let mut lines = Vec::new();
    for (lumina, value) in each(changes.key("panels"), "worn") {
        let Some((_, lumina, label)) = known(lumina).filter(|one| one.0 == "Pictos") else { bail!("Unknown Lumina {lumina}.") };
        tick(props, "EquippedPassiveEffects", lumina, on(value))?;
        lines.push(format!("{label}: {}", yes(on(value))));
    }
    counted(done, "Luminas worn", lines);
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut save) = read(path)?;
    let mut done = Vec::new();
    match changes.key("character").text() {
        PARTY => change_party(&mut save.props, changes, &mut done)?,
        id => {
            let known = hero(&save.props, id).is_some();
            if !known { bail!("{id} is not in this expedition.") }
            change_hero(id, hero_mut(&mut save.props, id)?, changes, &mut done)?;
        }
    }
    let written = keep(&file, &save.write(), |data| if Save::read(data)?.write() == data { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::gvas::made;
    use super::*;

    fn whole_int(name: &str, value: i32) -> super::super::gvas::Prop { made::number(name, "IntProperty", value.to_le_bytes().to_vec()) }

    fn game() -> Vec<u8> {
        let numbers = |all: &[(&str, i64)]| all.iter().map(|(id, many)| (name(id), small(*many))).collect::<Vec<_>>();
        let hero = made::props(&[whole_int("CurrentLevel_49_97AB", 3), whole_int("CurrentExperience_9_F9C7", 40), whole_int("LuminaFromConsumables_210_7CAC", 0), made::pairs("AssignedAttributePoints_190_4E4B", numbers(&[("ECharacterAttribute::NewEnumerator0", 2)])),
            made::names("UnlockedSkills_197_FAA1", &["Combo1_Gustave"]), made::names("EquippedSkills_201_05B6", &[]), made::names("EquippedPassiveEffects_176_BE66", &[])]);
        let props = made::props(&[whole_int("Gold", 5), made::text("MapToLoad", "Level_Lumiere_Main_V2"), made::object("SpawnPointTagToLoadAt", "GameplayTag", made::props(&[made::text("TagName", "Level.SpawnPoint.Generic.Dynamic")])),
            made::pairs(HEROES, vec![(name("Frey"), Data::Props(hero))]), made::pairs(INVENTORY, numbers(&[("Noahram", 1), ("Consumable_Respec", 2), ("dodger", 1)])),
            made::pairs("BattledEnemies", vec![(name("FirstLancelier"), Data::Bool(true)), (name("ObjectID_1"), Data::Bool(true))]),
            made::list(LEVELS, "S_Weapon", vec![made::props(&[made::text("DefinitionID_3_60EB", "Noahram"), whole_int("CurrentLevel_6_227A", 1)]), made::props(&[made::text("DefinitionID_3_60EB", "Dodger"), whole_int("CurrentLevel_6_227A", 4)])]),
            made::list(LEARNED, "S_Passive", vec![made::props(&[made::text("PassiveEffectName_3_A92D", "Dodger"), made::flag("IsLearnt_9_2561", false), whole_int("LearntSteps_6_A14D", 1)])])]);
        made::whole_save("/Game/Gameplay/Save/SaveObjects/BP_SaveGameObject_V7.BP_SaveGameObject_V7_C", &props)
    }

    #[test]
    fn every_button_works_and_the_other_files_are_left() {
        let folder = tests_folder("clair-obscur");
        std::fs::write(folder.join("ue4savegame.dpx.sav"), game()).unwrap();
        for sheet in inspect(&folder).unwrap()["characters"].as_array().unwrap() {
            for preset in crate::js::list(&sheet["presets"]) {
                let mut changes = preset["changes"].clone();
                changes["character"] = sheet["id"].clone();
                apply(&folder, &changes).unwrap();
            }
        }
        let after = inspect(&folder).unwrap()["characters"].clone();
        assert_eq!((after[0]["fields"][0]["value"].as_i64(), after[1]["name"].as_str(), after[1]["place"].as_str()), (Some(GOLD), Some("Gustave"), Some("Level 99")));
        let total: usize = rows().filter(|(_, row)| row[0] != "Consumable_SkillPoint").count() - rows().filter(|(category, _)| *category == "Key items").count();
        assert_eq!(after[0]["inventory"].as_array().unwrap().len(), total, "each thing is there once");
        let save = Save::read(&std::fs::read(folder.join("ue4savegame.dpx.sav")).unwrap()).unwrap();
        let arm = crate::js::list(&after[0]["inventory"]).iter().find(|item| item["category"].text().starts_with("Weapons")).unwrap();
        assert_eq!((arm["level"].as_i64(), arm["levelMax"].as_i64()), (Some(TOP), Some(TOP)), "the page reads a number");
        assert_eq!(structs(&save.props, LEVELS).len(), rows().filter(|one| grows(one.0)).count());
        assert!(structs(&save.props, LEVELS).iter().all(|one| int(one, "CurrentLevel") == TOP));
        // Too many points are refused, and the New Game+ can be written in a first game.
        let cycle = |value: i64| apply(&folder, &json!({ "character": PARTY, "fields": { "Cycle": value } }));
        cycle(7).unwrap();
        cycle(12_000).unwrap();
        assert_eq!(Save::read(&std::fs::read(folder.join("ue4savegame.dpx.sav")).unwrap()).unwrap().props.number(CYCLE) as i64, 12_000);
        assert!(apply(&folder, &json!({ "character": "Frey", "fields": { "CurrentLevel": 50 } })).unwrap_err().message.contains("gives 150"));
        apply(&folder, &json!({ "character": PARTY, "panels": { "travel": { "to": 2 }, "fights": { "FirstLancelier": 0 } }, "remove": ["Noahram"] })).unwrap();
        let after = inspect(&folder).unwrap()["characters"][0].clone();
        assert_eq!(after["place"], "Camp");
        assert!(crate::js::list(&after["inventory"]).iter().all(|item| item["id"] != "Noahram"));
        assert!(apply(&folder, &json!({ "character": PARTY, "add": [{ "id": "Nothing" }] })).is_err());
        assert!(apply(&folder, &json!({ "character": "Lune", "fields": { "CurrentLevel": 5 } })).is_err());
        std::fs::write(folder.join("ue4savegame.dpx.sav"), made::whole_save("/Game/BP_jRPG_SavesContainer_C", &made::props(&[whole_int("Gold", 1)]))).unwrap();
        assert!(inspect(&folder).unwrap_err().message.contains("EXPEDITION0"));
    }
    #[test]
    fn a_folder_of_slots_is_a_choice() {
        let folder = tests_folder("clair-obscur-slots");
        for name in ["sdimg_EXPEDITION0", "sdimg_BackupEXPEDITION0", "sdimg_SavesContainer"] { std::fs::create_dir_all(folder.join(name)).unwrap(); }
        for name in ["sdimg_EXPEDITION0", "sdimg_BackupEXPEDITION0"] { std::fs::write(folder.join(name).join("ue4savegame.dpx.sav"), game()).unwrap(); }
        std::fs::write(folder.join("sdimg_SavesContainer/ue4savegame.dpx.sav"), made::whole_save("/Game/BP_jRPG_SavesContainer_C", &made::props(&[whole_int("Gold", 1)]))).unwrap();
        let lines = super::super::choices("clair-obscur", std::slice::from_ref(&folder));
        assert_eq!(lines.iter().map(|line| line["error"].is_null()).collect::<Vec<_>>(), [true, true, false]);
    }
}
