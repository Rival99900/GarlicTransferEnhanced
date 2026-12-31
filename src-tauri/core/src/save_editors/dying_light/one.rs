//! Dying Light and its Enhanced Edition. What the player carries and the stash are
//! read as universal-save-editor (Lucasifium, GPL-3.0) does; the numbers of the
//! items come from saves of testers.
use super::*;
use crate::js::{list as items_of, Js};
use serde_json::{json, Map, Value};

const RICH: i64 = 999_999_999;
const PLENTY: i64 = 999_999;
/// What a weapon that never wears gets.
const TOUGH: f32 = 999_999.0;
const AMMO: i64 = 9_999;
/// The part of the file with the player: its number.
const PLAYER: u32 = 102;
const MODDED: &str = "Craft_Upgrade_DamL2DurL2BalL2_Clicker";
const SOCKETS: usize = 4;
/// (name in the save, name in the game, highest level, experience a finished save has)
const TREES: [(&str, &str, i64, u32); 6] = [("Runner", "Agility", 24, 259_800), ("Fighter", "Power", 24, 856_050), ("Status", "Survivor", 25, 2_000_000), ("Reputation", "Reputation", 25, 2_000_000), ("Driver", "Driver (buggy)", 25, 2_000_000), ("Legend", "Legend", 250, 789_230_000)];
const LEGEND: &str = "LegendSkill_";
const LEGEND_LEVEL: i64 = 25;
const BEYOND: i64 = 1_000;
const HIGHEST: i64 = 32_767;
const WEAPONS: &str = "Melee weapons";
const BAGS: [(&str, &str); 2] = [("0", "Backpack"), ("1", "Stash")];
/// The rows of the table: number, name, id, what it lasts, its ammunition.
const LASTS: usize = 3;
const FIRES: usize = 4;

fn data() -> &'static Value {
    static DATA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(crate::data::text("save-editors/dying-light.json")).unwrap())
}

fn rows() -> impl Iterator<Item = (&'static str, &'static Value)> {
    data()["items"].as_object().into_iter().flatten().flat_map(|(category, rows)| items_of(rows).iter().map(move |row| (category.as_str(), row)))
}

/// Something carried: the bytes before its number, and after its upgrades, are kept.
#[derive(Clone)]
struct Item { id: u32, name: String, plan: String, before: [u8; 12], count: i32, lasts: f32, between: [u8; 8], ammo: i32, upgrades: Vec<String>, after: [u8; 6] }

struct Bag { start: usize, end: usize, room: [u32; 3], lists: [Vec<Item>; 3], ammo: Vec<(u32, u32)>, plans: Vec<u32>, money: u32 }

