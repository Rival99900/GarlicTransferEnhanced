//! 7 Days to Die (PS4 version, Alpha 14.6).
//!
//! `primary.ttp` holds the player, `main.ttw` the clock of the world,
//! `gameOptions.sdf` its rules, `saveDataInfo.bin` the size of every file, and
//! `achievements.bin` (in the save of the profile) what the trophies count.
//! The layout of the player follows Karlovsky120/7DaysProfileEditor (facts
//! only) and was checked on real saves.
use super::common::*;
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const PLAYER: &str = "primary.ttp";
pub(super) const CLOCK: &str = "main.ttw";
pub(super) const RULES_FILE: &str = "gameOptions.sdf";
const SIZES: &str = "saveDataInfo.bin";
const COUNTERS: &str = "achievements.bin";
const VERSION: u8 = 35;
const ITEMS_FROM: u16 = 4096;
const QUALITY: i64 = 600;
const STACK: i64 = 30_000;
const MAGAZINE: i64 = 60_000;
const GOD: i64 = 100_000;
const RESERVE: i64 = 30_000;
const DAY: u64 = 24_000;
const PLACES: [(&str, &str); 2] = [("belt", "Toolbelt"), ("bag", "Backpack")];
const LEVEL_MAX: i64 = 200;

/// (rule of the save, name, choices)
const RULES: [(&str, &str, &[&str]); 5] = [
    ("GameDifficulty", "Difficulty", &["Scavenger", "Adventurer", "Nomad", "Warrior", "Survivalist", "Insane"]), ("ZombiesRun", "Zombies run", &["At night", "Never", "Always"]),
    ("EnemySpawnMode", "Zombies in the world", &["None", "Very few", "Few", "Normal", "Many", "Very many"]), ("EnemyDifficulty", "Zombies", &["Normal", "Feral"]),
    ("DropOnDeath", "Lost when you die", &["Everything", "The toolbelt", "The backpack", "Everything, deleted"]),
];
/// (rule of the save, name, lowest, highest)
const RULE_NUMBERS: [(&str, &str, i64, i64); 6] = [
    ("LootAbundance", "Loot (%)", 0, 1000), ("LootRespawnDays", "Days before the loot comes back", 1, 100), ("BlockDurabilityModifier", "Strength of the blocks (%)", 1, 1000),
    ("DayNightLength", "Length of a day (minutes)", 10, 1440), ("DayLightLength", "Hours of daylight", 1, 23), ("AirDropFrequency", "Hours between two airdrops", 0, 1000),
];
const SWITCHES: [(&str, &str); 2] = [("BuildCreate", "Creative mode"), ("AirDropMarker", "Airdrops on the map")];
/// (counter, beginning of the trophies that follow it, what to do, unit)
const TROPHIES: [(&str, &str, &str, &str); 5] = [
    ("ItemsCrafted", "Items", "craft one more item", "items crafted"), ("ZombiesKilled", "Zombies", "kill one more zombie", "zombies killed"), ("PlayersKilled", "Players", "kill one more player", "players killed"),
    ("KMTravelled", "Travel", "walk a few steps", "km travelled"), ("Deaths", "Die", "die once more", "deaths"),
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/seven-days-to-die/items.json")))
}

fn skills() -> &'static [Value] {
    static WORLD: OnceLock<Table> = OnceLock::new();
    crate::js::list(&WORLD.get_or_init(|| Table::new(crate::data::text("save-editors/seven-days-to-die/world.json"))).0["skills"])
}

// ---- Reading ----

pub(super) struct Reader<'a> { pub data: &'a [u8], pub at: usize }

impl Reader<'_> {
    pub fn take<const N: usize>(&mut self) -> Result<[u8; N]> { let bytes = self.data.at(self.at)?; self.at += N; Ok(bytes) }
    pub fn skip(&mut self, count: usize) -> Result<()> {
        self.at = self.at.checked_add(count).filter(|end| *end <= self.data.len()).ok_or_else(|| Error::new("The save ends too early."))?;
        Ok(())
    }
    pub fn u8(&mut self) -> Result<u8> { self.take::<1>().map(|[byte]| byte) }
    pub fn u16(&mut self) -> Result<u16> { self.take().map(u16::from_le_bytes) }
    pub fn i32(&mut self) -> Result<i32> { self.take().map(i32::from_le_bytes) }
    /// A count, never more than what the file can hold.
    pub fn count(&mut self) -> Result<usize> { let count = self.i32()?; usize::try_from(count).ok().filter(|count| *count <= self.data.len()).ok_or_else(|| Error::new("This save is not in a known format.")) }
    pub fn text(&mut self) -> Result<String> {
        let (mut size, mut shift) = (0usize, 0);
        loop {
            let byte = self.u8()?;
            size |= usize::from(byte & 0x7f) << shift;
            if byte < 0x80 { break }
            shift += 7;
            if shift > 21 { bail!("This save is not in a known format."); }
        }
        let start = self.at;
        self.skip(size)?;
        Ok(String::from_utf8_lossy(&self.data[start..self.at]).into_owned())
    }
}

/// One item: what it is, its wear, its quality, what it is loaded with, its
/// parts (a gun has four) and what is fixed on it.
#[derive(Clone, PartialEq, Debug, Default)]
struct Thing { kind: u16, wear: u16, quality: u16, load: u16, parts: Vec<Option<Thing>>, extras: Option<Vec<Thing>>, on: u8, ammo: u8 }

impl Thing {
    const VERSION: u8 = 3;

    fn read(from: &mut Reader, depth: usize) -> Result<Self> {
        if from.u8()? != Self::VERSION || depth > 4 {
            bail!("This save is not in a known format.");
        }
        let (kind, wear, quality, load) = (from.u16()?, from.u16()?, from.u16()?, from.u16()?);
        let mut thing = Self { kind, wear, quality, load, ..Self::default() };
        for _ in 0..from.u8()? {
            thing.parts.push(if from.u8()? != 0 { Some(Self::read(from, depth + 1)?) } else { None });
        }
        if from.u8()? != 0 {
            thing.extras = Some((0..from.u8()?).map(|_| Self::read(from, depth + 1)).collect::<Result<_>>()?);
        }
        (thing.on, thing.ammo) = (from.u8()?, from.u8()?);
        Ok(thing)
    }

    fn write(&self, out: &mut Vec<u8>) {
        out.push(Self::VERSION);
        for value in [self.kind, self.wear, self.quality, self.load] { out.extend(value.to_le_bytes()); }
        out.push(self.parts.len() as u8);
        for part in &self.parts {
            out.push(u8::from(part.is_some()));
            if let Some(part) = part { part.write(out); }
        }
        out.push(u8::from(self.extras.is_some()));
        if let Some(extras) = &self.extras {
            out.push(extras.len() as u8);
            for extra in extras { extra.write(out); }
        }
        out.extend([self.on, self.ammo]);
    }

    /// The item as the game makes it, with its parts.
    fn new(kind: u16, quality: u16) -> Self {
        let Some(row) = row_of(kind).map(|(_, row)| row) else { return Self { kind, ..Self::default() } };
        if row[3].is_null() { return Self { kind, ..Self::default() }; }
        let parts = crate::js::list(&row[4]).iter().filter_map(Value::as_u64).map(|part| Some(Self::new(part as u16, quality))).collect();
        Self { kind, quality, load: number(row, 5).min(MAGAZINE as u32) as u16, parts, ..Self::default() }
    }

    fn each(&mut self, change: &mut dyn FnMut(&mut Self)) {
        change(self);
        for part in self.parts.iter_mut().flatten() { part.each(change); }
    }

    fn worn_out(&self) -> bool { self.wear > 0 || self.parts.iter().flatten().any(Self::worn_out) }
}

