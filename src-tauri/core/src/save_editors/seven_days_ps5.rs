//! 7 Days to Die, Console Edition (PS5, player files of version 62).
//!
//! `Player/<account>.ttp` holds the player, `main.ttw` the clock of the world,
//! `gameOptions.sdf` its rules and `itemmappings.nim` the number of each item
//! used in this world. The layout comes from gamerpaddy/7daystodie-SaveDoctor
//! (Unlicense); the names of the items and skills from the files of the game.
use super::common::*;
use super::seven_days::{change_clock, clock_fields, rules, Reader, CLOCK, RULES_FILE};
use crate::error::{Error, Result};
use crate::js::{merge, Js};
use crate::{bail, files};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const VERSION: u8 = 62;
const NUMBERS: &str = "itemmappings.nim";
const BLOCKS: &str = "blockmappings.nim";
/// The numbers of the items start here in the list of the world.
const ITEMS_FROM: i32 = 65_536;
const ITEM: u8 = 9;
const QUALITY: i64 = 6;
const STACK: i64 = 30_000;
const MAGAZINE: i64 = 60_000;
const LEVEL_MAX: i64 = 300;
const GOD: &str = "god";
/// So little wear that no use reaches the end of it.
const NEVER: f32 = -10_000_000.0;
const PLACES: [(&str, &str); 2] = [("belt", "Toolbelt"), ("bag", "Backpack")];
const GAUGES: [&str; 4] = ["Health", "Stamina", "Water", "Food"];
const GROUPS: [(&str, &str); 4] = [("attributes", "Attributes"), ("perks", "Perks"), ("crafting", "Crafting"), ("books", "Books")];
/// (rule of the save, name, lowest, highest)
const RULE_NUMBERS: [(&str, &str, i64, i64); 4] = [
    ("LandClaimSize", "Size of a land claim (blocks)", 1, 201), ("LandClaimExpiryTime", "Days before a land claim ends", 1, 9_999), ("LandClaimDeadZone", "Blocks between two land claims", 0, 1_000),
    ("BedrollDeadZoneSize", "Blocks without zombies around a bed", 0, 200),
];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| Table::new(crate::data::text("save-editors/seven-days-to-die-ps5/items.json")))
}

fn known(group: &str) -> &'static [Value] {
    static WORLD: OnceLock<Table> = OnceLock::new();
    crate::js::list(&WORLD.get_or_init(|| Table::new(crate::data::text("save-editors/seven-days-to-die-ps5/world.json"))).0[group])
}

fn row_of(name: &str) -> Option<(&'static str, &'static Value)> {
    table().rows().find_map(|(category, rows)| rows.iter().find(|row| row[0] == name).map(|row| (category, row)))
}

/// "meleeToolTorch": "Melee tool torch".
fn readable(name: &str) -> String {
    let mut text = String::new();
    for letter in name.chars() {
        if letter.is_uppercase() && text.chars().last().is_some_and(char::is_lowercase) { text.push(' '); }
        if text.is_empty() { text.extend(letter.to_uppercase()); } else { text.extend(letter.to_lowercase()); }
    }
    text
}

/// An item that is fixed on another one has no place for more.
fn is_mod(name: &str) -> bool {
    (name.starts_with("mod") && !name.ends_with("Schematic")) || ["questWhiteRiverSupplies", "questCassadoreSupplies"].contains(&name)
}

// ---- The numbers of the items ----

/// number: name, as in the `.nim` files.
type Names = BTreeMap<i32, String>;

fn names(data: &[u8]) -> Result<Names> {
    let mut from = Reader { data, at: 4 };
    (0..from.count()?).map(|_| Ok((from.i32()?, from.text()?))).collect()
}

fn text(out: &mut Vec<u8>, text: &str) {
    let mut size = text.len();
    while size > 0x7f { out.push((size & 0x7f) as u8 | 0x80); size >>= 7; }
    out.push(size as u8);
    out.extend(text.bytes());
}

fn numbered(names: &Names) -> Vec<u8> {
    let mut out = 1i32.to_le_bytes().to_vec();
    out.extend((names.len() as i32).to_le_bytes());
    for (number, name) in names { out.extend(number.to_le_bytes()); text(&mut out, name); }
    out
}

// ---- Items ----

type Fixed = Vec<Option<Thing>>;

/// One item. `extra` and `rolled` are kept as they are: what a drone or a
/// quest writes on an item, and the values an item was found with.
#[derive(Clone, PartialEq, Debug, Default)]
struct Thing { number: i32, wear: f32, quality: u16, load: u16, extra: Vec<u8>, rolled: Option<Vec<u8>>, fixed: Option<(Fixed, Fixed)>, on: u8, ammo: u8, seed: u16, paint: Option<[u8; 8]> }

impl Thing {
    fn read(from: &mut Reader, names: &Names, depth: usize) -> Result<Self> {
        let version = from.u8()?;
        if version == 0 { return Ok(Self::default()); }
        if version != ITEM || depth > 3 { bail!("This save is not in a known format."); }
        let flags = from.u8()?;
        let number = i32::from(from.u16()?) + if flags & 1 != 0 { ITEMS_FROM } else { 0 };
        let mut thing = Self { number, wear: f32::from_bits(from.i32()? as u32), quality: from.u16()?, load: from.u16()?, ..Self::default() };
        let start = from.at;
        for _ in 0..from.u8()? {
            from.text()?;
            match from.i32()? { 0 => {} 1 | 2 => from.skip(4)?, 3 => { from.text()?; } _ => bail!("This save is not in a known format.") }
        }
        thing.extra = from.data[start..from.at].to_vec();
        if flags & 2 != 0 {
            let start = from.at;
            let count = from.u8()?;
            from.skip(usize::from(count) * 5)?;
            thing.rolled = Some(from.data[start..from.at].to_vec());
        }
        if !names.get(&number).is_some_and(|name| is_mod(name)) {
            let mut fixed = || -> Result<Fixed> { (0..from.u8()?).map(|_| Ok(if from.u8()? != 0 { Some(Self::read(from, names, depth + 1)?) } else { None })).collect() };
            thing.fixed = Some((fixed()?, fixed()?));
        }
        (thing.on, thing.ammo, thing.seed) = (from.u8()?, from.u8()?, from.u16()?);
        if from.u8()? != 0 { thing.paint = Some(from.take()?); }
        Ok(thing)
    }

    fn write(&self, out: &mut Vec<u8>) {
        if self.number == 0 { out.push(0); return; }
        let item = self.number >= ITEMS_FROM;
        out.extend([ITEM, u8::from(item) | if self.rolled.is_some() { 2 } else { 0 }]);
        out.extend(((self.number - if item { ITEMS_FROM } else { 0 }) as u16).to_le_bytes());
        out.extend(self.wear.to_le_bytes());
        out.extend(self.quality.to_le_bytes());
        out.extend(self.load.to_le_bytes());
        out.extend(&self.extra);
        out.extend(self.rolled.iter().flatten());
        if let Some((mods, looks)) = &self.fixed {
            for list in [mods, looks] {
                out.push(list.len() as u8);
                for one in list { out.push(u8::from(one.is_some())); if let Some(one) = one { one.write(out); } }
            }
        }
        out.extend([self.on, self.ammo]);
        out.extend(self.seed.to_le_bytes());
        out.push(u8::from(self.paint.is_some()));
        out.extend(self.paint.iter().flatten());
    }

