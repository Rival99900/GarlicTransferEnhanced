//! Bloodborne (decrypted PS4 saves, userdata0000 to userdata0009).
//!
//! What reads and writes the save is the core of Bloodborne Save Editor
//! Enhanced by Rival99900 (GPL-3.0), itself built on Noxde's editor and on the
//! research of Argagaes: see engine/ and data/save-editors/bloodborne. This
//! file shows it like the other editors do.
#[allow(dead_code, clippy::all)]
mod engine;

use super::common::*;
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use engine::article::Article;
use engine::enums::{ArticleType, Imprint, Location, SlotShape, UpgradeType};
use engine::save::SaveData;
use engine::upgrades::Upgrade;
use engine::{catalogs, chalices, effects, event_flags, lamps, research, shortcuts};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const LEVEL_BASE: i64 = 50; // level = sum of the six attributes - 50
const LEVEL_MAX: i64 = 544;
const ATTRIBUTES: [&str; 6] = ["Vitality", "Endurance", "Strength", "Skill", "Bloodtinge", "Arcane"];
const ORIGINS: [&str; 9] = ["Milquetoast", "Lone Survivor", "Troubled Childhood", "Violent Past", "Professional", "Military Veteran", "Noble Scion", "Cruel Fate", "Waste of Skin"];
const GENDERS: [&str; 2] = ["Female", "Male"];
const CYCLES: [&str; 8] = ["First game", "NG+1", "NG+2", "NG+3", "NG+4", "NG+5", "NG+6", "NG+7"];
const VOICES: [(u32, &str); 20] = [(0, "Young"), (1, "Mature"), (2, "Aged"), (41, "Simon"), (40, "Valtr"), (42, "Brador"), (17, "Annalise"), (24, "Imposter Doctor"), (25, "Bigoted Old Man"), (26, "Lonely Old Woman"), (27, "Beggar"),
    (28, "Arianna"), (32, "Adella"), (34, "Alfred"), (35, "Eileen"), (33, "Djura"), (21, "Micolash"), (u32::MAX, "Other"), (u32::MAX, "Other"), (u32::MAX, "Other")];
const VOICE_COUNT: usize = 18;
/// HP for each Vitality from 7 to 99, as the game computes it.
const HEALTH: [i64; 93] = [
    511, 531, 552, 573, 594, 616, 638, 659, 682, 698, 719, 742, 767, 793, 821, 849, 878, 908, 938, 970, 1001, 1034, 1066, 1100, 1123, 1147, 1170, 1193, 1216, 1239, 1261, 1283, 1304, 1325, 1346, 1366, 1386, 1405, 1424, 1442, 1458, 1474, 1489, 1500, 1508, 1517, 1526, 1535,
    1544, 1553, 1562, 1571, 1580, 1588, 1597, 1606, 1615, 1623, 1632, 1641, 1649, 1658, 1666, 1675, 1683, 1692, 1700, 1709, 1717, 1725, 1734, 1742, 1750, 1758, 1767, 1775, 1783, 1791, 1799, 1807, 1814, 1822, 1830, 1837, 1845, 1852, 1860, 1867, 1874, 1881, 1888, 1894, 1900,
];
/// The weapons and shields in hand and the attire worn: eight handles.
const WORN: [usize; 8] = [389, 393, 397, 401, 421, 425, 429, 433];
const RECORD: usize = 16;
const EMPTY: [u8; 12] = [0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0];

const CONSUMABLES: &str = "Consumables";
const MATERIALS: &str = "Materials";
const KEYS: &str = "Key items";
const CHALICES: &str = "Chalices";
const RIGHT: &str = "Right hand weapons";
const LEFT: &str = "Left hand weapons";
const ATTIRE: &str = "Attire";
const GEMS: &str = "Blood Gems";
const RUNES: &str = "Caryll Runes";
const GESTURES: &str = "Gestures and unused items";
const CATEGORIES: [&str; 10] = [CONSUMABLES, MATERIALS, RIGHT, LEFT, ATTIRE, GEMS, RUNES, CHALICES, KEYS, GESTURES];
const SINGLE: [&str; 5] = [RIGHT, LEFT, ATTIRE, GEMS, RUNES];
const IMPRINTS: [&str; 3] = ["Normal", "Uncanny", "Lost"];

/// Numbers for the shapes, far below the first effect.
const SHAPES: [(u32, &str); 5] = [(101, "Radial"), (102, "Triangle"), (103, "Waning"), (104, "Circle"), (105, "Droplet")];
const CLOSED: u32 = 100;
const RUNE_SHAPES: [(u32, &str, &str); 2] = [(110, "-", "Caryll Rune"), (111, "Oath", "Oath Rune")];
const NOTHING: u32 = u32::MAX;

/// Hunter's Essence: a family of weapons for each line of the trophy.
const HUNTER_WEAPONS: [u32; 26] = [7_000_000, 5_000_000, 22_000_000, 7_100_000, 8_000_000, 8_100_000, 4_000_000, 5_100_000, 10_100_000, 2_000_000, 10_000_000, 11_000_000, 13_000_000, 12_000_000, 9_000_000, 14_000_000, 6_000_000, 14_200_000, 6_100_000, 14_100_000, 15_000_000,
    18_100_000, 36_000_000, 20_100_000, 19_000_000, 18_000_000];
/// Hunter's Craft: the special Hunter Tools.
const HUNTER_TOOLS: [u32; 9] = [2060, 2020, 1310, 2070, 2000, 2110, 2080, 2010, 2050];
const VIALS_AND_BULLETS: [u32; 2] = [1000, 900];

fn failed(error: engine::enums::Error) -> Error {
    let text = error.to_string();
    Error::new(text.trim_start_matches("Save error: ").trim_start_matches("ERROR: ").to_string())
}

fn category_of(kind: ArticleType) -> &'static str {
    match kind {
        ArticleType::Consumable => CONSUMABLES,
        ArticleType::Material => MATERIALS,
        ArticleType::Key => KEYS,
        ArticleType::Chalice => CHALICES,
        ArticleType::RightHand => RIGHT,
        ArticleType::LeftHand => LEFT,
        ArticleType::Armor => ATTIRE,
    }
}

fn is_equipment(kind: ArticleType) -> bool {
    matches!(kind, ArticleType::RightHand | ArticleType::LeftHand | ArticleType::Armor)
}

// ---- Pictures ----

fn slug(name: &str) -> String {
    let mut slug = String::new();
    for letter in name.trim_end_matches(".webp").chars() {
        if letter.is_ascii_alphanumeric() { slug.push(letter.to_ascii_lowercase()) } else if !slug.ends_with('_') { slug.push('_') }
    }
    slug.trim_matches('_').into()
}

fn picture(image: &str) -> Value {
    if image.is_empty() { Value::Null } else { format!("bloodborne/{}", slug(image)).into() }
}

fn gem_colour(effect: &str) -> &'static str {
    let effect = effect.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| effect.contains(word));
    if has(&["vs beasts", "blood"]) { "blue" }
    else if has(&["slow poison effect", "rapid poison effect"]) { "purple" }
    else if has(&["bolt"]) { "yellow" }
    else if has(&["fire", "vs the kin"]) { "orange" }
    else if has(&["charge atks up", "stamina cost", "phys. up", "boosts rally", "hp continues", "wpn durability"]) { "green" }
    else if has(&["arcane"]) { "white" }
    else { "red" }
}

fn gem_picture(shape: &str, effect: &str, level: u8) -> String {
    format!("bloodborne/gem_{}_{}_{}", shape.to_lowercase(), gem_colour(effect), match level { 0..=2 => 1, 3..=5 => 4, _ => 7 })
}

fn rune_picture(name: &str, shape: &str, rating: u8) -> String {
    let name = slug(["Great ", "Arcane ", "Dissipating ", "Stunning ", "Clear ", "Fading "].iter().fold(name.to_string(), |name, word| name.replace(word, "")).as_str());
    if shape == "Oath" {
        let known = ["beast_s_embrace", "corruption", "hunter", "impurity", "milkweed", "radiance"];
        return format!("bloodborne/oath_{}", if known.contains(&name.as_str()) { &name } else { "hunter" });
    }
    let known = ["anti_clockwise_metamorphosis", "beast", "blood_rapture", "clawmark", "clockwise_metamorphosis", "communion", "deep_sea", "eye", "formless_oedon", "guidance", "heir", "lake", "moon", "oedon_writhe"];
    let most = if ["communion", "formless_oedon"].contains(&name.as_str()) { 4 } else { 2 };
    if known.contains(&name.as_str()) { format!("bloodborne/rune_{name}_{}", rating.min(most)) } else { "bloodborne/rune_moon_0".into() }
}

