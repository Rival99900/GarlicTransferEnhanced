//! Crimson Desert (save.save).
//!
//! The names, the limits of the things and the way the game writes a new one come from
//! Crimson Desert Save Editor by geonuz and from the one of AgentKush (both MIT).
mod parc;

use self::parc::{Body, Object, Value as Held};
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const ID: &str = "crimson-desert";
const BAGS: &str = "InventorySaveData";
const WORN: &str = "EquipmentSaveData";
const KNOWN: &str = "KnowledgeSaveData";
const PLACE: &str = "TransformSaveData";
const FRIENDS: &str = "FriendlySaveData";
const FOG: &str = "FogSaveData";
/// The keys of the bag people carry and of the storage of the camp, and how much they hold.
const BAG: u64 = 2;
const STORAGE: u64 = 8;
const FIRST_SLOTS: usize = 50;
const BAG_SLOTS: usize = 240;
const STORAGE_SLOTS: usize = 1000;
const MOST: i64 = 999_999_999;
const MOST_POINTS: i64 = 999;
const SOCKETS: usize = 5;
const NEW: u64 = 0xFFFF;
const MAIN_MAP: u64 = 1;
/// Between the highest place of the ground and the lowest of the Abyss.
const SKY: f32 = 1400.0;
const WARM: u64 = 100;
/// The ones of the three people, in the order of the save.
const PEOPLE: [&str; 3] = ["Kliff", "Oongka", "Damiane"];
/// (key, label, key of the thing)
const MONEY: [(&str, &str, u64); 2] = [("copper", "Copper", 1), ("funds", "Camp funds", 11)];
/// Abyss gear for the empty sockets, the most useful first.
const GEMS: [u64; 9] = [1_002_787, 1_002_793, 1_002_812, 1_002_796, 1_002_799, 1_002_824, 1_002_815, 1_002_754, 1_002_751];

fn data() -> &'static Value {
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA.get_or_init(|| table(ID)).0
}

/// A thing of the game: how many fit in a slot, its sockets, how far it can be refined, what fits in the sockets.
struct Thing { category: &'static str, name: &'static str, stack: u64, sockets: u64, refine: Option<u64>, fits: Option<usize> }

fn things() -> &'static HashMap<u64, Thing> {
    static THINGS: OnceLock<HashMap<u64, Thing>> = OnceLock::new();
    THINGS.get_or_init(|| {
        let known = data()["items"].as_object().into_iter().flatten().flat_map(|(category, rows)| crate::js::list(rows).iter().map(move |row| {
            let number = |at: usize| row[at].as_i64().filter(|number| *number >= 0).map(|number| number as u64);
            (row[0].as_u64().unwrap_or(0), Thing { category, name: row[1].text(), stack: number(2).unwrap_or(1), sockets: number(3).unwrap_or(0), refine: number(4), fits: number(5).map(|at| at as usize) })
        }));
        let others = crate::js::list(&data()["others"]).iter().map(|row| (row[0].as_u64().unwrap_or(0), Thing { category: "Other", name: row[1].text(), stack: 0, sockets: 0, refine: None, fits: None }));
        others.chain(known).collect()
    })
}

fn open(path: &Path) -> Result<(PathBuf, Vec<u8>, Body)> {
    let file = file_of(path, &|name| name.eq_ignore_ascii_case("save.save"), "No save.save here: choose one of the sdimg_slot folders.")?;
    let raw = files::read(&file)?;
    let body = Body::read(&parc::unlock(&raw)?)?;
    if body.block(BAGS).is_none() { bail!("There is no game in this file: choose save.save, not lobby.save.") }
    Ok((file, raw, body))
}

fn bags(body: &Body) -> &[Object] { body.block(BAGS).map_or(&[], |block| block.list("_inventorylist")) }
fn bag(body: &Body, key: u64) -> &[Object] { bags(body).iter().find(|bag| bag.number("_inventoryKey") == key).map_or(&[], |bag| bag.list("_itemList")) }
fn bag_mut(body: &mut Body, key: u64) -> Result<&mut Vec<Object>> {
    body.block_mut(BAGS)?.list_mut("_inventorylist").and_then(|all| all.iter_mut().find(|bag| bag.number("_inventoryKey") == key)).and_then(|bag| bag.list_mut("_itemList")).ok_or_else(|| Error::new("This save does not have that bag yet: play a little more."))
}
fn worn(body: &Body) -> impl Iterator<Item = (usize, &Object)> { body.block(WORN).map_or(&[][..], |block| block.list("_list")).iter().enumerate().filter_map(|(at, slot)| slot.object("_item").filter(|one| one.number("_itemKey") != 0).map(|one| (at, one))) }
fn levels(body: &Body) -> HashMap<u64, u64> { body.block(KNOWN).map_or(&[][..], |block| block.list("_list")).iter().map(|one| (one.number("_key"), one.number("_level"))).collect() }
fn points(body: &Body) -> &[Object] { body.block(KNOWN).map_or(&[], |block| block.list("_skillPointSaveDataList")) }