    /// The item as the game makes it, with the places its quality gives.
    fn new(number: i32, row: &Value, quality: u16) -> Self {
        let fixed = (!is_mod(row[0].text())).then(|| (vec![None; number_at(row, 4)], vec![None; number_at(row, 5)]));
        let rated = number_at(row, 3) > 0;
        Self { number, quality: if rated { quality } else { 0 }, load: number_at(row, 6) as u16, extra: vec![0], fixed, seed: u16::from_le_bytes(random()).max(1), ..Self::default() }
    }
}

fn number_at(row: &Value, index: usize) -> usize { row[index].as_u64().unwrap_or(0) as usize }

type Stack = (Thing, u16);

/// A row of places: the toolbelt, the backpack or what is worn.
#[derive(Clone, PartialEq, Debug)]
struct Grid { head: Vec<u8>, stacks: Vec<Stack>, tail: Vec<u8> }

impl Grid {
    fn read(data: &[u8], names: &Names) -> Result<Self> {
        let mut from = Reader { data, at: 11 };
        let count = from.u16()?;
        if data.u32(3)?.checked_mul(data.u32(7)?) != Some(count.into()) { bail!("This save is not in a known format."); }
        let stacks = (0..count).map(|_| { let count = from.u16()?; Ok((if count > 0 { Thing::read(&mut from, names, 0)? } else { Thing::default() }, count)) }).collect::<Result<_>>()?;
        Ok(Self { head: data[..13].to_vec(), stacks, tail: data[from.at..].to_vec() })
    }

    fn write(&self) -> Vec<u8> {
        let mut out = self.head.clone();
        for (thing, count) in &self.stacks {
            out.extend(count.to_le_bytes());
            if *count > 0 { thing.write(&mut out); }
        }
        out.extend(&self.tail);
        out
    }

    fn free(&self) -> Option<usize> { self.stacks.iter().position(|(thing, count)| thing.number == 0 || *count == 0) }
}

// ---- The player ----

/// A state of the character: its name and the 24 bytes that follow.
#[derive(Clone, PartialEq, Debug)]
struct Buff { name: String, rest: Vec<u8> }

struct Skill { name: String, at: usize, level: u8 }

/// The places of what can be changed. A `Range` holds a part whose size can
/// change; its size is in the four bytes before it.
struct Player {
    data: Vec<u8>, gauges: [usize; 4], twin: Option<Range<usize>>, grids: [Grid; 3], parts: [Range<usize>; 3], tally: usize, totals: usize, life: usize, dead: usize, challenges: Vec<(String, usize)>,
    progress: usize, points: usize, skills: Vec<Skill>, effects: Range<usize>, buffs: Vec<Buff>, played: usize,
}

fn part(from: &mut Reader) -> Result<Range<usize>> {
    let size = from.count()?;
    let start = from.at;
    from.skip(size)?;
    Ok(start..from.at)
}

fn skip_account(from: &mut Reader) -> Result<()> {
    if from.u8()? != 0 { from.skip(1)?; from.text()?; from.text()?; }
    Ok(())
}

fn skip_waypoints(from: &mut Reader) -> Result<()> {
    if from.u8()? != 7 { bail!("This save is not in a known format."); }
    for _ in 0..from.u16()? {
        from.skip(12)?;
        from.text()?;
        if from.u8()? != 0 { from.text()?; skip_account(from)?; }
        from.skip(2)?;
        skip_account(from)?;
        from.skip(15)?;
    }
    Ok(())
}

fn skip_points(from: &mut Reader) -> Result<()> { let count = from.count()?; from.skip(count.saturating_mul(8)) }

fn skip_quests(from: &mut Reader) -> Result<()> {
    if from.u8()? < 5 { bail!("This save is not in a known format."); }
    let count = from.u8()?;
    from.skip(usize::from(count) * 8)?;
    for _ in 0..from.u8()? { from.skip(4)?; skip_points(from)?; }
    for _ in 0..from.u16()? {
        let size = usize::from(from.u16()?);
        from.skip(size.checked_sub(2).ok_or_else(|| Error::new("This save is not in a known format."))?)?;
    }
    for _ in 0..from.u8()? {
        from.skip(8)?;
        for _ in 0..from.u8()? { from.skip(1)?; skip_points(from)?; }
        let count = from.u8()?;
        from.skip(usize::from(count) * 8 + 4)?;
    }
    Ok(())
}

fn skip_queue(from: &mut Reader, names: &Names) -> Result<()> {
    if from.u16()? < 2 { bail!("This save is not in a known format."); }
    from.skip(7)?;
    if from.u8()? != 0 { Thing::read(from, names, 0)?; from.skip(2)?; }
    from.skip(9)?;
    if from.u8()? != 0 {
        from.skip(19)?;
        from.text()?;
        for _ in 0..from.count()? { if from.u16()? > 0 { Thing::read(from, names, 0)?; } }
    }
    Ok(())
}

fn read_challenges(from: &mut Reader) -> Result<Vec<(String, usize)>> {
    let mut found = Vec::new();
    if from.u8()? == 1 { return Ok(found); }
    for _ in 0..from.count()? {
        let version = from.u8()?;
        let name = from.text()?;
        found.push((name, from.at));
        from.skip(if version >= 2 { 3 } else { 2 })?;
        for _ in 0..from.count()? { let kind = from.u8()?; from.skip(if kind == 25 { 8 } else { 4 })?; }
    }
    for _ in 0..from.count()? { from.text()?; from.skip(4)?; }
    from.text()?;
    Ok(found)
}

