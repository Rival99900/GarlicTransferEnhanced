//! Aliens: Fireteam Elite 1 and 2 (`char` and `hardcore` saves).
//!
//! GarlicTransfer Enhanced's own editor. The save is a JSON text whose bytes are mixed
//! with 0x42, except the last one: AFE2SaveEditor by gurudennis (MIT) showed it, and its
//! list gave most things of the second game. The ones of the first game come from the
//! saves of a tester.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MIX: u8 = 0x42;
const MOST_MONEY: i64 = 999_999;
const MOST_COPIES: i64 = 999;
/// What the second game writes for a thing that never runs out.
const ENDLESS: i64 = i32::MAX as i64;
const BEST_TIER: i64 = 11;
const WEAPON_LEVEL: i64 = 5;
const MOST_PRESTIGE: i64 = 100;
const RESOURCES: &str = "/Game/Blueprints/Resources/";
const DIFFICULTIES: [(&str, &str); 5] = [("Easy", "Casual"), ("Normal", "Standard"), ("Hard", "Intense"), ("Extreme", "Extreme"), ("Insane", "Insane")];
const CARDS: &str = "Challenge cards";
const CONSUMABLES: &str = "Consumables";
/// The categories kept with the attachments and not with the things to wear.
const MODS: [&str; 5] = ["Attachments", "Weapon perks", "Class perks", "Emotes", CONSUMABLES];
const LOOKS: [&str; 6] = ["Weapon colours", "Decals", "Headgear", "Outfits", "Outfit patterns", "Intel"];

/// What is not the same in the two games.
struct Rules {
    id: &'static str, data: &'static str,
    /// (key, label, class)
    money: [(&'static str, &'static str, &'static str); 3],
    /// The level a class stops at, and the experience it takes.
    class: (i64, i64), weapon: i64,
}

const ONE: Rules = Rules {
    id: "aliens-fireteam-elite", data: "one",
    money: [("cash", "Credits", "Resource_Common_Cash"), ("scrip", "Rep Scrip", "Resource_Common_RepScrip"), ("tokens", "Point Defense tokens", "Resource_Rare_PointDefense_Tokens")],
    class: (8, 200_000), weapon: 90_000,
};
const TWO: Rules = Rules {
    id: "aliens-fireteam-elite-2", data: "two",
    money: [("cash", "Credits", "Resource_Common_Cash"), ("converted", "Converted credits", "Resource_Common_ConvertedCash"), ("tokens", "Horde mode tokens", "Resource_Rare_HordeMode_Tokens")],
    class: (10, 100_000), weapon: 25_000,
};

impl Rules {
    fn table(&self) -> &'static Value {
        static DATA: OnceLock<Table> = OnceLock::new();
        &DATA.get_or_init(|| table("aliens-fireteam")).0[self.data]
    }
    fn categories(&self) -> Vec<&'static str> { self.table()["items"].as_object().into_iter().flatten().map(|(name, _)| name.as_str()).collect() }
    /// (category, name) of a thing.
    fn known(&self, class: &str) -> Option<(&'static str, &'static str)> {
        self.table()["items"].as_object()?.iter().find_map(|(category, rows)| crate::js::list(rows).iter().find(|row| row[0] == class).map(|row| (category.as_str(), row[1].text())))
    }
    fn endless(&self, category: &str) -> bool { category == CONSUMABLES && self.id == TWO.id }
    fn stacks(&self, category: &str) -> bool { category == CARDS || category == CONSUMABLES && !self.endless(category) }
}

/// The last part of a class, in words.
fn short(class: &str) -> String {
    let name = class.rsplit('.').next().unwrap_or(class).trim_end_matches("_C").trim_end_matches("_V2");
    name.trim_start_matches("Player_").trim_start_matches("Venus_").replace('_', " ")
}

fn class_of(name: &str) -> String { format!("{RESOURCES}{name}.{name}_C") }

fn open(data: &[u8]) -> Result<Value> {
    let wrong = || Error::new("This is not a save of Aliens: Fireteam Elite.");
    let (last, start) = data.split_last().ok_or_else(wrong)?;
    let text: Vec<u8> = start.iter().map(|byte| byte ^ MIX).chain([*last]).collect();
    let save: Value = serde_json::from_slice(&text).map_err(|_| wrong())?;
    if save["_Type"] == "AccountSettings" { bail!("These are the settings of the game. Choose the save named char, or hardcore.") }
    if save["_Type"] != "CharacterDoc" { return Err(wrong()) }
    Ok(save)
}

/// A number as the game writes it: 17 digits, without the zeros at the end.
fn real(value: f64) -> String {
    const DIGITS: i32 = 17;
    let text = format!("{value:.16e}");
    let (digits, power) = text.split_once('e').unwrap_or((&text, "0"));
    let power: i32 = power.parse().unwrap_or(0);
    let cut = |text: &str| if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text.to_string() };
    if (-4..DIGITS).contains(&power) { cut(&format!("{value:.*}", (DIGITS - 1 - power) as usize)) } else { format!("{}e{}{:02}", cut(digits), if power < 0 { '-' } else { '+' }, power.abs()) }
}

