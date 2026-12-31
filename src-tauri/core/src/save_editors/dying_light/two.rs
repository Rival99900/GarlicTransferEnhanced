//! Dying Light 2 and Dying Light: The Beast. The names of the items come from
//! DyingLight-Save-Editors (Skeltx, MIT) and from saves of testers.
use super::sgd::Part;
use super::*;
use crate::js::{list as items_of, Js};
use serde_json::{json, Map, Value};

const RICH: i64 = 999_999_999;
const PLENTY: i64 = 9_999;
/// What a weapon that never wears gets.
const TOUGH: f32 = 999_999.0;
/// The Beast writes its saves with this version or a later one.
const BEAST: u32 = 180;
/// Before this version of Dying Light 2, there are no legend skills.
const LEGENDS: u32 = 100;
const NOBODY: u32 = u32::MAX;
const BAGS: [(&str, &str, &str); 2] = [("main", "Backpack", "Main"), ("stash", "Stash", "Storage")];
/// What a bonus of a weapon is raised to.
const BONUS: f32 = 10_000.0;

struct Game {
    id: &'static str,
    beast: bool,
    other: &'static str,
    /// (name in the save, name in the game, highest level, its experience)
    levels: &'static [(&'static str, &'static str, i64, i64)],
    /// The best quality of the game.
    quality: u16,
}

static DL2: Game = Game {
    id: "dying-light-2", beast: false, other: "This is a save of Dying Light: The Beast. Open it with its own editor.", quality: 6,
    levels: &[("Traversal", "Parkour", 25, 330_500), ("Combat", "Combat", 25, 330_500), ("LegendPoints", "Legend", 250, 7_968_000), ("Inhibitors", "Inhibitors found", 157, 156)],
};
static THE_BEAST: Game = Game {
    id: "dying-light-the-beast", beast: true, other: "This is a save of Dying Light 2. Open it with its own editor.", quality: 4,
    levels: &[("Experience", "Level of the player", 15, 480_000), ("Traversal", "Parkour", 17, 126_000), ("Combat", "Combat", 17, 126_000), ("FuryPoints", "Beast points", 99, 98)],
};

/// (skill, name, what the god mode or the one-hit weapons of modders give it, what it is for)
const POWERS: [(&str, &str, i64, &str); 15] = [
    ("AntizinCapacityUpgradeHealth", "Health", 1050, "god"), ("AntizinCapacityUpgradeStamina", "Stamina", 1050, "god"), ("LP_reduce_damage_taken", "Damage taken, reduced", 32_767, "god"),
    ("LP_reduce_stamina_cost_of_attack", "Stamina of the attacks, reduced", 32_767, "god"), ("LP_heal_on_damage_done_melee", "Health for each hit", 1050, "god"),
    ("LP_1h_slash_dmg", "One-handed blades", 30_000, "hit"), ("LP_1h_blunt_dmg", "One-handed blunt weapons", 30_000, "hit"), ("LP_2h_slash_dmg", "Two-handed blades", 30_000, "hit"),
    ("LP_2h_blunt_dmg", "Two-handed blunt weapons", 30_000, "hit"), ("LP_bow_dmg", "Bows", 30_000, "hit"), ("LP_xbow_dmg", "Crossbows", 30_000, "hit"),
    ("LP_hth_dmg", "Fists and kicks", 30_000, "hit"), ("LP_throwables_dmg", "Throwing weapons", 30_000, "hit"), ("LP_expl_throwables_dmg", "Grenades", 30_000, "hit"), ("LP_critical_hit_chance", "Critical hits", 1050, "hit"),
];
const MOVES: [(&str, &str, i64, &str); 5] = [("run_faster", "Running speed", 8, "speed"), ("height_jump", "Height of the jumps", 12_543, "jump"), ("far_jump", "Length of the jumps", 5, "jump"), ("active_land", "Safe landings", 12_543, "jump"), ("active_land2", "Safe landings from very high", 25_855, "jump")];
const HIGHEST: i64 = 32_767;

fn data(game: &Game) -> &'static Value {
    static DATA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    &DATA.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/dying-light-2.json")).unwrap())[game.id]
}

fn rows(game: &Game) -> impl Iterator<Item = (&'static str, &'static Value)> {
    data(game)["items"].as_object().into_iter().flatten().flat_map(|(category, rows)| items_of(rows).iter().map(move |row| (category.as_str(), row)))
}