fn read_player(data: Vec<u8>, names: &Names) -> Result<Player> {
    if !data.starts_with(b"ttp\0") { bail!("This is not a player of 7 Days to Die."); }
    if data.byte(4)? != VERSION { bail!("This player was saved by another version of the game: open the world once in the current version, save, then try again."); }
    let mut from = Reader { data: &data, at: 5 };
    let entity = from.u8()?;
    if !(36..=38).contains(&entity) { bail!("This save is not in a known format."); }
    from.skip(4 + 4 + 4 + 24 + 1 + 12)?;
    if from.u8()? == 0 { bail!("This save has no character yet."); }
    let version = from.i32()?;
    let mut gauges = [0; 4];
    for (index, at) in gauges.iter_mut().enumerate() {
        if from.i32()? != 6 { bail!("This save is not in a known format."); }
        *at = from.at;
        from.skip(20)?;
        if index == 1 && version <= 10 { from.skip(24)?; }
    }
    from.skip(usize::from(version >= 11) + 2)?;
    let twin = if from.u8()? != 0 && entity >= 38 { Some(part(&mut from)?) } else { None };
    from.skip(15)?;
    Thing::read(&mut from, names, 0)?;
    from.skip(1)?;
    from.text()?;
    from.text()?;
    if from.u8()? != 0 {
        let version = from.i32()?;
        from.text()?;
        from.skip(1)?;
        from.text()?;
        from.skip(1)?;
        for least in [1, 2, 3, 3, 3, 4] { if version > least { from.text()?; } }
    }
    let size = usize::from(from.u16()?);
    from.skip(size)?;
    if from.u8()? != 0 { bail!("This save is not in a known format."); }
    from.skip(28)?;
    let (belt, bag) = (part(&mut from)?, part(&mut from)?);
    for _ in 0..from.u16()? { if from.u16()? > 0 { Thing::read(&mut from, names, 0)?; } }
    for _ in 0..from.u16()? { from.text()?; }
    let beds = from.u8()?;
    from.skip(usize::from(beds) * 12 + 8 + 1 + 2 + 1 + 16 + 4)?;
    let tally = from.at;
    from.skip(16)?;
    let worn = part(&mut from)?;
    for _ in 0..from.u16()? { from.text()?; }
    from.skip(2 + 12 + 2 + 2)?;
    for _ in 0..from.u8()? { skip_queue(&mut from, names)?; }
    for _ in 0..from.u16()? { from.text()?; }
    let totals = from.at;
    from.skip(4 + 4 + 4 + 8)?;
    skip_waypoints(&mut from)?;
    skip_quests(&mut from)?;
    let life = from.at + 4;
    let dead = life + 4;
    from.skip(9)?;
    // The mark the game itself checks.
    if from.u8()? != 88 { bail!("This save is not in a known format."); }
    from.skip(1)?;
    let challenges = read_challenges(&mut from)?;
    from.skip(16)?;
    let learnt = part(&mut from)?;
    let effects = part(&mut from)?;
    part(&mut from)?;
    let count = from.u16()?;
    from.skip(usize::from(count) * 2)?;
    for _ in 0..from.u16()? { from.text()?; }
    for _ in 0..from.u16()? { from.skip(8)?; let flags = from.u16()?; if flags & 1 != 0 { from.skip(12)?; } }
    let played = from.at;
    from.skip(4)?;

    let mut from = Reader { data: &data[..learnt.end], at: learnt.start + 1 };
    let progress = from.at;
    from.skip(6)?;
    let points = from.at;
    from.skip(2)?;
    let skills = (0..from.count()?).map(|_| { from.skip(1)?; let name = from.text()?; let at = from.at; let level = from.u8()?; from.skip(4)?; Ok(Skill { name, at, level }) }).collect::<Result<_>>()?;
    let mut from = Reader { data: &data[..effects.end], at: effects.start + 1 };
    let mut buffs = Vec::new();
    for _ in 0..from.u16()? {
        let name = from.text()?;
        let start = from.at;
        from.skip(24)?;
        buffs.push(Buff { name, rest: data[start..from.at].to_vec() });
    }
    // The values of the character close the part: a wrong start would not end there.
    let values = from.at;
    for _ in 0..from.u16()? { from.text()?; from.skip(4)?; }
    if from.at != effects.end { bail!("This save is not in a known format."); }
    let effects = effects.start..values;
    let grids = [Grid::read(&data[belt.clone()], names)?, Grid::read(&data[bag.clone()], names)?, Grid::read(&data[worn.clone()], names)?];
    Ok(Player { data, gauges, twin, grids, parts: [belt, bag, worn], tally, totals, life, dead, challenges, progress, points, skills, effects, buffs, played })
}

impl Player {
    fn gauge(&self, index: usize) -> Result<i64> { Ok(self.data.f32(self.gauges[index])?.round() as i64) }

    /// The file with its parts written again, from the last one to the first.
    fn packed(&self) -> Result<Vec<u8>> {
        let mut out = self.data.clone();
        let mut change = |range: &Range<usize>, whole: usize, part: &[u8]| -> Result<()> {
            let size = out.i32(whole)? as i64 + part.len() as i64 - range.len() as i64;
            out.splice(range.clone(), part.iter().copied());
            out.put32(whole, size)
        };
        let mut effects = vec![self.data.byte(self.effects.start)?];
        effects.extend((self.buffs.len() as u16).to_le_bytes());
        for buff in &self.buffs { text(&mut effects, &buff.name); effects.extend(&buff.rest); }
        change(&self.effects, self.effects.start - 4, &effects)?;
        for index in [2, 1, 0] { change(&self.parts[index], self.parts[index].start - 4, &self.grids[index].write())?; }
        // The character of the world carries the same backpack.
        if let Some(twin) = self.twin.as_ref().filter(|twin| self.data[(*twin).clone()] == self.data[self.parts[1].clone()]) { change(twin, twin.start - 4, &self.grids[1].write())?; }
        Ok(out)
    }
}

// ---- What the interface shows ----

struct World { file: PathBuf, names: Names, blocks: Names, player: Player }

fn read_world(file: &Path) -> Result<World> {
    let folder = file.parent().and_then(Path::parent).unwrap_or(file);
    let listed = files::read(folder.join(NUMBERS)).map_err(|_| Error::new("itemmappings.nim is missing: choose the whole folder of the save, not only the player."))?;
    let names = names(&listed)?;
    let blocks = files::read(folder.join(BLOCKS)).ok().and_then(|data| self::names(&data).ok()).unwrap_or_default();
    let player = read_player(files::read(file)?, &names)?;
    Ok(World { file: file.to_path_buf(), names, blocks, player })
}

impl World {
    fn near(&self, name: &str) -> PathBuf { self.file.parent().and_then(Path::parent).unwrap_or(&self.file).join(name) }

    fn row(&self, thing: &Thing) -> Option<(&'static str, &'static Value)> { self.names.get(&thing.number).and_then(|name| row_of(name)) }

    fn name(&self, thing: &Thing) -> String {
        match self.row(thing) {
            Some((_, row)) => row[1].string(),
            None => self.names.get(&thing.number).or_else(|| self.blocks.get(&thing.number)).map_or_else(|| format!("Item {}", thing.number), |name| readable(name)),
        }
    }

    fn hand(&self, thing: &Thing) -> bool { self.names.get(&thing.number).is_some_and(|name| name.starts_with("meleeHand")) }

    fn shown(&self, thing: &Thing, at: String, count: i64) -> Value {
        let row = self.row(thing);
        let (category, stack) = row.map_or((if thing.number < ITEMS_FROM { "Blocks" } else { "Special items" }, if thing.number < ITEMS_FROM { 2 } else { 1 }), |(category, row)| (category, row[2].as_i64().unwrap_or(1)));
        let mut item = json!({ "ref": at, "id": self.names.get(&thing.number), "name": self.name(thing), "category": category, "quantity": count, "max": if stack > 1 { STACK.max(count) } else { count }, "editable": stack > 1, "stack": stack > 1, "removable": true });
        if row.is_some_and(|(_, row)| number_at(row, 3) > 0) {
            item["level"] = thing.quality.into();
            item["levelMax"] = QUALITY.max(i64::from(thing.quality)).into();
            item["durability"] = i64::from(thing.wear <= 0.0).into();
            item["durabilityMax"] = 1.into();
        }
        item
    }

    fn inventory(&self) -> Vec<Value> {
        let mut found = Vec::new();
        for (index, (key, place)) in PLACES.iter().enumerate() {
            for (slot, (thing, count)) in self.player.grids[index].stacks.iter().enumerate().filter(|(_, (thing, count))| thing.number != 0 && *count > 0 && !self.hand(thing)) {
                found.push(merge(&self.shown(thing, format!("{key}:{slot}"), i64::from(*count)), json!({ "place": if index == 0 { BAG } else { BOX }, "movable": true, "note": format!("{place}, slot {}", slot + 1) })));
            }
        }
        for (slot, (thing, _)) in self.player.grids[2].stacks.iter().enumerate().filter(|(_, (thing, count))| thing.number != 0 && *count > 0) {
            found.push(merge(&self.shown(thing, format!("worn:{slot}"), 1), json!({ "place": BAG, "worn": true, "removable": false, "note": "Worn" })));
        }
        found
    }