/// The free slots of the bag and of the storage.
fn room(body: &Body) -> (usize, usize) {
    let grown = bags(body).iter().find(|one| one.number("_inventoryKey") == BAG).map_or(0, |one| one.number("_varyExpandSlotCount") as usize);
    let used = |key: u64| bag(body, key).iter().map(|one| { let stack = things().get(&one.number("_itemKey")).map_or(0, |thing| thing.stack); if stack > 1 { one.number("_stackCount").div_ceil(stack).max(1) as usize } else { 1 } }).sum::<usize>();
    ((FIRST_SLOTS + grown).min(BAG_SLOTS).saturating_sub(used(BAG)), STORAGE_SLOTS.saturating_sub(used(STORAGE)))
}

fn name_of(key: u64) -> String { things().get(&key).map_or_else(|| format!("Item {key}"), |thing| thing.name.into()) }

/// What can still be better on a piece of gear: its level, and the sockets that are closed or empty.
fn lacking(one: &Object) -> (bool, bool) {
    let Some(thing) = things().get(&one.number("_itemKey")) else { return (false, false) };
    let empty = one.list("_socketSaveDataList").iter().take(thing.sockets as usize).any(|socket| socket.number("_itemKey") == 0) && !gems(thing).is_empty();
    (thing.refine.is_some_and(|best| refine(one) < best) || one.number("_validSocketCount") < thing.sockets, empty)
}
fn refine(one: &Object) -> u64 { match one.number("_enchantLevel") { NEW => 0, level => level } }

/// The abyss gear this piece takes.
fn gems(thing: &Thing) -> Vec<u64> {
    let Some(fits) = thing.fits else { return Vec::new() };
    let fits = crate::js::list(&data()["fits"][fits]);
    let tag = |gem: u64| crate::js::list(&data()["gems"]).iter().find(|one| one[0] == gem).map(|one| &one[1]);
    GEMS.into_iter().filter(|gem| tag(*gem).is_some_and(|tag| fits.contains(tag))).collect()
}

fn field_row(body: &Body) -> Option<&Object> {
    let block = body.block(PLACE)?;
    block.list("_fieldSaveDataList").iter().find(|row| row.number("_fieldInfoKey") == block.number("_lastfieldInfoKey"))
}
/// Somebody on the ground of the main map can be put elsewhere.
fn can_travel(body: &Body) -> bool { field_row(body).is_some_and(|row| row.number("_fieldInfoKey") == MAIN_MAP && row.plain("_position").is_some_and(|at| at.f32(4).is_ok_and(|height| height < SKY))) }
fn travel() -> &'static [Value] { crate::js::list(&data()["travel"]) }
fn mastery() -> &'static [Value] { crate::js::list(&data()["mastery"]) }
fn places() -> impl Iterator<Item = (&'static str, &'static [Value])> { data()["places"].as_object().into_iter().flatten().map(|(title, all)| (title.as_str(), crate::js::list(all))) }

/// The codes of the map that still hide something.
fn hidden(body: &Body) -> bool { matches!(body.block(FOG).and_then(|fog| fog.object("_fogRLESaveData")).and_then(|fog| fog.value("_codeList")), Some(Held::Many(_, codes)) if codes.iter().any(|code| *code != 0xFF)) }

fn cold(body: &Body) -> bool { body.block(FRIENDS).is_some_and(|block| block.list("_friendlyDataList").iter().any(is_cold)) }
/// Somebody the game gives no friendship, like a wanted one, is left out.
fn is_cold(one: &Object) -> bool { one.number("_threatRewarded") == 0 && one.object("_levelData").is_some_and(|level| level.number("_level") == 0 && level.number("_exp") < WARM) }

