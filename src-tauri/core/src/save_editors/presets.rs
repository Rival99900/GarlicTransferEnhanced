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
    /// Every line of a panel.
    Panel(&'static str),
}
use Goal::{All, Named, Panel, Some as These};

/// (editor, preset, name, note, what it needs)
type Trophy = (&'static str, &'static str, &'static str, &'static str, &'static [Goal]);

const TROPHIES: [Trophy; 20] = [
    ("demons-souls", "trophy-rings", "Trophy: every ring", "King of Rings. Adds the rings you do not have.", &[All("Rings")]),
    ("demons-souls", "trophy-spells", "Trophies: every spell and miracle", "Sage's Trophy and Saint's Trophy.", &[Panel("spells"), Panel("miracles")]),
    ("dark-souls-1", "trophy-weapons", "Trophy: Knight's Honor", "Adds the rare weapons and shields you do not have.", &[These(&["Weapons", "Shields"], &KNIGHTS_HONOR)]),
    ("dark-souls-1", "trophy-spells", "Trophies: every spell", "Wisdom of a Sage, Bond of a Pyromancer and Prayer of a Maiden.", &[All("Spells")]),
    ("dark-souls-2", "trophy-spells", "Trophies: every spell", "Master of Sorcery, Miracles, Pyromancy and Hexes.", &[All("Spells")]),
    ("dark-souls-2", "trophy-gestures", "Trophy: every gesture", "Gesture Maestro.", &[All("Gestures")]),
    ("dark-souls-3", "trophy-rings", "Trophy: every ring", "Master of Rings. Adds the rings you do not have.", &[All("Rings")]),
    ("dark-souls-3", "trophy-spells", "Trophies: every spell", "Master of Sorceries, Pyromancies and Miracles.", &[All("Spells")]),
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
const ONE_ONLY: [&str; 21] = ["monad", "flask", "estus", "darksign", "orb", "separation crystal", "binoculars", "bottomless box", "repairbox", "lordvessel", "ember", "finger", "sign", "carving", "pulse cell", "grinder", "effigy bowl", "covenant", "soapstone", "unknown item", "tablet"];

fn stacks(editor: &str, character: &Value) -> Option<Value> {
    let categories = STACKS.iter().find(|(id, _)| *id == editor)?.1;
    let low: Map<String, Value> = list(&character["inventory"]).iter().filter(|item| item["editable"] == true && categories.contains(&item["category"].text()))
        .filter(|item| { let name = item["name"].text().to_lowercase(); !ONE_ONLY.iter().any(|word| name.contains(word)) })
        .filter(|item| item["quantity"].as_i64().is_some_and(|now| now < 99) && item["max"].as_i64().is_some_and(|most| most >= 99))
        .map(|item| (item["ref"].string(), 99.into())).collect();
    (!low.is_empty()).then(|| preset("stacks", "Fill every stack", "bag", "99 of each item, material and arrow you carry.", json!({ "quantities": low })))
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
    let mut take = |categories: &[&str], wanted: &dyn Fn(&str) -> bool| {
        for category in categories.iter().filter(|category| list(&character["canAdd"]).iter().any(|other| other == *category)) {
            let single = list(&character["separateCopies"]).iter().any(|other| other == category);
            for entry in list(&catalog[*category]).iter().filter(|entry| wanted(entry["name"].text()) && !owns(character, category, entry["name"].text())) {
                let mut item = json!({ "id": entry["id"], "name": entry["name"], "category": category });
                if !entry["icon"].is_null() { item["icon"] = entry["icon"].clone() }
                item[if single { "copies" } else { "quantity" }] = 1.into();
                add.push(item);
            }
        }
    };
    for goal in goals {
        match goal {
            All(category) => take(&[category], &|_| true),
            These(categories, names) => take(categories, &|name| names.contains(&name)),
            Named(category, start) => take(&[category], &|name| name.starts_with(start)),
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
    let mut found = Vec::new();
    if let Some(money) = list(&character["fields"]).iter().find(|field| ["Souls", "Runes", "Ergo", "Murks"].contains(&field["key"].text()) && field["editable"] == true) {
        let most = money["max"].as_i64().unwrap_or(MOST);
        if money["value"].as_i64().is_some_and(|now| now < most) {
            found.push(preset("money", &format!("All the {}", money["label"].text().to_lowercase()), "soul", "The highest number the game shows.", json!({ "fields": { money["key"].text(): most } })));
        }
    }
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
            let more = trophies(editor, character, &catalog);
            if let Some(presets) = character["presets"].as_array_mut() { presets.extend(more) }
        }
    }
    read
}