    fn fields(&self) -> Result<Vec<Value>> {
        let (player, data) = (&self.player, &self.player.data);
        let short = |at: usize| data.at::<2>(at).map(|two| i64::from(u16::from_le_bytes(two)));
        let mut found = vec![
            field("Level", short(player.progress)?, "Character", 1, LEVEL_MAX), noted(field("Experience to the next level", data.i32(player.progress + 2)?, "Character", 0, MOST), "1 is enough: the next thing you do gives the level."),
            field("Skill points", short(player.points)?, "Character", 0, 60_000),
        ];
        for (index, key) in GAUGES.iter().enumerate() {
            let value = player.gauge(index)?;
            found.push(noted(field(key, value, "Health", 0, 100.max(value)), "The game computes the most you can have from your level and perks."));
        }
        for (index, key) in ["Players killed", "Zombies killed", "Deaths", "Score"].iter().enumerate() { found.push(field(key, data.i32(player.tally + index * 4)?, "Statistics", 0, MOST)); }
        found.push(field("Items crafted", data.u32(player.totals)?, "Statistics", 0, MOST));
        for (key, at) in [("Distance walked", player.totals + 4), ("Longest life (minutes)", player.totals + 8), ("Minutes in this life", player.life), ("Minutes played", player.played)] { found.push(field(key, data.f32(at)? as i64, "Statistics", 0, 9_999_999)); }
        found.extend(clock_fields(&self.near(CLOCK)));
        Ok(found)
    }

    fn panels(&self) -> Vec<Value> {
        let player = &self.player;
        let mut found = Vec::new();
        for (id, title) in GROUPS {
            let lines: Vec<Value> = known(id).iter().filter_map(|row| player.skills.iter().find(|skill| row[0] == skill.name.to_lowercase().as_str()).map(|skill| {
                let most = row[2].as_i64().unwrap_or(1);
                if most == 1 { toggle(row[0].text(), row[1].text(), skill.level > 0) } else { entry(row[0].text(), row[1].text(), skill.level, 0, most.max(skill.level.into())) }
            })).collect();
            if !lines.is_empty() { found.push(panel(id, title, lines, if id == "books" { "One switch for each book read." } else { "" })); }
        }
        let lines: Vec<Value> = PLACES.iter().enumerate().flat_map(|(index, (key, _))| player.grids[index].stacks.iter().enumerate().map(move |(slot, (thing, count))| (key, slot, thing, count)))
            .filter(|(_, _, thing, count)| **count > 0 && self.row(thing).is_some_and(|(_, row)| number_at(row, 6) > 0))
            .map(|(key, slot, thing, _)| entry(format!("{key}:{slot}"), &self.name(thing), if thing.load == u16::MAX { 0 } else { thing.load }, 0, MAGAZINE)).collect();
        if !lines.is_empty() { found.push(panel("magazines", "Loaded ammunition", lines, "What is in the magazine: the weapon shoots it all before it needs to be loaded again.")); }
        let rated: Vec<f32> = player.grids.iter().flat_map(|grid| &grid.stacks).filter(|(thing, _)| thing.quality > 0).map(|(thing, _)| thing.wear).collect();
        if !rated.is_empty() { found.push(panel("wear", "Wear", vec![toggle("never", "Nothing you carry wears out", rated.iter().all(|wear| *wear < NEVER / 2.0))], "Weapons, tools and armour with a quality. Off, they are as good as new and wear out as usual.")); }
        let mut lines = vec![noted(toggle(GOD, "God mode", player.buffs.iter().any(|buff| buff.name == GOD)), "The god mode of the game itself: no damage, and health, stamina, food and water always full.")];
        lines.extend(player.buffs.iter().filter(|buff| buff.name != GOD).filter_map(|buff| known("effects").iter().find(|row| row[0] == buff.name.to_lowercase().as_str()).map(|row| toggle(&buff.name, row[1].text(), true))));
        found.push(panel("effects", "Effects on the character", lines, "Infection, broken leg… Turn one off to be cured of it."));
        let states: Vec<Value> = player.challenges.iter().filter_map(|(name, at)| player.data.byte(*at).ok().map(|state| choice(name, &readable(name), Some(state.into()), &["In progress", "Ready to claim", "Claimed"]))).collect();
        if !states.is_empty() { found.push(panel("challenges", "Challenges", states, "“Ready to claim”: open the challenges in the game to get the reward.")); }
        if let Ok(data) = files::read(self.near(RULES_FILE)) {
            let all = rules(&data);
            let place = |name: &str, kind: u8| all.iter().find(|(known, is, _)| known == name && *is == kind).map(|(_, _, at)| *at);
            let mut lines: Vec<Value> = place("BuildCreate", 3).and_then(|at| data.byte(at).ok()).map(|now| noted(toggle("BuildCreate", "Creative mode", now != 0), "Every item and block of the game for free, from the menu of the game.")).into_iter().collect();
            lines.extend(RULE_NUMBERS.iter().filter_map(|(key, name, low, high)| place(key, 1).and_then(|at| data.i32(at).ok()).map(|now| entry(key, name, now, (*low).min(now.into()), (*high).max(now.into())))));
            if !lines.is_empty() { found.push(panel("rules", "World", lines, "The rules chosen when the world was made.")); }
        }
        found
    }

