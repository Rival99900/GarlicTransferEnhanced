//! Kingdom Hearts III and Re Mind (slot0.bin to slot9.bin on PS4 and PS5).
//!
//! Where everything is and the names of the items come from KH3 Save Editor by
//! thirteenth-order (GPL-3.0), itself on the maps of KHSave by Xeeynamo. A
//! console keeps the save in clear, with a CRC32; its minigame records sit 0x1E0
//! bytes before those of the PC.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::path::Path;
use std::sync::OnceLock;

const MAGIC: &[u8] = b"S@vE";
const SIZE: usize = 0x04;
const SUM: usize = 0x0C;
const BODY: usize = 0x10;
/// The size a console writes, and where its records are; a longer save moves them.
const CONSOLE: usize = 0x0094_F2F8;
const RECORDS: usize = 0x83AF8;

const DIFFICULTY: usize = 0x14;
const CRITICAL: usize = 3;
const DIFFICULTIES: [&str; 4] = ["Beginner", "Standard", "Proud", "Critical"];
/// The abilities only the Critical mode gives.
const CRITICAL_ABILITIES: [usize; 3] = [0x068, 0x069, 0x06A];
const PARTY: usize = 0x32;
const PARTY_SLOTS: usize = 5;
const CLEARED: usize = 0x39;
const WORLD: usize = 0x18;
const TIME: usize = 0x20;
const MUNNY: usize = 0x28;
const EARNED: usize = 0x840;
const SPENT: usize = 0x844;

const ITEMS: usize = 0x8F4;
const ITEM_COUNT: usize = 0x400;
const MOST_ITEMS: i64 = 99;
const OWNED: u8 = 1;
const FRESH: u8 = 3;
const MATERIALS: usize = 0x165E;
const MATERIAL: &str = "Synthesis materials";

const HEROES: [&str; 15] = ["Sora", "Donald", "Goofy", "Hercules", "Woody", "Buzz", "Rapunzel", "Flynn", "Sulley", "Mike", "Marshmallow", "Baymax", "Jack", "Riku", "Mickey"];
const HERO: usize = 0x1880;
const HERO_SIZE: usize = 0x9C0;
const WEAPONS: usize = 0x80;
const WEAPON_KIND: u8 = 3;
const SLOT: usize = 8;
const ABILITIES: usize = 0x160;
const ABSENT: i64 = 0x444;
/// Owned, and owned and on, without anything worn that gives it.
const KNOWN: i64 = 0x449;
const ACTIVE: i64 = 0x44B;
const BOOSTS: [(usize, &str); 4] = [(0x980, "Strength boosts"), (0x981, "Magic boosts"), (0x982, "Defense boosts"), (0x983, "AP boosts")];
const HP: usize = 0x984;
const MP: usize = 0x988;
const FOCUS: usize = 0x98C;

const MAGIC_SLOTS: usize = 0xBF50;
/// (name, its first command): each family has three levels the game knows.
const SPELLS: [(&str, i64); 6] = [("Fire", 29), ("Blizzard", 33), ("Thunder", 37), ("Water", 41), ("Aero", 45), ("Cure", 49)];
const SPELL_LEVELS: [&str; 4] = ["Not learnt", "First level (Fire…)", "Second level (Fira…)", "Third level (Firaga…)"];
const LINKS: usize = 0xBF68;
const LINK_SLOTS: usize = 5;
const STORY: usize = 0xB4C4;