pub fn inspect(path: &Path) -> Result {
    let (file, _, body) = open(path)?;
    let known = levels(&body);
    let mut sheet = Sheet { id: "kliff".into(), file: files::name_of(&file), name: "Kliff".into(), add: categories(), apart: categories(), panels_name: "Gear, skills and map", ..Sheet::default() };
    let (free, stored) = room(&body);
    sheet.place = format!("{free} free slots in the bag, {stored} in the storage");

    for (key, label, thing) in MONEY { if let Some(one) = money(&body, thing) { let now = one.number("_stackCount") as i64; sheet.fields.push(labeled(field(key, now, "Money", 0, MOST.max(now)), label)); } }
    for one in points(&body) {
        let (who, now) = (one.number("_skillPointOwnerType") as usize, one.number("_currentSkillPoint") as i64);
        if let Some(name) = PEOPLE.get(who) { sheet.fields.push(labeled(field(&format!("points{who}"), now, "Abyss Artifacts to spend", 0, MOST_POINTS.max(now)), name)) }
    }

    for bag in bags(&body) {
        for (at, one) in bag.list("_itemList").iter().enumerate() {
            let (key, count) = (one.number("_itemKey"), one.number("_stackCount") as i64);
            if key == 0 { continue }
            let (thing, place) = (things().get(&key), format!("{}:{at}", bag.number("_inventoryKey")));
            let (name, category) = (name_of(key), thing.map_or("Other", |one| one.category));
            sheet.items.push(if thing.is_some_and(|one| one.stack == 1) { single(place, key, &name, category) } else { stack(place, key, &name, category, count, MOST) });
        }
    }

    let gear: Vec<(usize, &Object)> = worn(&body).collect();
    let refined = gear.iter().filter_map(|(at, one)| { let best = things().get(&one.number("_itemKey"))?.refine?; let now = refine(one) as i64; Some(entry(at, &name_of(one.number("_itemKey")), now, 0, now.max(best as i64))) }).collect::<Vec<_>>();
    if !refined.is_empty() { sheet.panels.push(panel("worn", "Gear you wear: refinement", refined, "")) }
    let vitals: Vec<Value> = mastery().iter().filter(|one| is_vital(one)).map(|one| toggle(&one[0], &format!("{}: {}", PEOPLE[one[4].as_u64().unwrap_or(0) as usize], one[1].text()), known.get(&one[0].as_u64().unwrap_or(0)).copied().unwrap_or(0) >= one[2].as_u64().unwrap_or(0))).collect();
    sheet.panels.push(panel("vitals", "Health, stamina and spirit at their best", vitals, "1,650 health, 400 stamina and 150 spirit, as at the end of the game. Unticking one does nothing to a level you bought."));
    let skills = crate::js::list(&data()["skills"]).iter().map(|one| toggle(&one[0], &format!("{} ({})", one[1].text(), PEOPLE[one[2].as_u64().unwrap_or(0) as usize]), known.contains_key(&one[0].as_u64().unwrap_or(0)))).collect();
    sheet.panels.push(panel("skills", "Skills learnt by watching", skills, ""));
    for (title, all) in places() { sheet.panels.push(panel(title, title, all.iter().map(|one| toggle(&one[0], one[1].text(), known.get(&one[0].as_u64().unwrap_or(0)).is_some_and(|level| *level > 0))).collect(), if title == "Abyss Nexus" { "The places you can travel to at once." } else { "" })) }
    sheet.panels.push(panel("fog", "Map", vec![toggle("fog", "The whole map is uncovered", !hidden(&body))], ""));
    if can_travel(&body) {
        let names: Vec<&str> = travel().iter().map(|one| one[0].text()).collect();
        sheet.panels.push(panel("travel", "Teleport", vec![choice("travel", "Start at", None, &names)], "Where the game puts you when it loads this save. Not tried in the game yet."));
    }

    let rich: Vec<(&str, i64)> = MONEY.iter().map(|one| (one.0, MOST)).collect();
    let rich = sheet.below(&rich);
    sheet.button("money", "Copper and camp funds", "coin", "999,999,999 of each.", json!({ "fields": rich }));
    let spend = sheet.below(&[("points0", MOST_POINTS), ("points1", MOST_POINTS), ("points2", MOST_POINTS)]);
    sheet.button("points", "Abyss Artifacts for the three", "star", "999 to spend on their skills.", json!({ "fields": spend }));
    let pieces = || gear.iter().map(|one| one.1).chain(bags(&body).iter().flat_map(|bag| bag.list("_itemList")));
    if pieces().any(|one| lacking(one).0) { sheet.button("gear", "Every piece of gear at its best", "sword", "The last refinement and all the sockets open, on what you wear and in the bags.", json!({ "gear": true })) }
    if pieces().any(|one| lacking(one).1) { sheet.button("sockets", "Abyss gear in the empty sockets", "gem", "Destruction, Insight, Swift, Fortification... III, where each fits. What is there stays.", json!({ "sockets": true })) }
    let best: Map<String, Value> = sheet.unticked(&["vitals"]);
    sheet.button("god", "God mode: health, stamina and spirit", "shield", "The most the game gives, for Kliff, Oongka and Damiane. With the gear at its best, you hardly die.", json!({ "panels": best }));
    if mastery().iter().any(|one| !is_mastered(one, &known)) { sheet.button("mastery", "Every skill at its best", "book", "As in a game finished at 100%, for the three.", json!({ "mastery": true })) }
    let mut seen = sheet.unticked(&["Abyss Nexus"]);
    sheet.button("travel", "Every place to travel to", "bolt", "All the Abyss Nexus points.", json!({ "panels": seen }));
    let titles: Vec<&str> = places().map(|one| one.0).filter(|title| !["Abyss Nexus", "Memory Fragment"].contains(title)).chain(["fog"]).collect();
    seen = sheet.unticked(&titles);
    sheet.button("map", "The whole map", "map", "Uncovered, with its regions, caves, shrines and villages.", json!({ "panels": seen }));
    let seen = sheet.unticked(&["Memory Fragment", "skills"]);
    sheet.button("found", "Every Memory Fragment and watched skill", "flag", "", json!({ "panels": seen }));
    if cold(&body) { sheet.button("friends", "Everybody is your friend", "heart", "The trust of everybody you have met goes to 100.", json!({ "friends": true })) }
    let held: HashSet<u64> = bags(&body).iter().flat_map(|bag| bag.list("_itemList")).map(|one| one.number("_itemKey")).chain(gear.iter().map(|one| one.1.number("_itemKey"))).collect();
    for (id, name, icon, wanted, copies) in [
        ("jewels", "Every ring, necklace, earring and abyss gear", "gem", &["Ring", "Necklace", "Earring", "Abyss Gear"][..], 1),
        ("materials", "Every ingredient and material", "box", &["Ingredient", "Alchemy Material", "Crafting and Refinement Material", "Alchemy Result", "Projectile"][..], 999),
        ("weapons", "Every weapon and shield", "sword", &["One-Handed Weapon", "Two-Handed Weapon", "Ranged Weapon", "Dagger", "Shield"][..], 1),
        ("outfits", "Every armour and cloak", "shirt", &["Body armour", "Headgear", "Gloves", "Footwear", "Cloak", "Mask", "Eyewear"][..], 1),
    ] {
        let new: Vec<Value> = wanted.iter().flat_map(|category| crate::js::list(&data()["items"][*category]).iter().map(move |row| (category, row))).filter(|(_, row)| !held.contains(&row[0].as_u64().unwrap_or(0))).map(|(category, row)| json!({ "id": row[0], "category": category, "quantity": row[2].as_i64().unwrap_or(1).min(copies) })).collect();
        if new.len() <= stored { sheet.button(id, name, icon, if copies > 1 { "In the storage of the camp, a full slot of each you do not have." } else { "In the storage of the camp, one of each you do not have." }, json!({ "add": new })) }
    }
    sheet.warnings.push("New things go to your bag, then to the storage of the camp when it is full.".into());
    Ok(json!({ "editor": ID, "characters": [sheet.json()] }))
}