fn upgrade_picture(upgrade: &Upgrade) -> String {
    match upgrade.upgrade_type {
        UpgradeType::Gem => gem_picture(&upgrade.shape, upgrade.effects.first().map_or("", |effect| &effect.1), upgrade.info.level),
        UpgradeType::Rune => rune_picture(&upgrade.info.name, &upgrade.shape, upgrade.info.rating),
    }
}

// ---- Names ----

fn strongest(name: &str) -> &str {
    name.split(" (").next().unwrap_or(name)
}

fn upgrade_name(upgrade: &Upgrade) -> String {
    match upgrade.upgrade_type {
        UpgradeType::Gem => format!("{}: {}", strongest(&upgrade.info.name), upgrade.info.effect),
        UpgradeType::Rune => format!("{}: {}", upgrade.info.name, upgrade.info.effect),
    }
}

fn shape_of(slot: SlotShape) -> u32 {
    match slot {
        SlotShape::Closed => CLOSED,
        SlotShape::Radial => 101,
        SlotShape::Triangle => 102,
        SlotShape::Waning => 103,
        SlotShape::Circle => 104,
        SlotShape::Droplet => 105,
    }
}

fn slot_shape(number: u32) -> Result<SlotShape> {
    Ok(match number {
        CLOSED => SlotShape::Closed,
        101 => SlotShape::Radial,
        102 => SlotShape::Triangle,
        103 => SlotShape::Waning,
        104 => SlotShape::Circle,
        105 => SlotShape::Droplet,
        _ => bail!("Unknown shape {number}."),
    })
}

/// Every effect the game knows, with its number: two can say the same thing.
struct Effects { names: Map<String, Value>, all: Vec<u32> }

fn effect_list() -> &'static Effects {
    static LIST: OnceLock<Effects> = OnceLock::new();
    LIST.get_or_init(|| {
        let catalogue = catalogs::upgrades();
        let mut names = Map::new();
        let mut all = Vec::new();
        for (kind, rune) in [("runeEffects", true), ("gemEffects", false)] {
            for (id, info) in catalogue[kind].as_object().into_iter().flatten() {
                let Some(number) = id.parse::<u32>().ok().filter(|number| *number != NOTHING) else { continue };
                let name = if rune { format!("{} (rune {}, #{id})", info["effect"].text(), info["name"].text()) } else { format!("{} (#{id})", info["effect"].text()) };
                names.insert(id.clone(), name.into());
                all.push(number);
            }
        }
        for (id, info) in effects::cut_effect_list() {
            names.insert(id.to_string(), format!("{} (#{id})", info.effect).into());
            all.push(id);
        }
        for (id, name) in SHAPES { names.insert(id.to_string(), name.into()); }
        for (id, _, name) in RUNE_SHAPES { names.insert(id.to_string(), name.into()); }
        names.insert(CLOSED.to_string(), "Closed".into());
        Effects { names, all }
    })
}

/// The gems and runes offered by "Add items": [name, note, effects, shape, rune]
struct Offer { name: String, note: String, effects: Vec<u32>, shape: &'static str, kind: UpgradeType, picture: String }

fn offers() -> &'static [Offer] {
    static OFFERS: OnceLock<Vec<Offer>> = OnceLock::new();
    OFFERS.get_or_init(|| {
        let rows: Vec<(String, String, Vec<u32>)> = serde_json::from_str(crate::data::text("save-editors/bloodborne/gem_presets.json")).expect("the gems are valid");
        let catalogue = catalogs::upgrades();
        let mut found: Vec<Offer> = rows.into_iter().map(|(name, note, effects)| {
            let info = &catalogue["gemEffects"][effects[0].to_string()];
            // A Droplet fits every slot.
            Offer { picture: gem_picture("Droplet", info["effect"].text(), 7), name, note, effects, shape: "Droplet", kind: UpgradeType::Gem }
        }).collect();
        for (id, info) in catalogue["runeEffects"].as_object().into_iter().flatten() {
            let Some(number) = id.parse::<u32>().ok().filter(|number| *number != NOTHING && engine::upgrades::rune_source_for_effect(*number).is_some()) else { continue };
            let shape = if number / 1_000_000 == 2 { "Oath" } else { "-" };
            found.push(Offer { name: format!("{}: {}", info["name"].text(), info["effect"].text()), note: info["note"].string(), effects: vec![number], shape, kind: UpgradeType::Rune,
                picture: rune_picture(info["name"].text(), shape, info["rating"].as_u64().unwrap_or(0) as u8) });
        }
        found
    })
}

// ---- The save ----

/// A line of the inventory, of the key items or of the storage.
struct Record { at: usize, first: u32, second: u32, amount: u32, storage: bool }

fn records(save: &SaveData) -> Vec<Record> {
    let (data, places) = (&save.file.bytes, &save.file.offsets);
    let mut found = Vec::new();
    for ((start, end), storage) in [(places.inventory, false), (places.key_inventory, false), (places.storage, true)] {
        for at in (start..end.saturating_sub(RECORD - 1)).step_by(RECORD) {
            let (Ok(first), Ok(second), Ok(amount)) = (data.u32(at + 4), data.u32(at + 8), data.u32(at + 12)) else { continue };
            if (first, second) != (0, NOTHING) && second != 0 {
                found.push(Record { at, first, second, amount, storage });
            }
        }
    }
    found
}

fn record(save: &SaveData, reference: &str) -> Result<Record> {
    let at: usize = reference.parse().map_err(|_| Error::new("This item is no longer in the inventory."))?;
    records(save).into_iter().find(|record| record.at == at).ok_or_else(|| Error::new("This item is no longer in the inventory."))
}

impl Record {
    fn article<'a>(&self, save: &'a SaveData) -> Option<&'a Article> {
        let place = if self.storage { &save.storage } else { &save.inventory };
        place.articles.values().flatten().find(|article| article.first_part == self.first && article.second_part == self.second && article.amount == self.amount)
    }

    fn upgrade<'a>(&self, save: &'a SaveData) -> Option<&'a Upgrade> {
        let place = if self.storage { &save.storage } else { &save.inventory };
        place.upgrades.values().flatten().find(|upgrade| upgrade.id == self.first)
    }
}

fn worn_handles(save: &SaveData) -> Vec<u32> {
    WORN.iter().filter_map(|at| save.file.bytes.u32(save.file.offsets.username + at).ok()).filter(|handle| *handle != 0).collect()
}

fn read(path: &Path) -> Result<SaveData> {
    SaveData::inspect(&files::text(path), PathBuf::new()).map_err(failed)
}

/// After bytes moved: the same save, read again.
fn again(save: &SaveData) -> Result<SaveData> {
    SaveData::parse_file(save.file.clone()).map_err(failed)
}

fn stat(save: &SaveData, name: &str) -> i64 {
    save.stats.iter().find(|stat| stat.name == name).map_or(0, |stat| i64::from(stat.value))
}

fn put_stat(save: &mut SaveData, name: &str, value: i64) {
    if let Some(stat) = save.stats.iter_mut().find(|stat| stat.name == name) {
        stat.value = value as u32;
        let (offset, length, times) = (stat.rel_offset, stat.length, stat.times);
        save.file.edit(offset, length, times, value as u32);
    }
}

fn name_place(save: &SaveData) -> usize {
    save.file.offsets.username + 1
}

// ---- What the interface shows ----

fn level_of(id: u32) -> u32 {
    id % 10_000 / 100
}