    fn presets(&self, items: &[Value], fields: &[Value], panels: &[Value]) -> Vec<Value> {
        let value = |key: &str| fields.iter().find(|field| field["key"] == key).and_then(|field| field["value"].as_i64());
        let wanted = |wanted: &[(&str, i64)]| -> Map<String, Value> { wanted.iter().filter(|(key, most)| value(key).is_some_and(|now| now < *most)).map(|(key, most)| (key.to_string(), (*most).into())).collect() };
        let lines = |id: &str| panels.iter().find(|panel| panel["id"] == id).map_or(&[][..], |panel| crate::js::list(&panel["entries"]));
        let filled = |id: &str, most: &dyn Fn(&Value) -> i64| -> Map<String, Value> { lines(id).iter().filter(|line| line["value"].as_i64() < Some(most(line))).map(|line| (line["key"].string(), most(line).into())).collect() };
        let empty = |value: &Value| value.as_object().is_some_and(Map::is_empty) || value.as_array().is_some_and(Vec::is_empty);
        let mut found = Vec::new();
        let mut add = |id: &str, name: &str, icon: &str, note: &str, mut changes: Value| {
            if let Some(panels) = changes.get_mut("panels").and_then(Value::as_object_mut) { panels.retain(|_, panel| !empty(panel)); }
            if let Some(all) = changes.as_object_mut() { all.retain(|_, part| !empty(part)); }
            if !empty(&changes) { found.push(preset(id, name, icon, note, changes)); }
        };
        let most = |line: &Value| line["max"].as_i64().unwrap_or(1);
        let full = wanted(&[("Health", 100), ("Stamina", 100), ("Water", 100), ("Food", 100)]);
        let god = lines("effects").first().is_some_and(|line| line["value"] == 0);
        if god { add("god", "God mode", "shield", "The god mode of the game itself, kept in the save: no damage, and health, stamina, food and water always full. Turn it off here when you want the danger back.", json!({ "fields": full, "panels": { "effects": { "god": 1 } } })); }
        add("healthy", "Perfect health", "heart", "Health, stamina, food and water full.", json!({ "fields": full }));
        let ills: Map<String, Value> = lines("effects").iter().skip(1).filter(|line| !["buffnewbiecoat", "buffdukenote"].contains(&line["key"].text())).map(|line| (line["key"].string(), 0.into())).collect();
        add("cure", "Cure everything", "heart", "Ends the infection, the broken leg and every other effect.", json!({ "panels": { "effects": ills } }));
        add("level", "Level 300", "star", "With 999 skill points.", json!({ "fields": wanted(&[("Level", LEVEL_MAX), ("Skill points", 999)]) }));
        add("skills", "Every skill and perk", "star", "Attributes, perks, crafting skills and books at their highest level: everything can be crafted.", json!({ "panels": { "attributes": filled("attributes", &most), "perks": filled("perks", &most), "crafting": filled("crafting", &most), "books": filled("books", &most) } }));
        add("ammo", "Endless ammunition", "sword", "60,000 rounds or units of fuel already loaded in every weapon and motor tool you carry.", json!({ "panels": { "magazines": filled("magazines", &|_| MAGAZINE) } }));
        let better: Map<String, Value> = items.iter().filter(|item| item["level"].as_i64().is_some_and(|now| now < QUALITY)).map(|item| (item["ref"].string(), QUALITY.into())).collect();
        add("quality", "Best quality", "gem", "Every tool, weapon and piece of armour at quality 6, and repaired.", json!({ "levels": better }));
        add("wear", "Nothing wears out", "shield", "The weapons, tools and armour you carry never break.", json!({ "panels": { "wear": filled("wear", &|_| 1) } }));
        let more: Map<String, Value> = items.iter().filter(|item| item["editable"] == true && item["quantity"].as_i64() < Some(9999)).map(|item| (item["ref"].string(), 9999.into())).collect();
        add("stacks", "9,999 of everything", "bag", "Of every item you carry that can be stacked.", json!({ "quantities": more }));
        let room = self.player.grids[1].stacks.iter().filter(|(thing, count)| thing.number == 0 || *count == 0).count();
        let mut kit = |id: &str, name: &str, icon: &str, note: &str, list: &[(&str, i64)]| {
            let lines: Vec<Value> = list.iter().filter_map(|(key, count)| row_of(key).map(|(category, row)| (category, row, count))).filter(|(_, row, _)| !items.iter().any(|item| item["id"] == row[0]))
                .map(|(category, row, count)| json!({ "id": row[0], "name": row[1], "category": category, "copies": 1, "quantity": count, "level": QUALITY, "to": BOX })).take(room).collect();
            add(id, name, icon, note, json!({ "add": lines }));
        };
        kit("arsenal", "Best weapons and tools", "sword", "M60, tactical rifle, auto shotgun, sniper rifle, Desert Vulture, rocket launcher, chainsaw, auger, steel tools and nailgun at quality 6, as many as your backpack has room for.",
            &[("gunMGT3M60", 1), ("gunMGT2TacticalAR", 1), ("gunShotgunT3AutoShotgun", 1), ("gunRifleT3SniperRifle", 1), ("gunHandgunT3DesertVulture", 1), ("gunExplosivesT3RocketLauncher", 1), ("meleeToolAxeT3Chainsaw", 1), ("meleeToolPickT3Auger", 1), ("meleeToolAxeT2SteelAxe", 1), ("meleeToolPickT2SteelPickaxe", 1), ("meleeToolRepairT3Nailgun", 1), ("meleeWpnBladeT3Machete", 1)]);
        kit("supplies", "Ammunition and materials", "bag", "Rounds of every kind, wood, stone, iron, steel, gas, repair kits, first aid kits, coffee and Duke's tokens.",
            &[("ammo762mmBulletAP", 9999), ("ammo9mmBulletAP", 9999), ("ammo44MagnumBulletAP", 9999), ("ammoShotgunSlug", 9999), ("ammoRocketHE", 999), ("ammoGasCan", 30_000), ("resourceWood", 30_000), ("resourceRockSmall", 30_000), ("resourceForgedIron", 9999), ("resourceForgedSteel", 9999), ("resourceRepairKit", 999), ("medicalFirstAidKit", 999), ("drinkJarCoffee", 999), ("casinoCoin", 30_000)]);
        add("challenges", "Every challenge ready to claim", "check", "Then claim the rewards from the menu of the challenges.", json!({ "panels": { "challenges": lines("challenges").iter().filter(|line| line["value"] == 0).map(|line| (line["key"].string(), 1.into())).collect::<Map<String, Value>>() } }));
        if lines("rules").iter().any(|line| line["key"] == "BuildCreate" && line["value"] == 0) { add("creative", "Creative mode", "gem", "Every item and block of the game for free, from the menu of the game.", json!({ "panels": { "rules": { "BuildCreate": 1 } } })); }
        if value("Level") < Some(LEVEL_MAX) { add("trophy-level", "Level 300, one step before", "trophy", "Level 299 with 1 point of experience missing: do anything in the game and the trophy comes, with the ones for levels 7, 28, 70 and 140.", json!({ "fields": { "Level": 299, "Experience to the next level": 1 } })); }
        if lines("attributes").iter().any(|line| line["key"] == "attfortitude" && line["value"].as_i64() < Some(9)) {
            add("trophy-fortitude", "10 in Fortitude, one step before", "trophy", "Fortitude at 9, with the points for the last step: buy it in the game and the trophy comes, with the ones for 4, 6 and 8.", json!({ "fields": wanted(&[("Skill points", 20), ("Level", 30)]), "panels": { "attributes": { "attfortitude": 9 } } }));
        }
        add("trophy-life", "A life of 1,680 minutes", "trophy", "1,679 minutes counted: stay alive one more minute in the game and the trophy comes, with the ones for 60, 180 and 600 minutes.", json!({ "fields": wanted(&[("Minutes in this life", 1679)]) }));
        found
    }

    fn shown_whole(&self) -> Result {
        let (fields, items, panels) = (self.fields()?, self.inventory(), self.panels());
        let presets = self.presets(&items, &fields, &panels);
        let of = |key: &str| fields.iter().find(|field| field["key"] == key).map_or(String::new(), |field| field["value"].string());
        let world = self.file.parent().and_then(Path::parent).map(files::name_of).unwrap_or_default();
        Ok(json!({ "name": if world.is_empty() { "Survivor".into() } else { world }, "place": format!("Day {}", of("Day")), "fields": fields, "inventory": items, "canAdd": table().categories(), "separateCopies": SINGLE, "panels": panels, "panelsName": "Skills and world",
            "places": [place(BAG, "Toolbelt", self.player.grids[0].stacks.len()), place(BOX, "Backpack", self.player.grids[1].stacks.len())], "groups": [], "presets": presets,
            "about": [["Level", of("Level")], ["Zombies killed", of("Zombies killed")]],
            "warnings": ["Chests and vehicles are part of the blocks of the world: they stay as they are. Put the items in the backpack or the toolbelt.", "Zombies killed, items crafted, kilometres and deaths: the console seems to count these trophies by itself, so a number changed here may not give them."] }))
    }

    // ---- Changes ----

    fn at(&mut self, at: &str) -> Result<(usize, usize)> {
        let (key, slot) = at.split_once(':').and_then(|(key, slot)| Some((key, slot.parse::<usize>().ok()?))).ok_or_else(|| Error::new("Unknown item."))?;
        let index = if key == "worn" { 2 } else { PLACES.iter().position(|(known, _)| *known == key).ok_or_else(|| Error::new("Unknown item."))? };
        match self.player.grids[index].stacks.get(slot).filter(|(thing, count)| thing.number != 0 && *count > 0) { Some(_) => Ok((index, slot)), None => gone() }
    }