fn is_vital(one: &Value) -> bool { ["Health", "Stamina", "Spirit"].contains(&one[1].text()) }
fn is_mastered(one: &Value, known: &HashMap<u64, u64>) -> bool { known.get(&one[0].as_u64().unwrap_or(0)) >= one[2].as_u64().as_ref() }
fn categories() -> Vec<&'static str> { data()["items"].as_object().into_iter().flatten().map(|one| one.0.as_str()).collect() }
fn money(body: &Body, thing: u64) -> Option<&Object> { bags(body).iter().flat_map(|bag| bag.list("_itemList")).find(|one| one.number("_itemKey") == thing) }

pub fn catalog() -> Value { let whole = Table(data()["items"].clone()); offers(&whole, &whole.categories()) }

/// The game gives each thing a number from a counter it keeps in lobby.save. The free
/// ones below the highest are never given again, so they are safe for new things.
struct Numbers { used: HashSet<u64>, next: u64 }

impl Numbers {
    fn of(body: &Body) -> Self {
        let mut used = HashSet::new();
        let mut next = 0;
        for block in &body.blocks { block.each(&mut |one| { used.extend(one.long_numbers()); next = next.max(Some(one.number("_itemNo")).filter(|number| *number != u64::MAX).unwrap_or(0)) }) }
        Self { used, next }
    }
    fn take(&mut self) -> Result<u64> {
        loop {
            self.next = self.next.checked_sub(1).filter(|next| *next > 0).ok_or_else(|| Error::new("This save has no free number for a new item."))?;
            if self.used.insert(self.next) { return Ok(self.next) }
        }
    }
}

fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_secs()) }

/// A new thing, as the game writes it.
fn new_thing(body: &Body, key: u64, count: u64, number: u64, slot: u64) -> Result<Object> {
    let mut one = body.blank("ItemSaveData")?;
    for (name, value) in [("_saveVersion", 1), ("_itemNo", number), ("_itemKey", key), ("_slotNo", slot), ("_stackCount", count), ("_endurance", NEW), ("_maxSocketCount", SOCKETS as u64), ("_transferredItemKey", key), ("_maxChargeUseableCount", 1), ("_chargedUseableCount", 1), ("_timeWhenPushItem", now())] { one.put(name, value)?; }
    let sockets = (0..SOCKETS).map(|_| body.blank("ItemSocketSaveData")).collect::<Result<_>>()?;
    one.set("_socketSaveDataList", Some(Held::List(0, sockets)))?;
    Ok(one)
}

struct Lesson { key: u64, level: u64, from: Option<u64> }

/// Learns these, or raises them. The game also keeps how somebody learnt each thing.
fn learn(body: &mut Body, lessons: &[Lesson]) -> Result<()> {
    let time = field_row(body).map_or(0, |row| row.number("_fieldTimeRaw"));
    let (new, from) = (body.blank("KnowledgeElementSaveData")?, body.blank("FollowLearnElementSaveData")?);
    let block = body.block_mut(KNOWN)?;
    let list = block.list_mut("_list").ok_or_else(|| Error::new("This save knows nothing yet: play a little more."))?;
    let places: HashMap<u64, usize> = list.iter().enumerate().map(|(at, one)| (one.number("_key"), at)).collect();
    let mut added = HashSet::new();
    for lesson in lessons {
        if let Some(at) = places.get(&lesson.key) { if list[*at].number("_level") < lesson.level { list[*at].put("_level", lesson.level)?; } continue }
        if !added.insert(lesson.key) { continue }
        let mut one = new.clone();
        for (name, value) in [("_key", lesson.key), ("_level", lesson.level), ("_learnedFieldTime", time), ("_isNewMark", 1)] { one.put(name, value)?; }
        list.push(one);
    }
    if let Some(list) = block.list_mut("_learnedFollowLearnKnowledge") {
        let known: HashSet<u64> = list.iter().map(|one| one.number("_knowledgeKey")).collect();
        for lesson in lessons.iter().filter(|lesson| !known.contains(&lesson.key) && added.contains(&lesson.key)) {
            let Some(how) = lesson.from else { continue };
            let mut one = from.clone();
            one.put("_knowledgeKey", lesson.key)?;
            one.put("_learnFromTypeRaw", how)?;
            list.push(one);
        }
    }
    Ok(())
}

fn forget(body: &mut Body, key: u64) -> Result<()> {
    let block = body.block_mut(KNOWN)?;
    for (list, name) in [("_list", "_key"), ("_learnedFollowLearnKnowledge", "_knowledgeKey")] { if let Some(list) = block.list_mut(list) { list.retain(|one| one.number(name) != key) } }
    Ok(())
}

