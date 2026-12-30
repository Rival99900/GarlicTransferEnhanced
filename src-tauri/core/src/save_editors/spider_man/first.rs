//! The first game and Miles Morales: the inventories are lists of things, each
//! with its size, and the numbers of the things are written high byte first.
use super::super::common::*;
use super::super::simple::*;
use super::dat1::{odd, File};
use super::{identity, known, places, PLENTY};
use crate::error::Result;
use crate::js::Js;
use crate::{bail, files};
use serde_json::{json, Value};
use std::path::Path;

/// The part of the inventories, and the word before each one.
const HERO: u32 = 0x00D0_A9DF;
const LIST: &[u8] = b"TVNI";

mod kind {
    /// (kind, the values that are written, what follows the number)
    pub type Kind = (u32, &'static [u8], &'static [u8]);
    pub const SUIT: Kind = (0x7F81_A0AE, &[0x7F], &[0; 6]);
    pub const POWER: Kind = (0xE31F_B216, &[0x3F], &[0; 5]);
    pub const SKILL: Kind = (0xA7E9_7888, &[0xFF, 0x07], &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0]);
    pub const COUNTED: u32 = 0xC69D_8B53;
}

const SKILL_POINTS: u64 = 0x8CA2_7088_A148_27DA;

/// (id of the game, its name in the table, its file, what it counts)
struct Game { id: &'static str, table: &'static str, file: &'static str, hero: &'static str, counted: &'static [(u64, &'static str, &'static str)], what: &'static str }

const TOKENS: &str = "Tokens";
const ONE: Game = Game {
    id: "spider-man", table: "one", file: "i20-s.save", hero: "Peter Parker",
    counted: &[(0x9245_3B45_C4AA_B55F, "Tokens 1", TOKENS), (0x88A9_46F6_01AC_FAE8, "Tokens 2", TOKENS), (0x89E6_9A8D_1D66_F952, "Tokens 3", TOKENS), (0xBD2B_928B_34E5_7585, "Tokens 4", TOKENS), (0xB0CD_5867_26EE_CF10, "Tokens 5", TOKENS), (0x9B2B_1D44_C9A0_BC2B, "Tokens 6", TOKENS)],
    what: "The Base, Challenge, Crime, Landmark, Research and Backpack Tokens: the save does not say which is which.",
};
const MILES: Game = Game {
    id: "spider-man-miles-morales", table: "miles", file: "i31-s.save", hero: "Miles Morales",
    counted: &[(0x923D_FBB3_BAAC_C5D5, "Tokens or Tech Parts 1", TOKENS), (0x823A_6E29_F278_5BD0, "Tokens or Tech Parts 2", TOKENS)],
    what: "The Activity Tokens and the Tech Parts: the save does not say which is which.",
};

// ---- The inventories ----

struct Thing { kind: u32, data: Vec<u8> }

impl Thing {
    /// The first bytes say which values are written: seven for each byte.
    fn head(&self) -> usize { 1 + usize::from(self.data.first().is_some_and(|first| first & 0x80 != 0)) }
    fn id(&self) -> u64 { self.data.at::<8>(self.head() + 8).map_or(0, u64::from_be_bytes) }
    fn count(&self) -> u32 { self.data.u32(self.head() + 16).unwrap_or(0) }
    fn set_count(&mut self, count: i64) -> Result<()> { let at = self.head() + 16; self.data.put32(at, count) }
    fn place(&self) -> u16 { self.data.at::<2>(self.head() + 20).map_or(0, u16::from_be_bytes) }

    fn new(kind: kind::Kind, id: u64, inventory: usize, count: u32, place: u16) -> Self {
        let mut data = kind.1.to_vec();
        data.extend(identity(id, inventory).to_le_bytes());
        data.extend(id.to_be_bytes());
        data.extend(count.to_le_bytes());
        data.extend(place.to_be_bytes());
        data.extend(kind.2);
        Self { kind: kind.0, data }
    }
}

struct Inventory { name: [u8; 4], things: Vec<Thing>, rest: Vec<u8> }

struct Hero { inventories: Vec<Inventory>, rest: Vec<u8> }