type Stack = (Thing, u16);

fn read_stacks(from: &mut Reader) -> Result<Vec<Stack>> {
    (0..from.u16()?).map(|_| Ok((Thing::read(from, 0)?, from.u16()?))).collect()
}

struct Skill { at: usize, key: i32, level: i32, locked: bool }

/// The player: the numbers stay where they are in `data`, the lists that can
/// change size are written again from their last to their first.
struct Player { data: Vec<u8>, stats: Vec<usize>, food: usize, belt: Range<usize>, bag: Range<usize>, equipment: Range<usize>, buffs: Range<usize>, kept: Vec<Buff>,
    tally: usize, experience: usize, points: Option<usize>, totals: usize, life: Option<usize>, skills: Vec<Skill>, stacks: [Vec<Stack>; 2], worn: Vec<Thing> }

fn skip_timer(from: &mut Reader) -> Result<()> {
    from.skip(4)?;
    match from.u8()? { 0 => Ok(()), 1 => from.skip(8), 2 => from.skip(24), _ => bail!("This save is not in a known format.") }
}

/// What changes a gauge for a while: its kind says how many numbers it has.
fn skip_modifier(from: &mut Reader) -> Result<()> {
    from.skip(4)?;
    let kind = from.u8()?;
    from.skip(14)?;
    skip_timer(from)?;
    from.skip(match kind { 1 => 16, 0 | 2..=4 => 8, _ => bail!("This save is not in a known format.") })
}

fn skip_action(from: &mut Reader) -> Result<()> {
    from.skip(17)?;
    for _ in 0..3 { from.text()?; }
    skip_timer(from)?;
    skip_timer(from)?;
    from.skip(2)
}

/// An effect on the player (an infection, a broken leg...): its name, if it
/// also changes a gauge, and its place in the file.
struct Buff { name: String, linked: bool, at: Range<usize> }

fn buff(from: &mut Reader) -> Result<Buff> {
    let start = from.at;
    from.skip(3)?;
    skip_timer(from)?;
    from.skip(8)?;
    from.text()?;
    for _ in 0..from.count()? { from.text()?; }
    from.skip(1)?;
    let linked = from.u8()?;
    from.skip(usize::from(linked) * 2)?;
    let changes = from.u8()?;
    from.skip(usize::from(changes) * 13 + 8)?;
    let name = from.text()?;
    for _ in 0..2 { for _ in 0..from.count()? { skip_action(from)?; } }
    for _ in 0..from.count()? { from.skip(4)?; from.text()?; from.text()?; from.skip(6)?; }
    for _ in 0..from.count()? { from.text()?; from.skip(4)?; }
    Ok(Buff { name, linked: linked > 0, at: start..from.at })
}

/// The nine gauges, in the order of the file.
const STATS: [&str; 9] = ["Health", "Stamina", "Sickness", "Gas", "Speed", "Wellness", "Body temperature", "Food", "Water"];

fn read_player(data: Vec<u8>) -> Result<Player> {
    let unknown = || Error::new("This save is not in a known format: only the PS4 version of 7 Days to Die can be edited.");
    if !data.starts_with(b"ttp\0") || data.get(4) != Some(&VERSION) {
        return Err(unknown());
    }
    let mut from = Reader { data: &data, at: 5 };
    from.skip(1 + 12 + 24 + 1)?;
    if from.i32()? != 2 { return Err(unknown()); }
    from.skip(31)?;
    if from.u8()? != 1 || from.i32()? != 6 { return Err(unknown()); }
    from.skip(4)?;
    let immune = from.count()?;
    from.skip(immune * 4)?;
    let mut stats = Vec::new();
    for _ in STATS {
        stats.push(from.at + 4);
        from.skip(29)?;
        for _ in 0..from.count()? { skip_modifier(&mut from)?; }
    }
    from.skip(4)?;
    let start = from.at;
    let mut kept = Vec::new();
    for _ in 0..from.count()? {
        kept.push(buff(&mut from)?);
    }
    let buffs = start..from.at;
    for _ in 0..from.count()? { from.text()?; from.skip(20)?; }
    from.skip(2)?;
    // Something the player carries as a container is never in his own save.
    if from.u8()? != 0 { return Err(unknown()); }
    from.skip(15)?;
    Thing::read(&mut from, 0)?;
    from.skip(1)?;
    for _ in 0..3 { from.text()?; }
    if from.u8()? != 0 {
        from.skip(4)?;
        from.text()?;
        let man = from.u8()? != 0;
        from.skip(36)?;
        from.text()?;
        if man { from.text()?; }
        from.skip(46 * 4)?;
    }
    let more = from.u16()?;
    from.skip(usize::from(more))?;
    if from.u8()? != 0 { return Err(unknown()); }
    let food = from.at;
    from.skip(24)?;
    let start = from.at;
    let belt_stacks = read_stacks(&mut from)?;
    let belt = start..from.at;
    from.skip(1)?;
    let start = from.at;
    let bag_stacks = read_stacks(&mut from)?;
    let bag = start..from.at;
    for _ in 0..from.u16()? { from.text()?; }
    let spawns = from.u8()?;
    from.skip(usize::from(spawns) * 12 + 8 + 4 + 16 + 4 + 12)?;
    let tally = from.at;
    from.skip(16)?;
    let equipment = |from: &mut Reader| -> Result<Vec<Thing>> { if from.u8()? != 1 { bail!("This save is not in a known format."); } (0..32).map(|_| Thing::read(from, 0)).collect() };
    let start = from.at;
    let worn = equipment(&mut from)?;
    let worn_at = start..from.at;
    for _ in 0..from.u16()? { from.text()?; }
    from.skip(14)?;
    equipment(&mut from)?;
    let experience = from.at;
    from.skip(9)?;
    // What is being crafted comes first, with whole recipes: the skills are
    // found by their own size, 18 bytes each after their number.
    let (first, count) = (from.at..data.len().saturating_sub(8)).find_map(|at| {
        let (size, count) = (data.u32(at).ok()? as usize, data.u32(at + 4).ok()? as usize);
        let whole = (1..=500).contains(&count) && size == 4 + count * 18 && at + 4 + size <= data.len();
        (whole && (0..count).all(|index| { let one = at + 8 + index * 18; data[one..one + 4] == data[one + 5..one + 9] })).then_some((at + 8, count))
    }).ok_or_else(unknown)?;
    let skills = (0..count).map(|index| { let at = first + index * 18; Ok(Skill { at, key: data.i32(at)?, level: data.i32(at + 14)?, locked: data.byte(at + 13)? != 0 }) }).collect::<Result<Vec<_>>>()?;
    let totals = first + count * 18;
    from.at = totals;
    from.skip(12)?;
    let points = (|| -> Result<usize> {
        from.skip(1)?;
        for _ in 0..from.u16()? { from.skip(12)?; from.text()?; from.text()?; from.skip(9)?; }
        from.skip(4)?;
        Ok(from.at - 4)
    })().ok().filter(|at| data.i32(*at).is_ok_and(|points| (0..1_000_000).contains(&points)));
    // How long this life lasts, after the quests: then a yes or no, and always 88.
    let life = points.and_then(|start| (start + 4..data.len().saturating_sub(6)).find(|at| {
        data[at + 5] == 88 && data[at + 4] < 2 && data[at + 6] < 2 && data.f32(*at).is_ok_and(|minutes| minutes == 0.0 || (0.001..1e7).contains(&minutes))
    }));
    Ok(Player { stats, food, belt, bag, equipment: worn_at, buffs, kept, tally, experience, points, totals, life, skills, stacks: [belt_stacks, bag_stacks], worn, data })
}

