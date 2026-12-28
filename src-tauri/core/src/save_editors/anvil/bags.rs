//! The heroes of the first games, up to Syndicate: a bag for each kind of
//! thing. Some bags count (money, bullets), the others list what is inside.
use super::titles::{Title, BAGS};
use super::tree::{key, leaf, Edits, Kind, Tree};
use super::{number_id, Hero, Number, Save, Spot, Unlock, PROGRESS, SNAPSHOT, TROPHIES};
use crate::bail;
use crate::error::Result;
use crate::js::Js;
use crate::save_editors::common::{list, MOST};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

const CHARACTERS: [u32; 2] = [key("PlayerCharacterData"), key("ProgressionCharacterData")];
const CARRIED: [u32; 2] = [key("PlayerInventorySpecification"), key("InventorySpecification")];
const CONTAINERS: u32 = key("InventoryContainerList");
const CATEGORY: u32 = key("Category");
const COUNT: u32 = key("CurrentItemCount");
const ITEMS: u32 = key("ItemList");
const ITEM: u32 = key("Item");
const GAINED: u32 = key("GainedInventoryItems");
const COLLECTED: u32 = key("QuestItemsCollectedAmounts");
const MONEY: [u32; 3] = [key("InvItem_Money"), key("InvItem_CreedPoints"), key("InvItem_MoneyPouch")];
const PLENTY: i64 = 99_999;
/// A bag with more than this lists everything owned; a small one, what is worn.
const LISTED: usize = 10;

fn bag_name(kind: u32) -> Option<&'static str> {
    BAGS.iter().find(|(known, _)| *known == kind).map(|(_, name)| *name)
}

/// (kind of the bag, the bag)
fn bags_of(tree: &Tree, hero: u32) -> Vec<(u32, u32)> {
    let Some(list) = CARRIED.iter().find_map(|name| tree.down(hero, &[*name, CONTAINERS])) else { return Vec::new() };
    tree.node(list).children.iter().filter_map(|bag| Some(((tree.value(*bag, CATEGORY)? >> 32) as u32, *bag))).collect()
}

fn listed(tree: &Tree, bag: u32) -> Vec<u64> {
    tree.child(bag, ITEMS).map_or(Vec::new(), |list| tree.node(list).children.iter().filter_map(|item| tree.value(*item, ITEM)).collect())
}

fn hero_number(tree: &Tree, hero: u32) -> u64 {
    tree.value(hero, key("PlayerCharacter")).map(|value| value & 0xffff_ffff)
        .or_else(|| tree.child(hero, key("ProgressionCharacterSelector")).and_then(|at| tree.value(at, key("ProgressionCharacter")))).unwrap_or(0)
}

fn characters(save: &Save, progress: u32) -> Vec<Spot> {
    let Some(spot) = save.top(progress) else { return Vec::new() };
    let Some(list) = CHARACTERS.iter().find_map(|name| save.child(spot, *name)) else { return Vec::new() };
    save.tree(list).node(list.1).children.iter().map(|id| (list.0, *id)).collect()
}

pub fn has(save: &Save, number: u64) -> bool {
    characters(save, PROGRESS).iter().any(|spot| hero_number(save.tree(*spot), spot.1) == number)
}

pub fn heroes(save: &Save) -> Vec<Hero> {
    let all = characters(save, PROGRESS);
    let tree = |spot: &Spot| save.tree(*spot);
    let named: Vec<Hero> = all.iter().enumerate().filter_map(|(at, spot)| {
        let number = hero_number(tree(spot), spot.1);
        let (_, name) = save.title.heroes.iter().find(|(known, _)| *known == number)?;
        (!bags_of(tree(spot), spot.1).is_empty()).then(|| Hero { at, name: name.to_string(), spot: *spot })
    }).collect();
    if !named.is_empty() { return named; }
    // Without a known number, the hero is who owns the most.
    all.iter().enumerate().map(|(at, spot)| (bags_of(tree(spot), spot.1).iter().map(|(_, bag)| listed(tree(spot), *bag).len()).sum::<usize>(), at, *spot)).filter(|(count, ..)| *count > 0).max_by_key(|(count, at, _)| (*count, usize::MAX - at))
        .map(|(_, at, spot)| Hero { at, name: save.title.heroes[0].1.into(), spot }).into_iter().collect()
}