impl Hero {
    fn read(data: &[u8]) -> Result<Self> {
        let (mut at, mut inventories) = (0, Vec::new());
        while data.get(at + 8..at + 12) == Some(LIST) {
            let end = at + 8 + data.u32(at + 4)? as usize;
            let mut next = at + 16;
            let mut things = Vec::new();
            for _ in 0..data.u32(at + 12)? {
                let size = data.u32(next + 4)? as usize;
                things.push(Thing { kind: data.u32(next)?, data: data.get(next + 8..next + 8 + size).ok_or_else(odd)?.to_vec() });
                next += 8 + size;
            }
            inventories.push(Inventory { name: data.at(at)?, things, rest: data.get(next..end).ok_or_else(odd)?.to_vec() });
            at = end;
        }
        let hero = Self { inventories, rest: data[at..].to_vec() };
        if hero.inventories.is_empty() || hero.write() != data { return Err(odd()) }
        Ok(hero)
    }

    fn write(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for one in &self.inventories {
            let size = 8 + one.things.iter().map(|thing| thing.data.len() + 8).sum::<usize>() + one.rest.len();
            out.extend(one.name);
            out.extend((size as u32).to_le_bytes());
            out.extend(LIST);
            out.extend((one.things.len() as u32).to_le_bytes());
            for thing in &one.things {
                out.extend(thing.kind.to_le_bytes());
                out.extend((thing.data.len() as u32).to_le_bytes());
                out.extend(&thing.data);
            }
            out.extend(&one.rest);
        }
        out.extend(&self.rest);
        out
    }

    fn things(&self) -> impl Iterator<Item = &Thing> { self.inventories.iter().flat_map(|one| &one.things) }
    fn has(&self, id: u64) -> bool { self.things().any(|thing| thing.id() == id) }
    fn counted(&self, id: u64) -> Option<u32> { self.things().find(|thing| thing.kind == kind::COUNTED && thing.id() == id).map(Thing::count) }

    fn count(&mut self, id: u64, count: i64) -> Result<()> {
        self.inventories.iter_mut().flat_map(|one| &mut one.things).find(|thing| thing.kind == kind::COUNTED && thing.id() == id).ok_or_else(odd)?.set_count(count)
    }

    /// One more thing in an inventory; nothing when it is there.
    fn give(&mut self, kind: kind::Kind, id: u64, inventory: usize, count: u32) -> Result<bool> {
        let Some(one) = self.inventories.get_mut(inventory) else { return Err(odd()) };
        if let Some(thing) = one.things.iter_mut().find(|thing| thing.id() == id) {
            let more = thing.count() < count;
            if more { thing.set_count(count.into())?; }
            return Ok(more);
        }
        let last = one.things.iter().map(Thing::place).max().ok_or_else(odd)?;
        one.things.push(Thing::new(kind, id, inventory, count, last.checked_add(1).ok_or_else(odd)?));
        Ok(true)
    }

    /// The gadgets that hold something: (where their number is, how many)
    fn ammo(&self) -> Vec<(usize, u32)> {
        const LINE: usize = 12;
        let rest = &self.inventories[0].rest;
        (0..rest.len() / LINE).map(|line| line * LINE).filter(|at| rest.u64(*at).is_ok_and(|id| id != 0)).filter_map(|at| Some((at + 8, rest.u32(at + 8).ok()?))).filter(|line| line.1 > 0).collect()
    }
}

/// (id, title, kind) of what can be opened at once.
const GROUPS: [(&str, &str, kind::Kind); 2] = [("skills", "Every skill and gadget upgrade", kind::SKILL), ("powers", "Every suit power and suit mod", kind::POWER)];

impl Hero {
    fn missing(&self, game: &Game, group: &str) -> (usize, usize) {
        let all: Vec<_> = known(game.table, group).collect();
        (all.iter().filter(|(id, row)| places(row).any(|(inventory, _)| !self.inventories.get(inventory).is_some_and(|one| one.things.iter().any(|thing| thing.id() == *id)))).count(), all.len())
    }
}

// ---- The page ----