struct Reader<'a> { data: &'a [u8], at: usize }

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> { let out = self.data.get(self.at..self.at + N)?.try_into().ok()?; self.at += N; Some(out) }
    fn u32(&mut self) -> Option<u32> { self.take().map(u32::from_le_bytes) }
    fn is(&mut self, value: u32) -> Option<()> { (self.u32()? == value).then_some(()) }
    fn text(&mut self) -> Option<String> {
        let length = u16::from_le_bytes(self.take()?) as usize;
        let text = self.data.get(self.at..self.at + length)?;
        self.at += length;
        ((1..=120).contains(&length) && text.iter().all(u8::is_ascii_graphic)).then(|| String::from_utf8_lossy(text).into_owned())
    }
    fn item(&mut self) -> Option<Item> {
        let (id, name, plan, before) = (self.u32()?, self.text()?, self.text()?, self.take()?);
        let (count, lasts, between, ammo) = (self.u32()? as i32, f32::from_le_bytes(self.take()?), self.take()?, self.u32()? as i32);
        let many = self.u32().filter(|many| *many <= 16)?;
        let upgrades = (0..many).map(|_| self.text()).collect::<Option<_>>()?;
        Some(Item { id, name, plan, before, count, lasts, between, ammo, upgrades, after: self.take()? })
    }
    fn items(&mut self) -> Option<(u32, Vec<Item>)> {
        let room = self.u32().filter(|room| (1..=2000).contains(room))?;
        let many = self.u32().filter(|many| *many <= 5000)?;
        Some((room, (0..many).map(|_| self.item()).collect::<Option<_>>()?))
    }
    /// Weapons, a list that stays empty, everything else; then the ammunition, the plans and the money.
    fn bag(&mut self) -> Option<Bag> {
        let start = self.at;
        let ((a, weapons), (b, empty), (c, things)) = (self.items()?, self.items()?, self.items()?);
        self.is(2)?;
        let many = self.u32().filter(|many| *many <= 500)?;
        let ammo = (0..many).map(|_| Some((self.u32()?, self.u32()?))).collect::<Option<_>>()?;
        self.is(9)?;
        let many = self.u32().filter(|many| *many <= 5000)?;
        let plans = (0..many).map(|_| self.u32()).collect::<Option<_>>()?;
        self.is(33)?;
        let money = self.u32()?;
        self.is(0)?;
        self.is(40)?;
        Some(Bag { start, end: self.at, room: [a, b, c], lists: [weapons, empty, things], ammo, plans, money })
    }
}

fn put_text(out: &mut Vec<u8>, text: &str) { out.extend((text.len() as u16).to_le_bytes()); out.extend(text.as_bytes()); }

fn put(out: &mut Vec<u8>, value: u32) { out.extend(value.to_le_bytes()); }

impl Bag {
    fn write(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (room, items) in self.room.iter().zip(&self.lists) {
            put(&mut out, *room);
            put(&mut out, items.len() as u32);
            for item in items {
                put(&mut out, item.id);
                put_text(&mut out, &item.name);
                put_text(&mut out, &item.plan);
                out.extend(item.before);
                out.extend(item.count.to_le_bytes());
                out.extend(item.lasts.to_le_bytes());
                out.extend(item.between);
                out.extend(item.ammo.to_le_bytes());
                put(&mut out, item.upgrades.len() as u32);
                for upgrade in &item.upgrades { put_text(&mut out, upgrade) }
                out.extend(item.after);
            }
        }
        put(&mut out, 2);
        put(&mut out, self.ammo.len() as u32);
        for (kind, many) in &self.ammo { put(&mut out, *kind); put(&mut out, *many) }
        put(&mut out, 9);
        put(&mut out, self.plans.len() as u32);
        for plan in &self.plans { put(&mut out, *plan) }
        for value in [33, self.money, 0, 40] { put(&mut out, value) }
        out
    }
}

/// Where the part of the player is: its size, its first byte, its end.
fn player(data: &[u8]) -> Option<(usize, usize, usize)> {
    let mut at = 20;
    loop {
        let (kind, size, inner) = (data.u32(at).ok()?, data.u32(at + 4).ok()?, data.u32(at + 8).ok()?);
        let (start, end) = (at + 12, at + 12 + inner as usize);
        if inner + 4 != size || end > data.len() { return None }
        if kind == PLAYER { return Some((at + 4, start, end)) }
        at = end;
    }
}

fn bags(data: &[u8]) -> Vec<Bag> {
    let Some((_, start, end)) = player(data) else { return Vec::new() };
    let (mut found, mut at) = (Vec::new(), start);
    while at + 40 < end && found.len() < BAGS.len() {
        let bag = (data[at + 2] == 0 && data[at + 3] == 0).then(|| Reader { data: &data[..end], at }.bag()).flatten();
        match bag { Some(bag) => { at = bag.end; found.push(bag) } None => at += 1 }
    }
    found
}