impl Player {
    fn packed(&self) -> Vec<u8> {
        let mut data = self.data.clone();
        let stacks = |stacks: &[Stack]| { let mut out = (stacks.len() as u16).to_le_bytes().to_vec(); for (thing, count) in stacks { thing.write(&mut out); out.extend(count.to_le_bytes()); } out };
        let mut worn = vec![1];
        for thing in &self.worn { thing.write(&mut worn); }
        let mut buffs = (self.kept.len() as u32).to_le_bytes().to_vec();
        for buff in &self.kept { buffs.extend(&self.data[buff.at.clone()]); }
        data.splice(self.equipment.clone(), worn);
        data.splice(self.bag.clone(), stacks(&self.stacks[1]));
        data.splice(self.belt.clone(), stacks(&self.stacks[0]));
        data.splice(self.buffs.clone(), buffs);
        data
    }

    fn stat(&self, name: &str) -> usize { self.stats[STATS.iter().position(|known| *known == name).unwrap_or(0)] }
    fn gauge(&self, name: &str) -> i64 { self.data.f32(self.stat(name)).unwrap_or(0.0).round() as i64 }

    /// A gauge and, when it is not enough, its three maximums.
    fn set_gauge(&mut self, name: &str, value: i64) -> Result<()> {
        let at = self.stat(name);
        self.data.set(at, &(value as f32).to_le_bytes())?;
        for most in [at + 12, at + 16] {
            if self.data.f32(most)? < value as f32 { self.data.set(most, &(value as f32).to_le_bytes())?; }
        }
        Ok(())
    }
}

/// The clock of the world: its place in main.ttw.
fn clock(data: &[u8]) -> Option<usize> {
    if !data.starts_with(b"ttw\0") { return None; }
    let mut from = Reader { data, at: 8 };
    from.text().ok()?;
    let at = from.at;
    // The size of a chunk, three times, then the seed.
    (data.u32(at + 16) == Ok(16) && data.u32(at + 20) == Ok(16)).then_some(at + 40).filter(|at| data.u64(*at).is_ok_and(|time| time < DAY * 1_000_000))
}

/// The day and the hour, from main.ttw.
pub(super) fn clock_fields(file: &Path) -> Vec<Value> {
    let Some(time) = files::read(file).ok().and_then(|data| clock(&data).and_then(|at| data.u64(at).ok())) else { return Vec::new() };
    vec![noted(field("Day", (time / DAY + 1) as i64, "World", 1, 1_000_000), "A horde comes every 7 days, at night."), field("Hour", (time % DAY / 1000) as i64, "World", 0, 23)]
}

/// The rules of a world: (name, kind, place of the value).
pub(super) fn rules(data: &[u8]) -> Vec<(String, u8, usize)> {
    let mut from = Reader { data, at: 0 };
    let mut found = Vec::new();
    while from.at < data.len() {
        let one = (|| -> Result<(String, u8, usize)> {
            let kind = from.u8()?;
            from.skip(2)?;
            let name = from.text()?;
            let at = from.at;
            match kind { 1 => from.skip(4)?, 3 => from.skip(1)?, 2 | 4 => { let size = from.u16()?; from.skip(1 + usize::from(size))? } _ => bail!("Unknown rule.") }
            Ok((name, kind, at))
        })();
        let Ok(one) = one else { break };
        found.push(one);
    }
    found
}

fn row_of(kind: u16) -> Option<(&'static str, &'static Value)> {
    table().rows().find_map(|(category, rows)| rows.iter().find(|row| row[0] == kind).map(|row| (category, row)))
}

fn name_of(kind: u16) -> String {
    row_of(kind).map_or_else(|| format!("Item {kind}"), |(_, row)| row[1].string())
}

fn hand(kind: u16) -> bool { kind < ITEMS_FROM && row_of(kind).is_none() }

/// "brokenLeg": "Broken leg".
fn readable(name: &str) -> String {
    let mut text = String::new();
    for letter in name.chars() {
        if letter.is_uppercase() && text.chars().last().is_some_and(char::is_lowercase) { text.push(' '); }
        if text.is_empty() { text.extend(letter.to_uppercase()); } else { text.extend(letter.to_lowercase()); }
    }
    text
}

/// How long an item lasts at its quality.
fn lasting(row: &Value, quality: u16) -> Option<i64> {
    let (low, high) = (row[3][0].as_i64()?, row[3][1].as_i64()?);
    Some(low + (high - low) * i64::from(quality.max(1)) / QUALITY)
}

// ---- What the interface shows ----

fn player_fields(player: &Player, folder: &Path) -> Result<Vec<Value>> {
    let data = &player.data;
    let mut found = vec![field("Level", data.i32(player.experience + 4)?, "Character", 1, LEVEL_MAX), noted(field("Experience", data.u32(player.experience)?, "Character", 0, MOST), "Counted towards the next level.")];
    if let Some(at) = player.points { found.push(field("Skill points", data.i32(at)?, "Character", 0, 99_999)); }
    for (key, note) in [("Health", "Above 200 the game must also have the same wellness."), ("Stamina", ""), ("Wellness", "It sets the most health and stamina you can have. The game stops at 200 by itself.")] {
        let value = player.gauge(key);
        let shown = field(key, value, "Health", if key == "Wellness" { 1 } else { 0 }, GOD.max(value));
        found.push(if note.is_empty() { shown } else { noted(shown, note) });
    }
    for (key, at) in [("Food", player.food), ("Water", player.food + 12)] {
        found.push(noted(field(key, data.at::<2>(at).map(i16::from_le_bytes)?, "Health", 0, RESERVE), "What is left before you are hungry or thirsty. 72 or more is full."));
    }
    for (index, key) in ["Players killed", "Zombies killed", "Deaths", "Score"].iter().enumerate() { found.push(field(key, data.i32(player.tally + index * 4)?, "Statistics", 0, MOST)); }
    found.push(field("Items crafted", data.u32(player.totals)?, "Statistics", 0, MOST));
    if let Some(at) = player.life { found.push(noted(field("Minutes in this life", data.f32(at)? as i64, "Statistics", 0, 9_999_999), "Four trophies ask for a long life: 1,250 minutes is the longest.")); }
    found.extend(clock_fields(&folder.join(CLOCK)));
    Ok(found)
}

fn shown(thing: &Thing, at: String, count: i64) -> Value {
    let row = row_of(thing.kind);
    let (category, stack) = row.map_or(("Special items", 1), |(category, row)| (category, row[2].as_i64().unwrap_or(1)));
    let mut item = json!({ "ref": at, "id": thing.kind, "name": name_of(thing.kind), "category": category, "quantity": count, "max": if stack > 1 { STACK.max(count) } else { count }, "editable": stack > 1, "stack": stack > 1, "removable": true });
    if let Some(row) = row.map(|(_, row)| row).filter(|row| !row[3].is_null()) {
        item["level"] = thing.quality.into();
        item["levelMax"] = QUALITY.max(i64::from(thing.quality)).into();
        let most = lasting(row, thing.quality).unwrap_or(if thing.worn_out() { 2 } else { 1 });
        item["durability"] = if row[3].is_array() { (most - i64::from(thing.wear)).max(0) } else { 1 }.into();
        item["durabilityMax"] = most.into();
    }
    item
}

fn inventory(player: &Player) -> Vec<Value> {
    let mut found = Vec::new();
    for (index, (key, place)) in PLACES.iter().enumerate() {
        for (slot, (thing, count)) in player.stacks[index].iter().enumerate().filter(|(_, (thing, count))| thing.kind != 0 && *count > 0 && !hand(thing.kind)) {
            found.push(merge(&shown(thing, format!("{key}:{slot}"), i64::from(*count)), json!({ "place": if index == 0 { BAG } else { BOX }, "movable": true, "note": format!("{place}, slot {}", slot + 1) })));
        }
    }
    for (slot, thing) in player.worn.iter().enumerate().filter(|(_, thing)| thing.kind != 0) {
        found.push(merge(&shown(thing, format!("worn:{slot}"), 1), json!({ "place": BAG, "worn": true, "removable": false, "note": "Worn" })));
    }
    found
}