fn inventory(save: &SaveData) -> Vec<Value> {
    let worn = worn_handles(save);
    let mut found = Vec::new();
    for record in records(save) {
        let place = if record.storage { BOX } else { BAG };
        if let Some(upgrade) = record.upgrade(save) {
            let rune = upgrade.upgrade_type == UpgradeType::Rune;
            let shape = if rune { RUNE_SHAPES.iter().find(|shape| shape.1 == upgrade.shape).map_or(110, |shape| shape.0) } else { SHAPES.iter().find(|shape| shape.1 == upgrade.shape).map_or(101, |shape| shape.0) };
            let mut lines = vec![json!({ "key": "shape", "label": if rune { "Kind" } else { "Shape" }, "value": shape, "pool": if rune { "rune-shapes" } else { "shapes" } })];
            for (index, effect) in upgrade.effects.iter().enumerate() {
                let mut line = json!({ "key": format!("effect{}", index + 1), "label": format!("Effect {}", index + 1), "value": effect.0, "pool": "effects" });
                if index > 0 { line["optional"] = true.into(); }
                lines.push(line);
            }
            let others: Vec<&str> = upgrade.effects.iter().skip(1).filter(|effect| effect.0 != NOTHING).map(|effect| effect.1.as_str()).collect();
            let mut item = json!({ "ref": record.at.to_string(), "id": upgrade.id, "category": if rune { RUNES } else { GEMS }, "name": upgrade_name(upgrade), "quantity": 1, "max": 1, "editable": false, "removable": true, "replaceable": true, "movable": true,
                "place": place, "effects": lines, "picture": upgrade_picture(upgrade) });
            if !others.is_empty() { item["note"] = others.join(" / ").into(); }
            found.push(item);
            continue;
        }
        let Some(article) = record.article(save) else { continue };
        let category = if research::item_info(article.id).is_some() && article.article_type == ArticleType::Key { GESTURES } else { category_of(article.article_type) };
        let (equipment, on) = (is_equipment(article.article_type), worn.contains(&record.first) && !record.storage);
        let stack = matches!(article.article_type, ArticleType::Consumable | ArticleType::Material);
        let mut item = json!({ "ref": record.at.to_string(), "id": article.id, "category": category, "name": article.info.item_name, "quantity": record.amount, "max": if !equipment { QUANTITY_MAX.max(record.amount.into()) } else { record.amount.into() },
            "editable": !equipment, "stack": stack, "removable": !equipment, "replaceable": !on && (stack || equipment), "movable": !on && (stack || equipment), "place": place, "picture": picture(&article.info.item_img) });
        if on {
            item["worn"] = true.into();
            item["note"] = "Worn".into();
        }
        if matches!(article.article_type, ArticleType::RightHand | ArticleType::LeftHand) {
            if engine::inventory::weapon_is_upgradable(article.id) {
                item["level"] = level_of(article.id).into();
                item["levelMax"] = 10.into();
                if article.article_type == ArticleType::RightHand {
                    item["infusion"] = (article.id % 100_000 / 10_000).into();
                    item["infusable"] = true.into();
                }
            }
            let gems = if record.storage { "gems-box" } else { "gems-bag" };
            let lines: Vec<Value> = article.slots.iter().flatten().enumerate().flat_map(|(index, slot)| {
                let number = index + 1;
                [json!({ "key": format!("slot{number}"), "label": format!("Gem slot {number}"), "value": shape_of(slot.shape), "pool": "slots" }),
                    json!({ "key": format!("gem{number}"), "label": format!("Gem {number}"), "value": slot.gem.as_ref().map_or(NOTHING, |gem| gem.id), "pool": gems, "optional": true, "free": true })]
            }).collect();
            item["effects"] = lines.into();
        }
        found.push(item);
    }
    found
}

/// The gems of a place that a weapon of the same place can hold.
fn gems(save: &SaveData, storage: bool) -> Vec<(u32, String)> {
    let place = if storage { &save.storage } else { &save.inventory };
    let label = |gem: &Upgrade, held: &str| (gem.id, format!("{} ({}){held}", upgrade_name(gem), gem.shape));
    let free = place.upgrades.get(&UpgradeType::Gem).into_iter().flatten().map(|gem| label(gem, ""));
    let held = place.articles.values().flatten().flat_map(|article| article.slots.iter().flatten().filter_map(|slot| slot.gem.as_ref()).map(|gem| label(gem, &format!(", on {}", article.info.item_name))));
    free.chain(held.filter(|(_, name)| !name.contains(" on Hunter Body"))).collect()
}

fn fields(save: &SaveData) -> Result<Vec<Value>> {
    let voice = VOICES[..VOICE_COUNT - 1].iter().position(|voice| i64::from(voice.0) == stat(save, "Voice")).unwrap_or(VOICE_COUNT - 1);
    let one = |key: &str, label: &str, value: i64, names: &[&str]| merge(&labeled(field(key, value, "Character", 0, names.len() as i64 - 1), label), json!({ "options": names }));
    let voices: Vec<&str> = VOICES[..VOICE_COUNT].iter().map(|voice| voice.1).collect();
    let mut found = vec![field("Name", name_at(&save.file.bytes, name_place(save))?, "Character", 1, 16),
        labeled(field("Echoes", stat(save, "Echoes"), "Character", 0, MOST), "Blood Echoes"),
        field("Insight", stat(save, "Insight"), "Character", 0, 9999.max(stat(save, "Insight")))];
    let (gender, origin, cycle) = (stat(save, "Gender"), stat(save, "Origin"), stat(save, "Ng"));
    if gender < 2 { found.push(one("Gender", "Body", gender, &GENDERS)); }
    if origin < 9 { found.push(one("Origin", "Origin", origin, &ORIGINS)); }
    found.push(one("Voice", "Voice", voice as i64, &voices));
    if cycle < 8 { found.push(one("Ng", "Journey", cycle, &CYCLES)); }
    // The time is kept in milliseconds.
    found.push(labeled(time_field("PlayTime", i64::from(save.playtime / 1000), "Character"), "Play time"));
    found.push(level(stat(save, "Level"), LEVEL_MAX, LEVEL_BASE));
    for name in ATTRIBUTES { found.push(field(name, stat(save, name), "Attributes", 1, 99.max(stat(save, name)))); }
    found.push(noted(labeled(field("Health", stat(save, "Health"), "Condition", 1, MOST), "Maximum HP"), COMPUTED));
    found.push(noted(labeled(field("Stamina", stat(save, "Stamina"), "Condition", 1, MOST), "Maximum stamina"), COMPUTED));
    Ok(found)
}

fn grouped(mut entry: Value, group: &str) -> Value {
    entry["group"] = group.into();
    entry
}

/// The boss table: [name, [(offset, dead, alive, shared by its area)]]
struct Boss { name: String, flags: Vec<(usize, u8, u8, bool)> }

fn boss_table() -> &'static [Boss] {
    static TABLE: OnceLock<Vec<Boss>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let rows: Value = serde_json::from_str(crate::data::text("save-editors/bloodborne/bosses.json")).expect("the bosses are valid");
        let small = |value: &Value| value.as_u64().unwrap_or(0) as u8;
        crate::js::list(&rows).iter().map(|row| Boss { name: row["name"].string(), flags: crate::js::list(&row["flags"]).iter()
            .map(|flag| (flag["rel_offset"].as_u64().unwrap_or(0) as usize, small(&flag["dead_value"]), small(&flag["alive_value"]), flag["_comment"] == "mp")).collect() }).collect()
    })
}

fn beaten(save: &SaveData, boss: &Boss) -> bool {
    let mut own = boss.flags.iter().filter(|flag| !flag.3).peekable();
    own.peek().is_some() && own.all(|flag| save.file.get_flag(flag.0).is_ok_and(|now| now & flag.1 == flag.1))
}

fn infinite(save: &SaveData) -> bool {
    VIALS_AND_BULLETS.iter().all(|id| records(save).iter().any(|record| !record.storage && record.second & 0xFF_FFFF == *id && record.second >> 24 == 0x40 && record.first == 0xB000_0000))
}

/// Isz: a chalice whose glyph blocks the others.
fn blocked_altar(save: &SaveData) -> bool {
    let [first, second] = save.file.get_isz();
    first == 0xFF && second <= 0xC0 && second != 0x30
}

fn dungeon_names() -> &'static Vec<String> {
    static NAMES: OnceLock<Vec<String>> = OnceLock::new();
    NAMES.get_or_init(|| chalices::catalogue().iter().map(|dungeon| {
        let about: String = dungeon.description.split(" http").next().unwrap_or("").chars().take(70).collect();
        format!("{} - {}{}", dungeon.glyph, about.trim(), if dungeon.category == chalices::CRASH_CATEGORY { " (can crash the game)" } else { "" })
    }).collect())
}

fn quest_flags() -> impl Iterator<Item = (&'static str, &'static event_flags::QuestFlag)> {
    event_flags::npc_quests().iter().flat_map(|npc| npc.flags.iter().map(|flag| (npc.name.as_str(), flag)))
}