/// (key, label, group, where it is, how many bytes, highest)
const NUMBERS: [(&str, &str, &str, usize, usize, i64); 13] = [
    ("munny", "Munny", "Wallet", MUNNY, 4, 9_999_999), ("level", "Level", "Sora", 0x2C, 1, 99), ("exp", "Experience", "Sora", 0x24, 4, 9_999_999),
    ("bonusHp", "HP bonus", "Sora", 0xB49C, 4, 999), ("bonusMp", "MP bonus", "Sora", 0xB4A0, 4, 999), ("bonusStrength", "Strength bonus", "Sora", 0xB4A4, 4, 999), ("bonusMagic", "Magic bonus", "Sora", 0xB4A8, 4, 999), ("bonusDefense", "Defense bonus", "Sora", 0xB4AC, 4, 999),
    ("emblems", "Lucky Emblems", "Progress", 0x17EC, 4, 90), ("enemies", "Enemies defeated", "Progress", 0x70, 4, MOST), ("saves", "Times saved", "Progress", 0x5B8, 2, 65_535), ("time", "Time played", "Progress", TIME, 4, LONGEST), ("photos", "Photo album limit", "Progress", 0x84E48, 4, 999),
];
/// The best scores: (label, highest that makes sense). A time is in the unit of the game.
const SCORES: [&str; 11] = ["Verum Rex: best score", "Verum Rex: time", "Flash Tracer, course A: best score", "Flash Tracer, course B: best score", "Flash Tracer, course A: time", "Flash Tracer, course B: time", "Frozen Slider: best score", "Frozen Slider: time", "Frozen Slider: treasures", "Festival Dance: best score", "Festival Dance: longest chain"];
const FLANS: [&str; 7] = ["Cherry Flan", "Strawberry Flan", "Orange Flan", "Banana Flan", "Grape Flan", "Watermelon Flan", "Honeydew Flan"];
/// The Flans in the order of the save.
const FLAN_ORDER: [usize; 7] = [0, 1, 3, 6, 4, 5, 2];
const FLAN: usize = 0x2C;

fn data() -> &'static Value {
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA.get_or_init(|| table("kingdom-hearts-3")).0
}
fn all(name: &str) -> &'static [Value] { crate::js::list(&data()[name]) }
fn items() -> Table { Table(data()["items"].clone()) }
fn places() -> Vec<&'static str> { data()["items"].as_object().into_iter().flatten().map(|(name, _)| name.as_str()).chain([MATERIAL]).collect() }
fn called(name: &str, id: i64) -> Option<&'static str> { all(name).iter().find(|one| one[0] == id).map(|one| one[1].text()) }

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.strip_prefix("slot").and_then(|rest| rest.strip_suffix(".bin")).is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
}

fn sum(data: &[u8]) -> Result<u32> {
    let size = data.u32(SIZE)? as usize;
    let body = data.get(BODY..BODY + size).ok_or_else(|| Error::new("This save ends too early."))?;
    let mut crc = flate2::Crc::new();
    crc.update(body);
    Ok(crc.sum())
}

fn check(data: &[u8]) -> Result<()> {
    if !data.starts_with(MAGIC) { bail!("This is not a save of Kingdom Hearts III. On a PC the game locks its saves with the account: only the ones of a console open here.") }
    if data.len() < RECORDS || sum(data)? != data.u32(SUM)? { bail!("This save is damaged: its sum is wrong.") }
    Ok(())
}

struct Save { data: Vec<u8> }

impl Save {
    fn read(path: &Path) -> Result<Self> {
        let data = files::read(path)?;
        check(&data)?;
        Ok(Self { data })
    }

    /// Past the links, a save of another length has its values further.
    fn at(&self, at: usize) -> usize { if at < RECORDS { at } else { (at + self.data.u32(SIZE).unwrap_or(0) as usize).saturating_sub(CONSOLE) } }

    fn get(&self, at: usize, size: usize) -> i64 {
        let at = self.at(at);
        match size { 1 => self.data.byte(at).map_or(0, i64::from), 2 => self.data.u16(at).map_or(0, i64::from), _ => self.data.i32(at).map_or(0, i64::from) }
    }

    fn set(&mut self, at: usize, size: usize, value: i64) -> Result<()> { let at = self.at(at); self.data.set(at, &value.to_le_bytes()[..size]) }

    fn hero(who: usize, at: usize) -> usize { HERO + who * HERO_SIZE + at }

    /// The spells: one slot for each family that is known, as commands.
    fn spell(&self, family: i64) -> Option<(usize, i64)> {
        (0..SPELLS.len()).find_map(|slot| { let now = self.get(MAGIC_SLOTS + slot * 4, 4); (family..family + 3).contains(&now).then_some((slot, now - family + 1)) })
    }