fn magazines(player: &Player) -> Vec<Value> {
    PLACES.iter().enumerate().flat_map(|(index, (key, _))| player.stacks[index].iter().enumerate().map(move |(slot, (thing, _))| (key, slot, thing)))
        .filter(|(_, _, thing)| row_of(thing.kind).is_some_and(|(_, row)| number(row, 5) > 0))
        .map(|(key, slot, thing)| entry(format!("{key}:{slot}"), &name_of(thing.kind), thing.load, 0, MAGAZINE)).collect()
}

fn skill_of(key: i32) -> Option<&'static Value> { skills().iter().find(|row| row[0] == key) }

fn panels(player: &Player, folder: &Path) -> Vec<Value> {
    let mut found = Vec::new();
    for (id, title, group) in [("skills", "Skills", "Skills"), ("crafting", "Crafting", "Crafting"), ("perks", "Perks", "Perks")] {
        let lines: Vec<Value> = player.skills.iter().filter_map(|skill| skill_of(skill.key).filter(|row| row[2] == group).map(|row| entry(skill.key, row[1].text(), skill.level, 0, row[3].as_i64().unwrap_or(100).max(skill.level.into())))).collect();
        if !lines.is_empty() { found.push(panel(id, title, lines, "")); }
    }
    let lines = magazines(player);
    if !lines.is_empty() { found.push(panel("magazines", "Loaded ammunition", lines, "What is in the magazine: the weapon shoots it all before it needs to be loaded again.")); }
    let ills: Vec<Value> = player.kept.iter().enumerate().filter(|(_, buff)| buff.name != "isPlayer" && !buff.linked).map(|(index, buff)| toggle(index, &readable(&buff.name), true)).collect();
    if !ills.is_empty() { found.push(panel("effects", "Effects on the character", ills, "Infection, broken leg… Turn one off to be cured of it.")); }
    if let Ok(data) = files::read(folder.join(RULES_FILE)) {
        let known = rules(&data);
        let value = |name: &str, kind: u8| known.iter().find(|(known, is, _)| known == name && *is == kind).and_then(|(_, _, at)| if kind == 1 { data.i32(*at).ok().map(i64::from) } else { data.byte(*at).ok().map(i64::from) });
        let mut lines: Vec<Value> = SWITCHES.iter().filter_map(|(key, name)| value(key, 3).map(|now| { let line = toggle(key, name, now != 0); if *key == "BuildCreate" { noted(line, "Every item and block of the game for free, from the menu of the game.") } else { line } })).collect();
        lines.extend(RULES.iter().filter_map(|(key, name, names)| value(key, 1).map(|now| choice(key, name, usize::try_from(now).ok().filter(|now| *now < names.len()), names))));
        lines.extend(RULE_NUMBERS.iter().filter_map(|(key, name, low, high)| value(key, 1).map(|now| entry(key, name, now, (*low).min(now), (*high).max(now)))));
        if !lines.is_empty() { found.push(panel("rules", "World", lines, "The rules chosen when the world was made.")); }
    }
    found
}

fn presets(player: &Player, items: &[Value], fields: &[Value], panels: &[Value]) -> Vec<Value> {
    let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64());
    let wanted = |wanted: &[(&str, i64)]| -> Map<String, Value> { wanted.iter().filter(|(key, most)| value(key).is_some_and(|now| now < *most)).map(|(key, most)| (key.to_string(), (*most).into())).collect() };
    let lines = |id: &str| panels.iter().find(|panel| panel["id"] == id).map_or(&[][..], |panel| crate::js::list(&panel["entries"]));
    let filled = |id: &str, most: &dyn Fn(&Value) -> i64| -> Map<String, Value> { lines(id).iter().filter(|line| line["value"].as_i64() < Some(most(line))).map(|line| (line["key"].string(), most(line).into())).collect() };
    let mut found = Vec::new();
    let mut add = |id: &str, name: &str, icon: &str, note: &str, changes: Value| if touches(&changes, &["fields", "panels", "levels", "quantities", "add"]) && !changes["panels"].as_object().is_some_and(|panels| panels.values().all(|panel| panel.as_object().is_some_and(Map::is_empty))) { found.push(preset(id, name, icon, note, changes)); };
    add("god", "God mode", "shield", "100,000 health, stamina and wellness, and nothing left to eat or drink for a very long time.", json!({ "fields": wanted(&[("Health", GOD), ("Stamina", GOD), ("Wellness", GOD), ("Food", RESERVE), ("Water", RESERVE)]) }));
    add("fed", "No hunger or thirst", "heart", "30,000 in reserve of both: the game counts to 72.", json!({ "fields": wanted(&[("Food", RESERVE), ("Water", RESERVE)]) }));
    add("healthy", "Perfect health", "heart", "200 wellness, the most of the game, with full health and stamina.", json!({ "fields": wanted(&[("Health", 200), ("Stamina", 200), ("Wellness", 200)]) }));
    let ills: Map<String, Value> = lines("effects").iter().map(|line| (line["key"].string(), 0.into())).collect();
    add("cure", "Cure everything", "heart", "Ends the infection, the broken leg and every other effect.", json!({ "panels": { "effects": ills } }));
    add("level", "Level 200", "star", "With 999 skill points.", json!({ "fields": wanted(&[("Level", LEVEL_MAX), ("Skill points", 999)]) }));
    let most = |line: &Value| line["max"].as_i64().unwrap_or(0);
    add("skills", "Every skill and perk", "star", "Skills, crafting and perks at their highest level.", json!({ "panels": { "skills": filled("skills", &most), "crafting": filled("crafting", &most), "perks": filled("perks", &most) } }));
    add("ammo", "Endless ammunition", "sword", "60,000 rounds or units of fuel already loaded in every weapon and motor tool you carry.", json!({ "panels": { "magazines": filled("magazines", &|_| MAGAZINE) } }));
    let better: Map<String, Value> = items.iter().filter(|item| item["level"].as_i64().is_some_and(|now| now < QUALITY)).map(|item| (item["ref"].string(), QUALITY.into())).collect();
    add("quality", "Best quality", "gem", "Every tool, weapon and piece of clothing at quality 600, and repaired.", json!({ "levels": better }));
    let more: Map<String, Value> = items.iter().filter(|item| item["editable"] == true && item["quantity"].as_i64() < Some(9999)).map(|item| (item["ref"].string(), 9999.into())).collect();
    add("stacks", "9,999 of everything", "bag", "Of every item you carry that can be stacked.", json!({ "quantities": more }));
    add("trophy-life", "A life of 1,250 minutes", "trophy", "1,249 minutes counted: stay alive one more minute in the game and the trophy comes, with the ones for 50, 150 and 500 minutes.", json!({ "fields": wanted(&[("Minutes in this life", 1249)]) }));
    add("trophy-wellness", "200 wellness", "trophy", "Play for a moment and the trophy comes, with the ones for 125, 150 and 175.", json!({ "fields": wanted(&[("Wellness", 200)]) }));
    let free = player.stacks[1].iter().filter(|(thing, count)| thing.kind == 0 || *count == 0).count();
    let kit: Vec<Value> = ["Rocket Launcher", "AK47", "Sniper Rifle", "Pump Shotgun", ".44 Magnum", "Auger", "Chainsaw", "Fireaxe Steel", "Pickaxe Steel", "Machete"].iter().filter(|name| !items.iter().any(|item| item["name"] == **name))
        .filter_map(|name| table().rows().find_map(|(category, rows)| rows.iter().find(|row| row[1] == **name).map(|row| json!({ "id": row[0], "name": name, "category": category, "copies": 1, "level": QUALITY, "to": BOX })))).take(free).collect();
    add("arsenal", "Best weapons and tools", "sword", "Rocket launcher, AK47, sniper rifle, shotgun, .44 Magnum, auger, chainsaw and steel tools at quality 600, as many as your backpack has room for.", json!({ "add": kit }));
    if lines("rules").iter().any(|line| line["key"] == "BuildCreate" && line["value"] == 0) { add("creative", "Creative mode", "gem", "Every item and block of the game for free, from the menu of the game.", json!({ "panels": { "rules": { "BuildCreate": 1 } } })); }
    if lines("rules").iter().any(|line| line["key"] == "EnemySpawnMode" && line["value"] != 0) { add("peace", "No zombies", "shield", "None appears in the world any more.", json!({ "panels": { "rules": { "EnemySpawnMode": 0 } } })); }
    if lines("rules").iter().any(|line| line["key"] == "LootAbundance" && line["value"].as_i64() < Some(200)) { add("loot", "Twice the loot", "bag", "200% in every container.", json!({ "panels": { "rules": { "LootAbundance": 200, "LootRespawnDays": 1 } } })); }
    found
}