fn panels(save: &SaveData) -> Vec<Value> {
    let mut found = Vec::new();
    let mut quick = vec![toggle("infinite", "Infinite Blood Vials and Quicksilver Bullets", infinite(save))];
    if blocked_altar(save) { quick.push(toggle("isz", "Repair the Isz chalice glitch", false)); }
    found.push(panel("supplies", "Supplies", quick, "The ones you carry are no longer used up. Turn it off to have the normal ones again."));
    found.push(panel("bosses", "Bosses", boss_table().iter().map(|boss| toggle(&boss.name, &boss.name, beaten(save, boss))).collect(), "On: defeated. Turn one off to fight it again."));
    if let Ok(states) = lamps::states(&save.file) {
        found.push(panel("lamps", "Lamps", lamps::catalogue().iter().zip(states).map(|(lamp, on)| grouped(toggle(lamp.event_flag, &lamp.name, on), &lamp.area)).collect(), "A lit lamp can be reached from the Hunter's Dream."));
    }
    if let Ok(states) = shortcuts::states(&save.file) {
        found.push(panel("shortcuts", "Shortcuts", shortcuts::catalogue().iter().zip(states).map(|(door, on)| grouped(toggle(door.event_flag, &door.name, on), &door.area)).collect(), "Doors, gates, ladders and lifts: on is open."));
    }
    if let Ok(altars) = chalices::altars(&save.file) {
        let names: Vec<&str> = dungeon_names().iter().map(String::as_str).collect();
        found.push(panel("altars", "Chalice altars", altars.iter().map(|altar| choice(altar.slot, &format!("Altar {}", altar.slot), altar.dungeon, &names)).collect(),
            "A dungeon known by the players for each altar, with its glyph: echoes farms, best gems, weapons."));
    }
    let numbers: Vec<u32> = quest_flags().map(|(_, flag)| flag.id).collect();
    let mut seen = std::collections::HashSet::new();
    let lines: Vec<Value> = quest_flags().zip(event_flags::read(&save.file, &numbers)).filter_map(|((npc, flag), on)| {
        let on = on.filter(|_| seen.insert(flag.id))?;
        let note: String = flag.note.chars().take(90).collect();
        Some(grouped(toggle(flag.id, &format!("{}: {note}", flag.section), on), npc))
    }).collect();
    if !lines.is_empty() {
        found.push(panel("quests", "Quests of the hunters and residents", lines, "For research: what each step does was read in the scripts of the game. Change few at a time."));
    }
    found
}

fn presets(save: &SaveData, items: &[Value], panels: &[Value]) -> Vec<Value> {
    let mut found = Vec::new();
    let left = |id: &str| -> Map<String, Value> {
        panels.iter().filter(|panel| panel["id"] == id).flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["toggle"] == true && entry["value"] == 0).map(|entry| (entry["key"].string(), 1.into())).collect()
    };
    if !infinite(save) {
        found.push(preset("infinite", "Infinite vials and bullets", "heart", "Blood Vials and Quicksilver Bullets are no longer used up.", json!({ "panels": { "supplies": { "infinite": 1 } } })));
    }
    if stat(save, "Echoes") < MOST || stat(save, "Insight") < 99 {
        found.push(preset("money", "All the Blood Echoes", "soul", "The highest number the game shows, and 99 Insight.", json!({ "fields": { "Echoes": MOST, "Insight": stat(save, "Insight").max(99) } })));
    }
    if ATTRIBUTES.iter().any(|name| stat(save, name) < 99) {
        let all: Map<String, Value> = ATTRIBUTES.iter().filter(|name| stat(save, name) < 99).map(|name| ((*name).into(), 99.into())).collect();
        found.push(preset("attributes", "Every attribute at 99", "level", "Level 544.", json!({ "fields": all })));
    }
    let levels: Map<String, Value> = items.iter().filter(|item| item["level"].as_i64().is_some_and(|level| level < 10)).map(|item| (item["ref"].string(), 10.into())).collect();
    if !levels.is_empty() {
        found.push(preset("upgrades", "Upgrade everything", "ore", "Every weapon at +10. Also the trophy Weapon Master.", json!({ "levels": levels })));
    }
    let stacks: Map<String, Value> = items.iter().filter(|item| item["stack"] == true && item["quantity"].as_i64().is_some_and(|now| now < if item["place"] == BOX { 600 } else { 99 })).map(|item| (item["ref"].string(), if item["place"] == BOX { 600 } else { 99 }.into())).collect();
    if !stacks.is_empty() {
        found.push(preset("stacks", "Fill every stack", "bag", "99 of each item you carry, 600 of each in storage.", json!({ "quantities": stacks })));
    }
    let gems: Vec<Value> = offers().iter().enumerate().filter(|(_, offer)| offer.kind == UpgradeType::Gem && ["Apex Physical", "Arcane Surge", "Flame Surge", "Bolt Surge", "Bloodtinge Hunter"].contains(&offer.name.as_str()))
        .map(|(index, _)| offer_value(index, GEMS)).map(|offer| merge(&offer, json!({ "copies": 3 }))).collect();
    found.push(preset("gems", "The best Blood Gems", "gem", "Three of each kind of build, in a shape that fits every slot.", json!({ "add": gems })));
    let world: Map<String, Value> = ["lamps", "shortcuts"].iter().filter_map(|id| Some((id.to_string(), Value::Object(left(id)))).filter(|(_, left)| left.as_object().is_some_and(|left| !left.is_empty()))).collect();
    if !world.is_empty() {
        found.push(preset("explore", "The whole map", "map", "Every lamp lit and every shortcut open.", json!({ "panels": world })));
    }
    let catalog = catalog();
    let missing = |category: &str, wanted: &dyn Fn(u64) -> bool, owned: &dyn Fn(u64) -> bool| -> Vec<Value> {
        crate::js::list(&catalog[category]).iter().filter(|entry| entry["id"].as_u64().is_some_and(|id| wanted(id) && !owned(id))).map(|entry| merge(entry, json!({ "category": category, "copies": 1, "quantity": 1 }))).collect()
    };
    let has = |id: u64, family: u64| items.iter().any(|item| item["id"].as_u64().is_some_and(|other| other / family == id / family) && !item["name"].is_null());
    let weapons: Vec<Value> = [RIGHT, LEFT].iter().flat_map(|category| missing(category, &|id| HUNTER_WEAPONS.contains(&(id as u32)), &|id| has(id, 100_000))).collect();
    if !weapons.is_empty() {
        found.push(preset("trophy-weapons", "Trophy: Hunter's Essence", "trophy", "Adds the hunter weapons you do not have among the 26.", json!({ "add": weapons })));
    }
    let tools = missing(CONSUMABLES, &|id| HUNTER_TOOLS.contains(&(id as u32)), &|id| has(id, 1));
    if !tools.is_empty() {
        found.push(preset("trophy-tools", "Trophy: Hunter's Craft", "trophy", "Adds the special hunter tools you do not have.", json!({ "add": tools })));
    }
    found
}

fn show(path: &Path) -> Result<(Value, SaveData)> {
    let save = read(path)?;
    let file = files::name_of(path);
    let (fields, items, panels) = (fields(&save)?, inventory(&save), panels(&save));
    let presets = presets(&save, &items, &panels);
    let free = |place| save.file.count_inv_empty_slots(place);
    let mut warnings = Vec::new();
    if save.compatibility_repair_applied { warnings.push("This file was damaged by a text transfer (FTP in ASCII mode): it is repaired when you save."); }
    if blocked_altar(&save) { warnings.push("The Isz chalice glitch is in this save: World, Supplies can repair it."); }
    let shown = json!({ "id": file, "file": file, "name": fields[0]["value"], "fields": fields, "inventory": items, "canAdd": CATEGORIES, "separateCopies": SINGLE, "infusions": IMPRINTS, "infusionLabel": "Imprint", "panels": panels, "panelsName": "World and chalices",
        "places": [place(BAG, "Inventory", 1983), place(BOX, "Storage", 1984)], "groups": [[CONSUMABLES, MATERIALS], [RIGHT, LEFT], [ATTIRE], [GEMS], [RUNES]], "presets": presets, "warnings": warnings,
        "about": [["Bosses defeated", format!("{} of {}", boss_table().iter().filter(|boss| beaten(&save, boss)).count(), boss_table().len())], ["Free places", format!("{} carried, {} in storage", free(Location::Inventory), free(Location::Storage))],
            ["Room for gems and runes", save.addable_upgrade_count().to_string()]] });
    Ok((shown, save))
}