/// The same hero in the copy the game keeps of the last checkpoint.
fn twin(save: &Save, hero: &Hero) -> Option<Spot> {
    characters(save, SNAPSHOT).get(hero.at).copied()
}

/// Liberation has a hero for each outfit: they share the same bags.
fn all_of(save: &Save, hero: &Hero) -> Vec<Spot> {
    let mut found = vec![hero.spot];
    if save.title.id == "assassins-creed-liberation" {
        let size = |spot: &Spot| bags_of(save.tree(*spot), spot.1).iter().map(|(_, bag)| listed(save.tree(*spot), *bag).len()).sum::<usize>();
        let now = size(&hero.spot);
        found.extend(characters(save, PROGRESS).into_iter().filter(|spot| spot.1 != hero.spot.1 && size(spot) == now));
    }
    found
}

pub fn numbers(save: &Save, hero: &Hero) -> Vec<Number> {
    let mut found = Vec::new();
    let (main, others) = (save.tree(hero.spot), all_of(save, hero));
    let twins: Vec<Spot> = others.iter().copied().chain(twin(save, hero)).collect();
    let mut simple = |name: &str, label: &str, group: &'static str, note: &'static str, highest: i64| {
        let places: Vec<Spot> = std::iter::once(hero.spot).chain(twin(save, hero)).filter_map(|spot| save.child(spot, key(name))).filter(|spot| save.tree(*spot).node(spot.1).kind == Kind::Leaf).collect();
        if let Some(first) = places.first() {
            let float = save.tree(*first).node(first.1).ty == 0x0a;
            found.push(Number { key: name.into(), label: label.into(), group, note, highest, float, places });
        }
    };
    simple("Life", "Health", "Health", "", PLENTY);
    simple("MaxLife", "Highest health", "Health", "The game can count it again when you change armour.", PLENTY);
    if main.value(hero.spot.1, key("ShipHealthOverrideHandle")).is_some_and(|handle| handle != 0) { simple("ShipLife", "Ship health", "Health", "", MOST); }
    simple("LifeRecoveryRate", "Health recovery", "Health", "", PLENTY);
    simple("XP", "Experience", "Progress", "", MOST);
    simple("AcquiredSkillPoints", "Skill points", "Points", "", PLENTY);
    // In III, the money stays with the homestead.
    let mut bags = bags_of(main, hero.spot.1).into_iter().map(|(kind, bag)| (kind, (hero.spot.0, bag))).collect::<Vec<_>>();
    if !bags.iter().any(|(kind, _)| *kind == MONEY[0]) {
        bags.extend(characters(save, PROGRESS).into_iter().find_map(|spot| bags_of(save.tree(spot), spot.1).into_iter().find(|(kind, _)| *kind == MONEY[0]).map(|(kind, bag)| (kind, (spot.0, bag)))));
    }
    for (kind, bag) in bags {
        let (Some(name), Some(count)) = (bag_name(kind), save.child(bag, COUNT)) else { continue };
        let now = save.tree(bag).number(count.1);
        if !listed(save.tree(bag), bag.1).is_empty() || BAGS.iter().position(|(known, _)| *known == kind) >= BAGS.iter().position(|(known, _)| *known == key("InvItem_Weapon")) { continue; }
        let mut places = vec![count];
        for spot in &twins {
            let same = bags_of(save.tree(*spot), spot.1).into_iter().find(|(other, _)| *other == kind).and_then(|(_, bag)| save.child((spot.0, bag), COUNT));
            places.extend(same.filter(|spot| *spot != count && save.tree(*spot).number(spot.1) == now));
        }
        let money = MONEY.contains(&kind);
        found.push(Number { key: format!("bag:{kind:08x}"), label: name.into(), group: if money { "Money" } else { "Supplies" }, note: if money { "" } else { "The game can bring it back to what you can carry at the next refill." }, highest: if money { MOST } else { PLENTY }, float: false, places });
    }
    found
}

