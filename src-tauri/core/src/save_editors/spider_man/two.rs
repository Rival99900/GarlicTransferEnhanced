//! Marvel's Spider-Man 2: everything is in named trees.
use super::super::common::*;
use super::super::simple::*;
use super::dat1::{odd, File, Tree};
use super::{identity, known, places, PLENTY};
use crate::error::Result;
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const FILE: &str = "game.save";
const RICH: i64 = 999_999;
/// The level 60 is the last one, and what it takes to be there.
const LEVEL: i64 = 60;
const EXPERIENCE: i64 = 229_168;
const FULL: i64 = 99;
const FARTHEST: i64 = 20_000;

/// (number, label, highest)
const COUNTED: [(u64, &str, i64); 6] = [
    (0xAA40_6AAD_7F3C_6C12, "Experience", 9_999_999),
    (0xA647_BF58_3174_13F1, "Skill points", PLENTY),
    (0xA28B_FE32_1D99_8759, "Tech Parts", RICH),
    (0x87A9_D5E7_FBEA_0D25, "Tokens 1", PLENTY),
    (0x8968_8422_AA24_2A27, "Tokens 2", PLENTY),
    (0xB47B_E0D6_9CC9_C98A, "Tokens 3", PLENTY),
];
const TOKENS: &str = "The City Tokens, the Hero Tokens and the Rare Tech Parts: the save does not say which is which.";
/// (path in the hero, name, label, highest)
const METERS: [(&str, &str, &str); 3] = [("CharacterManagerSave/VenomModeSave", "VenomMeter", "Venom meter"), ("RageModeSave", "RageMeter", "Symbiote meter"), ("", "SpiderAssaultEnergy", "Abilities meter")];
const METER: i64 = 300;
/// Where the game can start, read in real saves: (x, y, z, the number of the place)
const PLACES: [([f64; 3], &str); 5] = [
    ([3_352.804_443, 11.562_990, -669.031_006], "17504699602820708175"),
    ([1_641.062_256, 45.934_887, -662.732_727], "14481655282241695661"),
    ([3_347.555_664, 43.036_343, 815.649_780], "17397086419702153019"),
    ([-487.227_173, 7.441_681, -1_000.595_703], "10760300746486456409"),
    ([1_872.034_668, 14.325_562, -878.638_428], "10950114486093499472"),
];
const AXES: [(&str, &str); 3] = [("X", "Position: west to east"), ("Y", "Position: height"), ("Z", "Position: north to south")];
/// The trophies that count something you can do again: (name in the save, label, how many it takes)
const TROPHIES: [(&str, &str, i64); 8] = [
    ("MaxLevel", "Highest level reached", 60),
    ("CollectTechParts", "Tech Parts collected", 10_000),
    ("IronArmKills", "Enemies beaten with the Iron Arms abilities", 100),
    ("BlueVenomKills", "Enemies beaten with the Evolved Venom abilities", 100),
    ("WebLineTakedowns", "Web Line takedowns", 25),
    ("SymbiotePowersDuringRageMode", "Symbiote abilities used in Symbiote Surge", 25),
    ("AllPhotoLocations", "Photo locations", 23),
    ("AllSuits", "Suits unlocked", 62),
];
const LOADOUT: &str = "VanityLoadoutItemPrius";
const COLORS: &str = "VanityVariantGroupItemPrius";
const PERK: &str = "PerkItemPrius";
/// The inventory of the suits you own.
const WARDROBE: usize = 3;

// ---- The save ----

struct Save { file: PathBuf, data: File, trees: Vec<(u32, Tree)> }

/// The number of a thing, written as a text: "0x9575ac08227e0309"
fn thing(item: &Tree) -> u64 { u64::from_str_radix(item.text("ItemConfigHash").trim_start_matches("0x"), 16).unwrap_or(0) }

fn read(path: &Path) -> Result<Save> {
    let file = file_of(path, &|name| name.eq_ignore_ascii_case(FILE), "No game.save here: choose the decrypted save of the game.")?;
    let data = File::read(&files::read(&file)?)?;
    let trees = data.trees("Systems")?;
    let save = Save { file, data, trees };
    if save.system("HeroSystem").is_none() { return Err(odd()) }
    Ok(save)
}