pub fn inspect(path: &Path) -> Result {
    let (mut characters, mut failure) = (Vec::new(), None);
    let effects = effect_list();
    let (mut names, mut bag, mut boxed) = (effects.names.clone(), Vec::new(), Vec::new());
    // userdata0010 is the list of the characters.
    for file in userdata_files(path)?.into_iter().filter(|file| userdata_number(&files::name_of(file)).is_none_or(|number| number < 10)) {
        match show(&file) {
            Ok((mut character, save)) => {
                for (storage, pool, list) in [(false, "gems-bag", &mut bag), (true, "gems-box", &mut boxed)] {
                    let held = gems(&save, storage);
                    for item in character["inventory"].as_array_mut().into_iter().flatten() {
                        for line in item["effects"].as_array_mut().into_iter().flatten().filter(|line| line["pool"] == pool) {
                            line["pool"] = format!("{pool}-{}", files::name_of(&file)).into();
                        }
                    }
                    // Two characters can have a gem with the same number.
                    list.push((format!("{pool}-{}", files::name_of(&file)), held));
                }
                characters.push(character);
            }
            Err(error) => { failure.get_or_insert(error); }
        }
    }
    if characters.is_empty() {
        return Err(failure.unwrap_or_else(|| Error::new("No Bloodborne character in this folder: choose the decrypted save of the game.")));
    }
    let mut pools = json!({ "effects": effects.all, "shapes": SHAPES.map(|shape| shape.0), "rune-shapes": RUNE_SHAPES.map(|shape| shape.0), "slots": [CLOSED, 101, 102, 103, 104, 105] });
    for (pool, held) in bag.into_iter().chain(boxed) {
        pools[&pool] = held.iter().map(|(id, _)| *id).collect::<Vec<_>>().into();
        for (id, name) in held { names.entry(format!("{pool}:{id}")).or_insert(name.into()); }
    }
    Ok(json!({ "editor": "bloodborne", "characters": characters, "effectNames": names, "effectPools": pools }))
}

fn offer_value(index: usize, category: &str) -> Value {
    let offer = &offers()[index];
    json!({ "id": index, "name": offer.name, "category": category, "note": offer.note, "picture": offer.picture })
}

pub fn catalog() -> Value {
    let mut found: Map<String, Value> = CATEGORIES.iter().map(|category| ((*category).into(), json!([]))).collect();
    let mut put = |category: &str, entry: Value| { if let Some(list) = found.get_mut(category).and_then(Value::as_array_mut) { list.push(entry) } };
    let numbered = |id: &str, info: &Value| merge(&offer(id.parse::<u32>().unwrap_or(0), info["item_name"].text(), 0, false), json!({ "picture": picture(info["item_img"].text()) }));
    for (kind, category) in [("consumable", CONSUMABLES), ("material", MATERIALS), ("key", KEYS), ("chalice", CHALICES)] {
        for (id, info) in catalogs::items()[kind].as_object().into_iter().flatten() { put(category, numbered(id, info)); }
    }
    for (hand, category) in [("rightHand", RIGHT), ("leftHand", LEFT)] {
        for (id, info) in catalogs::weapons()[hand].as_object().into_iter().flatten() {
            let number: u32 = id.parse().unwrap_or(0);
            // Uncanny and Lost are the imprints of the same weapon.
            if [10_000, 20_000].contains(&(number % 100_000)) { continue; }
            let mut entry = numbered(id, info);
            if engine::inventory::weapon_is_upgradable(number) {
                entry["levelMax"] = 10.into();
                if category == RIGHT { entry["infusable"] = true.into(); }
            }
            put(category, entry);
        }
    }
    for (id, info) in catalogs::armors().as_object().into_iter().flatten() { put(ATTIRE, numbered(id, info)); }
    let unused = research::catalogue();
    let entry = |one: &research::ResearchEntry| merge(&offer(one.id, &one.name, 0, false), json!({ "picture": picture(&one.image) }));
    for one in &unused.items { put(GESTURES, entry(one)); }
    for one in &unused.weapons { put(RIGHT, entry(one)); }
    for one in &unused.armors { put(ATTIRE, entry(one)); }
    for (index, one) in offers().iter().enumerate() {
        let category = if one.kind == UpgradeType::Rune { RUNES } else { GEMS };
        put(category, offer_value(index, category));
    }
    found.into()
}

// ---- Changes ----

fn change_fields(save: &mut SaveData, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let mut attributes = false;
    for (key, value) in each(changes, "fields") {
        let pick = |names: &[&str], label: &str| clamp(value, 0, names.len() as i64 - 1, label);
        match key {
            "Name" => {
                let (name, bytes) = new_name(value, 16, 32)?;
                let at = name_place(save);
                save.file.bytes.set(at, &bytes)?;
                done.push(format!("Name = {name}"));
            }
            "PlayTime" => {
                let seconds = clamp(value, 0, LONGEST, "Play time")?;
                save.file.set_playtime(((seconds * 1000) as u32).to_le_bytes());
                done.push(format!("Play time = {}", hours(seconds)));
            }
            "Gender" => { let at = pick(&GENDERS, "Body")?; put_stat(save, key, at); done.push(format!("Body = {}", GENDERS[at as usize])); }
            "Origin" => { let at = pick(&ORIGINS, "Origin")?; put_stat(save, key, at); done.push(format!("Origin = {}", ORIGINS[at as usize])); }
            "Ng" => { let at = pick(&CYCLES, "Journey")?; put_stat(save, key, at); done.push(format!("Journey = {}", CYCLES[at as usize])); }
            "Voice" => {
                let voice = VOICES[clamp(value, 0, VOICE_COUNT as i64 - 2, "Voice")? as usize];
                put_stat(save, key, voice.0.into());
                done.push(format!("Voice = {}", voice.1));
            }
            "Echoes" | "Insight" | "Health" | "Stamina" => {
                let value = clamp(value, 0, MOST, key)?;
                put_stat(save, key, value);
                done.push(format!("{key} = {value}"));
            }
            _ if ATTRIBUTES.contains(&key) => {
                let value = clamp(value, 1, 99.max(stat(save, key)), key)?;
                put_stat(save, key, value);
                attributes = true;
                done.push(format!("{key} = {value}"));
            }
            _ => bail!("Unknown value {key}."),
        }
    }
    if attributes {
        let level = (ATTRIBUTES.iter().map(|name| stat(save, name)).sum::<i64>() - LEVEL_BASE).clamp(1, LEVEL_MAX);
        put_stat(save, "Level", level);
        done.push(format!("Level = {level}"));
        let health = usize::try_from(stat(save, "Vitality") - 7).ok().and_then(|at| HEALTH.get(at));
        if let Some(health) = health.filter(|_| changes.key("fields").key("Health").is_null()) { put_stat(save, "Health", *health); }
    }
    Ok(())
}

fn imprint(value: &Value) -> Result<Option<Option<Imprint>>> {
    if value.is_null() { return Ok(None); }
    Ok(Some(match clamp(value, 0, 2, "Imprint")? { 1 => Some(Imprint::Uncanny), 2 => Some(Imprint::Lost), _ => None }))
}

/// The weapon of a record: its upgrade and its imprint.
fn upgrade_weapon(save: &mut SaveData, record: &Record, level: &Value, infusion: &Value) -> Result<String> {
    let mut article = record.article(save).cloned().ok_or_else(|| Error::new("This item is no longer in the inventory."))?;
    let level = if level.is_null() { None } else { Some(clamp(level, 0, 10, &format!("Upgrade of {}", article.info.item_name))? as u8) };
    article.set_imprint_and_upgrade_in(&mut save.file, imprint(infusion)?, level, record.storage).map_err(failed)?;
    let id = article.second_part;
    *save = again(save)?;
    let name = engine::inventory::get_info_weapon(id, &PathBuf::new()).map_or(article.info.item_name, |(info, _)| info.item_name);
    Ok(upgraded(&name, level_of(id), ""))
}