    fn link(&self, id: i64) -> bool { (0..LINK_SLOTS).any(|slot| self.get(LINKS + slot * 4, 4) == id) }
}

fn ability(id: &str) -> Result<(usize, &'static str)> {
    id.parse::<i64>().ok().and_then(|id| Some((id as usize, called("abilities", id)?))).ok_or_else(|| Error::new(format!("Unknown ability {id}.")))
}

fn ability_at(id: usize) -> usize { Save::hero(0, ABILITIES + id * 4) }

fn sheet(file: &str, save: &Save) -> Value {
    let world = called("worlds", save.get(WORLD, 1)).unwrap_or("Unknown place");
    let difficulty = save.get(DIFFICULTY, 1);
    let mut sheet = Sheet { id: file.into(), file: file.into(), name: "Sora".into(), place: format!("{world}, {}", DIFFICULTIES.get(difficulty as usize).copied().unwrap_or("?")), add: places(), panels_name: "Abilities, magic and story", ..Sheet::default() };
    for (key, label, group, at, size, high) in NUMBERS {
        let now = save.get(at, size);
        sheet.fields.push(labeled(if at == TIME { time_field(key, now, group) } else { field(key, now, group, 0, high.max(now)) }, label));
    }
    for (place, rows) in items().rows() {
        for row in rows {
            let id = row[0].as_u64().unwrap_or(0) as usize;
            let (count, flags) = (save.get(ITEMS + id * 2, 1), save.get(ITEMS + id * 2 + 1, 1) as u8);
            if count > 0 && flags & OWNED != 0 { sheet.items.push(stack(format!("i{id}"), id, row[1].text(), place, count, MOST_ITEMS)) }
        }
    }
    for one in all("materials") {
        let count = save.get(MATERIALS + one[0].as_u64().unwrap_or(0) as usize * 2, 2);
        if count > 0 { sheet.items.push(stack(format!("m{}", one[0]), one[0].clone(), one[1].text(), MATERIAL, count, MOST_ITEMS)) }
    }
    sheet.panels.push(panel("difficulty", "Difficulty", vec![choice("difficulty", "Difficulty of the story", usize::try_from(difficulty).ok().filter(|now| *now < DIFFICULTIES.len()), &DIFFICULTIES), toggle("cleared", "The story is finished", save.get(CLEARED, 1) != 0)],
        "Critical also gives its three abilities and halves the health, as in the game."));
    let boosts = [0usize, 1, 2].iter().flat_map(|who| BOOSTS.iter().map(move |(at, label)| (who, at, label))).map(|(who, at, label)| entry(format!("{who}-{at}"), &format!("{}: {}", HEROES[*who], label.to_lowercase()), save.get(Save::hero(*who, *at), 1), 0, 255)).collect();
    sheet.panels.push(panel("boosts", "Boosts already eaten", boosts, "Each one gives a point for ever. AP lets more abilities be on at once."));
    let health = (0..HEROES.len()).filter(|who| save.get(Save::hero(*who, HP), 4) > 0).flat_map(|who| [(HP, "HP"), (MP, "MP"), (FOCUS, "focus")].map(|(at, label)| (who, at, label)))
        .map(|(who, at, label)| { let now = save.get(Save::hero(who, at), 4); entry(format!("{who}-{at}"), &format!("{}: {label}", HEROES[who]), now, 0, MOST.max(now)) }).collect();
    sheet.panels.push(panel("health", "Health and magic now", health, "What the save starts again with. The game computes the longest bar itself: the bonuses of Sora make it longer."));
    let abilities: Vec<Value> = all("abilities").iter().map(|one| toggle(one[0].clone(), one[1].text(), save.get(ability_at(one[0].as_u64().unwrap_or(0) as usize), 4) & 1 != 0)).collect();
    sheet.panels.push(panel("abilities", "Abilities of Sora", abilities, "A new one comes on: turn some off in the game if the AP are too few."));
    let spells = SPELLS.iter().map(|(name, family)| choice(family, name, save.spell(*family).map(|spell| spell.1 as usize).or(Some(0)), &SPELL_LEVELS)).collect();
    sheet.panels.push(panel("magic", "Magic", spells, ""));
    let links: Vec<Value> = all("links").iter().map(|one| toggle(one[0].clone(), one[1].text(), save.link(one[0].as_i64().unwrap_or(0)))).collect();
    sheet.panels.push(panel("links", "Links", links, ""));
    let blades: Vec<&str> = std::iter::once("Nothing").chain(all("keyblades").iter().map(|one| one[1].text())).collect();
    let hands = (0..3).map(|slot| {
        let at = Save::hero(0, WEAPONS + slot * SLOT);
        let now = if save.get(at + 1, 1) as u8 == WEAPON_KIND { all("keyblades").iter().position(|one| one[0] == save.get(at, 1)).map(|at| at + 1) } else { Some(0) };
        choice(slot, &format!("Keyblade {}", slot + 1), now, &blades)
    }).collect();
    sheet.panels.push(panel("keyblades", "Keyblades in hand", hands, "Any of them, even before the story gives it."));
    let guests: Vec<&str> = all("party").iter().map(|one| one[1].text()).collect();
    let party = (0..PARTY_SLOTS).map(|slot| choice(slot, &format!("Party, place {}", slot + 1), all("party").iter().position(|one| one[0] == save.get(PARTY + slot, 1)), &guests)).collect();
    sheet.panels.push(panel("party", "Party", party, "\"Default\" is an empty place. A guest outside their world may have no voice or moves."));
    let story = all("story").iter().map(|one| { let now = save.get(STORY + one[0].as_u64().unwrap_or(0) as usize * 4, 4); entry(one[0].clone(), one[1].text(), now, 0, 99_999.max(now)) }).collect();
    sheet.panels.push(panel("story", "Story steps", story, "How far each world is. Only for those who know the step they want: a wrong one can block the story."));
    let mut records: Vec<Value> = SCORES.iter().enumerate().map(|(at, label)| { let now = save.get(RECORDS + at * 4, 4); entry(format!("s{at}"), label, now, 0, MOST.max(now)) }).collect();
    records.extend(FLAN_ORDER.iter().enumerate().map(|(at, flan)| { let now = save.get(RECORDS + FLAN + at * 12, 4); entry(format!("f{at}"), &format!("{}: best score", FLANS[*flan]), now, 0, MOST.max(now)) }));
    sheet.panels.push(panel("records", "Records of the minigames", records, ""));

    let rich = sheet.below(&[("munny", 9_999_999)]);
    sheet.button("money", "Munny", "coin", "9,999,999 munny.", json!({ "fields": rich }));
    let top = sheet.below(&[("level", 99), ("exp", 9_999_999), ("bonusHp", 99), ("bonusMp", 99), ("bonusStrength", 99), ("bonusMagic", 99), ("bonusDefense", 99)]);
    let eaten: Map<String, Value> = (0..3).flat_map(|who| BOOSTS.iter().map(move |(at, _)| (who, *at))).filter(|(who, at)| save.get(Save::hero(*who, *at), 1) < 99).map(|(who, at)| (format!("{who}-{at}"), 99.into())).collect();
    sheet.button("strong", "Level 99, every bonus", "star", "The last level, 99 in each bonus of Sora, and 99 boosts for Sora, Donald and Goofy.", json!({ "fields": top, "panels": if eaten.is_empty() { json!({}) } else { json!({ "boosts": eaten }) } }));
    let god: Map<String, Value> = (0..HEROES.len()).filter(|who| save.get(Save::hero(*who, HP), 4) > 0).flat_map(|who| [HP, MP, FOCUS].map(|at| (who, at))).filter(|(who, at)| save.get(Save::hero(*who, *at), 4) < 9_999).map(|(who, at)| (format!("{who}-{at}"), 9_999.into())).collect();
    sheet.button("god", "God mode", "shield", "9,999 health, magic and focus for the whole party when the save starts. Not tried in the game yet: it may bring the bars back to their length.", json!({ "panels": if god.is_empty() { json!({}) } else { json!({ "health": god }) } }));
    let full = sheet.stacks();
    sheet.button("full", "99 of everything you have", "box", "", json!({ "quantities": full }));
    let held: std::collections::HashSet<(String, u64)> = sheet.items.iter().map(|item| (item["category"].string(), item["id"].as_u64().unwrap_or(0))).collect();
    let lacking = |names: &[&str]| -> Vec<Value> { crate::js::list(&catalog_list(names)).iter().filter(|one| !held.contains(&(one["category"].string(), one["id"].as_u64().unwrap_or(0)))).map(|one| { let mut one = one.clone(); one["quantity"] = MOST_ITEMS.into(); one }).collect() };
    let (useful, arms) = (lacking(&["Consumables", "Tents and boosts", "Dishes", "Ingredients", MATERIAL]), lacking(&["Keyblades", "Staves", "Shields", "Armour", "Accessories"]));
    sheet.button("items", "Every item, dish and material", "flask", "99 of each thing to use, to cook and to forge.", json!({ "add": useful }));
    sheet.button("weapons", "Every keyblade, armour and accessory", "sword", "The ones of Re Mind too.", json!({ "add": arms }));
    let learnt = sheet.unticked(&["abilities", "links"]);
    let magic: Map<String, Value> = SPELLS.iter().filter(|(_, family)| save.spell(*family).map_or(0, |spell| spell.1) < 3).map(|(_, family)| (family.to_string(), 3.into())).collect();
    let mut panels = learnt;
    if !magic.is_empty() { panels.insert("magic".into(), magic.into()); }
    sheet.button("skills", "Every ability, spell and link", "star", "For Sora, at the last level.", json!({ "panels": panels }));
    let fields = sheet.below(&[("emblems", 90)]);
    let scores: Map<String, Value> = [0usize, 2, 3, 6, 9].iter().map(|at| (format!("s{at}"), *at)).chain((0..FLANS.len()).map(|at| (format!("f{at}"), FLAN + at * 12))).filter(|(key, at)| save.get(RECORDS + if key.starts_with('s') { at * 4 } else { *at }, 4) < 99_999).map(|(key, _)| (key, 99_999.into())).collect();
    sheet.button("trophies", "Trophies: emblems and records", "trophy", "The ninety Lucky Emblems and 99,999 points in the minigames. Play each one once more for its trophy to come.", json!({ "fields": fields, "panels": if scores.is_empty() { json!({}) } else { json!({ "records": scores }) } }));
    sheet.about.push(json!(["Time played", hours(save.get(TIME, 4))]));
    sheet.json()
}

