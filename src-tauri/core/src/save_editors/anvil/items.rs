//! The heroes from Origins to Black Flag Resynced: one list of items, each
//! with its number, its level and what the game worked out for it.
use super::tree::{key, Edits, Kind, Tree};
use super::{number_id, Hero, Number, Save, Spot, Unlock, LATER_PROGRESS};
use crate::bail;
use crate::error::Result;
use crate::js::Js;
use crate::save_editors::common::{clamp, clamp_or, each, gone, list, MOST};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

const CHILDREN: u32 = key("ChildrenData");
const DATA: u32 = key("Data");
const ITEMS: u32 = key("Items");
const ITEM: u32 = key("Item");
const REFERENCE: u32 = key("ItemRef");
const SETTINGS: u32 = key("ItemSettings");
const NUMBER: u32 = key("ItemID");
const QUANTITY: u32 = key("Quantity");
const LEVEL: u32 = key("Level");
const HERO: u32 = key("ProgressionCharacter");
const SKILLS: [u32; 3] = [key("AcquiredSkills"), key("AcquiredSkillUpgrades"), key("AcquiredSkillUpgradeTiers")];
const RESOURCES: &str = "Resources";
pub const NAMELESS: &str = "Other items that stack";
/// The items the hero of Resynced ever had, and those of his ship.
const EVER: u32 = 0x9e3b_0a59;
const SHIP: u32 = 0xba66_ca99;

/// (name in the save, name shown, group, note)
const NUMBERS: [(&str, &str, &str, &str); 11] = [
    ("MaxLife", "Highest health", "Health", "The game can count it again when you change equipment."), ("XP", "Experience", "Progress", "The level follows it."),
    ("AcquiredSkillPoints", "Skill points", "Points", ""), ("AcquiredSpecialSkillPoints", "Mastery points", "Points", ""), ("MasterXP", "Mastery experience", "Progress", ""), ("MasterLevel", "Mastery level", "Progress", ""),
    ("Renown", "Renown", "Progress", ""), ("Charisma", "Charisma", "Progress", ""), ("AdrenalinPoints", "Adrenaline", "Progress", ""), ("HieroglyphKnowledge", "Hieroglyph knowledge", "Progress", ""), ("MaxSpentSkillPoints", "Skill points spent", "Progress", ""),
];

fn list_of(tree: &Tree, from: Option<u32>) -> Vec<u32> {
    from.map_or(Vec::new(), |id| tree.node(id).children.clone())
}

fn hero_number(tree: &Tree, hero: u32) -> u64 {
    tree.value(hero, HERO).or_else(|| tree.child(hero, key("ProgressionCharacterSelector")).and_then(|at| tree.value(at, HERO))).unwrap_or(0)
}

/// Shadows and Resynced keep each side of a hero in a part of its own.
fn sides(tree: &Tree, hero: u32) -> Vec<u32> {
    let mut found = vec![hero];
    for part in list_of(tree, tree.child(hero, CHILDREN)) {
        found.push(part);
        found.extend(tree.child(part, key("ProgressionData")).filter(|id| tree.node(*id).kind == Kind::Object));
    }
    found
}

/// The lists that hold the items of a hero (or of his ship).
#[derive(Clone, Copy, Default)]
struct Lists { now: Option<u32>, gained: Option<u32>, found: Option<u32>, pool: Option<u32>, ever: Option<u32> }

fn lists(tree: &Tree, hero: u32, ship: bool) -> Lists {
    for part in sides(tree, hero) {
        if ship {
            if let Some(pool) = tree.down(part, &[SHIP, ITEMS]) { return Lists { now: tree.down(part, &[key("VehicleInventorySaveData"), DATA]), pool: Some(pool), ..Lists::default() }; }
            continue;
        }
        if let Some(now) = tree.down(part, &[key("InventoryData"), ITEMS]) {
            return Lists { now: Some(now), gained: tree.down(part, &[key("GainedData"), ITEMS]), found: tree.child(part, key("GainedInventoryItems")), ..Lists::default() };
        }
        if tree.node(part).key == key("InventoryProgressionSaveData") {
            return Lists { now: tree.down(part, &[DATA, DATA]), gained: tree.down(part, &[key("Gained"), DATA]), found: None, pool: tree.down(part, &[key("ItemPool"), ITEMS]), ever: tree.down(part, &[EVER, ITEMS]) };
        }
    }
    Lists::default()
}