/// The text as the game lays it out.
fn lay(out: &mut String, value: &Value, depth: usize) {
    let line = |out: &mut String, depth: usize| { out.push('\n'); out.extend(std::iter::repeat_n('\t', depth)); };
    match value {
        Value::Object(parts) => {
            out.push('{');
            for (index, (key, part)) in parts.iter().enumerate() {
                if index > 0 { out.push(',') }
                line(out, depth + 1);
                out.push_str(&json!(key).to_string());
                out.push(':');
                if part.is_object() { line(out, depth + 1) } else { out.push(' ') }
                lay(out, part, depth + 1);
            }
            line(out, depth);
            out.push('}');
        }
        Value::Array(list) if list.is_empty() => out.push_str("[]"),
        Value::Array(list) => {
            // Numbers, ticks and empty places follow each other on a line.
            let brief = |one: &Value| !matches!(one, Value::Object(_) | Value::Array(_) | Value::String(_));
            out.push('[');
            for (index, part) in list.iter().enumerate() {
                if index > 0 { out.push(',') }
                if brief(part) && (index == 0 || brief(&list[index - 1])) { out.push(' ') } else { line(out, depth + 1) }
                lay(out, part, depth + 1);
            }
            if list.last().is_some_and(brief) { out.push(' ') } else { line(out, depth) }
            out.push(']');
        }
        Value::Number(number) if number.is_f64() => out.push_str(&real(number.as_f64().unwrap_or(0.0))),
        other => out.push_str(&other.to_string()),
    }
}

fn close(save: &Value) -> Vec<u8> {
    let mut text = String::new();
    lay(&mut text, save, 0);
    let mut data = text.into_bytes();
    let end = data.len() - 1;
    data[..end].iter_mut().for_each(|byte| *byte ^= MIX);
    data
}

fn read(path: &Path, rules: &Rules) -> Result<(PathBuf, Value)> {
    let is_save = |name: &str| { let name = name.to_lowercase(); name.ends_with(".sav") };
    let file = file_of(path, &is_save, "No .sav file here: choose the save named char, or hardcore.")?;
    let save = open(&files::read(&file)?)?;
    let newer = save.key("MeleeInventory").is_object();
    if newer != (rules.id == TWO.id) { bail!("{}", if newer { "This save is from the second game: open it with Aliens: Fireteam Elite 2." } else { "This save is from the first game: open it with Aliens: Fireteam Elite." }) }
    Ok((file, save))
}