// ---- The trophies ----

struct Counters { data: Vec<u8>, counts: Vec<(String, bool, usize)>, done: Vec<(String, bool)> }

fn counters(data: Vec<u8>) -> Result<Counters> {
    let unknown = || Error::new("This file does not hold the counters of the trophies.");
    if !data.starts_with(b"ttw\0") { return Err(unknown()); }
    let mut from = Reader { data: &data, at: 8 };
    from.text()?;
    let (mut counts, mut done) = (Vec::new(), Vec::new());
    while from.at < data.len() {
        let start = from.at;
        let name = from.text()?;
        match from.text().unwrap_or_default().as_str() {
            kind @ ("Int" | "Float") if done.is_empty() => { counts.push((name, kind == "Float", from.at)); from.skip(4)?; }
            _ => { from.at = start; let name = from.text()?; done.push((name, from.u8()? != 0)); }
        }
    }
    if counts.is_empty() { return Err(unknown()); }
    Ok(Counters { data, counts, done })
}

/// "Zombies500": 500, for the counter of the zombies.
fn goal(name: &str, start: &str) -> Option<i64> {
    name.strip_prefix(start).and_then(|digits| digits.parse().ok())
}

fn count_now(counters: &Counters, name: &str) -> Option<i64> {
    let (_, float, at) = counters.counts.iter().find(|(known, ..)| known == name)?;
    if *float { counters.data.f32(*at).ok().map(|value| value as i64) } else { counters.data.i32(*at).ok().map(i64::from) }
}

fn profile(file: &Path) -> Result {
    let counters = counters(files::read(file)?)?;
    let (mut lines, mut presets) = (Vec::new(), Vec::new());
    for (name, start, how, unit) in TROPHIES {
        let Some(now) = count_now(&counters, name) else { continue };
        let label = format!("{}{}", unit[..1].to_uppercase(), &unit[1..]);
        lines.push(entry(name, &label, now, 0, MOST));
        for (trophy, _) in counters.done.iter().filter(|(_, done)| !done) {
            if let Some(goal) = goal(trophy, start).filter(|goal| now < goal - 1) {
                presets.push(preset(&format!("trophy-{trophy}"), &format!("{goal} {unit}"), "trophy", &format!("{} counted: {how} in the game and the trophy comes, with the smaller ones of the same kind.", goal - 1), json!({ "panels": { "counters": { name: goal - 1 } } })));
            }
        }
    }
    let done = counters.done.iter().filter(|(_, done)| *done).count();
    Ok(json!({ "id": COUNTERS, "file": COUNTERS, "name": "Trophies", "place": "Profile", "fields": [], "inventory": [], "canAdd": [], "panels": [panel("counters", "Trophy counters", lines, "The trophy comes with the last action, done in the game.")], "panelsName": "Trophies",
        "groups": [], "presets": presets, "about": [["Trophies already counted", format!("{done} of {}", counters.done.len())]],
        "warnings": ["The trophies for the wellness and for a long life are in the save of the world, with the character."] }))
}

// ---- Files ----

pub fn is_save(name: &str) -> bool { [PLAYER, COUNTERS].iter().any(|known| known.eq_ignore_ascii_case(name)) }

pub fn save_files(path: &Path) -> Result<Vec<PathBuf>> {
    let found = saves_under(path, &is_save, "No primary.ttp or achievements.bin here: choose the decrypted save of the game.")?;
    // Any other file of the world opens the player next to it.
    let mut found: Vec<PathBuf> = found.into_iter().map(|file| if is_save(&files::name_of(&file)) { file } else { file.with_file_name(PLAYER) }).collect();
    found.sort_by_key(|file| files::name_of(file).eq_ignore_ascii_case(COUNTERS));
    Ok(found)
}

/// Everything next to the player that an edit can change, for the backup.
pub fn files_of(path: &Path) -> Result<Vec<PathBuf>> {
    Ok(save_files(path)?.into_iter().flat_map(|file| {
        let near: Vec<PathBuf> = if files::name_of(&file).eq_ignore_ascii_case(PLAYER) { [CLOCK, RULES_FILE, SIZES].iter().map(|name| file.with_file_name(name)).filter(|file| files::is_file(file)).collect() } else { Vec::new() };
        std::iter::once(file).chain(near)
    }).collect())
}

/// Two worlds have files of the same name: the folder tells them apart.
fn id_of(file: &Path, several: bool) -> String {
    let name = files::name_of(file);
    if several { format!("{}/{name}", file.parent().map(files::name_of).unwrap_or_default()) } else { name }
}

pub fn inspect(path: &Path) -> Result {
    let found = save_files(path)?;
    let several = found.iter().filter(|file| files::name_of(file).eq_ignore_ascii_case(PLAYER)).count() > 1;
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in &found {
        let one = if files::name_of(file).eq_ignore_ascii_case(COUNTERS) { profile(file) } else { world(file) };
        match one {
            Ok(mut one) => { let id = id_of(file, several); one["id"] = id.clone().into(); one["file"] = id.into(); characters.push(one); }
            Err(error) => { failed.get_or_insert(error); }
        }
    }
    if characters.is_empty() {
        return Err(failed.unwrap_or_else(|| Error::new("This save has no character yet.")));
    }
    Ok(json!({ "editor": "seven-days-to-die", "characters": characters }))
}

fn world(file: &Path) -> Result {
    let folder = file.parent().unwrap_or(file);
    let player = read_player(files::read(file)?)?;
    let (fields, items, panels) = (player_fields(&player, folder)?, inventory(&player), panels(&player, folder));
    let presets = presets(&player, &items, &fields, &panels);
    let of = |key: &str| fields.iter().find(|field| field["key"] == key).map_or(String::new(), |field| field["value"].string());
    Ok(json!({ "name": "Survivor", "place": format!("Day {}", of("Day")), "fields": fields, "inventory": items, "canAdd": table().categories(), "separateCopies": SINGLE, "panels": panels, "panelsName": "Skills and world",
        "places": [place(BAG, "Toolbelt", player.stacks[0].len()), place(BOX, "Backpack", player.stacks[1].len())], "groups": [], "presets": presets,
        "about": [["Level", of("Level")], ["Zombies killed", of("Zombies killed")]],
        "warnings": ["Chests and other containers are part of the blocks of the world: they stay as they are. Put the items in the backpack or the toolbelt."] }))
}