/// What an item is, whichever way its game says it.
fn settings(tree: &Tree, item: u32) -> Option<u64> {
    let plain = |at: u32, name: u32| tree.child(at, name).filter(|id| tree.node(*id).kind == Kind::Leaf);
    if let Some(id) = plain(item, SETTINGS).or_else(|| plain(item, ITEM)) { return Some(tree.number(id)); }
    if let Some(id) = plain(item, REFERENCE) {
        let bytes = tree.data.get(tree.node(id).from + 1..tree.node(id).to)?;
        return Some(bytes.iter().rev().fold(0, |value, byte| value << 8 | u64::from(*byte)));
    }
    [ITEM, DATA].into_iter().filter_map(|name| tree.child(item, name)).find_map(|inner| settings(tree, inner))
}

/// (element of the list, what it is)
fn known(tree: &Tree, lists: Lists) -> Vec<(u32, u64)> {
    let pool: HashMap<u64, u64> = list_of(tree, lists.pool).into_iter().filter_map(|item| Some((tree.value(item, NUMBER)?, settings(tree, item)?))).collect();
    list_of(tree, lists.now).into_iter().filter_map(|item| Some((item, if lists.pool.is_some() { *pool.get(&tree.value(item, NUMBER)?)? } else { settings(tree, item)? }))).collect()
}

fn characters(save: &Save) -> Vec<Spot> {
    let list = save.top(LATER_PROGRESS).and_then(|spot| save.child(spot, key("ProgressionCharacterData")).or_else(|| save.child(spot, key("CharacterData"))));
    list.map_or(Vec::new(), |list| save.tree(list).node(list.1).children.iter().map(|id| (list.0, *id)).collect())
}

pub fn has(save: &Save, number: u64) -> bool {
    characters(save).iter().any(|spot| hero_number(save.tree(*spot), spot.1) == number)
}

pub fn heroes(save: &Save) -> Vec<Hero> {
    let all: Vec<(usize, Spot, usize)> = characters(save).into_iter().enumerate().map(|(at, spot)| (at, spot, list_of(save.tree(spot), lists(save.tree(spot), spot.1, false).now).len())).filter(|(.., count)| *count > 0).collect();
    let mut found: Vec<Hero> = save.title.heroes.iter().filter_map(|(number, name)| all.iter().find(|(_, spot, _)| hero_number(save.tree(*spot), spot.1) == *number).map(|(at, spot, _)| Hero { at: *at, name: name.to_string(), spot: *spot })).collect();
    if found.is_empty() {
        found.extend(all.iter().max_by_key(|(.., count)| *count).map(|(at, spot, _)| Hero { at: *at, name: save.title.heroes[0].1.into(), spot: *spot }));
    }
    found
}

pub fn numbers(save: &Save, hero: &Hero) -> Vec<Number> {
    let tree = save.tree(hero.spot);
    let sides = sides(tree, hero.spot.1);
    NUMBERS.iter().filter_map(|(name, label, group, note)| {
        let place = sides.iter().find_map(|part| tree.child(*part, key(name))).filter(|id| tree.node(*id).kind == Kind::Leaf && tree.node(*id).size == 4)?;
        // Nothing is kept there: the game counts it by itself.
        if tree.number(place) == 0xffff_ffff { return None; }
        Some(Number { key: name.to_string(), label: label.to_string(), group, note, highest: if *group == "Progress" { MOST } else { 99_999 }, float: false, places: vec![(hero.spot.0, place)] })
    }).collect()
}

pub fn inventory(save: &Save, hero: &Hero) -> Vec<Value> {
    let tree = save.tree(hero.spot);
    let mut found = Vec::new();
    for ship in [false, true] {
        for (at, (item, id)) in known(tree, lists(tree, hero.spot.1, ship)).into_iter().enumerate() {
            let quantity = tree.value(item, QUANTITY).unwrap_or(1) as i64;
            let named = save.title.name_of(id);
            if named.is_none() && quantity < 2 { continue; }
            let (category, name) = named.map_or_else(|| (NAMELESS, format!("Item {id:x}")), |(category, name)| (category, name.to_string()));
            let stack = quantity > 1 || category == RESOURCES;
            found.push(json!({ "ref": format!("{}{at}:{id:x}", if ship { "s" } else { "h" }), "id": format!("{id:x}"), "name": name, "category": category, "quantity": quantity, "max": if stack { MOST.max(quantity) } else { 1 }, "editable": stack, "stack": stack, "removable": false }));
        }
    }
    found
}