// ---- Things ----

/// Where the game writes what was found once.
fn gained(save: &Save, hero: &Hero) -> Vec<Spot> {
    let mut found: Vec<Spot> = std::iter::once(hero.spot).chain(all_of(save, hero)).chain(twin(save, hero)).filter_map(|spot| save.child(spot, GAINED)).collect();
    if found.is_empty() { found.extend([PROGRESS, SNAPSHOT].iter().filter_map(|name| save.top(*name)).filter_map(|spot| save.child(spot, GAINED))); }
    found.sort_unstable();
    found.dedup();
    found
}

pub fn owned(save: &Save, hero: &Hero) -> HashSet<u64> {
    let tree = save.tree(hero.spot);
    let mut found: HashSet<u64> = gained(save, hero).first().map_or(Vec::new(), |spot| save.tree(*spot).packed(spot.1)).into_iter().collect();
    found.extend(bags_of(tree, hero.spot.1).iter().flat_map(|(_, bag)| listed(tree, *bag)));
    found
}

/// The heroes of a complete game.
fn complete_heroes(title: &Title) -> Vec<u32> {
    let whole = title.complete();
    CHARACTERS.iter().find_map(|name| whole.root(*name)).map_or(Vec::new(), |list| whole.node(list).children.clone())
}

fn complete_hero(save: &Save, hero: &Hero) -> Option<u32> {
    let (all, whole) = (complete_heroes(save.title), save.title.complete());
    let number = hero_number(save.tree(hero.spot), hero.spot.1);
    all.iter().copied().find(|other| hero_number(whole, *other) == number).or_else(|| (save.title.heroes.len() == 1).then(|| all.first().copied()).flatten())
}

/// The bags of a complete game that list things, without the names of the game.
pub fn numbered(title: &Title) -> Vec<(String, Vec<(u64, String)>)> {
    let whole = title.complete();
    let mut found: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
    for hero in complete_heroes(title) {
        for (kind, bag) in bags_of(whole, hero) {
            let Some(place) = BAGS.iter().position(|(known, _)| *known == kind) else { continue };
            let ids = found.entry(place).or_default();
            for id in listed(whole, bag) { if !ids.contains(&id) { ids.push(id); } }
        }
    }
    found.into_iter().filter(|(_, ids)| ids.len() > 1).map(|(place, ids)| {
        let name = BAGS[place].1;
        let one = match name { "Collectibles and quest items" => "Collectible", "Outfits and looks" => "Look", other => other.trim_end_matches('s') };
        (name.to_string(), ids.into_iter().enumerate().map(|(at, id)| (id, format!("{one} {}", at + 1))).collect())
    }).collect()
}

pub fn inventory(save: &Save, hero: &Hero) -> Vec<Value> {
    let owned = owned(save, hero);
    save.title.names().iter().flat_map(|(category, rows)| rows.iter().map(move |row| (category, row))).filter(|(_, (id, _))| owned.contains(id))
        .map(|(category, (id, name))| json!({ "ref": format!("{id:x}"), "id": format!("{id:x}"), "name": name, "category": category, "quantity": 1, "max": 1, "editable": false, "removable": false })).collect()
}