    fn change_items(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        for (at, quantity) in each(changes, "quantities") {
            let (index, slot) = self.at(at)?;
            let (thing, count) = &self.player.grids[index].stacks[slot];
            let name = self.name(thing);
            if index == 2 || self.row(thing).map_or(thing.number >= ITEMS_FROM, |(_, row)| row[2].as_i64() <= Some(1)) { bail!("{name} is counted one by one."); }
            let quantity = clamp(quantity, 1, STACK.max((*count).into()), &name)?;
            self.player.grids[index].stacks[slot].1 = quantity as u16;
            done.push(format!("{name} x{quantity}"));
        }
        for (at, quality) in each(changes, "levels") {
            let (index, slot) = self.at(at)?;
            let name = self.name(&self.player.grids[index].stacks[slot].0);
            let Some((_, row)) = self.row(&self.player.grids[index].stacks[slot].0).filter(|(_, row)| number_at(row, 3) > 0) else { bail!("{name} has no quality.") };
            let thing = &mut self.player.grids[index].stacks[slot].0;
            let quality = clamp(quality, 1, QUALITY.max(thing.quality.into()), &format!("Quality of {name}"))?;
            thing.quality = quality as u16;
            thing.wear = thing.wear.min(0.0);
            // A better item has more places for mods; none is ever taken away.
            if let Some((mods, _)) = thing.fixed.as_mut().filter(|_| quality == QUALITY) { let most = number_at(row, 4).max(mods.len()); mods.resize(most, None); }
            done.push(format!("{name}: quality {quality}"));
        }
        for at in list(changes, "repair") {
            let (index, slot) = self.at(at.text())?;
            let thing = &mut self.player.grids[index].stacks[slot].0;
            thing.wear = thing.wear.min(0.0);
            let name = self.name(&self.player.grids[index].stacks[slot].0);
            done.push(format!("{name} repaired"));
        }
        for (at, load) in each(changes.key("panels"), "magazines") {
            let (index, slot) = self.at(at)?;
            let name = self.name(&self.player.grids[index].stacks[slot].0);
            let load = clamp(load, 0, MAGAZINE, &format!("Ammunition of {name}"))?;
            self.player.grids[index].stacks[slot].0.load = load as u16;
            done.push(format!("{name}: {load} loaded"));
        }
        // What leaves its slot comes last: a "ref" is a slot.
        for at in list(changes, "remove") {
            let (index, slot) = self.at(at.text())?;
            let name = self.name(&self.player.grids[index].stacks[slot].0);
            if index == 2 { return worn(&name); }
            self.player.grids[index].stacks[slot] = Stack::default();
            done.push(format!("{name} removed"));
        }
        for (at, to_bag) in moves(changes)? {
            let (from, slot) = self.at(at)?;
            let name = self.name(&self.player.grids[from].stacks[slot].0);
            if from == 2 { return worn(&name); }
            let to = usize::from(to_bag);
            if from == to { continue; }
            let Some(room) = self.player.grids[to].free() else { done.push(format!("{name} stays where it is: there is no free slot on the other side")); continue };
            self.player.grids[to].stacks[room] = std::mem::take(&mut self.player.grids[from].stacks[slot]);
            done.push(moved(&name, to_bag, "backpack"));
        }
        for item in list(changes, "add") {
            let key = item.key("id").text();
            let Some((_, row)) = row_of(key) else { bail!("Unknown item {key}.") };
            let (name, single) = (row[1].text(), row[2].as_i64() <= Some(1));
            let quantity = if single { 1 } else { clamp_or(item.key("quantity"), 1, 1, STACK, "Quantity")? };
            let copies = clamp_or(item.key("copies"), 1, 1, 99, "Copies")?;
            let quality = clamp_or(item.key("level"), QUALITY, 0, QUALITY, &format!("Quality of {name}"))?.max(1) as u16;
            let number = self.number(key)?;
            let first = usize::from(item.key("to").text() != BAG);
            for _ in 0..copies {
                let place = if self.player.grids[first].free().is_some() { first } else { 1 - first };
                let Some(slot) = self.player.grids[place].free() else { bail!("There is no free slot left for {name}: remove something first.") };
                self.player.grids[place].stacks[slot] = (Thing::new(number, row, quality), quantity as u16);
            }
            done.push(added(name, (!single).then_some(quantity), copies));
        }
        Ok(())
    }

    /// The number of an item in this world. The list only has the items the
    /// world already used: another one takes the next number, which the game
    /// then keeps for it.
    fn number(&mut self, name: &str) -> Result<i32> {
        if let Some((number, _)) = self.names.iter().find(|(_, known)| *known == name) { return Ok(*number); }
        let next = self.names.keys().next_back().map_or(ITEMS_FROM, |last| last + 1).max(ITEMS_FROM + 1);
        if next >= ITEMS_FROM * 2 { bail!("This world has no number left for a new item."); }
        self.names.insert(next, name.into());
        Ok(next)
    }

    fn change_player(&mut self, changes: &Value, done: &mut Vec<String>) -> Result<()> {
        let player = &mut self.player;
        for (key, value) in each(changes, "fields") {
            if ["Day", "Hour"].contains(&key) { continue; }
            if let Some(index) = GAUGES.iter().position(|known| *known == key) {
                let value = clamp(value, 0, 100.max(player.gauge(index)?), key)?;
                player.data.set(player.gauges[index], &(value as f32).to_le_bytes())?;
                // A dead character with health would wait for a bed that never comes.
                if index == 0 && value > 0 { player.data.set(player.dead, &[0])?; }
                done.push(format!("{key}: {value}"));
                continue;
            }
            let (at, kind, low, high) = match key {
                "Level" => (player.progress, 'h', 1, LEVEL_MAX), "Experience to the next level" => (player.progress + 2, 'i', 0, MOST), "Skill points" => (player.points, 'h', 0, 60_000),
                "Players killed" => (player.tally, 'i', 0, MOST), "Zombies killed" => (player.tally + 4, 'i', 0, MOST), "Deaths" => (player.tally + 8, 'i', 0, MOST), "Score" => (player.tally + 12, 'i', 0, MOST),
                "Items crafted" => (player.totals, 'i', 0, MOST), "Distance walked" => (player.totals + 4, 'f', 0, 9_999_999), "Longest life (minutes)" => (player.totals + 8, 'f', 0, 9_999_999),
                "Minutes in this life" => (player.life, 'f', 0, 9_999_999), "Minutes played" => (player.played, 'f', 0, 9_999_999), _ => bail!("Unknown value {key}."),
            };
            let value = clamp(value, low, high, key)?;
            match kind { 'h' => player.data.put16(at, value)?, 'f' => player.data.set(at, &(value as f32).to_le_bytes())?, _ => player.data.put32(at, value)? }
            done.push(format!("{key}: {value}"));
        }
        let panels = changes.key("panels");
        for (group, _) in GROUPS {
            for (key, value) in each(panels, group) {
                let row = known(group).iter().find(|row| row[0] == key).ok_or_else(|| Error::new(format!("Unknown skill {key}.")))?;
                let skill = player.skills.iter().find(|skill| skill.name.eq_ignore_ascii_case(key)).ok_or_else(|| Error::new(format!("Unknown skill {key}.")))?;
                let value = clamp(value, 0, row[2].as_i64().unwrap_or(1).max(skill.level.into()), row[1].text())?;
                player.data.set(skill.at, &[value as u8])?;
                done.push(format!("{}: {value}", row[1].text()));
            }
        }
        for (key, value) in each(panels, "challenges") {
            let (name, at) = player.challenges.iter().find(|(name, _)| name == key).ok_or_else(|| Error::new(format!("Unknown challenge {key}.")))?;
            player.data.set(*at, &[clamp(value, 0, 2, name)? as u8])?;
            done.push(format!("{}: {}", readable(name), ["in progress", "ready to claim", "claimed"][player.data.byte(*at)? as usize]));
        }
        for (key, value) in each(panels, "effects") {
            let has = player.buffs.iter().any(|buff| buff.name == key);
            if key == GOD && on(value) && !has {
                // One dose, started, without an end, given by nobody.
                let mut rest = vec![1, 0, 0, 0, 0, 255, 255, 255, 255, 1];
                rest.resize(24, 0);
                player.buffs.push(Buff { name: GOD.into(), rest });
                done.push("God mode: on".into());
            } else if !on(value) && has {
                player.buffs.retain(|buff| buff.name != key);
                done.push(if key == GOD { "God mode: off".into() } else { format!("{} cured", known("effects").iter().find(|row| row[0] == key.to_lowercase().as_str()).map_or(readable(key), |row| row[1].string())) });
            }
        }
        if let Some(value) = panels.key("wear").get("never") {
            for (thing, _) in player.grids.iter_mut().flat_map(|grid| &mut grid.stacks).filter(|(thing, _)| thing.quality > 0) { thing.wear = if on(value) { NEVER } else { 0.0 }; }
            done.push(format!("Nothing wears out: {}", yes(on(value))));
        }
        Ok(())
    }
}