fn inspect(game: &Game, path: &Path) -> Result {
    let (file, _, hero) = read(game, path)?;
    let file = files::name_of(&file);
    let mut sheet = Sheet { id: file.clone(), file, name: game.hero.into(), place: "One save".into(), panels_name: "Suits and skills", ..Sheet::default() };
    let points = hero.counted(SKILL_POINTS);
    if let Some(points) = points { sheet.fields.push(labeled(field("points", points, "Progress", 0, PLENTY), "Skill points")) }
    for (id, label, group) in game.counted {
        if let Some(count) = hero.counted(*id) { sheet.fields.push(noted(labeled(field(&format!("{id:016x}"), count, group, 0, PLENTY), label), game.what)) }
    }
    let suits: Vec<Value> = known(game.table, "suits").map(|(id, row)| toggle(row[0].text(), row[1].text(), hero.has(id))).collect();
    let owned = suits.iter().filter(|suit| suit["value"] == 1).count();
    sheet.about.push(json!(["Suits", format!("{owned} / {}", suits.len())]));
    sheet.panels.push(panel("suits", "Suits", suits, "A suit you own stays yours. A few have no known name."));
    let groups: Vec<Value> = GROUPS.iter().filter_map(|(id, title, _)| {
        let (left, all) = hero.missing(game, id);
        (all > 0).then(|| noted(toggle(id, title, left == 0), &format!("{} of {all}", all - left)))
    }).collect();
    sheet.panels.push(panel("unlocks", "Skills", groups, "What is open stays open."));
    let ammo: Vec<Value> = hero.ammo().iter().enumerate().map(|(index, (at, count))| entry(at, &format!("Gadget {}", index + 1), *count, 0, FULL.max((*count).into()))).collect();
    let refill: serde_json::Map<String, Value> = ammo.iter().filter(|line| line["value"].as_i64() < Some(FULL)).map(|line| (line["key"].string(), FULL.into())).collect();
    if !ammo.is_empty() { sheet.panels.push(panel("ammo", "Gadget ammo", ammo, "The game can bring it back to what a gadget holds.")) }
    let mut rich: Vec<(String, i64)> = game.counted.iter().map(|one| (format!("{:016x}", one.0), PLENTY)).collect();
    rich.push(("points".into(), POINTS));
    let rich = sheet.below(&rich.iter().map(|(key, value)| (key.as_str(), *value)).collect::<Vec<_>>());
    sheet.button("money", "All the tokens and skill points", "coin", "9,999 of each token and 99 skill points, to buy every suit, gadget and skill.", json!({ "fields": rich }));
    let suits = sheet.unticked(&["suits"]);
    sheet.button("outfits", "Every suit", "head", "Every suit of the game and of its DLC goes into your list.", json!({ "panels": suits }));
    let skills = sheet.unticked(&["unlocks"]);
    sheet.button("skills", "Every skill, suit power and suit mod", "sword", "The best Spider-Man: everything the skill trees and the suits can open.", json!({ "panels": skills }));
    if !refill.is_empty() { sheet.button("god", "Never run out of gadgets", "shield", "99 in each gadget that still holds something.", json!({ "panels": { "ammo": refill } })) }
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. The game keeps no health in its saves, so there is no god mode: choose the easiest difficulty in its options.".into());
    Ok(json!({ "editor": game.id, "characters": [sheet.json()] }))
}

const FULL: i64 = 99;
const POINTS: i64 = 99;

fn read(game: &Game, path: &Path) -> Result<(std::path::PathBuf, File, Hero)> {
    let file = file_of(path, &|name| name.eq_ignore_ascii_case(game.file), &format!("No {} here: choose the decrypted save of the game.", game.file))?;
    let mut save = File::read(&files::read(&file)?)?;
    let hero = Hero::read(save.part(HERO).ok_or_else(odd)?)?;
    Ok((file, save, hero))
}