/// The gems of a weapon and the shape of its slots.
fn change_slots(save: &mut SaveData, at: usize, chosen: &Value, done: &mut Vec<String>) -> Result<()> {
    let find = |save: &SaveData| -> Result<(ArticleType, usize, bool, Article)> {
        let record = record(save, &at.to_string())?;
        let article = record.article(save).ok_or_else(|| Error::new("This item is no longer in the inventory."))?;
        Ok((article.article_type, article.index, record.storage, article.clone()))
    };
    let (_, _, storage, weapon) = find(save)?;
    let slots: Vec<(SlotShape, Option<u32>)> = weapon.slots.iter().flatten().map(|slot| (slot.shape, slot.gem.as_ref().map(|gem| gem.id))).collect();
    for (index, (shape, gem)) in slots.iter().enumerate() {
        let (new_shape, new_gem) = (chosen.key(&format!("slot{}", index + 1)), chosen.key(&format!("gem{}", index + 1)));
        let mut wanted = if new_gem.is_null() { *gem } else { Some(id(new_gem)?).filter(|id| *id != NOTHING && *id != 0) };
        let mut shape_wanted = if new_shape.is_null() { *shape } else { slot_shape(id(new_shape)?)? };
        if shape_wanted == SlotShape::Closed && !new_shape.is_null() { wanted = None; }
        // The gem leaves the slot before the slot changes.
        if gem.is_some() && wanted != *gem {
            let (kind, position, ..) = find(save)?;
            let place = if storage { &mut save.storage } else { &mut save.inventory };
            place.unequip_gem(&mut save.file, kind, position, index, storage).map_err(failed)?;
            *save = again(save)?;
        }
        if let Some(wanted) = wanted.filter(|wanted| Some(*wanted) != *gem) {
            // On another weapon: taken off first.
            let place = if storage { &save.storage } else { &save.inventory };
            let holder = place.articles.values().flatten().find_map(|article| article.slots.iter().flatten().position(|slot| slot.gem.as_ref().is_some_and(|gem| gem.id == wanted)).map(|slot| (article.article_type, article.index, slot)));
            if let Some((kind, position, slot)) = holder {
                let place = if storage { &mut save.storage } else { &mut save.inventory };
                place.unequip_gem(&mut save.file, kind, position, slot, storage).map_err(failed)?;
                *save = again(save)?;
            }
            let place = if storage { &save.storage } else { &save.inventory };
            let (number, name, gem_shape) = place.upgrades.get(&UpgradeType::Gem).into_iter().flatten().find(|gem| gem.id == wanted).map(|gem| (gem.index, upgrade_name(gem), gem.shape.clone())).ok_or_else(|| Error::new("This gem is not in the same place as the weapon."))?;
            if shape_wanted == SlotShape::Closed {
                shape_wanted = slot_shape(SHAPES.iter().find(|shape| shape.1 == gem_shape).map_or(105, |shape| shape.0))?;
            }
            open(save, find(save)?, index, shape_wanted)?;
            let (kind, position, ..) = find(save)?;
            let place = if storage { &mut save.storage } else { &mut save.inventory };
            place.equip_gem(&mut save.file, number, kind, position, index, storage).map_err(failed)?;
            *save = again(save)?;
            done.push(format!("{}: {name}", weapon.info.item_name));
        } else if shape_wanted != *shape {
            open(save, find(save)?, index, shape_wanted)?;
            done.push(format!("{}: slot {} = {shape_wanted:?}", weapon.info.item_name, index + 1));
        } else if wanted != *gem {
            done.push(format!("{}: slot {} is empty", weapon.info.item_name, index + 1));
        }
    }
    Ok(())
}

fn open(save: &mut SaveData, (_, _, _, mut weapon): (ArticleType, usize, bool, Article), slot: usize, shape: SlotShape) -> Result<()> {
    weapon.change_slot_shape(&mut save.file, slot, shape).map_err(failed)?;
    *save = again(save)?;
    Ok(())
}

fn change_upgrade(save: &mut SaveData, handle: u32, chosen: &Value, done: &mut Vec<String>) -> Result<()> {
    let all = |save: &SaveData| save.inventory.upgrades.values().chain(save.storage.upgrades.values()).flatten().find(|upgrade| upgrade.id == handle).cloned();
    let mut upgrade = all(save).ok_or_else(|| Error::new("This gem is no longer in the inventory."))?;
    for (key, value) in chosen.as_object().into_iter().flatten() {
        let value = if value.is_null() || value == "" { NOTHING } else { id(value)? };
        if key == "shape" {
            let shape = SHAPES.iter().map(|shape| (shape.0, shape.1)).chain(RUNE_SHAPES.iter().map(|shape| (shape.0, shape.1))).find(|shape| shape.0 == value).ok_or_else(|| Error::new("Unknown shape."))?;
            upgrade.change_shape(&mut save.file, shape.1.into()).map_err(failed)?;
            continue;
        }
        let index = key.strip_prefix("effect").and_then(|number| number.parse::<usize>().ok()).filter(|number| (1..=6).contains(number)).ok_or_else(|| Error::new(format!("Unknown entry {key}.")))? - 1;
        if index == 0 && value == NOTHING { bail!("The first effect cannot be empty."); }
        if value != NOTHING && !effect_list().names.contains_key(&value.to_string()) { bail!("Unknown effect {value}."); }
        upgrade.change_effect(&mut save.file, value, index).map_err(failed)?;
    }
    *save = again(save)?;
    done.push(all(save).map_or_else(String::new, |upgrade| format!("{} ({})", upgrade_name(&upgrade), upgrade.effects.iter().skip(1).filter(|effect| effect.0 != NOTHING).map(|effect| effect.1.as_str()).collect::<Vec<_>>().join(", "))).replace(" ()", ""));
    Ok(())
}

fn free_place(save: &SaveData, storage: bool) -> Result<usize> {
    save.file.find_inv_empty_slot(Location::from(storage)).ok_or_else(|| Error::new(if storage { "The storage is full." } else { "The inventory is full." }))
}

/// Puts a line in a free place of the inventory or of the storage, and counts it.
fn put_record(save: &mut SaveData, storage: bool, line: &[u8]) -> Result<()> {
    use engine::constants::*;
    let at = free_place(save, storage)?;
    let user = save.file.offsets.username;
    let counters = if storage { [USERNAME_TO_FIRST_STORAGE_COUNTER, USERNAME_TO_SECOND_STORAGE_COUNTER] } else { [USERNAME_TO_FIRST_INVENTORY_COUNTER, USERNAME_TO_SECOND_INVENTORY_COUNTER] };
    let data = &mut save.file.bytes;
    data.set(at, line)?;
    for counter in counters {
        let now = data.u32(user + counter)?;
        data.put32(user + counter, i64::from(now) + 1)?;
    }
    // The line that ends the list gets its number, as the game does.
    if data.at::<16>(at + 12)? == [0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0] && data.byte(at - 4)? != 0 {
        let next = data.byte(at - 4)?.wrapping_add(1);
        data.set(at + 12, &[next])?;
    }
    Ok(())
}