const SINGLE: [&str; 5] = ["Weapons", "Mods", "Tools", "Armour", "Vehicles"];

fn change_rules(data: &mut [u8], changes: &Value, done: &mut Vec<String>) -> Result<bool> {
    let all = rules(data);
    let mut changed = false;
    for (key, value) in each(changes.key("panels"), "rules") {
        let place = |kind: u8| all.iter().find(|(name, is, _)| name == key && *is == kind).map(|(_, _, at)| *at).ok_or_else(|| Error::new(format!("Unknown rule {key}.")));
        if key == "BuildCreate" {
            data.set(place(3)?, &[u8::from(on(value))])?;
            done.push(format!("Creative mode: {}", yes(on(value))));
        } else {
            let (_, name, low, high) = RULE_NUMBERS.iter().find(|(known, ..)| *known == key).ok_or_else(|| Error::new(format!("Unknown rule {key}.")))?;
            let at = place(1)?;
            let now = i64::from(data.i32(at)?);
            let value = clamp(value, (*low).min(now), (*high).max(now), name)?;
            data.put32(at, value)?;
            done.push(format!("{name}: {value}"));
        }
        changed = true;
    }
    Ok(changed)
}

/// The list of saves of the game shows the level written next to the player.
fn change_card(data: &[u8], level: i64) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(data).ok()?;
    let start = text.find(" level=\"")? + 8;
    let end = start + text[start..].find('"')?;
    Some(format!("{}{level}{}", &text[..start], &text[end..]).into_bytes())
}

// ---- The editor ----

pub fn is_save(name: &str) -> bool { name.to_ascii_lowercase().ends_with(".ttp") && !name.eq_ignore_ascii_case("primary.ttp") }

pub fn save_files(path: &Path) -> Result<Vec<PathBuf>> {
    let wanted = "No player of 7 Days to Die here: choose the whole folder of the decrypted save (it holds “Saves”).";
    // The file that was chosen can be any one of the world.
    let folder = if files::is_file(path) && !is_save(&files::name_of(path)) { path.parent().unwrap_or(path) } else { path };
    Ok(saves_under(folder, &is_save, wanted)?.into_iter().filter(|file| is_save(&files::name_of(file))).collect())
}

pub fn files_of(path: &Path) -> Result<Vec<PathBuf>> {
    Ok(save_files(path)?.into_iter().flat_map(|file| {
        let world = file.parent().and_then(Path::parent).unwrap_or(&file).to_path_buf();
        let near: Vec<PathBuf> = [CLOCK, RULES_FILE, NUMBERS].iter().map(|name| world.join(name)).chain([card_of(&file)]).filter(|file| files::is_file(file)).collect();
        std::iter::once(file).chain(near)
    }).collect())
}

fn card_of(file: &Path) -> PathBuf { file.with_file_name(format!("{}.meta", files::name_of(file))) }

/// A world and a player: the name of the account stays out of what is shown.
fn id_of(found: &[PathBuf], file: &Path) -> String {
    let world = |file: &Path| file.parent().and_then(Path::parent).map(files::name_of).unwrap_or_default();
    let name = world(file);
    let twins: Vec<&PathBuf> = found.iter().filter(|other| world(other) == name).collect();
    if twins.len() < 2 { return name; }
    format!("{name} ({})", twins.iter().position(|other| other.as_path() == file).unwrap_or(0) + 1)
}

pub fn inspect(path: &Path) -> Result {
    let found = save_files(path)?;
    let (mut characters, mut failed) = (Vec::new(), None);
    for file in &found {
        match read_world(file).and_then(|world| world.shown_whole()) {
            Ok(mut one) => { let id = id_of(&found, file); one["id"] = id.clone().into(); one["file"] = id.into(); characters.push(one); }
            Err(error) => { failed.get_or_insert(error); }
        }
    }
    if characters.is_empty() { return Err(failed.unwrap_or_else(|| Error::new("This save has no character yet."))); }
    Ok(json!({ "editor": "seven-days-to-die-ps5", "characters": characters }))
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let found = save_files(path)?;
    let wanted = changes.key("character").text();
    let file = found.iter().find(|file| id_of(&found, file) == wanted).ok_or_else(|| Error::new(format!("{wanted} is not in this save.")))?;
    let found_file = file.clone();
    let mut world = read_world(file)?;
    let (numbers, mut done) = (world.names.clone(), Vec::new());
    world.change_player(changes, &mut done)?;
    world.change_items(changes, &mut done)?;
    let data = world.player.packed()?;
    let again = read_player(data.clone(), &world.names)?;
    if again.grids != world.player.grids || again.buffs != world.player.buffs || again.skills.len() != world.player.skills.len() {
        bail!("The edited save could not be checked: nothing was written.");
    }
    // The list of numbers goes first: a player must never name an unknown one.
    let mut written = Vec::new();
    if world.names != numbers { written.push((world.near(NUMBERS), numbered(&world.names))); }
    written.push((file.clone(), data));
    if let Some(card) = changes.key("fields").get("Level").and_then(|_| files::read(card_of(file)).ok()).and_then(|card| change_card(&card, i64::from(again.data.at::<2>(again.progress).map(u16::from_le_bytes).unwrap_or(1)))) { written.push((card_of(file), card)); }
    if let Ok(mut clock) = files::read(world.near(CLOCK)) { if change_clock(&mut clock, changes, &mut done)? { written.push((world.near(CLOCK), clock)); } }
    if let Ok(mut rules) = files::read(world.near(RULES_FILE)) { if change_rules(&mut rules, changes, &mut done)? { written.push((world.near(RULES_FILE), rules)); } }
    for (file, data) in &written { write(file, data)?; }
    Ok(json!({ "written": written.iter().map(|(file, _)| if is_save(&files::name_of(file)) { "the player".into() } else if *file == card_of(&found_file) { "the card of the player".into() } else { files::name_of(file) }).collect::<Vec<_>>(), "changes": done }))
}