/// What these categories offer: [{id, category}...]
fn catalog_list(names: &[&str]) -> Value {
    let mut out = Vec::new();
    for (place, rows) in items().rows().filter(|(place, _)| names.contains(place)) { out.extend(rows.iter().map(|row| json!({ "id": row[0], "category": place }))) }
    if names.contains(&MATERIAL) { out.extend(all("materials").iter().map(|row| json!({ "id": row[0], "category": MATERIAL }))) }
    out.into()
}

pub fn inspect(path: &Path) -> Result {
    let found = saves_under(path, &is_save, "No slot0.bin here: choose the decrypted save of the game.")?;
    let characters = found.iter().map(|file| Ok(sheet(&files::name_of(file), &Save::read(file)?))).collect::<Result<Vec<_>>>()?;
    Ok(json!({ "editor": "kingdom-hearts-3", "characters": characters }))
}

pub fn catalog() -> Value {
    let whole = items();
    let mut out = offers(&whole, &whole.categories());
    out[MATERIAL] = all("materials").iter().map(|one| offer(one[0].clone(), one[1].text(), 0, false)).collect();
    out
}

/// Where the count of a thing is, how many bytes it takes, and its name.
fn held_at(key: &str) -> Result<(usize, usize, String)> {
    let (kind, id) = key.split_at(key.len().min(1));
    let id = id.parse::<i64>().map_err(|_| Error::new(format!("Unknown item {key}.")))?;
    if kind == "m" { if let Some(name) = called("materials", id) { return Ok((MATERIALS + id as usize * 2, 2, name.into())) } }
    if kind == "i" && (id as usize) < ITEM_COUNT { if let Some((_, name)) = named(&items(), id) { return Ok((ITEMS + id as usize * 2, 1, name)) } }
    bail!("Unknown item {key}.")
}