fn change_items(save: &mut SaveData, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let label = |save: &SaveData, record: &Record| record.article(save).map(|article| article.info.item_name.clone()).or_else(|| record.upgrade(save).map(upgrade_name)).unwrap_or_default();
    for (at, quantity) in each(changes, "quantities") {
        let record = record(save, at)?;
        let Some(article) = record.article(save).filter(|article| matches!(article.article_type, ArticleType::Consumable | ArticleType::Material | ArticleType::Key | ArticleType::Chalice)) else { bail!("The quantity of {} cannot change.", label(save, &record)) };
        let quantity = clamp(quantity, 1, QUANTITY_MAX.max(record.amount.into()), "Quantity")?;
        done.push(format!("{} x{quantity}", article.info.item_name));
        save.file.bytes.put32(record.at + 12, quantity)?;
        *save = again(save)?;
    }
    for (at, level, infusion) in upgrades(changes) {
        let record = record(save, at)?;
        done.push(upgrade_weapon(save, &record, level, infusion)?);
    }
    for (at, chosen) in each(changes, "effects") {
        let record = record(save, at)?;
        if record.upgrade(save).is_some() { change_upgrade(save, record.first, chosen, done)?; } else { change_slots(save, record.at, chosen, done)?; }
    }
    let worn = worn_handles(save);
    for (at, new) in each(changes, "replace") {
        let record = record(save, at)?;
        let old = label(save, &record);
        if worn.contains(&record.first) && !record.storage { return self::worn(&old); }
        if let Some(upgrade) = record.upgrade(save) {
            let offer = offers().get(id(new.key("id"))? as usize).filter(|offer| offer.kind == upgrade.upgrade_type).ok_or_else(|| Error::new("Unknown gem."))?;
            let mut chosen: Map<String, Value> = (0..6).map(|index| (format!("effect{}", index + 1), offer.effects.get(index).copied().unwrap_or(NOTHING).into())).collect();
            let shape = SHAPES.iter().map(|shape| (shape.0, shape.1)).chain(RUNE_SHAPES.iter().map(|shape| (shape.0, shape.1))).find(|shape| shape.1 == offer.shape).map_or(105, |shape| shape.0);
            chosen.insert("shape".into(), shape.into());
            change_upgrade(save, record.first, &chosen.into(), &mut Vec::new())?;
            done.push(replaced(&old, &offer.name));
            continue;
        }
        let mut article = record.article(save).cloned().ok_or_else(|| Error::new("This item is no longer in the inventory."))?;
        let kind = category_of(article.article_type);
        check_group(&[&[CONSUMABLES, MATERIALS], &[RIGHT, LEFT], &[ATTIRE]], (&old, kind), (&new.key("name").string(), new.key("category").text()))?;
        article.transform(&mut save.file, id(new.key("id"))?, record.storage).map_err(failed)?;
        *save = again(save)?;
        if matches!(article.article_type, ArticleType::RightHand | ArticleType::LeftHand) && engine::inventory::weapon_is_upgradable(article.id) {
            let now = self::record(save, at)?;
            let infusion = if article.article_type == ArticleType::RightHand { new.key("infusion") } else { &Value::Null };
            upgrade_weapon(save, &now, new.key("level"), infusion)?;
        }
        done.push(replaced(&old, &article.info.item_name));
    }
    for (at, to_box) in moves(changes)? {
        let record = record(save, at)?;
        let name = label(save, &record);
        if record.storage == to_box { continue; }
        if worn.contains(&record.first) && !record.storage { return self::worn(&name); }
        if let Some(article) = record.article(save) {
            if matches!(article.article_type, ArticleType::Key | ArticleType::Chalice) { bail!("{name} cannot be stored."); }
        }
        let line = save.file.bytes.at::<12>(record.at + 4)?;
        // A stack joins the one that is on the other side.
        let same = records(save).into_iter().find(|other| other.storage == to_box && other.second == record.second && record.second >> 24 == 0x40);
        if let Some(same) = same {
            save.file.bytes.put32(same.at + 12, more(same.amount.into(), record.amount.into()))?;
        } else {
            put_record(save, to_box, &line)?;
        }
        save.file.bytes.set(record.at + 4, &EMPTY)?;
        *save = again(save)?;
        done.push(moved(&name, to_box, "storage"));
    }
    for at in list(changes, "remove") {
        let record = record(save, &at.string())?;
        let name = label(save, &record);
        if record.article(save).is_some_and(|article| is_equipment(article.article_type)) { bail!("{name} cannot be removed: sell it in the game."); }
        save.file.bytes.set(record.at + 4, &EMPTY)?;
        *save = again(save)?;
        done.push(format!("{name} removed"));
    }
    for item in list(changes, "add") { add(save, item, done)?; }
    Ok(())
}