impl Save {
    fn systems(&self) -> impl Iterator<Item = &Tree> { self.trees.iter().filter_map(|(_, tree)| tree.inner("Systems")).flat_map(|all| all.0.iter().flat_map(|one| all.trees(&one.name))) }
    fn system(&self, name: &str) -> Option<&Tree> { self.systems().find(|one| one.text("SaveName") == name)?.inner("SaveData/Obj") }

    fn system_mut(&mut self, name: &str) -> Result<&mut Tree> {
        for (_, tree) in &mut self.trees {
            let Some(all) = tree.inner_mut("Systems") else { continue };
            let key = all.0.iter().find(|one| all.inner(&one.name).is_some_and(|one| one.text("SaveName") == name)).map(|one| one.name.clone());
            if let Some(key) = key { return all.inner_mut(&format!("{key}/SaveData/Obj")).ok_or_else(odd) }
        }
        Err(odd())
    }

    /// (inventory, kind, the thing) of everything the heroes have.
    fn items(&self) -> Vec<(usize, &str, &Tree)> {
        let Some(actors) = self.system("HeroSystem").and_then(|hero| hero.inner("InventoryActors")) else { return Vec::new() };
        actors.trees("Inventories").enumerate().filter_map(|(at, one)| Some((at, one.inner("Inventory/Obj")?))).flat_map(|(at, one)| one.trees("Items").filter_map(move |item| Some((at, item.inner("Prius")?.text("Type"), item.inner("Prius/Obj")?)))).collect()
    }

    fn inventory(&mut self, at: usize) -> Result<&mut Tree> {
        let actors = self.system_mut("HeroSystem")?.inner_mut("InventoryActors").ok_or_else(odd)?;
        let one = actors.named_mut("Inventories").and_then(|all| all.list.get_mut(at)).ok_or_else(odd)?;
        match one { super::dat1::Data::Tree(tree) => tree.inner_mut("Inventory/Obj").ok_or_else(odd), _ => Err(odd()) }
    }

    fn has(&self, kind: &str, id: u64) -> bool { self.items().iter().any(|item| item.1 == kind && thing(item.2) == id) }

    /// One more thing, like one of the same kind that is there.
    fn give(&mut self, at: usize, kind: &str, id: u64, count: u32) -> Result<bool> {
        let items = self.items();
        if items.iter().any(|item| item.1 == kind && thing(item.2) == id) { return Ok(false) }
        let last = items.iter().filter(|item| item.0 == at).filter_map(|item| item.2.number("ItemId")).max().ok_or_else(odd)?;
        let inventory = self.inventory(at)?;
        let Some(mut model) = inventory.trees("Items").find(|item| item.inner("Prius").is_some_and(|one| one.text("Type") == kind)).cloned() else { return Ok(false) };
        let item = model.inner_mut("Prius/Obj").ok_or_else(odd)?;
        item.put_text("ItemGuid", &identity(id, at).to_string())?;
        item.put_text("ItemConfigHash", &format!("0x{id:x}"))?;
        item.put("ItemCount", count.into())?;
        item.put("ItemId", (last + 1) as f64)?;
        if item.number("Owned").is_some() { item.put("Owned", 1.0)?; }
        inventory.push("Items", model)?;
        Ok(true)
    }

    fn count(&self, id: u64) -> Option<i64> { self.items().into_iter().find(|item| item.1 == "GameGeneralItemPrius" && thing(item.2) == id)?.2.number("ItemCount") }

    fn set_count(&mut self, id: u64, count: i64) -> Result<()> {
        let items = self.inventory(0)?.named_mut("Items").ok_or_else(odd)?;
        let item = items.list.iter_mut().filter_map(|one| match one { super::dat1::Data::Tree(tree) => tree.inner_mut("Prius/Obj"), _ => None }).find(|item| thing(item) == id).ok_or_else(odd)?;
        item.put("ItemCount", count as f64)
    }

    /// How many things of a list are missing, and how long it is.
    fn missing(&self, kind: &str, group: &str) -> (usize, usize) {
        let held: Vec<u64> = self.items().iter().filter(|item| item.1 == kind).map(|item| thing(item.2)).collect();
        let all: Vec<u64> = known("two", group).map(|one| one.0).collect();
        (all.iter().filter(|id| !held.contains(id)).count(), all.len())
    }