fn complete_hero(save: &Save, hero: &Hero) -> Option<u32> {
    let whole = save.title.complete();
    let all = list_of(whole, whole.root(key("ProgressionCharacterData")).or_else(|| whole.root(key("CharacterData"))));
    let number = hero_number(save.tree(hero.spot), hero.spot.1);
    all.into_iter().find(|other| hero_number(whole, *other) == number)
}

/// (what a complete hero has and this one does not, how many in all), on foot and at sea.
fn missing(save: &Save, hero: &Hero, line: &str) -> (Vec<u64>, usize) {
    let (whole, tree, Some(other)) = (save.title.complete(), save.tree(hero.spot), complete_hero(save, hero)) else { return (Vec::new(), 0) };
    if line == "skills" {
        let (theirs, mine) = (skills(whole, other), skills(tree, hero.spot.1));
        let left: Vec<u64> = theirs.iter().zip(&mine).flat_map(|(theirs, mine)| match mine { Some((_, mine)) => theirs.iter().flat_map(|(_, ids)| ids).copied().filter(|id| !mine.contains(id)).collect(), None => Vec::new() }).collect();
        return (left, theirs.iter().flatten().map(|(_, ids)| ids.len()).sum());
    }
    let (mut left, mut count, sea) = (Vec::new(), 0, sea(save, hero));
    for ship in [false, true] {
        let mine: HashSet<u64> = known(tree, lists(tree, hero.spot.1, ship)).into_iter().map(|(_, id)| id).collect();
        let mut seen = HashSet::new();
        for (_, id) in known(whole, lists(whole, other, ship)) {
            let category = save.title.name_of(id).map_or("", |(category, _)| category);
            if !seen.insert(id) || sea.contains(&id) != ship || category == RESOURCES || (line != "all" && line != category) { continue; }
            count += 1;
            if !mine.contains(&id) { left.push(id); }
        }
    }
    (left, count)
}

/// The lists of skills: (list, what is in it)
type Skills = [Option<(u32, Vec<u64>)>; 3];

fn skills(tree: &Tree, hero: u32) -> Skills {
    let sides = sides(tree, hero);
    SKILLS.map(|name| sides.iter().find_map(|part| tree.child(*part, name)).filter(|id| tree.node(*id).kind == Kind::Packed).map(|id| (id, tree.packed(id))))
}

pub fn unlocks(save: &Save, hero: &Hero) -> Vec<Unlock> {
    let mut lines = vec![("skills".to_string(), "Skills".to_string()), ("all".into(), "Every item, outfit and weapon".into())];
    lines.extend(save.title.names().iter().filter(|(category, _)| category != RESOURCES).map(|(category, _)| (category.clone(), category.clone())));
    lines.into_iter().filter_map(|(key, name)| {
        let (left, whole) = missing(save, hero, &key);
        (whole > 1).then_some(Unlock { key, name, missing: left.len(), whole })
    }).collect()
}

/// What an element holds, alone: its values can change, then it goes in a save.
fn alone(inside: &[u8]) -> Tree {
    let mut data = vec![0; 26];
    data.extend(inside);
    Tree::read(data, 26, false)
}

/// Every value of an element, however deep: (its name, the value).
fn deep(tree: &Tree) -> Vec<u32> {
    let mut left = tree.roots.clone();
    let mut found = Vec::new();
    while let Some(id) = left.pop() {
        found.push(id);
        // What is under an array belongs to something else (the runes of a weapon...).
        if tree.node(id).kind == Kind::Object { left.extend(&tree.node(id).children); }
    }
    found
}

struct New { id: u64, quantity: u64, number: u64, level: Option<u64> }