/// Puts other bytes in the part of the player.
fn replace(data: &mut Vec<u8>, start: usize, end: usize, new: &[u8]) -> Result<()> {
    let (size, _, _) = player(data).ok_or_else(odd)?;
    let more = new.len() as i64 - (end - start) as i64;
    data.splice(start..end, new.iter().copied());
    for at in [size, size + 4] {
        let value = u32::try_from(i64::from(data.as_slice().u32(at)?) + more).map_err(|_| odd())?;
        data[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

/// A branch: where its level is (twice in the summary, once with the player), and its experience.
struct Tree { summary: Vec<usize>, level: usize, points: usize }

fn trees(data: &[u8]) -> Vec<Option<Tree>> {
    let Some((_, start, _)) = player(data) else { return Vec::new() };
    TREES.iter().map(|(name, ..)| {
        let mut wanted = Vec::new();
        put_text(&mut wanted, name);
        let (mut summary, mut from) = (Vec::new(), 0);
        while let Some(at) = find(data, &wanted, from) {
            from = at + wanted.len();
            // 1, the level, when it was reached, the experience.
            if at < start { summary.push(from) } else if data.get(from..from + 2) == Some(&[1, 0]) && data.len() > from + 16 { return Some(Tree { summary, level: from + 2, points: from + 12 }) }
        }
        None
    }).collect()
}

/// The skills, then what each one gives: their names, their levels and how many bytes follow a name.
struct Skills { start: usize, end: usize, all: Vec<(String, u16)>, given: Vec<(String, u16)> }

const FOLLOWS: [usize; 2] = [7, 2];
const MARKS: [u32; 2] = [4, 5];

fn skills(data: &[u8]) -> Option<Skills> {
    let mut wanted = Vec::new();
    put_text(&mut wanted, "StunAttacks");
    let start = find(data, &wanted, player(data)?.1)?.checked_sub(8)?;
    let mut reader = Reader { data, at: start };
    let mut read = |mark: u32, follows: usize| {
        reader.is(mark)?;
        let many = reader.u32().filter(|many| *many < 1000)?;
        (0..many).map(|_| { let name = reader.text()?; let level = data.u16(reader.at).ok()?; reader.at += follows; Some((name, level)) }).collect::<Option<Vec<_>>>()
    };
    let (all, given) = (read(MARKS[0], FOLLOWS[0])?, read(MARKS[1], FOLLOWS[1])?);
    Some(Skills { start, end: reader.at, all, given })
}

impl Skills {
    fn write(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for ((list, mark), follows) in [&self.all, &self.given].into_iter().zip(MARKS).zip(FOLLOWS) {
            put(&mut out, mark);
            put(&mut out, list.len() as u32);
            for (name, level) in list { put_text(&mut out, name); out.extend(level.to_le_bytes()); out.resize(out.len() + follows - 2, 0) }
        }
        out
    }

    fn level(&self, name: &str) -> i64 { self.all.iter().find(|one| one.0 == name).map_or(0, |one| one.1.into()) }

    fn set(&mut self, name: &str, level: u16) {
        let given = format!("{name}_skill");
        if level == 0 { self.all.retain(|one| one.0 != name); self.given.retain(|one| one.0 != given); return }
        let set = |list: &mut Vec<(String, u16)>, name: &str| match list.iter_mut().find(|one| one.0 == name) { Some(one) => one.1 = level, None => list.push((name.into(), level)) };
        set(&mut self.all, name);
        if items_of(&data()["buffs"]).iter().any(|one| *one == *given) { set(&mut self.given, &given) }
    }
}

// ---- The page ----

fn known(name: &str) -> Option<(&'static str, &'static Value)> { rows().find(|(_, row)| row[2] == name) }

/// (category, name) of what is carried.
fn shown(item: &Item, weapon: bool) -> (&'static str, String) {
    known(&item.name).map(|(category, row)| (category, row[1].string())).unwrap_or_else(|| (if weapon { WEAPONS } else { "Valuables" }, title(item.name.trim_start_matches(['Z', 'z']).trim_start_matches('_'))))
}

fn sheet(content: &[u8], at: usize, file: &str) -> Option<Sheet> {
    let bag = bags(content).into_iter().nth(at)?;
    let mut sheet = Sheet { id: BAGS[at].0.into(), file: file.into(), name: BAGS[at].1.into(), place: slot(file), panels_name: "Skills", ..Sheet::default() };
    if at == 0 {
        sheet.fields.push(labeled(field("money", i64::from(bag.money), "Player", 0, RICH.max(bag.money.into())), "Money"));
        for (tree, (key, label, most, _)) in trees(content).iter().zip(TREES) {
            let Some(tree) = tree else { continue };
            let level = i64::from(content.u16(tree.level).unwrap_or(0));
            sheet.fields.push(labeled(field(key, level, "Levels", 1, most.max(level)), label));
        }
    } else { sheet.fields.push(labeled(field("money", i64::from(bag.money), "Stash", 0, RICH.max(bag.money.into())), "Money in the stash")) }
    let (mut full, mut worn, mut modded) = (Map::new(), Map::new(), Map::new());
    for (list, items) in bag.lists.iter().enumerate() {
        for (place, item) in items.iter().enumerate() {
            let key = format!("{list}.{place}");
            let (category, name) = shown(item, list == 0);
            let wears = item.lasts > 0.0 && (item.count <= 1 || category == WEAPONS);
            let mut line = if wears || category == WEAPONS || item.ammo >= 0 || item.count < 0 { single(&key, item.name.clone(), &name, category) } else { stack(&key, item.name.clone(), &name, category, item.count.into(), PLENTY) };
            if line["stack"] == true && i64::from(item.count) < PLENTY { full.insert(key.clone(), PLENTY.into()); }
            if wears {
                line["note"] = format!("Lasts {}", item.lasts.round()).into();
                if item.lasts < TOUGH { worn.insert(key.clone(), 1.into()); }
                if category == WEAPONS && item.upgrades.iter().filter(|one| *one == MODDED).count() < SOCKETS { modded.insert(key, 1.into()); }
            }
            sheet.items.push(line);
        }
    }
    let ammo = bag.ammo.iter().filter(|one| i64::from(one.1) < AMMO).count();
    let tools = [("tough", "Weapons that never wear", worn.is_empty()), ("modded", "Modded upgrades on every weapon", modded.is_empty()), ("ammo", "9,999 of every ammunition", ammo == 0)];
    let lines: Vec<Value> = tools.iter().filter(|one| one.0 != "ammo" || !bag.ammo.is_empty()).map(|(key, label, done)| toggle(key, label, *done)).collect();
    sheet.panels.push(panel("weapons", "Weapons", lines, "For everything in this bag. The upgrades are the ones modders use: damage, durability and handling, four times."));
    sheet.add = data()["items"].as_object().into_iter().flatten().map(|(category, _)| category.as_str()).collect();
    sheet.apart = vec![WEAPONS, "Firearms and bows"];
    if at == 0 {
        if let Some(skills) = skills(content) {
            let (legend, plain): (Vec<&Value>, Vec<&Value>) = items_of(&data()["skills"]).iter().partition(|name| name.text().starts_with(LEGEND));
            sheet.panels.push(panel("skills", "Skills", plain.iter().filter(|name| !name.text().starts_with("AutoSkill")).map(|name| toggle(name.text(), &title(name.text()), skills.level(name.text()) > 0)).collect(), ""));
            sheet.panels.push(panel("legend", "Legend skills", legend.iter().map(|name| { let level = skills.level(name.text()); entry(name.text(), &title(&name.text()[LEGEND.len()..]), level, 0, HIGHEST.max(level)) }).collect(), "25 is the highest of the game. Beyond, the bonus goes on growing (to try)."));
        }
        let missing = items_of(&data()["blueprints"]).iter().filter(|plan| !bag.plans.iter().any(|held| **plan == *held)).count();
        sheet.panels.push(panel("plans", "Blueprints", vec![noted(toggle("all", "Every blueprint", missing == 0), &format!("{} known", bag.plans.len()))], ""));
    }

    let raised = |sheet: &Sheet, level: i64| -> Map<String, Value> { sheet.panels.iter().filter(|one| one["id"] == "legend").flat_map(|one| items_of(&one["entries"])).filter(|one| one["value"].as_i64() < Some(level)).map(|one| (one["key"].string(), level.into())).collect() };
    let money = sheet.below(&[("money", RICH)]);
    sheet.button("money", "Infinite money", "coin", "999,999,999.", json!({ "fields": money }));
    if at == 0 {
        let levels = sheet.below(&TREES.map(|one| (one.0, one.2)));
        let (skills, legend) = (sheet.unticked(&["skills"]), raised(&sheet, LEGEND_LEVEL));
        let mut panels = skills;
        if !legend.is_empty() { panels.insert("legend".into(), legend.into()); }
        sheet.button("strong", "Highest levels and every skill", "star", "Agility, Power, Survivor, Driver and Legend 250, with all their skills.", json!({ "fields": levels, "panels": panels }));
        let god = raised(&sheet, BEYOND);
        sheet.button("god", "God mode: legend skills at 1,000 (to try)", "shield", "Health, regeneration, stamina and every kind of damage far beyond the limit of the game: most enemies die in one hit.", if god.is_empty() { json!({}) } else { json!({ "panels": { "legend": god } }) });
        let plans = sheet.unticked(&["plans"]);
        sheet.button("plans", "Every blueprint", "book", "The ones testers had, legendary ones too.", json!({ "panels": plans }));
    }
    for (id, name, icon, note) in [("tough", "Weapons that never wear", "sword", "999,999 of durability for each weapon and shield."), ("modded", "Modded weapons", "hammer", "Four modded upgrades on each weapon: much more damage, durability and handling."), ("ammo", "9,999 of every ammunition", "ammo", "For every weapon that fires.")] {
        if tools.iter().any(|one| one.0 == id && !one.2) { sheet.button(id, name, icon, note, json!({ "panels": { "weapons": { id: 1 } } })) }
    }
    sheet.button("full", "999,999 of what you carry", "bag", "Every stack of this bag.", json!({ "quantities": full }));
    let held: Vec<&str> = bag.lists.iter().flatten().map(|item| item.name.as_str()).collect();
    let missing = |categories: &[&str], many: i64| -> Vec<Value> { rows().filter(|(category, row)| categories.contains(category) && !held.contains(&row[2].text()) && !row[2].text().contains("Spit")).map(|(category, row)| json!({ "id": row[2], "name": row[1], "category": category, "quantity": many, "copies": 1 })).collect() };
    let (weapons, parts) = (missing(&[WEAPONS, "Firearms and bows"], 1), missing(&["Crafting parts", "Weapon upgrades", "Buggy parts", "Potions and medkits"], AMMO));
    sheet.button("arms", "Every weapon", "sword", "The machetes, the legendary weapons, the guns and the bows of the list.", json!({ "add": weapons }));
    sheet.button("parts", "Every crafting part and upgrade", "gear", "9,999 of each part, potion and upgrade that is not here yet.", json!({ "add": parts }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. A bag with hundreds of weapons is slow to open in the game: the stash is a better place for them.".into());
    Some(sheet)
}

fn open(path: &Path) -> Result<(PathBuf, Vec<u8>, bool)> {
    let (file, content, packed) = load(path)?;
    let found = bags(&content);
    if found.is_empty() { bail!("This is not a save of Dying Light: choose save_coop_0.sav.") }
    if found.iter().any(|bag| bag.write() != content[bag.start..bag.end]) { return Err(odd()) }
    Ok((file, content, packed))
}

pub fn inspect(path: &Path) -> Result {
    let (file, content, _) = open(path)?;
    let file = files::name_of(&file);
    let characters: Vec<Value> = (0..BAGS.len()).filter_map(|at| sheet(&content, at, &file)).map(Sheet::json).collect();
    Ok(json!({ "editor": "dying-light", "characters": characters }))
}

pub fn catalog() -> Value {
    Value::Object(data()["items"].as_object().into_iter().flatten().map(|(category, rows)| (category.clone(), items_of(rows).iter().map(|row| offer(row[2].clone(), row[1].text(), 0, false)).collect())).collect())
}

fn made(row: &Value, category: &str, quantity: i64) -> Item {
    let (ammo, lasts) = (row[FIRES].as_i64().unwrap_or(-1) as i32, row[LASTS].as_f64().unwrap_or(-1.0) as f32);
    let one = category == WEAPONS || ammo >= 0;
    Item { id: number(row, 0), name: row[2].string(), plan: "None".into(), before: [0; 12], count: if ammo >= 0 { 0 } else if category == WEAPONS { -1 } else if one { 1 } else { quantity as i32 }, lasts,
        between: [0; 8], ammo, upgrades: if category == WEAPONS { vec!["None".into(); SOCKETS - 1] } else { Vec::new() }, after: [0, 0, 0xFF, 0xFF, 0xFF, 0xFF] }
}

fn change_bag(bag: &mut Bag, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let place = |key: &str| -> Result<(usize, usize)> { key.split_once('.').and_then(|(list, at)| Some((list.parse().ok()?, at.parse().ok()?))).ok_or_else(|| Error::new(format!("Unknown item {key}."))) };
    let mut lines = Vec::new();
    for (key, value) in each(changes, "quantities") {
        let (list, at) = place(key)?;
        let Some(item) = bag.lists.get_mut(list).and_then(|items| items.get_mut(at)) else { return gone() };
        let value = clamp(value, 1, PLENTY.max(item.count.into()), "Quantity")?;
        item.count = value as i32;
        lines.push(format!("{} x{value}", shown(item, list == 0).1));
    }
    counted(done, "Items", lines);
    for (key, value) in each(changes.key("panels"), "weapons").filter(|(_, value)| on(value)) {
        let _ = value;
        match key {
            "ammo" => { for one in &mut bag.ammo { one.1 = one.1.max(AMMO as u32) } done.push("Ammunition filled".into()) }
            "tough" | "modded" => {
                let mut many = 0;
                for item in bag.lists.iter_mut().flatten().filter(|item| item.lasts > 0.0) {
                    let category = shown(item, true).0;
                    if item.count > 1 && category != WEAPONS { continue }
                    if key == "tough" { item.lasts = item.lasts.max(TOUGH) } else if category == WEAPONS {
                        for upgrade in &mut item.upgrades { *upgrade = MODDED.into() }
                        while item.upgrades.len() < SOCKETS { item.upgrades.push(MODDED.into()) }
                    } else { continue }
                    many += 1;
                }
                done.push(format!("{}: {many} changed", if key == "tough" { "Weapons that never wear" } else { "Modded weapons" }));
            }
            _ => bail!("Unknown value {key}."),
        }
    }
    let mut lines = Vec::new();
    let mut gone_items = list(changes, "remove").iter().map(|key| place(key.text())).collect::<Result<Vec<_>>>()?;
    gone_items.sort_unstable_by(|left, right| right.cmp(left));
    for (list, at) in gone_items {
        let Some(items) = bag.lists.get_mut(list).filter(|items| at < items.len()) else { return gone() };
        lines.push(format!("{} removed", shown(&items.remove(at), list == 0).1));
    }
    counted(done, "Items", lines);
    let mut lines = Vec::new();
    for one in list(changes, "add") {
        let Some((category, row)) = known(one.key("id").text()) else { bail!("Unknown item {}.", one.key("id").text()) };
        let (quantity, copies) = (clamp_or(one.key("quantity"), 1, 1, PLENTY, "Quantity")?, clamp_or(one.key("copies"), 1, 1, 99, "Copies")?);
        let list = if [WEAPONS, "Firearms and bows", "Throwables and shields", "Potions and medkits", "Gear and special"].contains(&category) && !row[2].text().starts_with("Medkit") { 0 } else { 2 };
        for _ in 0..copies { bag.lists[list].push(made(row, category, quantity)) }
        lines.push(added(row[1].text(), (quantity > 1).then_some(quantity), copies));
    }
    counted(done, "New items", lines);
    if each(changes.key("panels"), "plans").any(|(_, value)| on(value)) {
        let new: Vec<u32> = items_of(&data()["blueprints"]).iter().filter_map(|plan| plan.as_u64().map(|plan| plan as u32)).filter(|plan| !bag.plans.contains(plan)).collect();
        done.push(format!("Blueprints: {} new", new.len()));
        bag.plans.extend(new);
    }
    Ok(())
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let (file, mut content, packed) = open(path)?;
    let at = BAGS.iter().position(|one| one.0 == changes.key("character").text()).ok_or_else(|| Error::new("Unknown bag."))?;
    let mut done = Vec::new();
    let mut bag = bags(&content).into_iter().nth(at).ok_or_else(odd)?;
    // The skills come after the bags: they are written first, so that nothing moves before its turn.
    let panels = changes.key("panels");
    if touches(panels, &["skills", "legend"]) {
        let mut skills = skills(&content).ok_or_else(odd)?;
        if skills.write() != content[skills.start..skills.end] { return Err(odd()) }
        let mut lines = Vec::new();
        for panel in ["skills", "legend"] {
            for (key, value) in each(panels, panel) {
                if !items_of(&data()["skills"]).iter().any(|name| name == key) { bail!("Unknown skill {key}.") }
                let level = if panel == "skills" { i64::from(on(value)) } else { clamp(value, 0, HIGHEST.max(skills.level(key)), "Level")? };
                skills.set(key, level as u16);
                lines.push(format!("{}: {level}", title(key)));
            }
        }
        counted(&mut done, "Skills", lines);
        let (start, end, new) = (skills.start, skills.end, skills.write());
        replace(&mut content, start, end, &new)?;
    }
    for (key, value) in each(changes, "fields") {
        if key == "money" {
            bag.money = clamp(value, 0, RICH.max(bag.money.into()), "Money")? as u32;
            done.push(format!("Money = {}", bag.money));
            continue;
        }
        let Some((tree, (_, label, most, points))) = trees(&content).into_iter().zip(TREES).find(|one| one.1 .0 == key).and_then(|(tree, one)| Some((tree?, one))) else { bail!("Unknown value {key}.") };
        let level = clamp(value, 1, most.max(content.as_slice().u16(tree.level)?.into()), label)?;
        content[tree.level..tree.level + 2].copy_from_slice(&(level as u16).to_le_bytes());
        for copy in tree.summary { content[copy..copy + 4].copy_from_slice(&(level as u32).to_le_bytes()) }
        // The game counts the level again from the experience.
        let wanted = (u64::from(points) * level as u64 / most as u64) as u32;
        if content.as_slice().u32(tree.points)? < wanted { content[tree.points..tree.points + 4].copy_from_slice(&wanted.to_le_bytes()) }
        done.push(format!("{label} = {level}"));
    }
    change_bag(&mut bag, changes, &mut done)?;
    let (start, end, new) = (bag.start, bag.end, bag.write());
    replace(&mut content, start, end, &new)?;
    let written = keep(&file, &store(&content, packed)?, |_| {
        let found = bags(&content);
        if found.len() > at && found[at].write() == new { Ok(()) } else { bail!("different") }
    })?;
    Ok(json!({ "written": written, "changes": done }))
}