pub fn catalog() -> Value {
    Value::Object(table().rows().filter(|(_, rows)| !rows.is_empty()).map(|(category, rows)| (category.to_string(), rows.iter().map(|row| offer(row[0].clone(), row[1].text(), if number_at(row, 3) > 0 { QUALITY as u32 } else { 0 }, false)).collect())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "Test world";

    fn grid(version: u8, slots: usize, stacks: &[Stack]) -> Vec<u8> {
        let mut out = vec![version, 2, 0];
        for value in [slots as i32, 1] { out.extend(value.to_le_bytes()); }
        out.extend((slots as u16).to_le_bytes());
        for slot in 0..slots {
            let (thing, count) = stacks.get(slot).cloned().unwrap_or_default();
            out.extend(count.to_le_bytes());
            if count > 0 { thing.write(&mut out); }
        }
        out.extend([0; 11]);
        out
    }

    fn whole(out: &mut Vec<u8>, part: &[u8]) { out.extend((part.len() as i32).to_le_bytes()); out.extend(part); }

    /// A player made here: no save of a player is kept with the sources.
    fn player() -> Vec<u8> {
        let worn = Thing { number: ITEMS_FROM + 1, extra: vec![0], fixed: Some((vec![], vec![])), ..Thing::default() };
        let gun = Thing { number: ITEMS_FROM + 2, wear: 120.0, quality: 2, load: 5, extra: vec![0], fixed: Some((vec![Some(Thing { number: ITEMS_FROM + 3, extra: vec![0], ..Thing::default() }), None], vec![None])), ..Thing::default() };
        let bag = grid(2, 6, &[(worn.clone(), 40), (gun, 1)]);
        let mut out = b"ttp\0".to_vec();
        out.extend([VERSION, 38]);
        out.extend([0; 49]);
        out.push(1);
        out.extend(11i32.to_le_bytes());
        for value in [50f32, 60.0, 70.0, 80.0] { out.extend(6i32.to_le_bytes()); for number in [value, 0.0, 100.0, 100.0, 100.0] { out.extend(number.to_le_bytes()); } }
        out.extend([35, 0, 0, 1]);
        whole(&mut out, &bag);
        out.extend([0; 15]);
        worn.write(&mut out);
        out.push(0);
        text(&mut out, "Somebody");
        text(&mut out, "");
        out.push(0);
        out.extend([0; 3 + 28]);
        whole(&mut out, &grid(1, 4, &[]));
        whole(&mut out, &bag);
        out.extend([0; 5 + 32 + 16]);
        whole(&mut out, &grid(6, 3, &[]));
        out.extend([0; 2 + 18 + 1 + 2 + 20]);
        out.extend([7, 0, 0, 5, 0, 0, 0, 0, 0]);
        out.extend([0, 0, 0, 0, 0, 0, 0, 0, 0, 88, 0]);
        out.push(2);
        out.extend(1i32.to_le_bytes());
        out.push(2);
        text(&mut out, "craftbow");
        out.extend([0, 0, 1, 1, 0, 0, 0, 4, 0, 0, 0, 0]);
        out.extend([0; 4 + 1 + 16]);
        let mut learnt = vec![3, 7, 0, 0x10, 0x27, 0, 0, 4, 0];
        let skills = ["attfortitude", "perkdeadeye", "craftingblades"];
        learnt.extend((skills.len() as i32).to_le_bytes());
        for name in skills { learnt.push(1); text(&mut learnt, name); learnt.extend([1, 0, 0, 0, 0]); }
        learnt.extend([0; 4]);
        whole(&mut out, &learnt);
        let mut effects = vec![3, 1, 0];
        text(&mut effects, "buffLegBroken");
        effects.extend([0; 24]);
        effects.extend([1, 0]);
        text(&mut effects, "$value");
        effects.extend([0; 4]);
        whole(&mut out, &effects);
        whole(&mut out, &[0; 27]);
        out.extend([0; 6 + 4]);
        out
    }

    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("gte-seven-ps5-{}-{name}", std::process::id()));
            let world = root.join("Saves/Navezgane").join(ID);
            std::fs::create_dir_all(world.join("Player")).unwrap();
            let used = [(1, "resourceWood"), (2, "gunHandgunT1Pistol"), (3, "modGunLaserSight")];
            std::fs::write(world.join(NUMBERS), numbered(&used.into_iter().map(|(number, name)| (ITEMS_FROM + number, name.to_string())).collect())).unwrap();
            std::fs::write(world.join("Player/EOS_test.ttp"), player()).unwrap();
            std::fs::write(world.join("Player/EOS_test.ttp.meta"), "<p name=\"x\" level=\"7\" distance=\"1\" />").unwrap();
            Self(root)
        }
        fn change(&self, mut changes: Value) -> Result { changes["character"] = ID.into(); apply(&self.0, &changes) }
        fn world(&self) -> World { read_world(&save_files(&self.0).unwrap()[0]).unwrap() }
        fn seen(&self) -> Value { inspect(&self.0).unwrap()["characters"][0].clone() }
    }
    impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    #[test]
    fn a_player_is_written_as_it_was_read() {
        let folder = Folder::new("same");
        assert_eq!(folder.world().player.packed().unwrap(), player());
        assert_eq!(folder.seen()["name"], ID);
    }

    #[test]
    fn a_player_changes() {
        let folder = Folder::new("change");
        folder.change(json!({ "fields": { "Level": 300, "Skill points": 999, "Health": 100 }, "quantities": { "bag:0": 9999 }, "levels": { "bag:1": 6 }, "panels": { "attributes": { "attfortitude": 10 }, "magazines": { "bag:1": 60_000 }, "effects": { "god": 1, "buffLegBroken": 0 }, "challenges": { "craftbow": 1 }, "wear": { "never": 1 } },
            "add": [{ "id": "gunMGT3M60", "level": 6 }, { "id": "resourceWood", "quantity": 50, "to": "box" }] })).unwrap();
        let world = folder.world();
        let player = &world.player;
        assert_eq!((player.gauge(0).unwrap(), player.skills[0].level, player.buffs.len(), player.buffs[0].name.as_str()), (100, 10, 1, GOD));
        assert_eq!(player.grids[1].stacks[0].1, 9999);
        let gun = &player.grids[1].stacks[1].0;
        assert_eq!((gun.quality, gun.load, gun.wear < 0.0, gun.fixed.as_ref().unwrap().0.len(), gun.fixed.as_ref().unwrap().0[0].is_some()), (6, 60_000, true, 4, true));
        // The weapon the world never had takes a new number, the wood keeps its own.
        assert_eq!((world.names[&(ITEMS_FROM + 4)].as_str(), player.grids[1].stacks[2].0.number, world.names.len()), ("gunMGT3M60", ITEMS_FROM + 4, 4));
        assert_eq!(player.data[player.twin.clone().unwrap()], player.data[player.parts[1].clone()]);
        assert!(std::fs::read_to_string(card_of(&world.file)).unwrap().contains("level=\"300\""));
    }

    #[test]
    fn every_button_can_be_pressed() {
        let folder = Folder::new("presets");
        let presets = crate::js::list(&folder.seen()["presets"]).to_vec();
        assert!(["god", "cure", "level", "skills", "ammo", "quality", "arsenal", "challenges", "trophy-level", "trophy-fortitude"].iter().all(|id| presets.iter().any(|preset| preset["id"] == *id)));
        for preset in presets { folder.change(preset["changes"].clone()).unwrap_or_else(|error| panic!("{}: {error}", preset["id"])); }
    }

    #[test]
    fn a_wrong_change_or_version_is_refused() {
        let folder = Folder::new("wrong");
        for changes in [json!({ "add": [{ "id": "nothing" }] }), json!({ "quantities": { "bag:1": 5 } }), json!({ "remove": ["bag:5"] }), json!({ "panels": { "perks": { "perknothing": 1 } } }), json!({ "add": [{ "id": "gunMGT3M60", "copies": 50 }] })] { assert!(folder.change(changes).is_err()); }
        assert_eq!(folder.world().player.data, player());
        let mut other = player();
        other[4] = 58;
        std::fs::write(&save_files(&folder.0).unwrap()[0], other).unwrap();
        assert!(inspect(&folder.0).unwrap_err().to_string().contains("another version"));
    }
}