const SINGLE: [&str; 5] = ["Weapons", "Weapon parts", "Tools", "Clothing and armour", "Vehicle parts"];

// ---- Changes ----

fn at_of<'a>(player: &'a mut Player, at: &str) -> Result<(&'a mut Thing, Option<&'a mut u16>)> {
    let (key, slot) = at.split_once(':').and_then(|(key, slot)| Some((key, slot.parse::<usize>().ok()?))).ok_or_else(|| Error::new("Unknown item."))?;
    if key == "worn" {
        return match player.worn.get_mut(slot).filter(|thing| thing.kind != 0) { Some(thing) => Ok((thing, None)), None => gone() };
    }
    let index = PLACES.iter().position(|(known, _)| *known == key).ok_or_else(|| Error::new("Unknown item."))?;
    match player.stacks[index].get_mut(slot).filter(|(thing, count)| thing.kind != 0 && *count > 0) { Some((thing, count)) => Ok((thing, Some(count))), None => gone() }
}

fn free(stacks: &[Stack]) -> Option<usize> { stacks.iter().position(|(thing, count)| thing.kind == 0 || *count == 0) }

fn change_items(player: &mut Player, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (at, quantity) in each(changes, "quantities") {
        let (thing, count) = at_of(player, at)?;
        let name = name_of(thing.kind);
        let Some(count) = count.filter(|_| row_of(thing.kind).is_some_and(|(_, row)| row[2].as_i64() > Some(1))) else { bail!("{name} is counted one by one.") };
        *count = clamp(quantity, 1, STACK.max((*count).into()), &name)? as u16;
        done.push(format!("{name} x{count}"));
    }
    for (at, quality) in each(changes, "levels") {
        let (thing, _) = at_of(player, at)?;
        let name = name_of(thing.kind);
        if row_of(thing.kind).is_none_or(|(_, row)| row[3].is_null()) { bail!("{name} has no quality."); }
        let quality = clamp(quality, 1, QUALITY.max(thing.quality.into()), &format!("Quality of {name}"))? as u16;
        thing.each(&mut |part| { part.quality = quality; part.wear = 0; });
        done.push(format!("{name}: quality {quality}"));
    }
    for at in list(changes, "repair") {
        let (thing, _) = at_of(player, at.text())?;
        thing.each(&mut |part| part.wear = 0);
        done.push(format!("{} repaired", name_of(thing.kind)));
    }
    for (at, load) in each(changes.key("panels"), "magazines") {
        let (thing, _) = at_of(player, at)?;
        let name = name_of(thing.kind);
        thing.load = clamp(load, 0, MAGAZINE.max(thing.load.into()), &format!("Ammunition of {name}"))? as u16;
        done.push(format!("{name}: {} loaded", thing.load));
    }
    // What leaves its slot comes last: a "ref" is a slot.
    for at in list(changes, "remove") {
        let (thing, count) = at_of(player, at.text())?;
        let name = name_of(thing.kind);
        let Some(count) = count else { return worn(&name) };
        *count = 0;
        *thing = Thing::default();
        done.push(format!("{name} removed"));
    }
    for (at, to_bag) in moves(changes)? {
        let name = { let (thing, count) = at_of(player, at)?; let name = name_of(thing.kind); if count.is_none() { return worn(&name); } name };
        let from = usize::from(at.starts_with("bag"));
        let to = usize::from(to_bag);
        if from == to { continue; }
        let Some(room) = free(&player.stacks[to]) else { done.push(format!("{name} stays where it is: there is no free slot on the other side")); continue };
        let slot: usize = at.split_once(':').and_then(|(_, slot)| slot.parse().ok()).unwrap_or(0);
        let stack = std::mem::take(&mut player.stacks[from][slot]);
        player.stacks[to][room] = stack;
        done.push(moved(&name, to_bag, "backpack"));
    }
    for item in list(changes, "add") {
        let kind = u16::try_from(id(item.key("id"))?).map_err(|_| Error::new("Unknown item."))?;
        let Some((_, row)) = row_of(kind) else { bail!("Unknown item {kind}.") };
        let (name, single) = (row[1].text(), row[2].as_i64() <= Some(1));
        let quantity = if single { 1 } else { clamp_or(item.key("quantity"), 1, 1, STACK, "Quantity")? };
        let copies = clamp_or(item.key("copies"), 1, 1, 99, "Copies")?;
        let quality = clamp_or(item.key("level"), QUALITY, 0, QUALITY, &format!("Quality of {name}"))?.max(1) as u16;
        let first = usize::from(item.key("to").text() != BAG);
        for _ in 0..copies {
            let place = if free(&player.stacks[first]).is_some() { first } else { 1 - first };
            let Some(slot) = free(&player.stacks[place]) else { bail!("There is no free slot left for {name}: remove something first.") };
            player.stacks[place][slot] = (Thing::new(kind, quality), quantity as u16);
        }
        done.push(added(name, (!single).then_some(quantity), copies));
    }
    Ok(())
}

fn change_player(player: &mut Player, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    for (key, value) in each(changes, "fields") {
        let (at, short) = match key {
            "Day" | "Hour" => continue,
            "Health" | "Stamina" | "Wellness" => {
                let value = clamp(value, 0, GOD.max(player.gauge(key)), key)?;
                player.set_gauge(key, value)?;
                done.push(format!("{key}: {value}"));
                continue;
            }
            "Minutes in this life" => {
                let (at, minutes) = (player.life.ok_or_else(|| Error::new("Unknown value Minutes in this life."))?, clamp(value, 0, 9_999_999, key)?);
                player.data.set(at, &(minutes as f32).to_le_bytes())?;
                done.push(format!("{key}: {minutes}"));
                continue;
            }
            "Level" => (player.experience + 4, false), "Experience" => (player.experience, false), "Skill points" => (player.points.ok_or_else(|| Error::new("Unknown value Skill points."))?, false),
            "Food" => (player.food, true), "Water" => (player.food + 12, true), "Items crafted" => (player.totals, false),
            "Players killed" => (player.tally, false), "Zombies killed" => (player.tally + 4, false), "Deaths" => (player.tally + 8, false), "Score" => (player.tally + 12, false),
            _ => bail!("Unknown value {key}."),
        };
        let value = clamp(value, i64::from(key == "Level"), match key { "Level" => LEVEL_MAX, "Food" | "Water" => RESERVE, "Skill points" => 99_999, _ => MOST }, key)?;
        if short { player.data.put16(at, value)?; } else { player.data.put32(at, value)?; }
        done.push(format!("{key}: {value}"));
    }
    let panels = changes.key("panels");
    for (key, value) in ["skills", "crafting", "perks"].iter().flat_map(|group| each(panels, group)) {
        let Some(skill) = key.parse().ok().and_then(|key: i32| player.skills.iter().find(|skill| skill.key == key)) else { bail!("Unknown skill {key}.") };
        let row = skill_of(skill.key).ok_or_else(|| Error::new("Unknown skill."))?;
        let value = clamp(value, 0, row[3].as_i64().unwrap_or(100).max(skill.level.into()), row[1].text())?;
        let (at, locked) = (skill.at, skill.locked);
        player.data.put32(at + 14, value)?;
        if locked && value > 0 { player.data.set(at + 13, &[0])?; }
        done.push(format!("{}: {value}", row[1].text()));
    }
    let cured: Vec<usize> = each(panels, "effects").filter(|(_, value)| !on(value)).filter_map(|(key, _)| key.parse().ok()).collect();
    for index in &cured { if let Some(buff) = player.kept.get(*index) { done.push(format!("{} cured", readable(&buff.name))); } }
    let mut index = 0;
    player.kept.retain(|buff| { index += 1; buff.name == "isPlayer" || buff.linked || !cured.contains(&(index - 1)) });
    Ok(())
}