type Names = std::collections::HashMap<String, (&'static str, &'static str, &'static str)>;

/// Name of the save, in lower case: (category, name of the game, exact name of the save).
fn names(game: &Game) -> &'static Names {
    static NAMES: std::sync::OnceLock<[Names; 2]> = std::sync::OnceLock::new();
    let read = |game: &Game| rows(game).map(|(category, row)| (row[0].text().to_lowercase(), (category, row[1].text(), row[0].text()))).collect();
    &NAMES.get_or_init(|| [read(&DL2), read(&THE_BEAST)])[usize::from(game.beast)]
}

/// The save, and its parts.
struct Save { file: PathBuf, content: Vec<u8>, packed: bool, bag: Part, skills: Part, levels: Part }

const STATE: &str = "Savegame::Inventory::State";
const SKILLS: &str = "Savegame::SkillsState";
const LEVELS: &str = "Savegame::ProgressionState";

fn version(content: &[u8]) -> u32 { content.u32(12).unwrap_or(0) }

fn open(game: &Game, path: &Path) -> Result<Save> {
    let (file, content, packed) = load(path)?;
    if find(&content, STATE.as_bytes(), 0).is_none() { bail!("This is not a save of Dying Light 2 or The Beast: choose save_main_0.sav or save_ft_0.sav.") }
    if (version(&content) >= BEAST) != game.beast { bail!("{}", game.other) }
    let part = |root| Part::open(&content, root).ok_or_else(odd);
    let (bag, skills, levels) = (part(STATE)?, part(SKILLS)?, part(LEVELS)?);
    Ok(Save { file, bag, skills, levels, content, packed })
}

// ---- What is carried ----

fn group(bag: &Part, name: &str) -> Option<u64> { bag.list(bag.root(), "m_InventoryGroups").into_iter().find(|group| bag.text(*group, "m_Type") == name) }

fn containers(bag: &Part, group: u64) -> Vec<(String, u64)> {
    bag.list(group, "m_ItemContainers").into_iter().map(|one| {
        let (kind, sub) = (bag.text(one, "m_Type"), bag.text(one, "m_SubType"));
        (if kind == "Main" { sub } else { kind }, one)
    }).collect()
}

fn id_of(bag: &Part, item: u64, field: &str) -> String { bag.address(item, field).map(|id| bag.text(id, "m_NameId")).unwrap_or_default() }

fn is_weapon(category: &str) -> bool { ["Melee weapons", "Bows and crossbows", "Firearms", "Weapons", "Bows and firearms"].contains(&category) }

/// (category, name) of what is carried in a container.
fn shown(game: &Game, id: &str, container: &str) -> (&'static str, String) {
    if let Some((category, name, _)) = names(game).get(&id.to_lowercase()) { return (category, (*name).into()) }
    let category = match container {
        "Other" => if game.beast { "Weapons" } else { "Melee weapons" },
        "Ammo" => "Ammunition",
        "Equipment" | "Consumables" => if game.beast { "Tools, medicine and boosters" } else { "Throwables and tools" },
        _ if id.to_lowercase().starts_with("outfit") => "Outfits",
        _ if game.beast => "Crafting and valuables",
        "Special" => "Paragliders and gear",
        "Token" => "Tokens",
        _ => "Valuables",
    };
    (category, title(id))
}

/// The container an item of the list goes to.
fn container_for(category: &str, id: &str) -> &'static str {
    let lower = id.to_lowercase();
    match category {
        category if is_weapon(category) => "Other",
        "Ammunition" => "Ammo",
        "Medicine and potions" => "Consumables",
        "Throwables and tools" => "Equipment",
        "Tools, medicine and boosters" => if ["medkit", "potion", "energy", "drinks", "booster"].iter().any(|start| lower.starts_with(start)) { "Consumables" } else { "Equipment" },
        "Tokens" => "Token",
        "Paragliders and gear" => "Special",
        "Easter eggs and special" if !lower.contains("outfit") => "Consumables",
        "Crafting and valuables" if lower.starts_with("dlc_ft_") => "Token",
        _ => "Items",
    }
}

fn skill_level(skills: &Part, list: &str, name: &str) -> i64 {
    let field = if list == "m_Skills" { "m_SkillLevel" } else { "m_StackCount" };
    skills.list(skills.root(), list).into_iter().find(|one| skills.text(*one, "m_NameId") == name).and_then(|one| skills.number(one, field)).unwrap_or(0)
}