fn put(save: &mut Save, key: &str, count: i64, new: bool) -> Result<String> {
    let (at, size, name) = held_at(key)?;
    save.set(at, size, count)?;
    if size == 1 {
        let flags = save.get(at + 1, 1) as u8;
        save.set(at + 1, 1, if count == 0 { 0 } else if new { flags | FRESH } else { flags | OWNED }.into())?;
    }
    Ok(name)
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let file = character_file(saves_under(path, &is_save, "No slot0.bin here.")?, changes)?;
    let mut save = Save::read(&file)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        let Some((_, label, _, at, size, high)) = NUMBERS.iter().find(|number| number.0 == key) else { bail!("Unknown value {key}.") };
        let value = clamp(value, 0, (*high).max(save.get(*at, *size)), label)?;
        if *at == MUNNY { let spent = save.get(SPENT, 4); save.set(EARNED, 4, value + spent)?; }
        save.set(*at, *size, value)?;
        done.push(format!("{label} = {}", if *at == TIME { hours(value) } else { value.to_string() }));
    }
    let mut lines = Vec::new();
    for (key, value) in each(changes, "quantities") {
        let (at, size, name) = held_at(key)?;
        let value = clamp(value, 1, MOST_ITEMS.max(save.get(at, size)), &name)?;
        put(&mut save, key, value, false)?;
        lines.push(format!("{name}: {value}"));
    }
    for one in list(changes, "remove") { lines.push(format!("{} removed", put(&mut save, &one.string(), 0, false)?)) }
    counted(&mut done, "Items", std::mem::take(&mut lines));
    for one in list(changes, "add") {
        let (id, place) = (id(one.key("id"))?, one.key("category").text());
        if place != MATERIAL && name_in(&items(), place, id.into()).is_none() { bail!("Unknown item {id}.") }
        let key = format!("{}{id}", if place == MATERIAL { "m" } else { "i" });
        let (at, size, name) = held_at(&key)?;
        let count = (save.get(at, size) + clamp_or(one.key("quantity"), 1, 1, MOST_ITEMS, &name)?).min(MOST_ITEMS);
        put(&mut save, &key, count, true)?;
        lines.push(added(&name, Some(count), 1));
    }
    counted(&mut done, "Added", std::mem::take(&mut lines));
    let panels = changes.key("panels");
    for (key, value) in each(panels, "difficulty") {
        if key == "cleared" { save.set(CLEARED, 1, on(value).into())?; done.push(format!("The story is finished: {}", yes(on(value)))); continue }
        let (new, old) = (clamp(value, 0, CRITICAL as i64, "Difficulty")? as usize, save.get(DIFFICULTY, 1) as usize);
        save.set(DIFFICULTY, 1, new as i64)?;
        if (new == CRITICAL) != (old == CRITICAL) {
            for id in CRITICAL_ABILITIES { save.set(ability_at(id), 4, if new == CRITICAL { ACTIVE } else { ABSENT })?; }
            for at in (0..HEROES.len()).flat_map(|who| [HP, MP].map(|at| Save::hero(who, at))) { let now = save.get(at, 4); if now > 0 { save.set(at, 4, if new == CRITICAL { (now / 2).max(1) } else { (now * 2).min(MOST) })?; } }
        }
        done.push(format!("Difficulty: {}", DIFFICULTIES[new]));
    }
    for (kind, size, high) in [("boosts", 1, 255), ("health", 4, MOST)] {
        for (key, value) in each(panels, kind) {
            let place = key.split_once('-').and_then(|(who, at)| Some((who.parse::<usize>().ok()?, at.parse::<usize>().ok()?)));
            let Some((who, at)) = place.filter(|(who, at)| *who < HEROES.len() && if size == 1 { BOOSTS.iter().any(|one| one.0 == *at) } else { [HP, MP, FOCUS].contains(at) }) else { bail!("Unknown value {key}.") };
            let value = clamp(value, 0, high, "Value")?;
            save.set(Save::hero(who, at), size, value)?;
            let label = BOOSTS.iter().find(|one| one.0 == at).map_or(match at { HP => "HP", MP => "MP", _ => "Focus" }, |one| one.1);
            lines.push(format!("{}, {label}: {value}", HEROES[who]));
        }
        counted(&mut done, if size == 1 { "Boosts" } else { "Health" }, std::mem::take(&mut lines));
    }
    for (key, value) in each(panels, "abilities") {
        let (id, name) = ability(key)?;
        let now = save.get(ability_at(id), 4);
        if on(value) == (now & 1 != 0) { continue }
        save.set(ability_at(id), 4, if on(value) { KNOWN | ACTIVE } else { ABSENT })?;
        lines.push(format!("{name}: {}", yes(on(value))));
    }
    counted(&mut done, "Abilities", std::mem::take(&mut lines));
    for (key, value) in each(panels, "magic") {
        let Some((name, family)) = SPELLS.iter().find(|spell| spell.1.to_string() == key) else { bail!("Unknown spell {key}.") };
        let level = clamp(value, 0, 3, name)?;
        // The spells that are known follow each other: a new one takes the first empty place.
        let slot = save.spell(*family).map(|spell| spell.0).or_else(|| (0..SPELLS.len()).find(|slot| save.get(MAGIC_SLOTS + slot * 4, 4) == 0));
        let Some(slot) = slot else { bail!("There is no room for one more spell.") };
        if level > 0 { save.set(MAGIC_SLOTS + slot * 4, 4, family + level - 1)? } else if save.spell(*family).is_some() {
            for at in slot..SPELLS.len() { let next = if at + 1 < SPELLS.len() { save.get(MAGIC_SLOTS + (at + 1) * 4, 4) } else { 0 }; save.set(MAGIC_SLOTS + at * 4, 4, next)? }
        }
        done.push(format!("{name}: {}", if level == 0 { "not learnt".into() } else { format!("level {level}") }));
    }
    for (key, value) in each(panels, "links") {
        let Some((id, name)) = key.parse::<i64>().ok().and_then(|id| Some((id, called("links", id)?))) else { bail!("Unknown link {key}.") };
        let mut held: Vec<i64> = (0..LINK_SLOTS).map(|slot| save.get(LINKS + slot * 4, 4)).filter(|one| *one != 0 && *one != id).collect();
        if on(value) { held.push(id) }
        for slot in 0..LINK_SLOTS { save.set(LINKS + slot * 4, 4, held.get(slot).copied().unwrap_or(0))? }
        done.push(format!("{name}: {}", yes(on(value))));
    }
    for (key, value) in each(panels, "keyblades") {
        let slot = key.parse::<usize>().ok().filter(|slot| *slot < 3).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        let value = clamp(value, 0, all("keyblades").len() as i64, "Keyblade")? as usize;
        if slot == 0 && value == 0 { bail!("Sora needs a Keyblade in his first place.") }
        let at = Save::hero(0, WEAPONS + slot * SLOT);
        let id = if value == 0 { 0 } else { all("keyblades")[value - 1][0].as_i64().unwrap_or(0) };
        save.set(at, 1, id)?;
        save.set(at + 1, 1, if value == 0 { 0 } else { WEAPON_KIND.into() })?;
        save.set(at + 4, 1, 1)?;
        done.push(format!("Keyblade {}: {}", slot + 1, if value == 0 { "nothing" } else { all("keyblades")[value - 1][1].text() }));
    }
    for (key, value) in each(panels, "party") {
        let slot = key.parse::<usize>().ok().filter(|slot| *slot < PARTY_SLOTS).ok_or_else(|| Error::new(format!("Unknown value {key}.")))?;
        let guest = &all("party")[clamp(value, 0, all("party").len() as i64 - 1, "Party")? as usize];
        save.set(PARTY + slot, 1, guest[0].as_i64().unwrap_or(0))?;
        done.push(format!("Party, place {}: {}", slot + 1, guest[1].text()));
    }
    for (key, value) in each(panels, "story") {
        let Some((id, name)) = key.parse::<i64>().ok().and_then(|id| Some((id, called("story", id)?))) else { bail!("Unknown story {key}.") };
        let value = clamp(value, 0, MOST, name)?;
        save.set(STORY + id as usize * 4, 4, value)?;
        done.push(format!("{name}: step {value}"));
    }
    for (key, value) in each(panels, "records") {
        let (kind, at) = key.split_at(key.len().min(1));
        let at = at.parse::<usize>().unwrap_or(usize::MAX);
        let (place, name) = match kind {
            "s" if at < SCORES.len() => (RECORDS + at * 4, SCORES[at]),
            "f" if at < FLANS.len() => (RECORDS + FLAN + at * 12, FLANS[FLAN_ORDER[at]]),
            _ => bail!("Unknown record {key}."),
        };
        let value = clamp(value, 0, MOST, name)?;
        save.set(place, 4, value)?;
        lines.push(format!("{name}: {value}"));
    }
    counted(&mut done, "Records", lines);
    if done.is_empty() { bail!("There is nothing to change.") }
    let sum = sum(&save.data)?;
    save.data.set(SUM, &sum.to_le_bytes())?;
    let written = keep(&file, &save.data, check)?;
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made() -> Vec<u8> {
        let mut data = vec![0; RECORDS + 0x2000];
        data[..4].copy_from_slice(MAGIC);
        let size = data.len() - BODY;
        data.put32(SIZE, size as i64).unwrap();
        data.put32(MUNNY, 100).unwrap();
        data.put32(EARNED, 400).unwrap();
        data.put32(SPENT, 300).unwrap();
        for id in 0..512 { data.put32(ability_at(id), ABSENT).unwrap() }
        data.set(ITEMS + 2, &[5, 1]).unwrap();
        data.put32(MAGIC_SLOTS, 29).unwrap();
        data.put32(MAGIC_SLOTS + 4, 42).unwrap();
        for who in 0..3 { data.put32(Save::hero(who, HP), 100).unwrap() }
        let sum = sum(&data).unwrap();
        data.set(SUM, &sum.to_le_bytes()).unwrap();
        data
    }

    #[test]
    fn a_new_game_gets_everything() {
        let folder = tests_folder("kh3");
        // The records follow the size of the save: this one is shorter than a real one.
        let file = folder.join("slot0.bin");
        std::fs::write(&file, made()).unwrap();
        let read = || inspect(&folder).unwrap()["characters"][0].clone();
        let one = read();
        assert_eq!((one["inventory"][0]["name"].text(), one["inventory"][0]["quantity"].as_i64()), ("Potion", Some(5)));
        let change = |changes: Value| apply(&folder, &crate::js::merge(&changes, json!({ "character": "slot0.bin" }))).unwrap();
        change(json!({ "fields": { "munny": 5000 }, "quantities": { "i1": 9 }, "add": [{ "id": 3, "category": MATERIAL, "quantity": 7 }], "panels": { "magic": { "29": 0, "49": 2 }, "difficulty": { "difficulty": 3 }, "abilities": { "1": 1 } } }));
        let save = Save::read(&file).unwrap();
        assert_eq!((save.get(EARNED, 4), save.get(MATERIALS + 6, 2), save.get(Save::hero(0, HP), 4), save.get(ability_at(0x68), 4)), (5300, 7, 50, ACTIVE));
        assert_eq!([0, 4, 8].map(|at| save.get(MAGIC_SLOTS + at, 4)), [42, 50, 0], "the spells follow each other");
        for preset in crate::js::list(&read()["presets"]) { if preset["id"] != "trophies" { change(preset["changes"].clone()); } }
        let left: Vec<String> = crate::js::list(&read()["presets"]).iter().map(|preset| preset["id"].string()).collect();
        assert!(left.iter().all(|id| id == "trophies"), "{left:?}");
        let mut wrong = std::fs::read(&file).unwrap();
        wrong[MUNNY] ^= 1;
        std::fs::write(&file, wrong).unwrap();
        assert!(inspect(&folder).is_err());
    }
}