pub(super) fn change_clock(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<bool> {
    let fields = changes.key("fields");
    if fields.key("Day").is_null() && fields.key("Hour").is_null() { return Ok(false); }
    let at = clock(data).ok_or_else(|| Error::new("The clock of this world cannot be read."))?;
    let time = data.u64(at)?;
    let day = clamp_or(fields.key("Day"), (time / DAY + 1) as i64, 1, 1_000_000, "Day")? as u64;
    let hour = clamp_or(fields.key("Hour"), (time % DAY / 1000) as i64, 0, 23, "Hour")? as u64;
    let rest = if fields.key("Hour").is_null() { time % 1000 } else { 0 };
    data.set(at, &((day - 1) * DAY + hour * 1000 + rest).to_le_bytes())?;
    done.push(format!("Day {day}, {hour}:00"));
    Ok(true)
}

fn change_rules(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<bool> {
    let known = rules(data);
    let mut changed = false;
    for (key, value) in each(changes.key("panels"), "rules") {
        let place = |kind: u8| known.iter().find(|(name, is, _)| name == key && *is == kind).map(|(_, _, at)| *at).ok_or_else(|| Error::new(format!("Unknown rule {key}.")));
        if let Some((_, name)) = SWITCHES.iter().find(|(known, _)| *known == key) {
            data.set(place(3)?, &[u8::from(on(value))])?;
            done.push(format!("{name}: {}", yes(on(value))));
        } else {
            let at = place(1)?;
            let now = i64::from(data.i32(at)?);
            let (name, low, high) = RULES.iter().map(|(known, name, names)| (*known, *name, 0, names.len() as i64 - 1)).chain(RULE_NUMBERS).find(|(known, ..)| *known == key).map(|(_, name, low, high)| (name, low, high)).ok_or_else(|| Error::new(format!("Unknown rule {key}.")))?;
            let value = clamp(value, low.min(now), high.max(now), name)?;
            data.put32(at, value)?;
            let said = RULES.iter().find(|(known, ..)| *known == key).and_then(|(_, _, names)| names.get(value as usize)).map_or(value.to_string(), |name| name.to_string());
            done.push(format!("{name}: {said}"));
        }
        changed = true;
    }
    Ok(changed)
}

/// `saveDataInfo.bin` lists every file with its size: it must follow the edit.
fn change_sizes(data: &mut Vec<u8>, sizes: &[(&str, usize)]) -> Result<bool> {
    let mut from = Reader { data, at: 0 };
    let mut found = Vec::new();
    for _ in 0..from.count()? {
        let name = from.text()?;
        let at = from.at;
        from.skip(4)?;
        if let Some((_, size)) = sizes.iter().find(|(known, _)| *known == name) { found.push((at, *size)); }
    }
    let mut changed = false;
    for (at, size) in found {
        changed |= data.u32(at)? as usize != size;
        data.put32(at, size as i64)?;
    }
    Ok(changed)
}

fn apply_counters(file: &Path, changes: &Value) -> Result {
    let mut counters = counters(files::read(file)?)?;
    let mut done = Vec::new();
    for (key, value) in each(changes.key("panels"), "counters") {
        let Some((_, _, _, unit)) = TROPHIES.iter().find(|(known, ..)| *known == key) else { bail!("Unknown trophy {key}.") };
        let Some((_, float, at)) = counters.counts.iter().find(|(known, ..)| known == key) else { bail!("Unknown trophy {key}.") };
        let value = clamp(value, 0, MOST, unit)?;
        let bytes = if *float { (value as f32 + 0.99).to_le_bytes() } else { (value as i32).to_le_bytes() };
        counters.data.set(*at, &bytes)?;
        done.push(format!("{value} {unit}"));
    }
    write(file, &counters.data)?;
    Ok(json!({ "written": [files::name_of(file)], "changes": done }))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let found = save_files(path)?;
    let several = found.iter().filter(|file| files::name_of(file).eq_ignore_ascii_case(PLAYER)).count() > 1;
    let wanted = changes.key("character").text();
    let file = found.into_iter().find(|file| id_of(file, several) == wanted).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))?;
    if files::name_of(&file).eq_ignore_ascii_case(COUNTERS) {
        return apply_counters(&file, changes);
    }
    let mut player = read_player(files::read(&file)?)?;
    let mut done = Vec::new();
    change_player(&mut player, changes, &mut done)?;
    change_items(&mut player, changes, &mut done)?;
    let data = player.packed();
    let again = read_player(data.clone())?;
    if again.stacks != player.stacks || again.worn != player.worn || again.kept.len() != player.kept.len() {
        bail!("The edited save could not be checked: nothing was written.");
    }
    let mut written = vec![(file.clone(), data.clone())];
    if let Ok(mut clock) = files::read(file.with_file_name(CLOCK)) {
        if change_clock(&mut clock, changes, &mut done)? { written.push((file.with_file_name(CLOCK), clock)); }
    }
    if let Ok(mut rules) = files::read(file.with_file_name(RULES_FILE)) {
        if change_rules(&mut rules, changes, &mut done)? { written.push((file.with_file_name(RULES_FILE), rules)); }
    }
    if let Ok(mut sizes) = files::read(file.with_file_name(SIZES)) {
        if change_sizes(&mut sizes, &[(PLAYER, data.len())])? { written.push((file.with_file_name(SIZES), sizes)); }
    }
    for (file, data) in &written { write(file, data)?; }
    Ok(json!({ "written": written.iter().map(|(file, _)| files::name_of(file)).collect::<Vec<_>>(), "changes": done }))
}