fn add(save: &mut SaveData, item: &Value, done: &mut Vec<String>) -> Result<()> {
    let (id, category, storage) = (id(item.key("id"))?, item.key("category").text(), item.key("to").text() == BOX);
    let place = Location::from(storage);
    let copies = clamp_or(item.key("copies"), 1, 1, COPIES_MAX, "Copies")?;
    if category == GEMS || category == RUNES {
        let offer = offers().get(id as usize).ok_or_else(|| Error::new("Unknown gem."))?;
        for _ in 0..copies {
            save.add_direct_upgrade_with(offer.kind, offer.shape.into(), offer.effects.clone(), place, true).map_err(failed)?;
        }
        done.push(added(&offer.name, None, copies));
        return Ok(());
    }
    if SINGLE.contains(&category) {
        let armour = category == ATTIRE;
        let mut name = String::new();
        for _ in 0..copies {
            let article = save.add_experimental_equipment(id, armour, place).map_err(failed)?;
            name = article.info.item_name.clone();
            let (level, infusion) = (item.key("level"), item.key("infusion"));
            if !armour && engine::inventory::weapon_is_upgradable(id) && (on(level) || on(infusion)) {
                let record = records(save).into_iter().find(|record| record.first == article.first_part).ok_or_else(|| Error::new("The weapon could not be added."))?;
                name = upgrade_weapon(save, &record, level, if category == RIGHT { infusion } else { &Value::Null })?;
            }
        }
        done.push(added(&name, None, copies));
        return Ok(());
    }
    let (info, kind) = engine::inventory::get_info_item(id, &PathBuf::new()).map_err(failed)?;
    let storage = storage && matches!(kind, ArticleType::Consumable | ArticleType::Material);
    let code = id | 0x4000_0000;
    let held = records(save).into_iter().find(|record| record.second == code && record.storage == storage);
    if matches!(kind, ArticleType::Key | ArticleType::Chalice) && held.is_some() {
        done.push(format!("{} is already there", info.item_name));
        return Ok(());
    }
    let quantity = if matches!(kind, ArticleType::Key | ArticleType::Chalice) { 1 } else { clamp_or(item.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")? };
    if let Some(held) = held {
        save.file.bytes.put32(held.at + 12, more(held.amount.into(), quantity))?;
    } else {
        let mut line = [0; 12];
        line.put32(0, i64::from(id | 0xB000_0000))?;
        line.put32(4, i64::from(code))?;
        line.put32(8, quantity)?;
        put_record(save, storage, &line)?;
    }
    *save = again(save)?;
    done.push(added(&info.item_name, Some(quantity), 1));
    Ok(())
}

fn change_panels(save: &mut SaveData, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let panels = changes.key("panels");
    for (key, value) in each(panels, "supplies") {
        match key {
            "infinite" => { save.set_infinite_consumables(on(value)).map_err(failed)?; *save = again(save)?; done.push(format!("Infinite vials and bullets: {}", yes(on(value)))); }
            "isz" if on(value) => done.push(save.file.fix_isz()),
            "isz" => {}
            _ => bail!("Unknown entry {key}."),
        }
    }
    let chosen: Vec<(&Boss, bool)> = each(panels, "bosses").map(|(name, value)| boss_table().iter().find(|boss| boss.name == name).map(|boss| (boss, on(value))).ok_or_else(|| Error::new(format!("Unknown entry {name}.")))).collect::<Result<_>>()?;
    for (boss, dead) in &chosen {
        for flag in boss.flags.iter().filter(|flag| !flag.3) {
            if *dead { save.file.apply_mask_or(flag.0, flag.1) } else { save.file.apply_mask(flag.0, !flag.1) }.map_err(failed)?;
        }
        done.push(format!("{}: {}", boss.name, if *dead { "defeated" } else { "alive" }));
    }
    // Players can join an area again until all its bosses are defeated.
    for (boss, dead) in &chosen {
        for flag in boss.flags.iter().filter(|flag| flag.3) {
            if !dead { save.file.apply_mask(flag.0, flag.2).map_err(failed)?; continue; }
            if boss_table().iter().filter(|other| other.flags.iter().any(|one| one.3 && (one.0, one.1) == (flag.0, flag.1))).all(|other| beaten(save, other)) { save.file.apply_mask_or(flag.0, flag.1).map_err(failed)?; }
        }
    }
    let numbers = |panel: &'static str| -> Result<Vec<(u32, bool)>> { each(panels, panel).map(|(key, value)| Ok((id(&key.into())?, on(value)))).collect() };
    let lit: Vec<_> = numbers("lamps")?.into_iter().map(|(event_flag, enabled)| lamps::LampChange { event_flag, enabled }).collect();
    if !lit.is_empty() {
        lamps::apply(&mut save.file, &lit).map_err(failed)?;
        done.extend(lit.iter().filter_map(|change| lamps::catalogue().iter().find(|lamp| lamp.event_flag == change.event_flag).map(|lamp| format!("Lamp {}: {}", lamp.name, yes(change.enabled)))));
    }
    let doors: Vec<_> = numbers("shortcuts")?.into_iter().map(|(event_flag, open)| shortcuts::ShortcutChange { event_flag, open }).collect();
    if !doors.is_empty() {
        shortcuts::apply(&mut save.file, &doors).map_err(failed)?;
        done.push(format!("{} shortcut(s) changed", doors.len()));
    }
    for (altar, value) in each(panels, "altars") {
        let (altar, index) = (clamp(&altar.into(), 1, 6, "Altar")?, clamp(value, 0, chalices::catalogue().len() as i64 - 1, "Dungeon")?);
        chalices::assign(&mut save.file, altar as usize, index as usize, true).map_err(failed)?;
        done.push(format!("Altar {altar}: {}", dungeon_names()[index as usize]));
    }
    let steps = numbers("quests")?;
    if !steps.is_empty() {
        let known: HashMap<u32, &str> = quest_flags().map(|(npc, flag)| (flag.id, npc)).collect();
        if let Some((flag, _)) = steps.iter().find(|(flag, _)| !known.contains_key(flag)) { bail!("Unknown entry {flag}."); }
        event_flags::write(&mut save.file, &steps.iter().map(|&(flag, on)| event_flags::FlagChange { flag, on }).collect::<Vec<_>>()).map_err(failed)?;
        done.push(format!("{} quest step(s) changed", steps.len()));
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(userdata_files(path)?, changes)?;
    let mut save = read(&file)?;
    let size = save.file.bytes.len();
    let mut done = Vec::new();
    change_fields(&mut save, changes, &mut done)?;
    change_items(&mut save, changes, &mut done)?;
    change_panels(&mut save, changes, &mut done)?;
    // The edited save must open again, with every weapon and gem in its place.
    let save = again(&save)?;
    save.validate_game_load_safety().map_err(failed)?;
    if save.file.bytes.len() != size { bail!("The edited save could not be checked: nothing was written."); }
    write(&file, &save.file.bytes)?;
    Ok(json!({ "written": [files::name_of(&file)], "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GEM: u32 = 0xC080_0001;
    const RUNE: u32 = 0xC080_0002;
    const CLEAVER: u32 = 0x8080_0003;
    const PISTOL: u32 = 0x8080_0004;
    const HAT: u32 = 0x9080_0005;
    const USER: usize = 33_223;
    const BAG_AT: usize = USER + 469;

    struct Folder(PathBuf);
    impl Folder {
        /// A save made here: no save of a player is kept with the sources.
        fn new(name: &str) -> Self {
            let mut data = vec![0u8; 0x14_0000];
            let mut at = 84;
            for (handle, source, kind, effect) in [(GEM, 0x8000_CD8C_u32, 1, 165_620), (RUNE, 0x8001_86A1, 2, 1_100_000)] {
                data.put_all(at, &[handle, source, kind, 1, effect, NOTHING, NOTHING, NOTHING, NOTHING, NOTHING]).unwrap();
                at += 40;
            }
            for (handle, id) in [(CLEAVER, 7_000_000), (PISTOL, 14_000_000), (HAT, 0x1000_2710)] {
                data.put_all(at, &[handle, id, 200, 0, 1]).unwrap();
                for slot in 0..5 { data.put_all(at + 20 + slot * 8, &[if slot == 0 && handle == CLEAVER { 1 } else { 0x8000_0000 }, 0]).unwrap(); }
                at += 60;
            }
            while at < USER - 151 { data.put_all(at, &[0, NOTHING]).unwrap(); at += 8; }
            for (place, count) in [(BAG_AT, 1983), (BAG_AT + 34_268, 1984)] {
                for line in 0..count { data.put_all(place + line * 16, &[0, 0, NOTHING, 0]).unwrap(); }
            }
            data.put_all(BAG_AT, &[0xFFFF_F040, CLEAVER, 7_000_000, 1, 0x41, PISTOL, 14_000_000, 1, 0x42, HAT, 0x1000_2710, 1, 0x43, GEM, 0x8000_CD8C, 1, 0x44, RUNE, 0x8001_86A1, 1, 0x45, 0xB000_03E8, 0x4000_03E8, 5]).unwrap();
            data.put_all(BAG_AT + 34_028 - 4, &[0]).unwrap();
            data.set(BAG_AT + 34_028, b"FACE").unwrap();
            data.set(1_000_000, b"LCED").unwrap();
            data.put_all(1_000_016, &[NOTHING]).unwrap();
            data.set(USER + 1, &utf16("Hunter")).unwrap();
            data.put32(USER + 389, PISTOL.into()).unwrap();
            for at in [103, 95, 79, 71, 63, 55] { data.put32(USER - at, 10).unwrap(); }
            let folder = std::env::temp_dir().join(format!("gte-bloodborne-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("userdata0000"), data).unwrap();
            Self(folder)
        }
        fn change(&self, mut changes: Value) -> Result { changes["character"] = "userdata0000".into(); apply(&self.0, &changes) }
        fn sheet(&self) -> Value { inspect(&self.0).unwrap()["characters"][0].clone() }
        fn item(&self, name: &str) -> Value { crate::js::list(&self.sheet()["inventory"]).iter().find(|item| item["name"].text().contains(name)).cloned().unwrap_or(Value::Null) }
        fn line(&self, name: &str) -> String { self.item(name)["ref"].string() }
    }
    impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn a_character_and_its_items_change() {
        let save = Folder::new("change");
        let (cleaver, vials, gem) = (save.line("Saw Cleaver"), save.line("Blood Vial"), save.item("Tempering"));
        save.change(json!({ "fields": { "Name": "Eileen", "Vitality": 50, "Echoes": 1234, "PlayTime": 60 }, "quantities": { &vials: 99 }, "levels": { &cleaver: 10 }, "infusions": { &cleaver: 2 },
            "effects": { &cleaver: { "gem1": gem["id"], "slot3": 103 } } })).unwrap();
        let sheet = save.sheet();
        let value = |key: &str| crate::js::list(&sheet["fields"]).iter().find(|field| field["key"] == key).unwrap()["value"].clone();
        assert_eq!((value("Name"), value("Level"), value("Health"), value("PlayTime")), (json!("Eileen"), json!(50), json!(1500), json!(60)));
        let weapon = save.item("Saw Cleaver");
        assert_eq!((&weapon["name"], &weapon["level"], &weapon["infusion"]), (&json!("Lost Saw Cleaver"), &json!(10), &json!(2)));
        let slots: Vec<u32> = crate::js::list(&weapon["effects"]).iter().map(|line| line["value"].as_u64().unwrap() as u32).collect();
        assert_eq!(slots[..6], [101, GEM, CLOSED, NOTHING, 103, NOTHING]);
        assert_eq!(save.item("Blood Vial")["quantity"], 99);
        // The gem left the inventory for the weapon.
        assert_eq!(save.item("Tempering"), Value::Null);
    }

    #[test]
    fn new_items_and_places() {
        let save = Folder::new("add");
        save.change(json!({ "add": [{ "id": 2_000_000, "category": RIGHT, "level": 5, "infusion": 1, "copies": 2 }, { "id": 0, "category": GEMS, "to": BOX }, { "id": 1000, "category": CONSUMABLES, "quantity": 7 }, { "id": 3000, "category": MATERIALS, "quantity": 9, "to": BOX }, { "id": 10_000, "category": ATTIRE }] })).unwrap();
        let sheet = save.sheet();
        let named = |name: &str| crate::js::list(&sheet["inventory"]).iter().filter(|item| item["name"].text().contains(name)).cloned().collect::<Vec<_>>();
        assert_eq!(named("Uncanny Chikage").iter().map(|item| item["level"].clone()).collect::<Vec<_>>(), [5, 5]);
        assert_eq!((named("Blood Vial")[0]["quantity"].clone(), named("Blood Stone Shard")[0]["place"].clone()), (json!(12), json!(BOX)));
        assert_eq!(named("Tempering").len(), 2);
        let hat = save.line("Grey Wolf Cap");
        save.change(json!({ "move": { hat: BOX } })).unwrap();
        assert!(save.change(json!({ "move": { save.line("Hunter Pistol"): BOX } })).unwrap_err().to_string().contains("worn"));
        assert_eq!(inspect(&save.0).unwrap()["characters"][0]["inventory"].as_array().unwrap().iter().filter(|item| item["name"] == "Grey Wolf Cap" && item["place"] == BOX).count(), 1);
    }

    #[test]
    fn the_world() {
        let save = Folder::new("world");
        save.change(json!({ "panels": { "supplies": { "infinite": 1 }, "bosses": { "Father Gascoigne": 1 }, "lamps": { "12207810": 1 }, "altars": { "2": 5 } } })).unwrap();
        let sheet = save.sheet();
        let value = |panel: &str, key: &str| crate::js::list(&sheet["panels"]).iter().find(|one| one["id"] == panel).and_then(|one| crate::js::list(&one["entries"]).iter().find(|entry| entry["key"] == key)).unwrap()["value"].clone();
        assert_eq!((value("supplies", "infinite"), value("bosses", "Father Gascoigne"), value("bosses", "Gehrman"), value("lamps", "12207810"), value("altars", "2")), (json!(1), json!(1), json!(0), json!(1), json!(5)));
        assert!(save.change(json!({ "effects": { save.line("Tempering"): { "effect1": 3 } } })).is_err());
    }
}