/// What a complete game has and this one does not, for one line of the page.
fn missing(save: &Save, hero: &Hero, line: &str) -> (Vec<u64>, usize) {
    let (whole, Some(other)) = (save.title.complete(), complete_hero(save, hero)) else { return (Vec::new(), 0) };
    let (tree, owned) = (save.tree(hero.spot), owned(save, hero));
    let ids: Vec<u64> = match line {
        "skills" => {
            let (theirs, mine) = (whole.child(other, key("AcquiredSkills")).map_or(Vec::new(), |id| whole.packed(id)), tree.child(hero.spot.1, key("AcquiredSkills")).map_or(Vec::new(), |id| tree.packed(id)));
            let count = theirs.len();
            return (if mine.is_empty() && tree.child(hero.spot.1, key("AcquiredSkills")).is_none() { Vec::new() } else { theirs.into_iter().filter(|id| !mine.contains(id)).collect() }, count);
        }
        "found" => {
            let all = whole.child(other, GAINED).or_else(|| whole.root(GAINED)).map_or(Vec::new(), |id| whole.packed(id));
            let bags: HashSet<u64> = bags_of(whole, other).iter().flat_map(|(_, bag)| listed(whole, *bag)).collect();
            all.into_iter().filter(|id| !bags.contains(id)).collect()
        }
        kind => bags_of(whole, other).into_iter().filter(|(known, _)| format!("{known:08x}") == kind).flat_map(|(_, bag)| listed(whole, bag)).collect(),
    };
    let ids: Vec<u64> = ids.iter().copied().collect::<HashSet<_>>().into_iter().collect();
    let count = ids.len();
    let mut left: Vec<u64> = ids.into_iter().filter(|id| !owned.contains(id)).collect();
    left.sort_unstable();
    (left, count)
}

pub fn unlocks(save: &Save, hero: &Hero) -> Vec<Unlock> {
    let Some(other) = complete_hero(save, hero) else { return Vec::new() };
    let whole = save.title.complete();
    let mut lines: Vec<(String, String)> = Vec::new();
    if save.child(hero.spot, key("AvatarSkills")).is_some() {
        let left = every_skill(save, hero).count_ones() as usize;
        if left > 0 { lines.push(("skills".into(), format!("Skills|{left}"))); }
    } else {
        lines.push(("skills".into(), "Skills".into()));
    }
    lines.extend(bags_of(whole, other).into_iter().filter(|(_, bag)| listed(whole, *bag).len() > 1).filter_map(|(kind, _)| Some((format!("{kind:08x}"), bag_name(kind)?.to_string()))));
    lines.push(("found".into(), "Chests, collectibles and other finds".into()));
    lines.into_iter().filter_map(|(key, name)| {
        if let Some((name, left)) = name.split_once('|') { let left = left.parse().unwrap_or(0); return Some(Unlock { key, name: name.into(), missing: left, whole: left }); }
        let (left, whole) = missing(save, hero, &key);
        (whole > 0).then_some(Unlock { key, name, missing: left.len(), whole })
    }).collect()
}

/// Unity keeps its skills as one bit each: those a complete game has and this one not.
fn every_skill(save: &Save, hero: &Hero) -> u64 {
    let (whole, name) = (save.title.complete(), key("AvatarSkills"));
    let all = complete_hero(save, hero).and_then(|other| whole.value(other, name)).unwrap_or(0);
    all & !save.value(hero.spot, name).unwrap_or(all)
}

/// Adds things: what was found, and the bag that lists them.
fn give(save: &Save, hero: &Hero, ids: &[u64], edits: &mut [Edits]) {
    let whole = save.title.complete();
    for (part, list) in gained(save, hero) {
        let tree = &save.parts[part].1;
        let known: HashSet<u64> = tree.packed(list).into_iter().collect();
        let new: Vec<u64> = ids.iter().copied().filter(|id| !known.contains(id)).collect();
        edits[part].extend(tree, list, &new);
    }
    let Some(other) = complete_hero(save, hero) else { return };
    let models: Vec<(u32, HashSet<u64>, Option<u32>)> = bags_of(whole, other).into_iter().map(|(kind, bag)| (kind, listed(whole, bag).into_iter().collect(), whole.child(bag, ITEMS).and_then(|list| whole.node(list).children.first().copied()))).collect();
    for spot in all_of(save, hero).into_iter().chain(twin(save, hero)) {
        let tree = save.tree(spot);
        for (kind, bag) in bags_of(tree, spot.1) {
            let (Some((_, theirs, Some(model))), Some(list)) = (models.iter().find(|(known, theirs, _)| *known == kind && theirs.len() > LISTED), tree.child(bag, ITEMS)) else { continue };
            let known: HashSet<u64> = listed(tree, bag).into_iter().collect();
            let new: Vec<Vec<u8>> = ids.iter().filter(|id| theirs.contains(id) && !known.contains(id)).map(|id| thing(save.title, *id)).collect();
            edits[spot.0].append(tree, list, whole.node(*model).key, &new);
        }
    }
}