/// A skill of a finished game, with what it gives and what it cost.
fn master(body: &mut Body, all: &[&Value]) -> Result<()> {
    const PRIOR: u64 = 20;
    let number = |value: &Value| value.as_u64().unwrap_or(0);
    let known = levels(body);
    let all: Vec<&&Value> = all.iter().filter(|one| !is_mastered(one, &known)).collect();
    let lessons: Vec<Lesson> = all.iter().flat_map(|one| std::iter::once(Lesson { key: number(&one[0]), level: number(&one[2]), from: None }).chain(crate::js::list(&one[5]).iter().map(|gift| Lesson { key: number(&gift[0]), level: number(&gift[1]), from: Some(PRIOR) }))).collect();
    learn(body, &lessons)?;
    body.describe("SkillLearnElementSaveData", &[("_knowledgeKey", "KnowledgeKey", 0, 4), ("_usedArtifactCount", "TStackCount", 0, 8), ("_skillPointOwnerType", "SkillPointOwnerType", 2, 1)])?;
    let new = body.blank("SkillLearnElementSaveData")?;
    let Some(list) = body.block_mut(KNOWN)?.list_mut("_skillLearnSaveDataList") else { bail!("This save has no place for the skills.") };
    for skill in all {
        let at = match list.iter().position(|one| one.number("_knowledgeKey") == number(&skill[0])) { Some(at) => at, None => { list.push(new.clone()); list.len() - 1 } };
        for (name, value) in [("_knowledgeKey", &skill[0]), ("_usedArtifactCount", &skill[3]), ("_skillPointOwnerType", &skill[4])] { list[at].put(name, number(value))?; }
    }
    Ok(())
}

/// Every piece of gear, worn or in a bag.
fn each_piece(body: &mut Body, change: &mut dyn FnMut(&mut Object, &Thing) -> Result<()>) -> Result<()> {
    let mut piece = |one: &mut Object| things().get(&one.number("_itemKey")).map_or(Ok(()), |thing| change(one, thing));
    for slot in body.block_mut(WORN)?.list_mut("_list").into_iter().flatten() { if let Some(one) = slot.object_mut("_item") { piece(one)?; } }
    for bag in body.block_mut(BAGS)?.list_mut("_inventorylist").into_iter().flatten() { if bag.value("_itemList").is_some() { for one in bag.list_mut("_itemList").into_iter().flatten() { piece(one)?; } } }
    Ok(())
}