/// An element made for another item, from one of the same kind.
fn made(inside: &[u8], new: &New, copied: bool) -> Result<Vec<u8>> {
    let tree = alone(inside);
    let mut edits = Edits::default();
    for id in deep(&tree) {
        let node = tree.node(id);
        if node.kind != Kind::Leaf { continue; }
        match node.key {
            SETTINGS | ITEM if node.size == 8 => edits.set(&tree, id, new.id),
            REFERENCE => edits.bytes(node.from, &[&[1], &new.id.to_le_bytes()[..]].concat()),
            NUMBER => edits.set(&tree, id, new.number),
            QUANTITY => edits.set(&tree, id, new.quantity),
            LEVEL if tree.number(id) > 1 => if let Some(level) = new.level { edits.set(&tree, id, level.min(tree.number(id)).max(1)) },
            // Made from another item: the game works out the rest when it loads.
            name if !copied && name == key("Initialized") => edits.set(&tree, id, 0),
            name if !copied && name == key("UIItemInfo") => edits.bytes(node.from, &[3, 0, 0, 0, 0, 0, 0, 0, 0]),
            _ => {}
        }
    }
    Ok(tree.finish(edits)?.data[26..].to_vec())
}

/// The elements a hero already has or gets, so nothing is given twice.
fn give(save: &Save, hero: &Hero, wanted: &[(u64, u64)], edits: &mut [Edits]) -> Result<()> {
    let (tree, whole) = (save.tree(hero.spot), save.title.complete());
    let level = save.top(key("PlayerLevel")).map(|spot| save.tree(spot).number(spot.1)).filter(|level| (1..200).contains(level) && save.title.id == "assassins-creed-origins");
    let edits = &mut edits[hero.spot.0];
    let sea = sea(save, hero);
    for ship in [false, true] {
        let ids: Vec<(u64, u64)> = wanted.iter().copied().filter(|(id, _)| sea.contains(id) == ship).collect();
        if ids.is_empty() { continue; }
        let mine = lists(tree, hero.spot.1, ship);
        let Some(now) = mine.now else { bail!("This hero cannot carry it yet: play a little more and save first.") };
        // Elements of a complete game first, then the simplest one of this save as a model.
        let (theirs, others) = complete_hero(save, hero).map_or((Lists::default(), Vec::new()), |other| { let lists = lists(whole, other, ship); (lists, known(whole, lists)) });
        let source: HashMap<u64, u32> = others.iter().rev().map(|(item, id)| (*id, *item)).collect();
        let pools: HashMap<u64, u32> = list_of(whole, theirs.pool).into_iter().rev().filter_map(|item| Some((settings(whole, item)?, item))).collect();
        let simplest = |list: Option<u32>| list_of(tree, list).into_iter().min_by_key(|item| tree.inside(*item).len());
        let mut used: HashSet<u64> = list_of(tree, mine.pool.or(mine.now)).into_iter().filter_map(|item| tree.value(item, NUMBER).or_else(|| tree.child(item, ITEM).and_then(|inner| tree.value(inner, NUMBER)))).collect();
        let (mut new, mut instances) = (Vec::new(), Vec::new());
        for (id, quantity) in ids {
            let mut number = 0;
            while number == 0 || !used.insert(number) { number = u64::from(u32::from_le_bytes(crate::files::random::<4>())); }
            let wanted = New { id, quantity, number, level };
            let (inside, copied) = match source.get(&id) {
                Some(item) => (whole.inside(*item), true),
                None => match simplest(Some(now)) { Some(item) => (tree.inside(item), false), None => bail!("Pick up one item in the game first.") },
            };
            new.push(made(inside, &wanted, copied)?);
            if mine.pool.is_some() {
                let (inside, copied) = match pools.get(&id) {
                    Some(item) => (whole.inside(*item), true),
                    None => match simplest(mine.pool) { Some(item) => (tree.inside(item), false), None => bail!("Pick up one item in the game first.") },
                };
                instances.push(made(inside, &wanted, copied)?);
            }
        }
        let name = |list: u32, other: Option<u32>| tree.node(list).children.first().map(|first| tree.node(*first).key).or_else(|| other.and_then(|list| whole.node(list).children.first()).map(|first| whole.node(*first).key)).unwrap_or(key("ItemData"));
        for (list, elements) in [(mine.now, &new), (mine.gained, &new), (mine.pool, &instances), (mine.ever, &instances)] {
            if let Some(list) = list { edits.append(tree, list, name(list, if elements.len() == instances.len() && mine.pool.is_some() && Some(list) != mine.now && Some(list) != mine.gained { theirs.pool } else { theirs.now }), elements); }
        }
        if let Some(list) = mine.found {
            let known = tree.packed(list);
            edits.extend(tree, list, &wanted.iter().map(|(id, _)| *id).filter(|id| !known.contains(id)).collect::<Vec<_>>());
        }
    }
    Ok(())
}

