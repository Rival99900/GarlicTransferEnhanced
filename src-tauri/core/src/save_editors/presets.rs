//! The quick changes of the Souls games and of Lies of P: buttons that put
//! many changes in the form at once. Resident Evil has its own (resident_evil).
//!
//! For the trophies: what a character must own, compared with what it has. Only
//! the game gives a trophy, the next time it checks its condition.
use super::common::{preset, MOST};
use crate::js::{list, Js};
use serde_json::{json, Map, Value};

/// What a trophy asks for.
enum Goal {
    /// Every item of a category.
    All(&'static str),
    /// These items, in these categories.
    Some(&'static [&'static str], &'static [&'static str]),
    /// The items of a category whose name starts like this.
    Named(&'static str, &'static str),
    /// The items of a category whose number is between these two.
    Ids(&'static str, u64, u64),
    /// Every line of a panel.
    Panel(&'static str),
}
use Goal::{All, Ids, Named, Panel, Some as These};

/// (editor, preset, name, note, what it needs)
type Trophy = (&'static str, &'static str, &'static str, &'static str, &'static [Goal]);

const TROPHIES: [Trophy; 28] = [
    ("demons-souls", "trophy-rings", "Trophy: every ring", "King of Rings. Adds the rings you do not have.", &[All("Rings")]),
    ("demons-souls", "trophy-spells", "Trophy: every spell", "Sage's Trophy.", &[Panel("spells")]),
    ("demons-souls", "trophy-miracles", "Trophy: every miracle", "Saint's Trophy.", &[Panel("miracles")]),
    ("dark-souls-1", "trophy-weapons", "Trophy: Knight's Honor", "Adds the rare weapons and shields you do not have.", &[These(&["Weapons", "Shields"], &KNIGHTS_HONOR)]),
    ("dark-souls-1", "trophy-sorceries", "Trophy: every sorcery", "Wisdom of a Sage.", &[Ids("Spells", 3000, 3999)]),
    ("dark-souls-1", "trophy-pyromancies", "Trophy: every pyromancy", "Bond of a Pyromancer.", &[Ids("Spells", 4000, 4999)]),
    ("dark-souls-1", "trophy-miracles", "Trophy: every miracle", "Prayer of a Maiden.", &[Ids("Spells", 5000, 5999)]),
    ("dark-souls-2", "trophy-sorceries", "Trophy: every sorcery", "Master of Sorcery.", &[Ids("Spells", 31_000_000, 31_999_999)]),
    ("dark-souls-2", "trophy-miracles", "Trophy: every miracle", "Master of Miracles.", &[Ids("Spells", 32_000_000, 32_999_999)]),
    ("dark-souls-2", "trophy-pyromancies", "Trophy: every pyromancy", "Master of Pyromancy.", &[Ids("Spells", 33_000_000, 33_999_999)]),
    ("dark-souls-2", "trophy-hexes", "Trophy: every hex", "Master of Hexes.", &[Ids("Spells", 34_000_000, 35_999_999)]),
    ("dark-souls-2", "trophy-gestures", "Trophy: every gesture", "Gesture Maestro.", &[All("Gestures")]),
    ("dark-souls-3", "trophy-rings", "Trophy: every ring", "Master of Rings. Adds the rings you do not have.", &[All("Rings")]),
    ("dark-souls-3", "trophy-sorceries", "Trophy: every sorcery", "Master of Sorceries.", &[Ids("Spells", 1_074_900_000, 1_075_999_999)]),
    ("dark-souls-3", "trophy-pyromancies", "Trophy: every pyromancy", "Master of Pyromancies.", &[Ids("Spells", 1_076_000_000, 1_076_999_999)]),
    ("dark-souls-3", "trophy-miracles", "Trophy: every miracle", "Master of Miracles.", &[Ids("Spells", 1_077_000_000, 1_077_999_999)]),
    ("elden-ring", "trophy-armaments", "Trophy: Legendary Armaments", "Adds the ones you do not have among the nine.", &[These(&["Weapons"], &LEGENDARY_ARMAMENTS)]),
    ("elden-ring", "trophy-ashes", "Trophy: Legendary Ashen Remains", "Adds the ones you do not have among the six.", &[These(&["Spirit Ashes"], &LEGENDARY_ASHES)]),
    ("elden-ring", "trophy-spells", "Trophy: Legendary Sorceries and Incantations", "Adds the ones you do not have among the seven.", &[These(&["Sorceries", "Incantations"], &LEGENDARY_SPELLS)]),
    ("elden-ring", "trophy-talismans", "Trophy: Legendary Talismans", "Adds the ones you do not have among the eight.", &[These(&["Talismans"], &LEGENDARY_TALISMANS)]),
    ("lies-of-p", "trophy-weapons", "Trophies: every weapon", "Normal Weapon Collector and Special Weapon Collector.", &[All("Weapons")]),
    ("lies-of-p", "trophy-arms", "Trophy: every Legion Arm", "Legion Arm Collector.", &[All("Legion arms")]),
    ("lies-of-p", "trophy-gestures", "Trophy: every gesture", "Learning about Emotions.", &[These(&["Gestures"], &GESTURES)]),
    ("lies-of-p", "trophy-records", "Trophy: every record", "Golden Melody. Then play each one at the Hotel Krat.", &[Named("Key items and collectibles", "Record ")]),
    ("dark-souls-2", "explore", "Every bonfire", "The whole map open for travel. Some lead past the story: keep the order you want.", &[Panel("bonfires")]),
    ("dark-souls-3", "explore", "Every bonfire", "The whole map open for travel, except the end of the story.", &[Panel("bonfires")]),
    ("lies-of-p", "explore", "Every Stargazer", "All of them repaired, for fast travel.", &[Panel("stargazers")]),
    ("elden-ring", "explore", "The whole map", "Every site of grace and every map fragment.", &[Panel("graces"), Panel("maps")]),
];

const KNIGHTS_HONOR: [&str; 47] = [
    "Moonlight Butterfly Horn", "Crystal Ring Shield", "Quelaag's Furysword", "Chaos Blade", "Greatsword of Artorias (Cursed)", "Greatsword of Artorias", "Greatshield of Artorias", "Golem Axe", "Dragon Bone Fist", "Lifehunt Scythe",
    "Dragonslayer Spear", "Smough's Hammer", "Darkmoon Bow", "Tin Darkmoon Catalyst", "Great Lord Greatsword", "Drake Sword", "Dragon King Greataxe", "Priscilla's Dagger", "Moonlight Greatsword", "Dragon Greatsword", "Gravelord Sword",
    "Dark Hand", "Black Knight Sword", "Black Knight Greatsword", "Black Knight Greataxe", "Black Knight Halberd", "Black Knight Shield", "Channeler's Trident", "Crescent Axe", "Crest Shield", "Giant's Halberd", "Silver Knight Straight Sword",
    "Silver Knight Spear", "Silver Knight Shield", "Stone Greatsword", "Stone Greatshield", "Grant", "Sanctus", "Dragon Crest Shield", "Havel's Greatshield", "Dragon Tooth", "Dragonslayer Greatbow", "Velka's Rapier", "Astora's Straight Sword",
    "Bloodshield", "Black Iron Greatshield", "Effigy Shield",
];
const LEGENDARY_ARMAMENTS: [&str; 9] = ["Ruins Greatsword", "Eclipse Shotel", "Grafted Blade Greatsword", "Sword of Night and Flame", "Marais Executioner's Sword", "Dark Moon Greatsword", "Devourer's Scepter", "Golden Order Greatsword", "Bolt of Gransax"];
const LEGENDARY_ASHES: [&str; 6] = ["Lhutel the Headless", "Black Knife Tiche", "Redmane Knight Ogha", "Mimic Tear Ashes", "Ancient Dragon Knight Kristoff", "Cleanrot Knight Finlay"];
const LEGENDARY_SPELLS: [&str; 7] = ["Flame of the Fell God", "Greyoll's Roar", "Elden Stars", "Founding Rain of Stars", "Ranni's Dark Moon", "Comet Azur", "Stars of Ruin"];
const LEGENDARY_TALISMANS: [&str; 8] = ["Radagon Icon", "Radagon's Soreseal", "Godfrey Icon", "Moon of Nokstella", "Dragoncrest Greatshield Talisman", "Marika's Soreseal", "Old Lord's Talisman", "Erdtree's Favor +2"];
/// The other gestures of the list are tests the game never gives.
const GESTURES: [&str; 14] = ["Anger", "Boast", "Clap", "Fear", "Hi", "Joy", "Praise", "Pray", "Provoke", "Sad", "Show Cloth", "Sitdown", "Sword Salute", "Test Apology"];

/// What each game lets you carry by dozens: "Fill every stack" stops at 99 of each.
const STACKS: [(&str, &[&str]); 6] = [
    ("demons-souls", &["Consumables", "Upgrade materials", "Arrows and bolts"]),
    ("dark-souls-1", &["Consumables", "Upgrade materials", "Arrows and bolts"]),
    ("dark-souls-2", &["Goods", "Upgrade materials", "Arrows and bolts"]),
    ("dark-souls-3", &["Consumables", "Upgrade materials", "Arrows and bolts", "Gems", "Covenant items"]),
    ("elden-ring", &["Consumables", "Arrows and bolts", "Smithing Stones", "Somber Smithing Stones", "Grave Glovewort", "Ghost Glovewort", "Crafting: Plant", "Crafting: Animal", "Crafting: Inorganic", "Throwables", "Meats", "Grease"]),
    ("lies-of-p", &["Consumables"]),
];
/// One is all the game knows for these, or their number means something else.
const ONE_ONLY: [&str; 21] = ["monad", "potion", "estus", "darksign", "orb", "separation crystal", "binoculars", "bottomless box", "repairbox", "lordvessel", "ember", "finger", "sign", "carving", "pulse cell", "grinder", "effigy bowl", "covenant", "soapstone", "unknown item", "tablet"];

fn stacks(editor: &str, character: &Value) -> Option<Value> {
    let categories = STACKS.iter().find(|(id, _)| *id == editor)?.1;
    let low: Map<String, Value> = list(&character["inventory"]).iter().filter(|item| item["editable"] == true && categories.contains(&item["category"].text()))
        .filter(|item| { let name = item["name"].text().to_lowercase(); !ONE_ONLY.iter().any(|word| name.contains(word)) })
        .map(|item| (item, item["max"].as_i64().unwrap_or(1).min(99))).filter(|(item, most)| *most > 1 && item["quantity"].as_i64().is_some_and(|now| now < *most))
        .map(|(item, most)| (item["ref"].string(), most.into())).collect();
    (!low.is_empty()).then(|| preset("stacks", "Fill every stack", "bag", "99 of each item, material and arrow you carry, or the limit of the game.", json!({ "quantities": low })))
}

/// The stacks above what the game accepts, back at its limit.
fn too_many(character: &Value) -> Option<Value> {
    let high: Map<String, Value> = list(&character["inventory"]).iter().filter(|item| item["editable"] == true && item["quantity"].as_i64() > item["max"].as_i64() && item["max"].as_i64() > Some(0))
        .map(|item| (item["ref"].string(), item["max"].clone())).collect();
    (!high.is_empty()).then(|| preset("limits", "Quantities the game accepts", "bag", "Brings every stack that is too big back to the limit of the game.", json!({ "quantities": high })))
}

/// Health, magic and stamina far above every fight. The game works them out
/// again when the character levels up or changes his equipment.
const SOULS: [&str; 5] = ["demons-souls", "dark-souls-1", "dark-souls-3", "elden-ring", "bloodborne"];
const TOUGH: i64 = 99_999;

fn god(editor: &str, character: &Value) -> Option<Value> {
    if !SOULS.contains(&editor) { return None; }
    let low: Map<String, Value> = list(&character["fields"]).iter().filter(|field| ["HP", "FP", "MP", "Stamina", "Health"].contains(&field["key"].text()) && field["editable"] == true)
        .map(|field| (field, field["max"].as_i64().unwrap_or(0).min(TOUGH))).filter(|(field, most)| field["value"].as_i64() < Some(*most)).map(|(field, most)| (field["key"].string(), most.into())).collect();
    (!low.is_empty()).then(|| preset("god", "God mode", "shield", "99,999 health and stamina, and magic where the game has it. The game can count them again when you level up: put it back then.", json!({ "fields": low })))
}

/// Every attribute at 99, where that is the highest one of the game.
fn attributes(character: &Value) -> Option<Value> {
    let low: Map<String, Value> = list(&character["fields"]).iter().filter(|field| field["group"] == "Attributes" && field["editable"] == true && field["max"] == 99 && field["value"] != 99).map(|field| (field["key"].string(), 99.into())).collect();
    (!low.is_empty()).then(|| preset("attributes", "Every attribute at 99", "level", "The level follows.", json!({ "fields": low })))
}

fn owns(character: &Value, category: &str, name: &str) -> bool {
    list(&character["inventory"]).iter().any(|item| item["name"] == name && (item["category"] == category || item["category"].is_null()))
}

/// What the character does not have yet, as changes.
fn missing(character: &Value, catalog: &Value, goals: &[Goal]) -> Value {
    let (mut add, mut panels) = (Vec::new(), Map::new());
    let mut take = |categories: &[&str], wanted: &dyn Fn(&str, u64) -> bool| {
        for category in categories.iter().filter(|category| list(&character["canAdd"]).iter().any(|other| other == *category)) {
            let single = list(&character["separateCopies"]).iter().any(|other| other == category);
            for entry in list(&catalog[*category]).iter().filter(|entry| wanted(entry["name"].text(), entry["id"].as_u64().or_else(|| entry["id"].text().parse().ok()).unwrap_or(0)) && !owns(character, category, entry["name"].text())) {
                let mut item = json!({ "id": entry["id"], "name": entry["name"], "category": category });
                if !entry["icon"].is_null() { item["icon"] = entry["icon"].clone() }
                item[if single { "copies" } else { "quantity" }] = 1.into();
                add.push(item);
            }
        }
    };
    for goal in goals {
        match goal {
            All(category) => take(&[category], &|_, _| true),
            These(categories, names) => take(categories, &|name, _| names.contains(&name)),
            Named(category, start) => take(&[category], &|name, _| name.starts_with(start)),
            Ids(category, low, high) => take(&[category], &|_, id| (*low..=*high).contains(&id)),
            Panel(id) => {
                let left: Map<String, Value> = list(&character["panels"]).iter().filter(|panel| panel["id"] == *id).flat_map(|panel| list(&panel["entries"]))
                    // The bonfires of the end of Dark Souls III wait for the last fight.
                    .filter(|entry| (entry["toggle"] == true || *id == "bonfires") && entry["value"] == 0 && !["thrones", "Kiln of the First Flame"].iter().any(|word| entry["label"].text().contains(word))).map(|entry| (entry["key"].string(), 1.into())).collect();
                if !left.is_empty() { panels.insert((*id).into(), left.into()); }
            }
        }
    }
    let mut changes = Map::new();
    if !add.is_empty() { changes.insert("add".into(), add.into()); }
    if !panels.is_empty() { changes.insert("panels".into(), panels.into()); }
    changes.into()
}

/// The highest upgrade of an item: some infusions stop before.
fn highest(character: &Value, item: &Value) -> i64 {
    let most = item["levelMax"].as_i64().unwrap_or(0);
    item["infusion"].as_u64().and_then(|infusion| character["infusionLevels"].get(infusion as usize)?.as_i64()).map_or(most, |limit| limit.min(most))
}

fn presets(editor: &str, character: &Value, catalog: &Value) -> Vec<Value> {
    let mut found: Vec<Value> = god(editor, character).into_iter().collect();
    if let Some(money) = list(&character["fields"]).iter().find(|field| ["Souls", "Runes", "Ergo", "Murks"].contains(&field["key"].text()) && field["editable"] == true) {
        let most = money["max"].as_i64().unwrap_or(MOST);
        if money["value"].as_i64().is_some_and(|now| now < most) {
            found.push(preset("money", &format!("All the {}", money["label"].text().to_lowercase()), "soul", "The highest number the game shows.", json!({ "fields": { money["key"].text(): most } })));
        }
    }
    found.extend(too_many(character));
    found.extend(attributes(character));
    found.extend(stacks(editor, character));
    let levels: Map<String, Value> = list(&character["inventory"]).iter().filter(|item| item["level"].as_i64().is_some_and(|level| level < highest(character, item))).map(|item| (item["ref"].string(), highest(character, item).into())).collect();
    if !levels.is_empty() {
        found.push(preset("upgrades", "Upgrade everything", "ore", "Every weapon and shield you own at its highest upgrade.", json!({ "levels": levels })));
    }
    found.extend(trophies(editor, character, catalog));
    found
}

fn trophies(editor: &str, character: &Value, catalog: &Value) -> Vec<Value> {
    TROPHIES.iter().filter(|trophy| trophy.0 == editor).filter_map(|(_, id, name, note, goals)| {
        let changes = missing(character, catalog, goals);
        changes.as_object().is_some_and(|changes| !changes.is_empty()).then(|| preset(id, name, if *id == "explore" { "map" } else { "trophy" }, note, changes))
    }).collect()
}

/// Adds the quick changes to what an editor read.
pub fn with_presets(editor: &str, mut read: Value, catalog: fn() -> Value) -> Value {
    let catalog = catalog();
    for character in read["characters"].as_array_mut().into_iter().flatten() {
        if character["presets"].is_null() {
            character["presets"] = presets(editor, character, &catalog).into();
        } else {
            let (god, more) = (god(editor, character), trophies(editor, character, &catalog));
            if let Some(presets) = character["presets"].as_array_mut() {
                if let Some(god) = god { presets.insert(0, god) }
                presets.extend(more);
            }
        }
    }
    read
}