fn add(body: &mut Body, wanted: &[Value], lines: &mut Vec<String>) -> Result<()> {
    if wanted.is_empty() { return Ok(()) }
    let mut numbers = Numbers::of(body);
    let (free, stored) = room(body);
    // A few things go to the bag; a whole collection goes to the storage.
    let mut left = if wanted.len() <= free { [(BAG, free), (STORAGE, stored)] } else { [(STORAGE, stored), (BAG, 0)] };
    let mut slots: HashMap<u64, HashSet<u64>> = [BAG, STORAGE].into_iter().map(|key| (key, bag(body, key).iter().map(|one| one.number("_slotNo")).collect())).collect();
    for one in wanted {
        let key = one.key("id").as_u64().unwrap_or(0);
        let Some(thing) = things().get(&key).filter(|thing| thing.stack > 0) else { bail!("Unknown item {key}.") };
        let count = clamp_or(one.key("quantity"), 1, 1, MOST, thing.name)? as u64 * clamp_or(one.key("copies"), 1, 1, 99, thing.name)? as u64;
        lines.push(added(thing.name, None, count as i64));
        if thing.stack > 1 {
            // A bag keeps one line for the things that pile up.
            if let Some(line) = [BAG, STORAGE].into_iter().find(|key_of| bag(body, *key_of).iter().any(|one| one.number("_itemKey") == key)) {
                if let Some(one) = bag_mut(body, line)?.iter_mut().find(|one| one.number("_itemKey") == key) { let sum = (one.number("_stackCount") + count).min(MOST as u64); one.put("_stackCount", sum)?; }
                continue;
            }
        }
        for _ in 0..if thing.stack > 1 { 1 } else { count.min(99) } {
            let needed = if thing.stack > 1 { count.div_ceil(thing.stack).min(STORAGE_SLOTS as u64) as usize } else { 1 };
            let Some((place, free)) = left.iter_mut().find(|one| one.1 >= needed) else { bail!("The bag and the storage of the camp are full: {} does not fit.", thing.name) };
            *free -= needed;
            let used = slots.entry(*place).or_default();
            let slot = (0..).find(|slot| !used.contains(slot)).unwrap_or(0);
            used.insert(slot);
            let new = new_thing(body, key, if thing.stack > 1 { count } else { 1 }, numbers.take()?, slot)?;
            bag_mut(body, *place)?.push(new);
        }
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, raw, mut body) = open(path)?;
    let (mut done, mut lines) = (Vec::new(), Vec::new());
    let place_of = |reference: &str| -> Option<(u64, usize)> { let (bag, at) = reference.split_once(':')?; Some((bag.parse().ok()?, at.parse().ok()?)) };
    for (key, value) in each(changes, "fields") {
        if let Some((_, label, thing)) = MONEY.iter().find(|one| one.0 == key) {
            let value = clamp(value, 0, MOST, label)?;
            let one = body.block_mut(BAGS)?.list_mut("_inventorylist").into_iter().flatten().filter(|bag| bag.value("_itemList").is_some()).filter_map(|bag| bag.list_mut("_itemList")).flatten().find(|one| one.number("_itemKey") == *thing).ok_or_else(|| Error::new(format!("This save has no {label} yet.")))?;
            one.put("_stackCount", value as u64)?;
            done.push(format!("{label} = {value}"));
        } else {
            let who = key.strip_prefix("points").and_then(|who| who.parse::<usize>().ok()).filter(|who| *who < PEOPLE.len()).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
            let value = clamp(value, 0, MOST_POINTS, "Abyss Artifacts")?;
            let one = body.block_mut(KNOWN)?.list_mut("_skillPointSaveDataList").and_then(|all| all.iter_mut().find(|one| one.number("_skillPointOwnerType") as usize == who)).ok_or_else(|| Error::new("This save has no skills yet."))?;
            one.put("_currentSkillPoint", value as u64)?;
            done.push(format!("{}: {value} Abyss Artifacts", PEOPLE[who]));
        }
    }
    for (reference, value) in each(changes, "quantities") {
        let Some(one) = place_of(reference).and_then(|(key, at)| bag_mut(&mut body, key).ok()?.get_mut(at)) else { return gone() };
        let name = name_of(one.number("_itemKey"));
        if things().get(&one.number("_itemKey")).is_some_and(|thing| thing.stack == 1) { bail!("{name} does not pile up.") }
        let value = clamp(value, 1, MOST, &name)?;
        one.put("_stackCount", value as u64)?;
        lines.push(format!("{name}: {value}"));
    }
    let mut out = list(changes, "remove").iter().map(|one| place_of(one.text()).ok_or_else(|| Error::new("This item is no longer in the save."))).collect::<Result<Vec<_>>>()?;
    out.sort_unstable();
    for (key, at) in out.into_iter().rev() {
        let list = bag_mut(&mut body, key)?;
        if at >= list.len() { return gone() }
        lines.push(format!("{} removed", name_of(list.remove(at).number("_itemKey"))));
    }
    add(&mut body, list(changes, "add"), &mut lines)?;

    let panels = changes.key("panels");
    for (key, value) in each(panels, "worn") {
        let slot = key.parse::<usize>().ok().and_then(|at| body.block_mut(WORN).ok()?.list_mut("_list")?.get_mut(at)).and_then(|slot| slot.object_mut("_item")).ok_or_else(|| Error::new("This piece is no longer worn."))?;
        let best = things().get(&slot.number("_itemKey")).and_then(|thing| thing.refine).unwrap_or(0).max(refine(slot));
        let value = clamp(value, 0, best as i64, "Refinement")?;
        slot.put("_enchantLevel", value as u64)?;
        lines.push(format!("{} +{value}", name_of(slot.number("_itemKey"))));
    }
    let vitals: Vec<&Value> = mastery().iter().filter(|one| changes.key("mastery") == true || is_vital(one) && on(panels.key("vitals").key(&one[0].string()))).collect();
    if !vitals.is_empty() { master(&mut body, &vitals)?; done.push(format!("{} skills at their best", vitals.len())); }
    let mut lessons = Vec::new();
    let watched = crate::js::list(&data()["skills"]);
    for (title, all) in places().chain([("skills", watched)]) {
        for (key, value) in each(panels, title) {
            let Some(one) = all.iter().find(|one| one[0].string() == key) else { bail!("Unknown place {key}.") };
            let number = one[0].as_u64().unwrap_or(0);
            if !on(value) { forget(&mut body, number)?; } else if title == "skills" {
                lessons.push(Lesson { key: number, level: 1, from: one[3].as_u64() });
                lessons.extend(crate::js::list(&one[4]).iter().map(|gift| Lesson { key: gift[0].as_u64().unwrap_or(0), level: gift[1].as_u64().unwrap_or(1), from: Some(20) }));
            } else { lessons.push(Lesson { key: number, level: one[2].as_u64().unwrap_or(1), from: one[3].as_u64() }) }
            lines.push(format!("{}: {}", one[1].text(), yes(on(value))));
        }
    }
    if !lessons.is_empty() { learn(&mut body, &lessons)?; }
    if each(panels, "fog").any(|(_, value)| on(value)) {
        let Some(Held::Many(_, codes)) = body.block_mut(FOG)?.object_mut("_fogRLESaveData").and_then(|fog| fog.value_mut("_codeList")) else { bail!("This save has no map yet.") };
        codes.fill(0xFF);
        done.push("The whole map is uncovered".into());
    }
    if let Some((_, value)) = each(panels, "travel").next() {
        if !can_travel(&body) { bail!("This save is in the Abyss or in a scene: save on the ground first.") }
        let place = &travel()[clamp(value, 0, travel().len() as i64 - 1, "Place")? as usize];
        let at: Vec<u8> = crate::js::list(&place[1]).iter().flat_map(|one| (one.as_f64().unwrap_or(0.0) as f32).to_le_bytes()).collect();
        let block = body.block_mut(PLACE)?;
        let map = block.number("_lastfieldInfoKey");
        if let Some(row) = block.list_mut("_fieldSaveDataList").and_then(|all| all.iter_mut().find(|row| row.number("_fieldInfoKey") == map)) { row.write("_position", at)?; }
        done.push(format!("Starts at {}", place[0].text()));
    }
    if changes.key("gear") == true {
        let mut count = 0;
        each_piece(&mut body, &mut |one, thing| {
            if !lacking(one).0 { return Ok(()) }
            if let Some(best) = thing.refine.filter(|best| *best > refine(one)) { one.put("_enchantLevel", best)?; }
            if one.number("_validSocketCount") < thing.sockets { one.put("_validSocketCount", thing.sockets)?; }
            count += 1;
            Ok(())
        })?;
        done.push(format!("{count} pieces of gear at their best"));
    }
    if changes.key("sockets") == true {
        let mut count = 0;
        each_piece(&mut body, &mut |one, thing| {
            let gems = gems(thing);
            if gems.is_empty() || !lacking(one).1 { return Ok(()) }
            if one.number("_validSocketCount") < thing.sockets { one.put("_validSocketCount", thing.sockets)?; }
            let mut next = gems.iter().cycle();
            for socket in one.list_mut("_socketSaveDataList").into_iter().flatten().take(thing.sockets as usize).filter(|socket| socket.number("_itemKey") == 0) {
                if let Some(gem) = next.next() { socket.put("_itemKey", *gem)?; socket.put("_currentEndurance", NEW)?; count += 1; }
            }
            Ok(())
        })?;
        done.push(format!("{count} pieces of abyss gear in the sockets"));
    }
    if changes.key("friends") == true {
        let mut count = 0;
        for one in body.block_mut(FRIENDS)?.list_mut("_friendlyDataList").into_iter().flatten().filter(|one| is_cold(one)) { if let Some(level) = one.object_mut("_levelData") { level.put("_exp", WARM)?; count += 1; } }
        // The people near you have their own copy.
        for block in body.blocks.iter_mut().filter(|block| block.kind.name == "FieldNPCSaveData") { if let Some(level) = block.object_mut("_friendly").filter(|level| level.number("_level") == 0 && level.number("_exp") > 0) { level.put("_exp", WARM)?; } }
        done.push(format!("{count} people trust you"));
    }

    counted(&mut done, "Items, skills and places", lines);
    if done.is_empty() { bail!("There is nothing to change.") }
    let new = body.write();
    let written = keep(&file, &parc::lock(&raw, &new)?, |data| { let body = parc::unlock(data)?; if body == new { Body::read(&body).map(|_| ()) } else { bail!("The save is not the same once read again.") } })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::parc::made;
    use super::*;

    const ITEM: made::Shape = ("ItemSaveData", &[("_saveVersion", 0, 4), ("_itemNo", 0, 8), ("_itemKey", 0, 4), ("_slotNo", 0, 2), ("_stackCount", 0, 8), ("_enchantLevel", 0, 2), ("_endurance", 0, 2), ("_maxSocketCount", 0, 1), ("_validSocketCount", 0, 1), ("_socketSaveDataList", 6, 0), ("_transferredItemKey", 0, 4), ("_maxChargeUseableCount", 0, 4), ("_chargedUseableCount", 0, 8), ("_timeWhenPushItem", 0, 8)]);

    fn save() -> Body {
        let mut body = made::body(&[
            ITEM, ("ItemSocketSaveData", &[("_currentEndurance", 0, 2), ("_itemKey", 0, 4)]),
            (BAGS, &[("_inventorylist", 6, 0)]), ("InventoryElementSaveData", &[("_inventoryKey", 0, 2), ("_varyExpandSlotCount", 0, 2), ("_itemList", 6, 0)]),
            (WORN, &[("_list", 6, 0)]), ("EquipSlotElementSaveData", &[("_item", 4, 0)]),
            (KNOWN, &[("_list", 6, 0), ("_learnedFollowLearnKnowledge", 6, 0), ("_skillLearnSaveDataList", 6, 0), ("_skillPointSaveDataList", 6, 0)]),
            ("KnowledgeElementSaveData", &[("_key", 0, 4), ("_level", 0, 4), ("_learnedFieldTime", 0, 8), ("_isNewMark", 0, 1)]), ("FollowLearnElementSaveData", &[("_knowledgeKey", 0, 4), ("_learnFromTypeRaw", 0, 1)]),
            ("SkillPointSaveData", &[("_skillPointOwnerType", 0, 1), ("_currentSkillPoint", 0, 4)]),
            (PLACE, &[("_lastfieldInfoKey", 0, 4), ("_fieldSaveDataList", 6, 0)]), ("TransformFieldSaveData", &[("_fieldInfoKey", 0, 4), ("_fieldTimeRaw", 0, 8), ("_position", 0, 12)]),
            (FRIENDS, &[("_friendlyDataList", 6, 0)]), ("FriendlyElementSaveData", &[("_characterKey", 0, 4), ("_levelData", 4, 0), ("_threatRewarded", 0, 1)]), ("ExperienceLevelSaveData", &[("_level", 0, 4), ("_exp", 0, 8)]),
            (FOG, &[("_fogRLESaveData", 4, 0)]), ("SimpleRunLengthEncodingSaveData", &[("_codeList", 3, 1)]),
        ], &[BAGS, WORN, KNOWN, PLACE, FRIENDS, FOG]);
        let with = |body: &Body, name: &str, all: &[(&str, u64)]| { let mut one = body.blank(name).unwrap(); for (name, value) in all { one.put(name, *value).unwrap(); } one };
        let (copper, funds, mut sword) = (new_thing(&body, 1, 150, 90, 0).unwrap(), new_thing(&body, 11, 5, 91, 0).unwrap(), new_thing(&body, 1_001_524, 1, 5000, 0).unwrap());
        sword.put("_validSocketCount", 1).unwrap();
        let bag = |body: &Body, key: u64, all: Vec<Object>| { let mut one = with(body, "InventoryElementSaveData", &[("_inventoryKey", key), ("_varyExpandSlotCount", 190)]); one.set("_itemList", Some(Held::List(0, all))).unwrap(); one };
        let bags = vec![bag(&body, BAG, vec![copper]), bag(&body, 4, vec![funds]), with(&body, "InventoryElementSaveData", &[("_inventoryKey", STORAGE)])];
        let mut slot = body.blank("EquipSlotElementSaveData").unwrap();
        slot.set("_item", Some(Held::One(Box::new(sword)))).unwrap();
        let mut friend = with(&body, "FriendlyElementSaveData", &[("_characterKey", 704)]);
        friend.set("_levelData", Some(Held::One(Box::new(body.blank("ExperienceLevelSaveData").unwrap())))).unwrap();
        let mut row = with(&body, "TransformFieldSaveData", &[("_fieldInfoKey", MAIN_MAP), ("_fieldTimeRaw", 77)]);
        row.write("_position", vec![0; 12]).unwrap();
        let mut fog = body.blank("SimpleRunLengthEncodingSaveData").unwrap();
        fog.set("_codeList", Some(Held::Many(4, vec![0, 255, 3, 0]))).unwrap();
        let first = with(&body, "KnowledgeElementSaveData", &[("_key", 1), ("_level", 1)]);
        let points = (0..3).map(|who| with(&body, "SkillPointSaveData", &[("_skillPointOwnerType", who)])).collect();
        for (block, list, all) in [(BAGS, "_inventorylist", bags), (WORN, "_list", vec![slot]), (KNOWN, "_list", vec![first]), (KNOWN, "_learnedFollowLearnKnowledge", vec![]), (KNOWN, "_skillPointSaveDataList", points), (PLACE, "_fieldSaveDataList", vec![row]), (FRIENDS, "_friendlyDataList", vec![friend])] { body.block_mut(block).unwrap().set(list, Some(Held::List(0, all))).unwrap(); }
        body.block_mut(PLACE).unwrap().put("_lastfieldInfoKey", MAIN_MAP).unwrap();
        body.block_mut(FOG).unwrap().set("_fogRLESaveData", Some(Held::One(Box::new(fog)))).unwrap();
        body
    }

    #[test]
    fn a_new_game_gets_everything() {
        let folder = tests_folder("crimson-desert");
        let file = folder.join("save.save");
        std::fs::write(&file, parc::lock(&made::head(), &save().write()).unwrap()).unwrap();
        let first = || super::inspect(&folder).unwrap()["characters"][0].clone();
        let one = first();
        let ids: Vec<&str> = crate::js::list(&one["presets"]).iter().map(|preset| preset["id"].text()).collect();
        assert_eq!(ids, ["money", "points", "gear", "sockets", "god", "mastery", "travel", "map", "found", "friends", "jewels", "materials", "weapons", "outfits"]);
        for preset in crate::js::list(&one["presets"]).iter().filter(|preset| !["weapons", "outfits"].contains(&preset["id"].text())) { apply(&folder, &preset["changes"]).unwrap(); }
        let after = first();
        let left: Vec<&str> = crate::js::list(&after["presets"]).iter().map(|preset| preset["id"].text()).collect();
        assert!(left.iter().all(|id| ["weapons", "outfits", "gear", "sockets"].contains(id)), "{left:?}");
        apply(&folder, &json!({ "panels": { "travel": { "travel": 1 }, "worn": { "0": 4 } }, "add": [{ "id": 1_001_524, "category": "One-Handed Weapon", "copies": 2 }, { "id": 50_001, "quantity": 30 }], "remove": ["2:0"] })).unwrap();
        let (_, _, body) = open(&folder).unwrap();
        let sword = worn(&body).next().unwrap().1;
        assert_eq!((refine(sword), sword.number("_validSocketCount"), sword.list("_socketSaveDataList")[0].number("_currentEndurance")), (4, 3, NEW));
        assert_eq!(field_row(&body).unwrap().plain("_position").unwrap().f32(4).unwrap(), 657.871);
        let mut numbers = HashSet::new();
        for block in &body.blocks { block.each(&mut |one| if one.kind.name == "ItemSaveData" { assert!(numbers.insert(one.number("_itemNo")), "each thing has its own number") }) }
        assert_eq!(bag(&body, BAG).iter().filter(|one| one.number("_itemKey") == 1_001_524).count(), 2);
        assert!(apply(&folder, &json!({ "quantities": { "2:0": 5 } })).is_err(), "a sword does not pile up");
        let nexus = places().find(|one| one.0 == "Abyss Nexus").unwrap().1[0][0].string();
        apply(&folder, &json!({ "panels": { "Abyss Nexus": { nexus.clone(): 0 } } })).unwrap();
        assert!(!levels(&open(&folder).unwrap().2).contains_key(&nexus.parse().unwrap()));
    }
}