/// In Resynced, what is for the ship goes with the ship.
fn sea(save: &Save, hero: &Hero) -> HashSet<u64> {
    let whole = save.title.complete();
    let theirs = complete_hero(save, hero).map_or(Vec::new(), |other| known(whole, lists(whole, other, true)));
    let named = save.title.names().iter().filter(|(category, _)| matches!(category.as_str(), "Ship weapons and upgrades" | "Ship looks")).flat_map(|(_, rows)| rows.iter().map(|(id, _)| *id));
    theirs.into_iter().map(|(_, id)| id).chain(named).collect()
}

pub fn change(save: &Save, hero: &Hero, changes: &Value, lines: &[&str], edits: &mut [Edits], done: &mut Vec<String>) -> Result<()> {
    let tree = save.tree(hero.spot);
    let mine = [known(tree, lists(tree, hero.spot.1, false)), known(tree, lists(tree, hero.spot.1, true))];
    let name = |id: u64| save.title.name_of(id).map_or_else(|| format!("Item {id:x}"), |(_, name)| name.to_string());
    for (at, quantity) in each(changes, "quantities") {
        let (place, id) = at.split_once(':').unwrap_or((at, ""));
        let (ship, index) = (place.starts_with('s'), place.get(1..).and_then(|index| index.parse::<usize>().ok()).unwrap_or(usize::MAX));
        let Some((item, known)) = mine[usize::from(ship)].get(index).filter(|(_, known)| format!("{known:x}") == id) else { return gone() };
        let quantity = clamp(quantity, 0, MOST, &name(*known))?;
        edits[hero.spot.0].put(tree, *item, QUANTITY, quantity as u64);
        done.push(format!("{} x{quantity}", name(*known)));
    }
    let names = unlocks(save, hero);
    let mut wanted: Vec<(u64, u64)> = Vec::new();
    for line in lines {
        let Some(known) = names.iter().find(|one| one.key == *line) else { bail!("Unknown line {line}.") };
        if known.missing == 0 { continue; }
        if *line == "skills" {
            let whole = save.title.complete();
            let theirs = complete_hero(save, hero).map(|other| skills(whole, other)).unwrap_or_default();
            for (theirs, mine) in theirs.iter().zip(skills(tree, hero.spot.1)) {
                if let (Some((_, theirs)), Some((list, mine))) = (theirs, mine) {
                    edits[hero.spot.0].extend(tree, list, &theirs.iter().copied().filter(|id| !mine.contains(id)).collect::<Vec<_>>());
                }
            }
        } else {
            wanted.extend(missing(save, hero, line).0.into_iter().map(|id| (id, 1)));
        }
        done.push(format!("{}: {} added", known.name, known.missing));
    }
    for item in list(changes, "add") {
        let id = number_id(item.key("id"))?;
        let Some((category, _)) = save.title.name_of(id) else { bail!("Unknown item {id:x}.") };
        let quantity = if category == RESOURCES { clamp_or(item.key("quantity"), 1, 1, MOST, "Quantity")? } else { 1 };
        if let Some((held, _)) = mine.iter().flatten().find(|(_, known)| *known == id) {
            if category == RESOURCES {
                let now = tree.value(*held, QUANTITY).unwrap_or(0) as i64;
                edits[hero.spot.0].put(tree, *held, QUANTITY, (now + quantity).min(MOST) as u64);
                done.push(format!("{} x{}", name(id), (now + quantity).min(MOST)));
            }
            continue;
        }
        wanted.push((id, quantity as u64));
        done.push(format!("{} added", name(id)));
    }
    let mut seen = HashSet::new();
    wanted.retain(|(id, _)| seen.insert(*id));
    if wanted.is_empty() { return Ok(()); }
    give(save, hero, &wanted, edits)
}