/// The level a bonus works with: what it gives counts more than the skill.
fn power(skills: &Part, name: &str) -> i64 { skill_level(skills, "m_Buffs", &format!("{name}_skill")).max(skill_level(skills, "m_Skills", name)) }

fn known_skills(game: &Game, version: u32) -> [&'static [Value]; 2] {
    if game.beast || version >= LEGENDS { [items_of(&data(game)["skills"]), items_of(&data(game)["buffs"])] } else { [items_of(&data(game)["oldSkills"]), items_of(&data(game)["oldBuffs"])] }
}

fn powers(game: &Game, version: u32) -> Vec<&'static (&'static str, &'static str, i64, &'static str)> {
    let [skills, _] = known_skills(game, version);
    POWERS.iter().chain(&MOVES).filter(|one| skills.iter().any(|name| name == one.0)).collect()
}

fn effects(bag: &Part, item: u64) -> Vec<u64> { bag.list(item, "m_Affixes").into_iter().flat_map(|affix| bag.list(affix, "m_Effects")).collect() }

fn sheet(game: &Game, save: &Save, at: usize) -> Option<Sheet> {
    let (bag, file) = (&save.bag, files::name_of(&save.file));
    let owner = group(bag, BAGS[at].2)?;
    let mut sheet = Sheet { id: BAGS[at].0.into(), place: slot(&file), file, name: BAGS[at].1.into(), panels_name: "Skills", ..Sheet::default() };
    if at == 0 {
        let cash = bag.number(owner, "m_Cash").unwrap_or(0);
        sheet.fields.push(labeled(field("money", cash, "Player", 0, RICH.max(cash)), "Old World money"));
        for bucket in save.levels.list(save.levels.root(), "m_Buckets") {
            let name = save.levels.text(bucket, "m_Type");
            let Some((key, label, most, _)) = game.levels.iter().find(|one| one.0 == name) else { continue };
            let level = save.levels.number(bucket, "m_Level").unwrap_or(0);
            sheet.fields.push(labeled(field(key, level, "Levels", 1, (*most).max(level)), label));
        }
    }
    let (mut full, mut worn, mut poor, mut weak, mut weapons) = (Map::new(), 0, 0, 0, 0);
    for (container, holder) in containers(bag, owner) {
        for item in bag.list(holder, "m_Items") {
            let id = id_of(bag, item, "m_Id");
            let (category, name) = shown(game, &id, &container);
            let count = bag.number(item, "m_Count").unwrap_or(0);
            let one = is_weapon(category) || category == "Outfits" || container == "Special";
            let mut line = if one { single(item, id, &name, category) } else { stack(item, id, &name, category, count, PLENTY.max(count)) };
            if !one && count < PLENTY { full.insert(item.to_string(), PLENTY.into()); }
            if effects(bag, item).iter().any(|effect| bag.float(*effect, "m_EffectValue").is_some_and(|value| value > 0.0 && value < BONUS)) { weak += 1 }
            if is_weapon(category) {
                weapons += 1;
                let (lasts, quality) = (bag.float(item, "m_Condition").unwrap_or(-1.0), bag.number(item, "m_Seed").unwrap_or(0) as u16 >> 10);
                if lasts >= 0.0 { line["note"] = format!("Lasts {}", lasts.round()).into(); if lasts < TOUGH { worn += 1 } }
                if quality < game.quality { poor += 1 }
            }
            sheet.items.push(line);
        }
    }
    let mut tools = Vec::new();
    if weapons > 0 { tools = vec![("tough", "Weapons that never wear", worn == 0), ("quality", "Best quality for every weapon", poor == 0)] }
    if game.beast && weapons > 0 { tools.push(("bonus", "Bonuses of the weapons and outfits at 10,000", weak == 0)) }
    if !tools.is_empty() { sheet.panels.push(panel("weapons", "Weapons", tools.iter().map(|(key, label, done)| toggle(key, label, *done)).collect(), "For everything in this bag.")) }
    sheet.add = data(game)["items"].as_object().into_iter().flatten().map(|(category, _)| category.as_str()).collect();
    sheet.apart = sheet.add.iter().copied().filter(|category| is_weapon(category) || *category == "Outfits").collect();

    let mut powered: Map<String, Value> = Map::new();
    if at == 0 {
        let version = version(&save.content);
        let [skills, _] = known_skills(game, version);
        let numbers = powers(game, version);
        let lines = |moves: bool| -> Vec<Value> { numbers.iter().filter(|one| MOVES.iter().any(|move_| move_.0 == one.0) == moves).map(|(key, label, ..)| { let level = power(&save.skills, key); entry(key, label, level, 0, HIGHEST.max(level)) }).collect() };
        let plain: Vec<Value> = skills.iter().map(Js::text).filter(|name| !numbers.iter().any(|one| one.0 == *name) && *name != "LockpickBreak" && *name != "CubeKey").map(|name| toggle(name, &title(name), skill_level(&save.skills, "m_Skills", name) > 0)).collect();
        sheet.panels.push(panel("skills", "Skills", plain, ""));
        let strength = lines(false);
        if !strength.is_empty() { sheet.panels.push(panel("powers", "Strength", strength, "The game stops at much less: high values are the god mode and the one-hit weapons of modders.")) }
        sheet.panels.push(panel("moves", "Speed and jumps", lines(true), "1 is the skill of the game. High values make very fast runs and huge jumps."));
        for (kind, wanted) in numbers.iter().map(|one| (one.3, one)) {
            if power(&save.skills, wanted.0) < wanted.2 {
                let panel = if ["speed", "jump"].contains(&kind) { "moves" } else { "powers" };
                powered.entry(kind.to_owned()).or_insert_with(|| json!({ panel: {} }))[panel][wanted.0] = wanted.2.into();
            }
        }
        let held: std::collections::HashSet<String> = bag.list(owner, "m_Collectables").into_iter().map(|one| bag.text(one, "m_NameId")).collect();
        let missing = |list: &str| items_of(&data(game)[list]).iter().filter(|name| !held.contains(name.text())).count();
        sheet.panels.push(panel("found", "Blueprints and collectables", vec![toggle("plans", "Every blueprint", missing("plans") == 0), toggle("collectables", "Every collectable testers found", missing("collectables") == 0)], "Notes, tapes and inhibitors, for the collection and its trophies."));
    }

    if at == 0 {
        let money = sheet.below(&[("money", RICH)]);
        sheet.button("money", "Infinite money", "coin", "999,999,999.", json!({ "fields": money }));
        let caps: Vec<(&str, i64)> = game.levels.iter().map(|one| (one.0, one.2)).collect();
        let (levels, skills) = (sheet.below(&caps), sheet.unticked(&["skills"]));
        sheet.button("strong", "Highest levels and every skill", "star", if game.beast { "Level 15, parkour, combat and the skills of the beast." } else { "Parkour 25, combat 25, legend 250 and every skill." }, json!({ "fields": levels, "panels": skills }));
        for (kind, name, icon, note) in [("god", "God mode: health and stamina", "shield", "1,050 of health and stamina, and next to no damage taken where the version of the save has legend skills."), ("hit", "One-hit weapons", "sword", "30,000 for every kind of weapon."), ("speed", "Super speed", "legs", "Eight times the running skill."), ("jump", "Super jumps", "arrow", "Very high and long jumps, with landings that do not hurt.")] {
            if let Some(panels) = powered.remove(kind) { sheet.button(kind, name, icon, note, json!({ "panels": panels })) }
        }
        let found = sheet.unticked(&["found"]);
        sheet.button("found", "Every blueprint and collectable", "book", "The ones testers have, for the workbench and the collection trophies.", json!({ "panels": found }));
    }
    for (id, name, icon, note) in [("tough", "Weapons that never wear", "hammer", "999,999 of durability."), ("quality", "Best quality for every weapon", "gem", "The highest color of the game."), ("bonus", "Bonuses at 10,000 (to try)", "star", "Damage, resistance, healing: whatever each weapon and outfit already gives.")] {
        if tools.iter().any(|one| one.0 == id && !one.2) { sheet.button(id, name, icon, note, json!({ "panels": { "weapons": { id: 1 } } })) }
    }
    sheet.button("full", "9,999 of what you carry", "bag", "Every stack of this bag.", json!({ "quantities": full }));
    let held: std::collections::HashSet<String> = sheet.items.iter().map(|item| item["id"].text().to_lowercase()).collect();
    let missing = |wanted: &dyn Fn(&str, &str) -> bool, many: i64| -> Vec<Value> { rows(game).filter(|(category, row)| wanted(category, row[0].text()) && !held.contains(&row[0].text().to_lowercase())).map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": many, "copies": 1 })).collect() };
    let parts = missing(&|category, _| ["Crafting parts", "Crafting and valuables", "Valuables", "Ammunition"].contains(&category), PLENTY);
    sheet.button("parts", "Every part, valuable and ammunition", "gear", "9,999 of each one that is not here yet.", json!({ "add": parts }));
    let special = |category: &str, id: &str| { let id = id.to_lowercase(); is_weapon(category) && (game.beast || ["exotic", "artifact", "legend", "easteregg", "tr_", "doom", "vampire", "bloody"].iter().any(|word| id.contains(word))) };
    let weapons = missing(&special, 1);
    sheet.button("arms", if game.beast { "Every weapon" } else { "Exotic and legendary weapons" }, "sword", if game.beast { "The best rank of each weapon, military and developer ones too." } else { "Exotic, artifact and event weapons, with the ones that can no longer be found." }, json!({ "add": weapons }));
    let outfits = missing(&|category, _| category == "Outfits", 1);
    sheet.button("outfits", "Every outfit", "body", "Event and unreleased ones too.", json!({ "add": outfits }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. What cannot normally be obtained can be missing from your version of the game: add it to the stash, a little at a time.".into());
    Some(sheet)
}

fn look(game: &Game, path: &Path) -> Result {
    let save = open(game, path)?;
    let characters: Vec<Value> = (0..BAGS.len()).filter_map(|at| sheet(game, &save, at)).map(Sheet::json).collect();
    Ok(json!({ "editor": game.id, "characters": characters }))
}

fn offered(game: &Game) -> Value {
    Value::Object(data(game)["items"].as_object().into_iter().flatten().map(|(category, rows)| (category.clone(), items_of(rows).iter().map(|row| offer(row[0].clone(), row[1].text(), 0, false)).collect())).collect())
}

// ---- Changes ----

/// The number that goes with a name: the one of this save, or the one of the same version of the game.
fn number_for(game: &Game, name: &str, content: &[u8]) -> u32 {
    let mut wanted = (name.len() as u16).to_le_bytes().to_vec();
    wanted.extend(name.as_bytes());
    let mut from = 0;
    while let Some(at) = find(content, &wanted, from) {
        from = at + 1;
        // An identity holds its number, then its name, and nothing else.
        if at >= 32 && content[at - 32..].starts_with(b"SGDs") && content.u32(at - 24).is_ok_and(|size| size as usize == 20 + wanted.len()) { return content.u32(at - 4).unwrap_or(NOBODY) }
    }
    data(game)["numbers"][name].as_u64().map_or(NOBODY, |number| number as u32)
}

fn name_it(bag: &mut Part, id: Option<u64>, number: Option<u32>, name: &str) -> Result<()> {
    let Some(id) = id else { return Ok(()) };
    if let Some(number) = number { bag.set(id, "m_Id", &number.to_le_bytes())? }
    bag.set_text(id, "m_NameId", name)
}

const SHOTS: [(&str, &str); 9] = [("shotgun", "Shotgun"), ("pistol", "Pistol"), ("revolver", "Revolver"), ("rifle", "Rifle"), ("sniper", "Rifle"), ("smg", "SMG"), ("submachinegun", "SMG"), ("grenadelauncher", "GrenadeLauncher"), ("flamethrower", "FlameThrower")];

/// What a weapon fires, from its name.
fn fired(id: &str) -> Option<String> {
    let id = id.to_lowercase();
    if id.contains("crossbow") { return Some("Bullet_Bolt".into()) }
    if id.contains("bow") { return Some("Bullet_Arrow".into()) }
    SHOTS.iter().find(|one| id.contains(one.0)).map(|one| format!("Bullet_Firearm_{}", one.1))
}

/// A new item, made from one the save has.
fn create(game: &Game, save: &mut Save, id: &str, category: &str, container: &str, quantity: i64) -> Result<u64> {
    let melee = is_weapon(category) && fired(id).is_none();
    let bag = &save.bag;
    let all: Vec<(String, u64)> = bag.list(bag.root(), "m_InventoryGroups").into_iter().flat_map(|group| containers(bag, group)).flat_map(|(kind, holder)| bag.list(holder, "m_Items").into_iter().map(move |item| (kind.clone(), item))).collect();
    let fits = |item: &u64| bag.list(*item, "m_Mods").is_empty() != melee;
    let model = all.iter().filter(|one| fits(&one.1)).find(|one| one.0 == container).or_else(|| all.iter().find(|one| fits(&one.1))).ok_or_else(|| Error::new(format!("{} cannot be added yet: {}", title(id), if melee { "have a melee weapon in this save first." } else { "pick up one item in the game first." })))?.1;
    let numbers = (number_for(game, id, &save.content), fired(id).map(|shot| (number_for(game, &shot, &save.content), shot)));
    let bag = &mut save.bag;
    let same = bag.address(model, "m_Id").and_then(|one| bag.number(one, "m_Id")).unwrap_or(0) as u32;
    let item = bag.copy(model);
    let number = if numbers.0 == NOBODY { same } else { numbers.0 };
    name_it(bag, bag.address(item, "m_Id"), Some(number), id)?;
    for field in ["m_CraftPlanId", "m_BaseCraftItemId", "m_ItemAppearanceId", "m_BulletId"] {
        let (number, name) = match &numbers.1 { Some((number, shot)) if field == "m_BulletId" => (*number, shot.as_str()), _ => (NOBODY, "None") };
        name_it(bag, bag.address(item, field), Some(number), name)?;
    }
    for list in ["m_Mods", "m_CraftParts"] {
        for one in bag.list(item, list) {
            let id = bag.address(one, "m_Id").or(Some(one));
            name_it(bag, id, Some(NOBODY), "None")?;
            for field in ["m_Condition", "m_Cooldown", "m_ActiveTime", "m_TimerTime"] { if bag.has(one, field) { bag.set(one, field, &[0; 4])? } }
        }
    }
    for affix in bag.list(item, "m_Affixes") { for effect in bag.list(affix, "m_Effects") { if !melee { bag.set(effect, "m_EffectValue", &[0; 4])? } } }
    let old = bag.number(item, "m_Seed").unwrap_or(0) as u32 & 0xFFFF_0000;
    let rank = id.to_lowercase().rsplit_once("_r").and_then(|(_, rank)| rank.parse::<u32>().ok()).filter(|rank| *rank < 64).unwrap_or(0);
    let quality = if is_weapon(category) || category == "Outfits" { u32::from(game.quality) << 10 | rank << 4 } else { 0 };
    bag.set(item, "m_Seed", &(old | quality).to_le_bytes())?;
    bag.set(item, "m_SlotId", &u16::MAX.to_le_bytes())?;
    bag.set(item, "m_IsVisited", &[0])?;
    bag.set(item, "m_Count", &(quantity as u32).to_le_bytes())?;
    bag.set(item, "m_Condition", &(if melee { 1000.0f32 } else { -1.0 }).to_le_bytes())?;
    bag.set(item, "m_RepairsDone", &[0; 4])?;
    Ok(item)
}

fn add(game: &Game, save: &mut Save, owner: u64, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let mut lines = Vec::new();
    for one in list(changes, "add") {
        let Some((category, name, id)) = names(game).get(&one.key("id").text().to_lowercase()).copied() else { bail!("Unknown item {}.", one.key("id").text()) };
        let (quantity, copies) = (clamp_or(one.key("quantity"), 1, 1, PLENTY, "Quantity")?, clamp_or(one.key("copies"), 1, 1, 99, "Copies")?);
        let wanted = container_for(category, id);
        let holder = containers(&save.bag, owner).into_iter().find(|one| one.0 == wanted).ok_or_else(|| Error::new(format!("{name} has no place in this bag.")))?.1;
        for _ in 0..copies {
            let item = create(game, save, id, category, wanted, quantity)?;
            let mut items = save.bag.list(holder, "m_Items");
            // The pockets of the backpack are numbered; the stash is not.
            let places: Vec<i64> = items.iter().filter_map(|item| save.bag.number(*item, "m_SlotId")).filter(|place| *place != i64::from(u16::MAX)).collect();
            if places.len() * 2 > items.len() { save.bag.set(item, "m_SlotId", &((places.iter().max().unwrap_or(&0) + 1) as u16).to_le_bytes())? }
            items.push(item);
            save.bag.set_list(holder, "m_Items", &items)?;
        }
        lines.push(added(name, (quantity > 1).then_some(quantity), copies));
    }
    counted(done, "New items", lines);
    Ok(())
}

/// Gives a skill, or what a skill gives, a level.
fn learn(skills: &mut Part, list: &str, name: &str, level: i64) -> Result<()> {
    let root = skills.root();
    let field = if list == "m_Skills" { "m_SkillLevel" } else { "m_StackCount" };
    let mut all = skills.list(root, list);
    let found = all.iter().copied().find(|one| skills.text(*one, "m_NameId") == name);
    if level == 0 {
        all.retain(|one| Some(*one) != found);
        return skills.set_list(root, list, &all);
    }
    let one = match found { Some(one) => one, None => {
        let Some(model) = all.first().copied() else { bail!("Learn one skill in the game first.") };
        let new = skills.copy(model);
        skills.set_text(new, "m_NameId", name)?;
        all.push(new);
        skills.set_list(root, list, &all)?;
        new
    } };
    skills.set(one, field, &(level as u16).to_le_bytes())
}

fn change(game: &Game, path: &Path, changes: &Value) -> Result {
    let mut save = open(game, path)?;
    let at = BAGS.iter().position(|one| one.0 == changes.key("character").text()).ok_or_else(|| Error::new("Unknown bag."))?;
    let owner = group(&save.bag, BAGS[at].2).ok_or_else(odd)?;
    let (mut done, panels, version) = (Vec::new(), changes.key("panels"), version(&save.content));
    for (key, value) in each(changes, "fields") {
        if key == "money" {
            let held = save.bag.number(owner, "m_Cash").unwrap_or(0);
            let value = clamp(value, 0, RICH.max(held), "Money")?;
            save.bag.set(owner, "m_Cash", &(value as u32).to_le_bytes())?;
            done.push(format!("Money = {value}"));
            continue;
        }
        let levels = &mut save.levels;
        let Some((bucket, (_, label, most, points))) = levels.list(levels.root(), "m_Buckets").into_iter().find(|one| levels.text(*one, "m_Type") == key).zip(game.levels.iter().find(|one| one.0 == key)) else { bail!("Unknown value {key}.") };
        let level = clamp(value, 1, (*most).max(levels.number(bucket, "m_Level").unwrap_or(0)), label)?;
        // The experience goes with the level: the game counts one from the other.
        let points = levels.number(bucket, "m_Points").unwrap_or(0).max(points * (level - 1) / (most - 1));
        levels.set(bucket, "m_Level", &(level as i32).to_le_bytes())?;
        levels.set(bucket, "m_Points", &points.to_le_bytes())?;
        done.push(format!("{label} = {level}"));
    }
    let items: Vec<(String, u64, u64)> = containers(&save.bag, owner).into_iter().flat_map(|(kind, holder)| save.bag.list(holder, "m_Items").into_iter().map(move |item| (kind.clone(), holder, item)).collect::<Vec<_>>()).collect();
    let find_item = |key: &str| items.iter().find(|one| one.2.to_string() == key);
    let mut lines = Vec::new();
    for (key, value) in each(changes, "quantities") {
        let Some((kind, _, item)) = find_item(key) else { return gone() };
        let value = clamp(value, 1, PLENTY.max(save.bag.number(*item, "m_Count").unwrap_or(0)), "Quantity")?;
        save.bag.set(*item, "m_Count", &(value as u32).to_le_bytes())?;
        lines.push(format!("{} x{value}", shown(game, &id_of(&save.bag, *item, "m_Id"), kind).1));
    }
    counted(&mut done, "Items", lines);
    for (key, _) in each(panels, "weapons").filter(|(_, value)| on(value)) {
        let mut many = 0;
        for (kind, _, item) in &items {
            let bag = &mut save.bag;
            if key == "bonus" {
                for effect in effects(bag, *item) { if bag.float(effect, "m_EffectValue").is_some_and(|value| value > 0.0 && value < BONUS) { bag.set(effect, "m_EffectValue", &BONUS.to_le_bytes())?; many += 1 } }
                continue;
            }
            if !is_weapon(shown(game, &id_of(bag, *item, "m_Id"), kind).0) { continue }
            match key {
                "tough" => if bag.float(*item, "m_Condition").is_some_and(|value| (0.0..TOUGH).contains(&value)) { bag.set(*item, "m_Condition", &TOUGH.to_le_bytes())?; many += 1 },
                "quality" => {
                    let seed = bag.number(*item, "m_Seed").unwrap_or(0) as u32;
                    if (seed as u16) >> 10 < game.quality { bag.set(*item, "m_Seed", &(seed & 0xFFFF_03FF | u32::from(game.quality) << 10).to_le_bytes())?; many += 1 }
                }
                _ => bail!("Unknown value {key}."),
            }
        }
        done.push(format!("{}: {many} changed", match key { "tough" => "Weapons that never wear", "quality" => "Best quality", _ => "Bonuses" }));
    }
    let mut lines = Vec::new();
    for key in list(changes, "remove") {
        let Some((kind, holder, item)) = find_item(key.text()) else { return gone() };
        let left: Vec<u64> = save.bag.list(*holder, "m_Items").into_iter().filter(|one| one != item).collect();
        lines.push(format!("{} removed", shown(game, &id_of(&save.bag, *item, "m_Id"), kind).1));
        save.bag.set_list(*holder, "m_Items", &left)?;
    }
    counted(&mut done, "Items", lines);
    add(game, &mut save, owner, changes, &mut done)?;

    let [known, given] = known_skills(game, version);
    let mut lines = Vec::new();
    for (panel, key, value) in ["skills", "powers", "moves"].into_iter().flat_map(|panel| each(panels, panel).map(move |(key, value)| (panel, key, value))) {
        if !known.iter().any(|name| name == key) { bail!("Unknown skill {key}.") }
        let (skill, buff) = if panel == "skills" { let on = i64::from(on(value)); (on, on) } else { let level = clamp(value, 0, HIGHEST.max(power(&save.skills, key)), "Level")?; (if key.starts_with("LP_") { level } else { level.min(1) }, level) };
        let gives = format!("{key}_skill");
        // A skill that has levels keeps the one it had.
        if skill == 0 || skill_level(&save.skills, "m_Skills", key) < skill || key.starts_with("LP_") { learn(&mut save.skills, "m_Skills", key, skill)? }
        if given.iter().any(|name| *name == *gives) && (buff == 0 || panel != "skills" || skill_level(&save.skills, "m_Buffs", &gives) == 0) { learn(&mut save.skills, "m_Buffs", &gives, buff)? }
        lines.push(format!("{}: {buff}", title(key)));
    }
    counted(&mut done, "Skills", lines);
    for (key, _) in each(panels, "found").filter(|(_, value)| on(value)) {
        if !["plans", "collectables"].contains(&key) { bail!("Unknown value {key}.") }
        let mut held = save.bag.list(owner, "m_Collectables");
        let names: std::collections::HashSet<String> = held.iter().map(|one| save.bag.text(*one, "m_NameId")).collect();
        let Some(model) = held.first().copied().or_else(|| items.first().and_then(|one| save.bag.address(one.2, "m_Id"))) else { bail!("Pick up one item in the game first.") };
        let mut many = 0;
        for name in items_of(&data(game)[key]).iter().map(Js::text).filter(|name| !names.contains(*name)) {
            let number = data(game)["numbers"][name].as_u64().map(|number| number as u32);
            let new = save.bag.copy(model);
            name_it(&mut save.bag, Some(new), number, name)?;
            held.push(new);
            many += 1;
        }
        save.bag.set_list(owner, "m_Collectables", &held)?;
        done.push(format!("{}: {many} new", if key == "plans" { "Blueprints" } else { "Collectables" }));
    }
    // The last part of the file first: the ones before keep their place.
    let Save { file, mut content, packed, bag, skills, levels } = save;
    let mut parts = [&bag, &skills, &levels];
    parts.sort_by_key(|part| std::cmp::Reverse(part.place()));
    for part in parts { part.write(&mut content)? }
    let written = keep(&file, &store(&content, packed)?, |_| {
        for (root, part) in [(STATE, &bag), (SKILLS, &skills), (LEVELS, &levels)] { if !Part::open(&content, root).is_some_and(|new| new.same(part)) { bail!("different") } }
        Ok(())
    })?;
    Ok(json!({ "written": written, "changes": done }))
}

macro_rules! game {
    ($module:ident, $game:ident) => {
        pub mod $module {
            use super::*;
            pub fn inspect(path: &Path) -> Result { look(&$game, path) }
            pub fn apply(path: &Path, changes: &Value) -> Result { change(&$game, path, changes) }
            pub fn catalog() -> Value { offered(&$game) }
        }
    };
}

game!(two, DL2);
game!(beast, THE_BEAST);