pub fn catalog() -> Value {
    Value::Object(table().rows().filter(|(_, rows)| !rows.is_empty()).map(|(category, rows)| (category.to_string(), rows.iter().map(|row| offer(row[0].clone(), row[1].text(), if row[3].is_null() { 0 } else { QUALITY as u32 }, false)).collect())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(out: &mut Vec<u8>, text: &str) { out.push(text.len() as u8); out.extend(text.bytes()); }

    fn effect(name: &str) -> Vec<u8> {
        let mut out = vec![7, 0, 0, 2, 0, 0, 0, 1];
        out.extend([0; 8]);
        out.extend([2, 0, 0, 0, 0, 0, 0, 0]);
        text(&mut out, "Shown");
        out.extend([0; 7]);
        out.extend([0; 8]);
        text(&mut out, name);
        out.extend([0; 16]);
        out
    }

    /// A player made here: no save of a player is kept with the sources.
    fn player() -> Vec<u8> {
        let mut out = b"ttp\0".to_vec();
        out.extend([VERSION, 27]);
        out.extend([0; 37]);
        out.extend([2, 0, 0, 0]);
        out.extend([0; 31]);
        out.extend([1, 6, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
        for value in [39f32, 99.0, 0.0, 0.0, 1.0, 99.0, 77.0, 50.0, 50.0] {
            out.extend([5, 0, 0, 0]);
            for number in [value, 0.0, 0.0, 99.0, 99.0, 100.0] { out.extend(number.to_le_bytes()); }
            out.extend([0; 5]);
        }
        out.extend([0; 4]);
        out.extend([2, 0, 0, 0]);
        out.extend(effect("isPlayer"));
        out.extend(effect("brokenLeg"));
        out.extend([1, 0, 0, 0]);
        text(&mut out, "food");
        out.extend([0; 20]);
        out.extend([0; 18]);
        Thing::default().write(&mut out);
        out.push(0);
        for _ in 0..3 { text(&mut out, ""); }
        out.extend([0, 0, 0, 0]);
        for value in [48i16, 0, 0, 0, 0, 0, 68, 0, 0, 0, 0, 0] { out.extend(value.to_le_bytes()); }
        for (slots, stacks) in [(8u16, vec![(Thing::new(4102, 2), 1u16)]), (32, vec![(Thing::new(5397, 0), 90), (Thing::new(4144, 100), 1)])] {
            out.extend(slots.to_le_bytes());
            for slot in 0..slots as usize { let (thing, count) = stacks.get(slot).cloned().unwrap_or_default(); thing.write(&mut out); out.extend(count.to_le_bytes()); }
            if slots == 8 { out.push(0); }
        }
        out.extend([0; 2 + 1 + 8 + 4 + 16 + 4 + 12]);
        for value in [0i32, 9, 1, 9] { out.extend(value.to_le_bytes()); }
        let worn = |out: &mut Vec<u8>| { out.push(1); for _ in 0..32 { Thing::default().write(out); } };
        worn(&mut out);
        out.extend([0; 16]);
        worn(&mut out);
        out.extend([10, 0, 0, 0, 2, 0, 0, 0, 0]);
        out.extend([0, 0, 0]);
        let known = [skills()[0][0].as_i64().unwrap() as i32, skills()[1][0].as_i64().unwrap() as i32];
        out.extend((4 + 18 * known.len() as u32).to_le_bytes());
        out.extend((known.len() as u32).to_le_bytes());
        for (key, level) in known.iter().zip([6i32, 0]) { out.extend(key.to_le_bytes()); out.push(2); out.extend(key.to_le_bytes()); out.extend([0; 5]); out.extend(level.to_le_bytes()); }
        out.extend([0; 12]);
        out.extend([2, 0, 0]);
        out.extend(5i32.to_le_bytes());
        out.extend([1, 0, 0]);
        out.extend([0; 4]);
        out.extend(41.5f32.to_le_bytes());
        out.extend([0, 88, 0, 1, 0, 0]);
        out
    }

    fn rule(out: &mut Vec<u8>, name: &str, value: Option<i32>) {
        out.extend([if value.is_some() { 1 } else { 3 }, name.len() as u8, 0]);
        text(out, name);
        match value { Some(value) => out.extend(value.to_le_bytes()), None => out.push(0) }
    }

    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("gte-seven-days-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let player = player();
            let mut sizes = vec![1, 0, 0, 0];
            text(&mut sizes, PLAYER);
            sizes.extend((player.len() as u32).to_le_bytes());
            sizes.extend([0x88; 40]);
            let mut clock = b"ttw\0\x0d\0\0\0".to_vec();
            text(&mut clock, "Alpha 14.6");
            for value in [0u32, 6, 0, 0, 16, 16, 16, 0, 4, 1234] { clock.extend(value.to_le_bytes()); }
            clock.extend(14_405u64.to_le_bytes());
            let mut rules = Vec::new();
            for (name, value) in [("GameDifficulty", Some(0)), ("EnemySpawnMode", Some(4)), ("LootAbundance", Some(100)), ("BuildCreate", None)] { rule(&mut rules, name, value); }
            let mut counters = b"ttw\0\x01\0\0\0".to_vec();
            text(&mut counters, "Alpha 14.6");
            for (name, kind) in [("ZombiesKilled", "Int"), ("KMTravelled", "Float")] { text(&mut counters, name); text(&mut counters, kind); counters.extend([0; 4]); }
            for (name, done) in [("Zombies10", 1), ("Zombies500", 0), ("Travel50", 0)] { text(&mut counters, name); counters.push(done); }
            for (name, data) in [(PLAYER, player), (SIZES, sizes), (CLOCK, clock), (RULES_FILE, rules), (COUNTERS, counters)] { std::fs::write(folder.join(name), data).unwrap(); }
            Self(folder)
        }
        fn change(&self, name: &str, mut changes: Value) -> Result { changes["character"] = name.into(); apply(&self.0, &changes) }
        fn read(&self, name: &str) -> Vec<u8> { std::fs::read(self.0.join(name)).unwrap() }
        fn player(&self) -> Player { read_player(self.read(PLAYER)).unwrap() }
    }
    impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn a_player_is_written_as_it_was_read() {
        let data = player();
        assert_eq!(read_player(data.clone()).unwrap().packed(), data);
    }

    #[test]
    fn the_player_and_his_world_change_together() {
        let folder = Folder::new("change");
        let skill = skills()[1][0].to_string();
        folder.change(PLAYER, json!({ "fields": { "Health": 100_000, "Food": 30_000, "Level": 200, "Skill points": 999, "Minutes in this life": 1249, "Day": 7, "Hour": 8 }, "quantities": { "bag:0": 9999 }, "levels": { "bag:1": 600 },
            "add": [{ "id": 4144, "category": "Weapons", "level": 600, "copies": 2, "to": "box" }], "remove": ["belt:0"],
            "panels": { "perks": { skill: 5 }, "effects": { "1": 0 }, "rules": { "EnemySpawnMode": 0, "BuildCreate": 1 }, "magazines": { "bag:1": 60_000 } } })).unwrap();
        let after = folder.player();
        assert_eq!((after.gauge("Health"), after.data.f32(after.stat("Health") + 12).unwrap(), after.kept.len()), (100_000, 100_000.0, 1));
        assert_eq!((after.data.i32(after.experience + 4).unwrap(), after.data.i32(after.points.unwrap()).unwrap(), after.skills[1].level), (200, 999, 5));
        assert_eq!(after.data.f32(after.life.unwrap()).unwrap(), 1249.0);
        assert_eq!((after.stacks[1][0].1, after.stacks[1][1].0.quality, after.stacks[1][1].0.load, after.stacks[0][0].1), (9999, 600, 60_000, 0));
        assert_eq!((after.stacks[1][3].0.kind, after.stacks[1][3].0.parts.len(), after.stacks[1][3].0.parts[0].as_ref().unwrap().quality), (4144, 4, 600));
        assert_eq!(folder.read(SIZES)[4 + 1 + PLAYER.len()..][..4], (after.data.len() as u32).to_le_bytes());
        let clock_data = folder.read(CLOCK);
        assert_eq!(clock_data.u64(clock(&clock_data).unwrap()).unwrap(), 6 * DAY + 8000);
        let data = folder.read(RULES_FILE);
        let at = |name: &str| rules(&data).into_iter().find(|(known, ..)| known == name).unwrap().2;
        assert_eq!((data.i32(at("EnemySpawnMode")).unwrap(), data[at("BuildCreate")]), (0, 1));
    }

    #[test]
    fn a_full_bag_takes_nothing_more() {
        let folder = Folder::new("full");
        assert!(folder.change(PLAYER, json!({ "add": [{ "id": 4102, "category": "Weapons", "copies": 60 }] })).unwrap_err().to_string().contains("no free slot"));
        folder.change(PLAYER, json!({ "move": { "belt:0": "box" } })).unwrap();
        assert_eq!((folder.player().stacks[0][0].1, folder.player().stacks[1][2].0.kind), (0, 4102));
    }

    #[test]
    fn a_trophy_counter_stops_just_before_the_trophy() {
        let folder = Folder::new("trophies");
        let shown = inspect(&folder.0).unwrap();
        let presets = shown["characters"][1]["presets"].as_array().unwrap().clone();
        assert_eq!(presets.iter().map(|preset| preset["name"].text()).collect::<Vec<_>>(), ["500 zombies killed", "50 km travelled"]);
        folder.change(COUNTERS, presets[0]["changes"].clone()).unwrap();
        assert_eq!(count_now(&counters(folder.read(COUNTERS)).unwrap(), "ZombiesKilled"), Some(499));
    }
}