    /// The gadgets that hold something: (their place in the list, how many)
    fn ammo(&self) -> Vec<(usize, i64)> {
        let general = self.system("HeroSystem").and_then(|hero| hero.inner("InventoryActors/Inventories/Inventory/Obj"));
        general.into_iter().flat_map(|one| one.trees("AmmoInfo")).enumerate().filter(|one| one.1.text("WeaponId") != "0x0").filter_map(|(at, one)| Some((at, one.number("AmmoCount")?))).filter(|one| one.1 > 0).collect()
    }

    fn awards(&self) -> Option<&Tree> { self.system("AwardSystem")?.inner("Awards") }
}

fn award<'a>(awards: &'a Tree, name: &str) -> Option<(&'a str, &'a Tree)> {
    awards.0.iter().find_map(|one| { let tree = awards.inner(&one.name)?; (tree.text("CodeName") == name).then(|| Some((one.name.as_str(), tree.inner("AwardSave/Obj")?)))? })
}

const GROUPS: [(&str, &str, &str); 2] = [("skills", "Every skill and suit tech", PERK), ("colors", "Every color of the suits", COLORS)];

// ---- The page ----

pub fn inspect(path: &Path) -> Result {
    let save = read(path)?;
    let hero = save.system("HeroSystem").ok_or_else(odd)?;
    let file = files::name_of(&save.file);
    let mut sheet = Sheet { id: file.clone(), file, name: "Peter and Miles".into(), panels_name: "Suits, skills and trophies", ..Sheet::default() };
    if let Some(level) = hero.number("DisplayLevel") {
        sheet.place = format!("Level {level}");
        sheet.fields.push(labeled(field("DisplayLevel", level, "Progress", 1, LEVEL.max(level)), "Level"));
    }
    for (id, label, high) in COUNTED {
        let Some(count) = save.count(id) else { continue };
        let token = label.starts_with("Tokens");
        let one = labeled(field(&format!("{id:016x}"), count, if token || label == "Tech Parts" { "Tokens" } else { "Progress" }, 0, high.max(count)), label);
        sheet.fields.push(if token { noted(one, TOKENS) } else { one });
    }
    for (path, name, label) in METERS {
        if let Some(value) = (if path.is_empty() { Some(hero) } else { hero.inner(path) }).and_then(|tree| tree.number(name)) { sheet.fields.push(labeled(field(name, value, "Meters", 0, METER.max(value)), label)) }
    }
    let story = save.system("SaveFile");
    if let Some(place) = story.and_then(|story| story.inner("PerchPosition")) {
        for (axis, label) in AXES { if let Some(value) = place.number(axis) { sheet.fields.push(labeled(field(axis, value, "Position", -FARTHEST, FARTHEST), label)) } }
    }
    let suits: Vec<Value> = known("two", "suits").map(|(id, row)| toggle(row[0].text(), row[1].text(), save.has(LOADOUT, id))).collect();
    sheet.about.push(json!(["Suits", format!("{} / {}", suits.iter().filter(|suit| suit["value"] == 1).count(), suits.len())]));
    sheet.panels.push(panel("suits", "Suits", suits, "A suit you own stays yours. A few have no known name."));
    let groups: Vec<Value> = GROUPS.iter().map(|(id, title, kind)| {
        let (left, all) = save.missing(kind, id);
        noted(toggle(id, title, left == 0), &format!("{} of {all}", all - left))
    }).collect();
    sheet.panels.push(panel("unlocks", "Skills and colors", groups, "What is open stays open."));
    if let Some(story) = story {
        let mut lines = Vec::new();
        if let Some(place) = story.inner("PerchPosition") {
            let here = PLACES.iter().position(|one| story.text("PerchUID") == one.1 && place.number("X") == Some(one.0[0].round() as i64));
            lines.push(choice("place", "Start from", here, &["Place 1", "Place 2", "Place 3", "Place 4", "Place 5"]));
        }
        if let Some(open) = story.number("NewGamePlusUnlocked") { lines.push(toggle("plus", "New Game+ unlocked", open == 1)) }
        sheet.panels.push(panel("story", "Story and teleport", lines, "Five places of the city where a save can start. For another one, change the position."));
    }
    let trophies: Vec<Value> = save.awards().into_iter().flat_map(|awards| TROPHIES.iter().filter_map(|(name, label, most)| {
        let one = award(awards, name)?.1;
        (one.number("PrizeGiven") == Some(0)).then(|| entry(name, label, one.number("CurrentValue").unwrap_or(0), 0, *most - 1))
    })).collect();
    let ready: Map<String, Value> = trophies.iter().filter(|line| line["value"].as_i64() < line["max"].as_i64()).map(|line| (line["key"].string(), line["max"].clone())).collect();
    if !trophies.is_empty() { sheet.panels.push(panel("trophies", "Trophies", trophies, "One less than the trophy needs: do it once more in the game and it comes.")) }
    let ammo: Vec<Value> = save.ammo().iter().enumerate().map(|(index, (at, count))| entry(at, &format!("Gadget {}", index + 1), *count, 0, FULL.max(*count))).collect();
    let refill: Map<String, Value> = ammo.iter().filter(|line| line["value"].as_i64() < Some(FULL)).map(|line| (line["key"].string(), FULL.into())).collect();
    if !ammo.is_empty() { sheet.panels.push(panel("ammo", "Gadget ammo", ammo, "The game can bring it back to what a gadget holds.")) }

    let keys = COUNTED.map(|one| (format!("{:016x}", one.0), one.1));
    let key = |label: &str| keys.iter().find(|one| one.1 == label).map_or("", |one| one.0.as_str());
    let level = sheet.below(&[("DisplayLevel", LEVEL), (key("Experience"), EXPERIENCE)]);
    sheet.button("level", "Level 60", "star", "The last level, with the experience it takes.", json!({ "fields": level }));
    let rich = sheet.below(&[(key("Skill points"), FULL), (key("Tech Parts"), RICH), (key("Tokens 1"), PLENTY), (key("Tokens 2"), PLENTY), (key("Tokens 3"), PLENTY)]);
    sheet.button("money", "All the tokens, Tech Parts and skill points", "coin", "Enough to buy every suit, color, gadget upgrade and skill.", json!({ "fields": rich }));
    let suits = sheet.unticked(&["suits"]);
    let mut outfits = json!({ "panels": suits });
    if sheet.panels[1]["entries"][1]["value"] == 0 { outfits["panels"]["unlocks"] = json!({ "colors": 1 }) }
    sheet.button("outfits", "Every suit and color", "head", "Peter's and Miles' suits, New Game+ and special ones too.", outfits);
    if sheet.panels[1]["entries"][0]["value"] == 0 { sheet.button("skills", "Every skill and suit tech", "sword", "The best Spider-Men: the three skill trees and the suit tech.", json!({ "panels": { "unlocks": { "skills": 1 } } })) }
    let full = sheet.below(&[("VenomMeter", 100), ("RageMeter", 100), ("SpiderAssaultEnergy", METER)]);
    let mut god = json!({ "fields": full });
    if !refill.is_empty() { god["panels"] = json!({ "ammo": refill }) }
    sheet.button("god", "Full meters and gadgets", "shield", "Venom, symbiote and abilities ready, 99 in each gadget.", god);
    sheet.button("trophies", "Trophies of the counters", "trophy", "Each counter one step before its trophy.", json!({ "panels": { "trophies": ready } }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. The game keeps no health in its saves, so there is no god mode: choose the easiest difficulty in its options.".into());
    Ok(json!({ "editor": "spider-man-2", "characters": [sheet.json()] }))
}

fn change_field(save: &mut Save, key: &str, value: &Value) -> Result<String> {
    if let Some((id, label, high)) = COUNTED.iter().find(|one| format!("{:016x}", one.0) == key) {
        let count = clamp(value, 0, (*high).max(save.count(*id).unwrap_or(0)), label)?;
        save.set_count(*id, count)?;
        return Ok(format!("{label} = {count}"));
    }
    if let Some((axis, label)) = AXES.iter().find(|one| one.0 == key) {
        let at = clamp(value, -FARTHEST, FARTHEST, label)?;
        save.system_mut("SaveFile")?.inner_mut("PerchPosition").ok_or_else(odd)?.put(axis, at as f64)?;
        return Ok(format!("{label} = {at}"));
    }
    let hero = save.system_mut("HeroSystem")?;
    if key == "DisplayLevel" {
        let level = clamp(value, 1, LEVEL.max(hero.number(key).unwrap_or(0)), "Level")?;
        hero.put(key, level as f64)?;
        return Ok(format!("Level = {level}"));
    }
    let Some((path, name, label)) = METERS.iter().find(|one| one.1 == key) else { bail!("Unknown value {key}.") };
    let tree = if path.is_empty() { hero } else { hero.inner_mut(path).ok_or_else(odd)? };
    let meter = clamp(value, 0, METER.max(tree.number(name).unwrap_or(0)), label)?;
    tree.put(name, meter as f64)?;
    Ok(format!("{label} = {meter}"))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let mut save = read(path)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") { done.push(change_field(&mut save, key, value)?) }
    let panels = changes.key("panels");
    let mut suits = Vec::new();
    for (key, value) in each(panels, "suits") {
        let Some((id, row)) = known("two", "suits").find(|suit| suit.1[0] == key) else { bail!("Unknown suit {key}.") };
        if !on(value) && save.has(LOADOUT, id) { bail!("{} stays yours: the game does not take suits back.", row[1].text()); }
        if on(value) && save.give(WARDROBE, LOADOUT, id, 1)? { suits.push(format!("{}: yours", row[1].text())); }
    }
    counted(&mut done, "Suits", suits);
    for (key, value) in each(panels, "unlocks") {
        let Some((_, title, kind)) = GROUPS.iter().find(|group| group.0 == key) else { bail!("Unknown value {key}.") };
        if !on(value) { bail!("What is open stays open."); }
        let mut opened = 0;
        for (id, row) in known("two", key) {
            let (at, count) = places(row).next().unwrap_or((WARDROBE, 1));
            opened += usize::from(save.give(at, kind, id, count)?);
        }
        done.push(format!("{title}: {opened} opened"));
    }
    for (key, value) in each(panels, "story") {
        let story = save.system_mut("SaveFile")?;
        if key == "plus" {
            story.put("NewGamePlusUnlocked", f64::from(on(value)))?;
            done.push(format!("New Game+: {}", yes(on(value))));
        } else if key == "place" {
            let at = clamp(value, 0, PLACES.len() as i64 - 1, "Place")? as usize;
            let (place, id) = PLACES[at];
            let tree = story.inner_mut("PerchPosition").ok_or_else(odd)?;
            for (axis, value) in AXES.iter().zip(place) { tree.put(axis.0, value)?; }
            story.put_text("PerchUID", id)?;
            done.push(format!("Start from place {}", at + 1));
        } else { bail!("Unknown value {key}.") }
    }
    for (key, value) in each(panels, "trophies") {
        let Some((_, label, most)) = TROPHIES.iter().find(|one| one.0 == key) else { bail!("Unknown trophy {key}.") };
        let count = clamp(value, 0, most - 1, label)?;
        let name = save.awards().and_then(|awards| award(awards, key)).ok_or_else(odd)?.0.to_string();
        save.system_mut("AwardSystem")?.inner_mut(&format!("Awards/{name}/AwardSave/Obj")).ok_or_else(odd)?.put("CurrentValue", count as f64)?;
        done.push(format!("{label} = {count}"));
    }
    let (held, mut ammo) = (save.ammo(), Vec::new());
    for (key, value) in each(panels, "ammo") {
        let Some(index) = held.iter().position(|one| one.0.to_string() == key) else { bail!("Unknown gadget {key}.") };
        let count = clamp(value, 0, FULL.max(held[index].1), "Ammo")?;
        match save.inventory(0)?.named_mut("AmmoInfo").and_then(|all| all.list.get_mut(held[index].0)) { Some(super::dat1::Data::Tree(tree)) => tree.put("AmmoCount", count as f64)?, _ => return Err(odd()) }
        ammo.push(format!("Gadget {}: {count}", index + 1));
    }
    counted(&mut done, "Gadget ammo", ammo);
    for (id, tree) in &save.trees { save.data.put_tree(*id, tree)?; }
    let written = keep(&save.file, &save.data.write()?, |data| if File::read(data)?.trees("Systems")? == save.trees { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::super::dat1::{tests as made, Data, Named};
    use super::*;

    fn item(names: &mut Vec<u8>, kind: &str, id: u64, count: i64, place: i64) -> Data {
        let text = |text: String| vec![Data::Text(text)];
        let whole = |value: i64, size: usize| vec![Data::Bytes(value.to_le_bytes()[..size].to_vec())];
        let mut values = vec![made::value(names, "ItemGuid", 10, text("1".into())), made::value(names, "ItemConfigHash", 10, text(format!("0x{id:x}"))), made::value(names, "ItemCount", 2, whole(count, 4)), made::value(names, "ItemId", 1, whole(place, 2)), made::value(names, "ItemFlags", 0x13, whole(0, 1))];
        if kind == LOADOUT { values.push(made::value(names, "Owned", 15, whole(1, 1))) }
        let inner = tree(names, "Obj", values);
        let prius = vec![made::value(names, "Type", 10, text(kind.into())), inner];
        let prius = tree(names, "Prius", prius);
        Data::Tree(Tree(vec![prius]))
    }

    fn tree(names: &mut Vec<u8>, name: &str, values: Vec<Named>) -> Named { made::value(names, name, 13, vec![Data::Tree(Tree(values))]) }

    fn inventory(names: &mut Vec<u8>, items: Vec<Data>) -> Data {
        let items = made::value(names, "Items", 13, items);
        let inner = tree(names, "Obj", vec![items]);
        Data::Tree(Tree(vec![tree(names, "Inventory", vec![inner])]))
    }

    #[test]
    fn suits_skills_and_places_change() {
        let folder = tests_folder("spider-man-2");
        let mut names = made::names();
        let n = &mut names;
        let general = vec![item(n, "GameGeneralItemPrius", COUNTED[2].0, 50, 1), item(n, PERK, 5, 1, 2)];
        let equipped = vec![item(n, PERK, 6, 1, 300)];
        let wardrobe = vec![item(n, LOADOUT, 7, 1, 10_007), item(n, COLORS, 8, 1, 10_008)];
        let all = vec![inventory(n, general), inventory(n, equipped), inventory(n, vec![]), inventory(n, wardrobe)];
        let all = made::value(n, "Inventories", 13, all);
        let actors = tree(n, "InventoryActors", vec![all]);
        let level = made::value(n, "DisplayLevel", 2, vec![Data::Bytes(vec![5, 0, 0, 0])]);
        let hero = tree(n, "Obj", vec![actors, level]);
        let hero = tree(n, "SaveData", vec![hero]);
        let title = made::value(n, "SaveName", 10, vec![Data::Text("HeroSystem".into())]);
        let hero = tree(n, "3324242380", vec![title, hero]);
        let axes = AXES.map(|axis| made::value(n, axis.0, 8, vec![Data::Bytes(1.5f32.to_le_bytes().to_vec())]));
        let position = tree(n, "PerchPosition", axes.into());
        let id = made::value(n, "PerchUID", 10, vec![Data::Text("0".into())]);
        let story = tree(n, "Obj", vec![position, id]);
        let story = tree(n, "SaveData", vec![story]);
        let title = made::value(n, "SaveName", 10, vec![Data::Text("SaveFile".into())]);
        let story = tree(n, "951174261", vec![title, story]);
        let systems = tree(n, "Systems", vec![hero, story]);
        let mut part = Vec::new();
        Tree(vec![systems]).write(&mut part);
        std::fs::write(folder.join(FILE), made::file(&names, &[(1, part), (2, vec![3; 5])])).unwrap();
        let sheet = || inspect(&folder).unwrap()["characters"][0].clone();
        let first = sheet();
        assert_eq!((first["fields"][0]["value"].as_i64(), first["fields"][1]["value"].as_i64()), (Some(5), Some(50)));
        for preset in ["level", "money", "outfits", "skills"] {
            let changes = first["presets"].as_array().unwrap().iter().find(|one| one["id"] == preset).unwrap()["changes"].clone();
            apply(&folder, &changes).unwrap();
        }
        apply(&folder, &json!({ "panels": { "story": { "place": 3 } } })).unwrap();
        let last = sheet();
        assert!(last["presets"].as_array().unwrap().is_empty(), "{}", last["presets"]);
        assert_eq!((last["fields"][0]["value"].as_i64(), last["fields"][2]["value"].as_i64(), last["panels"][2]["entries"][0]["value"].as_i64()), (Some(60), Some(-487), Some(3)));
        assert!(apply(&folder, &json!({ "panels": { "unlocks": { "skills": 0 } } })).is_err());
    }
}