/// One thing in a bag. Until Rogue it also says where it stands in the world.
fn thing(title: &Title, id: u64) -> Vec<u8> {
    let mut out = leaf(ITEM, 0x12, &id.to_le_bytes());
    if *title.version.start() < 40 { out.extend(leaf(key("Entity"), 0x12, &[0; 8])); }
    out
}

pub fn change(save: &Save, hero: &Hero, changes: &Value, lines: &[&str], edits: &mut [Edits], done: &mut Vec<String>) -> Result<()> {
    let mut ids: Vec<u64> = Vec::new();
    let names = unlocks(save, hero);
    for line in lines {
        let Some(known) = names.iter().find(|one| one.key == *line) else { bail!("Unknown line {line}.") };
        if known.missing == 0 { continue; }
        if *line == "skills" { learn(save, hero, edits); } else { ids.extend(missing(save, hero, line).0); }
        done.push(format!("{}: {} added", known.name, known.missing));
    }
    let owned = owned(save, hero);
    let mut counters: BTreeMap<usize, u64> = BTreeMap::new();
    for item in list(changes, "add") {
        let id = number_id(item.key("id"))?;
        let Some((_, name)) = save.title.name_of(id) else { bail!("Unknown item {id:x}.") };
        if owned.contains(&id) || ids.contains(&id) { continue; }
        ids.push(id);
        if let Some((_, _, _, counter, _)) = TROPHIES.iter().find(|(game, _, start, ..)| *game == save.title.id && name.starts_with(start)) { *counters.entry(*counter).or_default() += 1; }
        done.push(format!("{name} added"));
    }
    if ids.is_empty() { return Ok(()); }
    ids.sort_unstable();
    ids.dedup();
    give(save, hero, &ids, edits);
    for spot in [PROGRESS, SNAPSHOT].iter().filter_map(|name| save.top(*name)).filter_map(|spot| save.child(spot, COLLECTED)) {
        let tree = save.tree(spot);
        let (node, now) = (tree.node(spot.1), tree.packed(spot.1));
        for (at, count) in counters.iter().filter(|(at, _)| **at < now.len()) {
            edits[spot.0].bytes(node.from + at * node.size, &(now[*at] + count).to_le_bytes()[..node.size]);
        }
    }
    Ok(())
}

fn learn(save: &Save, hero: &Hero, edits: &mut [Edits]) {
    let bits = every_skill(save, hero);
    let ids = missing(save, hero, "skills").0;
    for spot in std::iter::once(hero.spot).chain(twin(save, hero)) {
        let tree = save.tree(spot);
        if bits != 0 {
            for name in ["AvatarSkills", "AvatarSkillsUnlock"] {
                if let Some(now) = tree.value(spot.1, key(name)) { edits[spot.0].put(tree, spot.1, key(name), now | bits); }
            }
            continue;
        }
        if let Some(list) = tree.child(spot.1, key("AcquiredSkills")) {
            let known = tree.packed(list);
            let new: Vec<u64> = ids.iter().copied().filter(|id| !known.contains(id)).collect();
            edits[spot.0].extend(tree, list, &new);
        }
    }
}