fn apply(game: &Game, path: &Path, changes: &Value) -> Result {
    let (file, mut save, mut hero) = read(game, path)?;
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        let (id, label) = if key == "points" { (SKILL_POINTS, "Skill points") } else {
            let Some(one) = game.counted.iter().find(|one| format!("{:016x}", one.0) == key) else { bail!("Unknown value {key}.") };
            (one.0, one.1)
        };
        let most = PLENTY.max(hero.counted(id).unwrap_or(0).into());
        let count = clamp(value, 0, most, label)?;
        hero.count(id, count)?;
        done.push(format!("{label} = {count}"));
    }
    let panels = changes.key("panels");
    let (mut suits, held) = (Vec::new(), hero.ammo());
    for (key, value) in each(panels, "suits") {
        let Some((id, row)) = known(game.table, "suits").find(|suit| suit.1[0] == key) else { bail!("Unknown suit {key}.") };
        let owned = hero.has(id);
        if !on(value) && owned { bail!("{} stays yours: the game does not take suits back.", row[1].text()); }
        if on(value) && !owned && hero.give(kind::SUIT, id, 0, 1)? { suits.push(format!("{}: yours", row[1].text())); }
    }
    counted(&mut done, "Suits", suits);
    for (key, value) in each(panels, "unlocks") {
        let Some((_, title, kind)) = GROUPS.iter().find(|group| group.0 == key) else { bail!("Unknown value {key}.") };
        if !on(value) { bail!("What is open stays open."); }
        let mut opened = 0;
        for (id, row) in known(game.table, key) {
            for (inventory, count) in places(row) { opened += usize::from(hero.give(*kind, id, inventory, count)?); }
        }
        done.push(format!("{title}: {opened} opened"));
    }
    let mut ammo = Vec::new();
    for (key, value) in each(panels, "ammo") {
        let Some(index) = held.iter().position(|line| line.0.to_string() == key) else { bail!("Unknown gadget {key}.") };
        let count = clamp(value, 0, FULL.max(held[index].1.into()), "Ammo")?;
        hero.inventories[0].rest.put32(held[index].0, count)?;
        ammo.push(format!("Gadget {}: {count}", index + 1));
    }
    counted(&mut done, "Gadget ammo", ammo);
    let part = hero.write();
    *save.part(HERO).ok_or_else(odd)? = part.clone();
    let written = keep(&file, &save.write()?, |data| if File::read(data)?.part(HERO) == Some(&mut part.clone()) && Hero::read(&part).is_ok() { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

macro_rules! game {
    ($name:ident, $game:ident) => {
        pub mod $name {
            use super::*;
            pub fn inspect(path: &Path) -> Result { super::inspect(&$game, path) }
            pub fn apply(path: &Path, changes: &Value) -> Result { super::apply(&$game, path, changes) }
        }
    };
}
game!(one, ONE);
game!(miles, MILES);

#[cfg(test)]
mod tests {
    use super::super::dat1::tests as made;
    use super::*;

    #[test]
    fn suits_skills_and_tokens_are_added() {
        let folder = tests_folder("spider-man-1");
        let mut things = vec![Thing::new(kind::SUIT, known("one", "suits").next().unwrap().0, 0, 1, 1)];
        for (index, id) in [ONE.counted[0].0, SKILL_POINTS].into_iter().enumerate() { things.push(Thing::new((kind::COUNTED, &[0x3F], &[0; 5]), id, 0, 7, 2 + index as u16)) }
        let mut ammo = vec![0; 36];
        ammo.put32(0, 5).unwrap();
        ammo.put32(8, 3).unwrap();
        let other = |place| Inventory { name: *b"abcd", things: vec![Thing::new(kind::SKILL, 9, 1, 1, place)], rest: Vec::new() };
        let hero = Hero { inventories: vec![Inventory { name: *b"1234", things, rest: ammo }, other(10), other(40_000)], rest: vec![1, 2, 3] };
        std::fs::write(folder.join("i20-s.save"), made::file(&made::names(), &[(5, vec![9; 21]), (HERO, hero.write()), (7, vec![8; 3])])).unwrap();
        let sheet = || one::inspect(&folder).unwrap()["characters"][0].clone();
        let first = sheet();
        assert_eq!(first["fields"].as_array().unwrap().iter().map(|field| field["value"].as_i64().unwrap()).collect::<Vec<_>>(), [7, 7]);
        for preset in ["money", "outfits", "skills", "god"] {
            let changes = first["presets"].as_array().unwrap().iter().find(|one| one["id"] == preset).unwrap()["changes"].clone();
            one::apply(&folder, &changes).unwrap();
        }
        let last = sheet();
        assert!(last["presets"].as_array().unwrap().is_empty(), "{}", last["presets"]);
        assert_eq!(last["fields"][1]["value"], PLENTY);
        assert!(one::apply(&folder, &json!({ "panels": { "suits": { "8ada046d01d15596": 0 } } })).is_err());
        let (_, mut save, hero) = read(&ONE, &folder).unwrap();
        assert_eq!((hero.inventories[2].things.last().unwrap().place() > 40_000, save.part(7).cloned()), (true, Some(vec![8; 3])));
    }
}