const GEAR: [&str; 2] = ["GeneralInventory", "Items"];
const PARTS: [&str; 2] = ["ModInventory", "UnlimitedModStorage"];
/// (where, the name of the class, the name of the amount)
fn places() -> [([&'static str; 2], &'static str, &'static str); 2] { [(GEAR, "Class", "Count"), (PARTS, "ModDef", "OwnedCount")] }

fn all<'a>(save: &'a Value, place: [&str; 2]) -> &'a [Value] { crate::js::list(&save[place[0]][place[1]]) }
fn all_mut<'a>(save: &'a mut Value, place: [&str; 2]) -> Result<&'a mut Vec<Value>> { save[place[0]][place[1]].as_array_mut().ok_or_else(|| Error::new("This save is not finished: play the first mission, then save.")) }
fn kits(save: &Value) -> &[Value] { all(save, ["CharacterInventory", "CharacterKits"]) }
fn guns(save: &Value) -> &[Value] { all(save, ["GunInventory", "GunFrames"]) }
fn amount(save: &Value, name: &str) -> i64 { let class = class_of(name); all(save, GEAR).iter().find(|one| one["Class"] == class.as_str()).map_or(0, |one| one["Count"].as_i64().unwrap_or(0)) }
fn level(one: &Value) -> i64 { one["LevelData"]["Level"].as_i64().unwrap_or(1) }
fn has(list: &Value, name: &str) -> bool { crate::js::list(list).iter().any(|one| one == name) }

fn inspect(path: &Path, rules: &Rules) -> Result {
    let (file, save) = read(path, rules)?;
    let hardcore = save["bIsHardcore"] == true;
    let mut sheet = Sheet { id: "marine".into(), file: files::name_of(&file), name: if hardcore { "Hardcore marine" } else { "Marine" }.into(), add: rules.categories(), panels_name: "Classes, weapons and missions", ..Sheet::default() };
    sheet.place = format!("{} h played", save["TimePlayed"].as_f64().unwrap_or(0.0) as i64 / 60);
    for (key, label, name) in rules.money { let now = amount(&save, name); sheet.fields.push(labeled(field(key, now, "Money", 0, MOST_MONEY.max(now)), label)); }
    let prestige = save["PrestigeLevel"]["LevelInstance"]["Level"].as_i64().unwrap_or(1);
    sheet.fields.push(noted(labeled(field("prestige", prestige, "Progress", 1, MOST_PRESTIGE.max(prestige)), "Prestige level"), "Not tried in the game yet."));
    if hardcore { let now = save["MaxHardcoreTierAvailable"].as_i64().unwrap_or(0); sheet.fields.push(labeled(field("tier", now, "Progress", 0, BEST_TIER.max(now)), "Highest hardcore tier")); }

    let mut held = HashSet::new();
    for (place, class, count) in places() {
        for (at, one) in all(&save, place).iter().enumerate() {
            let id = one[class].text();
            held.insert(id);
            let Some((category, name)) = rules.known(id) else { continue };
            let (at, now) = (format!("{}:{at}", place[0]), one[count].as_i64().unwrap_or(0));
            sheet.items.push(if rules.stacks(category) { stack(at, id, name, category, now, MOST_COPIES) } else { single(at, id, name, category) });
        }
    }

    let classes = kits(&save).iter().map(|kit| toggle(kit["CharacterClass"].text(), &short(kit["CharacterClass"].text()), level(kit) >= rules.class.0)).collect();
    sheet.panels.push(panel("classes", "Classes at the best level", classes, &format!("Level {}. Unticked, the class starts again at level 1.", rules.class.0)));
    let owned = |class: &str| guns(&save).iter().find(|gun| gun["GunClass"] == class);
    let table = crate::js::list(&rules.table()["guns"]);
    sheet.panels.push(panel("guns", "Weapons", table.iter().map(|gun| toggle(gun[0].text(), gun[1].text(), owned(gun[0].text()).is_some())).collect(), "A ticked weapon is in the armory."));
    sheet.panels.push(panel("ranks", "Weapons with every star", table.iter().filter_map(|gun| owned(gun[0].text()).map(|one| toggle(gun[0].text(), gun[1].text(), level(one) >= WEAPON_LEVEL))).collect(), ""));
    let missions = &save["MissionCheckpoints"];
    let entries = rules.table()["missions"].as_object().into_iter().flatten().flat_map(|(_, all)| crate::js::list(all)).map(|one| toggle(one.text(), &mission(one.text()), has(&missions["CompletedMissions"], one.text()))).collect();
    sheet.panels.push(panel("missions", "Missions completed", entries, "With the campaigns they open."));
    let names: Vec<&str> = DIFFICULTIES.iter().map(|one| one.1).collect();
    sheet.panels.push(panel("difficulty", "Highest difficulty open", vec![choice("difficulty", "Difficulty", DIFFICULTIES.iter().position(|one| save["MaxUnlockedDifficulty"] == one.0), &names)], ""));
    let tokens = crate::js::list(&save["UnlocksInventory"]["Unlocks"]);
    sheet.panels.push(panel("features", "Parts of the game open", crate::js::list(&rules.table()["unlocks"]).iter().map(|one| toggle(one.text(), &spaced(one.text()), tokens.iter().any(|token| token["Unlock"] == *one))).collect(), "Shops, seasons, modes."));
    if save["bIsHardcoreDeceased"] == true { sheet.panels.push(panel("alive", "Hardcore", vec![toggle("alive", "The marine is alive again", false)], "")); }

    let rich = sheet.below(&rules.money.map(|one| (one.0, MOST_MONEY)));
    sheet.button("money", "All the money", "coin", "999,999 of each.", json!({ "fields": rich }));
    let (top, best) = (sheet.unticked(&["classes"]), sheet.unticked(&["guns", "ranks"]));
    sheet.button("classes", "Every class at the best level", "star", "With all the perk slots this level opens.", json!({ "panels": top }));
    sheet.button("guns", "Every weapon", "gun", "All in the armory, then press again for every star.", json!({ "panels": best }));
    let lacking = |wanted: &dyn Fn(&str) -> bool, copies: i64| -> Vec<Value> {
        rules.table()["items"].as_object().into_iter().flatten().filter(|(category, _)| wanted(category)).flat_map(|(category, rows)| crate::js::list(rows).iter().map(move |row| (category, row)))
            .filter(|(_, row)| !held.contains(row[0].text())).map(|(category, row)| json!({ "id": row[0], "category": category, "quantity": copies })).collect()
    };
    let (parts, looks, used) = (lacking(&|one| MODS.contains(&one) && one != CONSUMABLES, 1), lacking(&|one| LOOKS.contains(&one), 1), lacking(&|one| one == CARDS || one == CONSUMABLES, MOST_COPIES));
    sheet.button("parts", "Every attachment, perk and emote", "gear", "", json!({ "add": parts }));
    sheet.button("looks", "Every outfit, hat, colour, decal and intel", "shirt", "", json!({ "add": looks }));
    let full = sheet.stacks();
    sheet.button("supplies", "All the consumables and challenge cards", "box", if rules.id == TWO.id { "The consumables never run out, 999 of each card." } else { "999 of each." }, json!({ "quantities": full, "add": used }));
    let mut story = sheet.unticked(&["missions", "features", "alive"]);
    if save["MaxUnlockedDifficulty"] != DIFFICULTIES[DIFFICULTIES.len() - 1].0 { story.insert("difficulty".into(), json!({ "difficulty": DIFFICULTIES.len() - 1 })); }
    sheet.button("story", "Every mission, difficulty and mode", "flag", "All the campaigns are done and every shop is open.", json!({ "panels": story }));
    sheet.warnings.push("The health of the marine comes from the class and its perks, not from the save: there is no god mode here.".into());
    Ok(json!({ "editor": rules.id, "characters": [sheet.json()] }))
}

fn spaced(name: &str) -> String {
    let mut out = String::new();
    for letter in name.chars() { if letter.is_ascii_uppercase() && out.ends_with(|last: char| last.is_ascii_lowercase()) { out.push(' ') } out.push(letter); }
    out.replace("Store Category ", "Shop: ")
}

/// "SC-C1M2" is the mission 2 of the campaign 1.
fn mission(id: &str) -> String {
    let tail = id.trim_start_matches("SC-").trim_start_matches("SC_");
    if let Some((campaign, number)) = tail.strip_prefix('C').and_then(|one| one.split_once('M')) { return format!("Campaign {campaign}, mission {number}") }
    spaced(id.trim_start_matches("AVO").trim_start_matches("Avo"))
}

fn catalog(rules: &Rules) -> Value { offers(&Table(rules.table()["items"].clone()), &rules.categories()) }

fn set_level(one: &mut Value, (level, experience): (i64, i64)) { one["LevelData"]["Level"] = level.into(); one["LevelData"]["ExperiencePoints"] = experience.into(); }

/// The highest number the save gives to one of its parts.
fn last_id(value: &Value) -> i64 {
    match value {
        Value::Object(parts) => parts.iter().map(|(key, one)| if key == "_Guid" { one.as_i64().unwrap_or(0) } else { last_id(one) }).max().unwrap_or(0),
        Value::Array(list) => list.iter().map(last_id).max().unwrap_or(0),
        _ => 0,
    }
}

/// A weapon as a new save holds it.
fn new_gun(save: &Value, gun: &Value, newer: bool) -> Value {
    let next = last_id(save) + 1;
    let decal = json!({ "_Type": "GunDecalInst", "LocationU": 0, "LocationV": 0, "Rotation": 0, "Scale": 0.25, "bFlip": true });
    let mut one = json!({ "_Guid": next + 2, "_Type": "GunInstance", "Nickname": "", "AssignedMods": { "_Guid": next + 3, "_Type": "AssignedModsArray", "AssignedModClasses": gun[2] } });
    if newer { one["AssignedDecals"] = json!([decal, decal, decal]); one["LatestWearAndTearPercent"] = 0.into(); } else { one["AssignedDecal"] = decal }
    json!({ "_Guid": next, "_Type": "GunFrame", "GunClass": gun[0], "LevelData": { "_Guid": next + 1, "_Type": "LevelUpInstance", "ExperiencePoints": 0, "Level": 1 }, "GunInstances": [one] })
}

fn tick(list: &mut Value, name: &str, on: bool) {
    let Some(list) = list.as_array_mut() else { return };
    list.retain(|one| one != name);
    if on { list.push(name.into()) }
}

fn complete(save: &mut Value, rules: &Rules, name: &str, on: bool) -> Result<()> {
    let table = &rules.table()["missions"];
    let Some((group, all)) = table.as_object().into_iter().flatten().find(|(_, all)| has(all, name)) else { bail!("Unknown mission {name}.") };
    let missions = &mut save["MissionCheckpoints"];
    tick(&mut missions["CompletedMissions"], name, on);
    if on { tick(&mut missions["UnlockedGroups"], group, true); tick(&mut missions["UnlockedMissions"], name, true) }
    let whole = crate::js::list(all).iter().all(|one| has(&missions["CompletedMissions"], one.text()));
    if let Some(list) = missions["FullyCompletedMissionGroups"].as_array_mut() {
        list.retain(|one| one["GroupID"] != group.as_str());
        if whole { list.push(json!({ "_Type": "MissionLocation", "ZoneID": "Campaign", "GroupID": group, "MissionID": "None" })) }
    }
    let every = table.as_object().into_iter().flatten().flat_map(|(_, all)| crate::js::list(all)).all(|one| has(&missions["CompletedMissions"], one.text()));
    if missions["bCampaignCompleted"].is_boolean() { missions["bCampaignCompleted"] = every.into() }
    Ok(())
}

fn apply(path: &Path, changes: &Value, rules: &Rules) -> Result {
    let (file, mut save) = read(path, rules)?;
    let (mut done, mut lines) = (Vec::new(), Vec::new());
    for (key, value) in each(changes, "fields") {
        if let Some((_, label, name)) = rules.money.iter().find(|one| one.0 == key) {
            let value = clamp(value, 0, MOST_MONEY.max(amount(&save, name)), label)?;
            let class = class_of(name);
            let list = all_mut(&mut save, GEAR)?;
            match list.iter_mut().find(|one| one["Class"] == class.as_str()) { Some(one) => one["Count"] = value.into(), None => list.push(json!({ "_Type": "GeneralInventorySlot", "Class": class, "Count": value })) }
            done.push(format!("{label} = {value}"));
        } else if key == "prestige" {
            let value = clamp(value, 1, MOST_PRESTIGE, "Prestige level")?;
            save["PrestigeLevel"]["LevelInstance"]["Level"] = value.into();
            done.push(format!("Prestige level = {value}"));
        } else if key == "tier" {
            let value = clamp(value, 0, BEST_TIER, "Hardcore tier")?;
            save["MaxHardcoreTierAvailable"] = value.into();
            done.push(format!("Highest hardcore tier = {value}"));
        } else { bail!("Unknown value {key}.") }
    }

    let place_of = |reference: &str| -> Result<([&'static str; 2], &'static str, usize)> {
        reference.split_once(':').and_then(|(name, at)| places().into_iter().find(|one| one.0[0] == name).and_then(|one| Some((one.0, one.1, at.parse().ok()?)))).ok_or_else(|| Error::new("This item is no longer in the save."))
    };
    for (reference, value) in each(changes, "quantities") {
        let (place, class, at) = place_of(reference)?;
        let Some(one) = all_mut(&mut save, place)?.get_mut(at) else { return gone() };
        let Some((category, name)) = rules.known(one[class].text()).filter(|found| rules.stacks(found.0)) else { bail!("This item has no quantity.") };
        let now = one[if category == CARDS { "Count" } else { "OwnedCount" }].as_i64().unwrap_or(0);
        let value = clamp(value, 1, MOST_COPIES.max(now), name)?;
        for key in ["Count", "OwnedCount", "EquippableCount"] { if !one[key].is_null() { one[key] = value.into() } }
        lines.push(format!("{name}: {value}"));
    }
    let mut out = list(changes, "remove").iter().map(|one| place_of(one.text())).collect::<Result<Vec<_>>>()?;
    out.sort_by_key(|one| (one.0, one.2));
    for (place, class, at) in out.into_iter().rev() {
        let list = all_mut(&mut save, place)?;
        if at >= list.len() { return gone() }
        let one = list.remove(at);
        lines.push(format!("{} removed", rules.known(one[class].text()).map_or("Item", |one| one.1)));
    }
    for one in list(changes, "add") {
        let id = one.key("id").text();
        let Some((category, name)) = rules.known(id) else { bail!("Unknown item {id}.") };
        let copies = if rules.endless(category) { ENDLESS } else if rules.stacks(category) { clamp_or(one.key("quantity"), 1, 1, MOST_COPIES, name)? } else { 1 };
        let when = all(&save, PARTS).iter().filter_map(|one| one["DateTimeAdded"].as_f64()).fold(0.0, f64::max);
        let (place, class, _) = if MODS.contains(&category) { places()[1] } else { places()[0] };
        let newer = rules.id == TWO.id;
        let list = all_mut(&mut save, place)?;
        if let Some(old) = list.iter_mut().find(|old| old[class] == id) {
            for key in ["Count", "OwnedCount", "EquippableCount"] { if let Some(now) = old[key].as_i64() { old[key] = if rules.stacks(category) { (now + copies).min(MOST_COPIES.max(now)) } else { copies }.into() } }
        } else if place == PARTS {
            let mut slot = json!({ "_Type": "ModInventorySlot", "DateTimeAdded": when, "ModDef": id, "OwnedCount": copies });
            if newer { slot["bUnlocked"] = rules.endless(category).into() }
            slot["EquippableCount"] = copies.into();
            list.push(slot);
        } else { list.push(json!({ "_Type": "GeneralInventorySlot", "Class": id, "Count": copies })) }
        lines.push(added(name, None, 1));
    }

    let panels = changes.key("panels");
    for (key, value) in each(panels, "classes") {
        let Some(kit) = all_mut(&mut save, ["CharacterInventory", "CharacterKits"])?.iter_mut().find(|kit| kit["CharacterClass"] == key) else { bail!("Unknown class {key}.") };
        set_level(kit, if on(value) { rules.class } else { (1, 0) });
        lines.push(format!("{}: level {}", short(key), level(kit)));
    }
    for (key, value) in each(panels, "guns") {
        let Some(gun) = crate::js::list(&rules.table()["guns"]).iter().find(|gun| gun[0] == key) else { bail!("Unknown weapon {key}.") };
        let owned = guns(&save).iter().any(|one| one["GunClass"] == key);
        if on(value) && !owned { let new = new_gun(&save, gun, rules.id == TWO.id); all_mut(&mut save, ["GunInventory", "GunFrames"])?.push(new); }
        if !on(value) && owned {
            // A class must not keep a weapon that is no longer there.
            let used: HashSet<i64> = kits(&save).iter().flat_map(|kit| crate::js::list(&kit["CharacterInstances"])).flat_map(|one| crate::js::list(&one["AssignedGuns"])).filter_map(Value::as_i64).collect();
            let list = all_mut(&mut save, ["GunInventory", "GunFrames"])?;
            if list.iter().filter(|one| one["GunClass"] == key).flat_map(|one| crate::js::list(&one["GunInstances"])).any(|one| one["_Guid"].as_i64().is_some_and(|id| used.contains(&id))) { bail!("{} is in the hands of a class: take another weapon in the game first.", gun[1].text()) }
            list.retain(|one| one["GunClass"] != key);
        }
        lines.push(format!("{}: {}", gun[1].text(), yes(on(value))));
    }
    for (key, value) in each(panels, "ranks") {
        let Some(gun) = all_mut(&mut save, ["GunInventory", "GunFrames"])?.iter_mut().find(|gun| gun["GunClass"] == key) else { bail!("This weapon is not in the save.") };
        set_level(gun, if on(value) { (WEAPON_LEVEL, rules.weapon) } else { (1, 0) });
        lines.push(format!("{}: rank {}", short(key), level(gun)));
    }
    for (key, value) in each(panels, "missions") { complete(&mut save, rules, key, on(value))?; lines.push(format!("{}: {}", mission(key), yes(on(value)))); }
    for (_, value) in each(panels, "difficulty") {
        let one = DIFFICULTIES[clamp(value, 0, DIFFICULTIES.len() as i64 - 1, "Difficulty")? as usize];
        save["MaxUnlockedDifficulty"] = one.0.into();
        done.push(format!("Highest difficulty: {}", one.1));
    }
    for (key, value) in each(panels, "features") {
        if !has(&rules.table()["unlocks"], key) { bail!("Unknown part {key}.") }
        let list = all_mut(&mut save, ["UnlocksInventory", "Unlocks"])?;
        list.retain(|one| one["Unlock"] != key);
        if on(value) { list.push(json!({ "_Type": "UnlockToken", "Unlock": key })) }
        lines.push(format!("{}: {}", spaced(key), yes(on(value))));
    }
    for (_, value) in each(panels, "alive") { if on(value) { save["bIsHardcoreDeceased"] = false.into(); done.push("The marine is alive".into()); } }

    counted(&mut done, "Items, weapons and missions", lines);
    if done.is_empty() { bail!("There is nothing to change.") }
    let written = keep(&file, &close(&save), |data| if open(data)? == save { Ok(()) } else { bail!("The save is not the same once read again.") })?;
    Ok(json!({ "written": written, "changes": done }))
}

pub mod one {
    use super::{Path, Result, Value, ONE};
    pub fn inspect(path: &Path) -> Result { super::inspect(path, &ONE) }
    pub fn apply(path: &Path, changes: &Value) -> Result { super::apply(path, changes, &ONE) }
    pub fn catalog() -> Value { super::catalog(&ONE) }
}
pub mod two {
    use super::{Path, Result, Value, TWO};
    pub fn inspect(path: &Path) -> Result { super::inspect(path, &TWO) }
    pub fn apply(path: &Path, changes: &Value) -> Result { super::apply(path, changes, &TWO) }
    pub fn catalog() -> Value { super::catalog(&TWO) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(rules: &Rules) -> Value {
        let gun = &rules.table()["guns"][0];
        let mut save = json!({
            "_Type": "CharacterDoc", "TimePlayed": 14970.55078125, "bIsHardcore": true, "bIsHardcoreDeceased": true, "MaxHardcoreTierAvailable": 1, "MaxUnlockedDifficulty": "Normal",
            "PrestigeLevel": { "_Guid": 7, "LevelInstance": { "_Guid": 8, "ExperiencePoints": 0, "Level": 1 } },
            "GeneralInventory": { "_Guid": 10, "Items": [{ "_Type": "GeneralInventorySlot", "Class": class_of("Resource_Common_Cash"), "Count": 5 }] },
            "ModInventory": { "_Guid": 1, "UnlimitedModStorage": [{ "_Type": "ModInventorySlot", "DateTimeAdded": 6.3786578301846e17, "ModDef": rules.table()["items"][CONSUMABLES][0][0], "OwnedCount": 2, "EquippableCount": 2 }] },
            "CharacterInventory": { "_Guid": 2, "CharacterKits": [{ "_Guid": 6, "CharacterClass": "/Game/X.Player_Gunner_C", "LevelData": { "_Guid": 9, "ExperiencePoints": 3, "Level": 1 }, "CharacterInstances": [{ "_Guid": 30, "AssignedGuns": [33] }] }] },
            "UnlocksInventory": { "_Guid": 27, "Unlocks": [] },
            "MissionCheckpoints": { "UnlockedGroups": [], "CompletedMissions": [], "FullyCompletedMissionGroups": [] },
        });
        let mut frame = new_gun(&json!({ "_Guid": 30 }), gun, false);
        frame["GunInstances"][0]["_Guid"] = 33.into();
        save["GunInventory"] = json!({ "_Guid": 3, "GunFrames": [frame] });
        if rules.id == TWO.id { save["MeleeInventory"] = json!({}) }
        save
    }

    #[test]
    fn numbers_are_written_like_the_game() {
        for (value, text) in [(6.3786578301846003e17, "6.3786578301846003e+17"), (f64::from(1.4f32), "1.3999999761581421"), (14970.55078125, "14970.55078125"), (0.5, "0.5"), (1e-7, "9.9999999999999995e-08")] { assert_eq!(real(value), text); }
        let mut text = String::new();
        lay(&mut text, &json!({ "a": { "b": 1 }, "c": [{ "d": null }, [], [1, null, "e", null]] }), 0);
        assert_eq!(text, "{\n\t\"a\":\n\t{\n\t\t\"b\": 1\n\t},\n\t\"c\": [\n\t\t{\n\t\t\t\"d\": null\n\t\t},\n\t\t[],\n\t\t[ 1, null,\n\t\t\t\"e\",\n\t\t\tnull ]\n\t]\n}");
    }

    #[test]
    fn a_new_marine_gets_everything() {
        for rules in [&ONE, &TWO] {
            let folder = tests_folder(rules.id);
            let file = folder.join("char.sav");
            std::fs::write(&file, close(&made(rules))).unwrap();
            let first = || super::inspect(&folder, rules).unwrap()["characters"][0].clone();
            // The stars of the weapons come with a second press, once they are all there.
            for _ in 0..2 { for preset in crate::js::list(&first()["presets"]) { super::apply(&folder, &preset["changes"], rules).unwrap(); } }
            assert!(first()["presets"].as_array().unwrap().is_empty(), "{}", first()["presets"]);
            let save = open(&std::fs::read(&file).unwrap()).unwrap();
            assert_eq!((amount(&save, "Resource_Common_Cash"), level(&kits(&save)[0]), save["bIsHardcoreDeceased"].clone(), save["MaxUnlockedDifficulty"].text()), (MOST_MONEY, rules.class.0, false.into(), "Insane"));
            let mut ids = Vec::new();
            for gun in guns(&save) { ids.extend([gun["_Guid"].as_i64(), gun["LevelData"]["_Guid"].as_i64(), gun["GunInstances"][0]["_Guid"].as_i64()]); assert_eq!(level(gun), WEAPON_LEVEL); }
            let count = ids.len();
            assert_eq!(ids.into_iter().collect::<HashSet<_>>().len(), count, "each part has its own number");
            assert!(super::apply(&folder, &json!({ "panels": { "guns": { rules.table()["guns"][0][0].text(): 0 } } }), rules).unwrap_err().to_string().contains("in the hands"));
            super::apply(&folder, &json!({ "remove": ["GeneralInventory:1", "ModInventory:0"], "fields": { "prestige": 5, "tier": 11 } }), rules).unwrap();
            assert!(super::inspect(&folder, if rules.id == ONE.id { &TWO } else { &ONE }).is_err());
        }
    }
}
