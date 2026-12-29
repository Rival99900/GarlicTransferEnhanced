//! Dragon Ball Xenoverse and Xenoverse 2 (SDATA000.DAT, PS4 saves).
//!
//! GarlicTransfer Enhanced's own editor. The places of the values come from
//! Xv2CoreLib by LazyBone152 (MIT), found again in real PS4 saves: the consoles
//! do not have the number of the Steam account, so everything after it is eight
//! bytes earlier. The encryption of the second game was published by bawsdeep,
//! Eternity and bucanero. The names of the items are those of the game.
use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use aes::cipher::{BlockEncrypt, KeyInit};
use md5::{Digest, Md5};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const MAGIC: &[u8] = b"H\x89\x01L";
const PART: &[u8] = b"#SAV";
const HEAD: usize = 0x20;
/// The number of the account of the Steam version, that the consoles do not have.
const ACCOUNT: usize = 8;
const FACES: usize = 8;
const RICH: i64 = 999_999_999;
const EVERY: i64 = 99;
const BEST: i64 = 200;
const RACES: [&str; 8] = ["Human (male)", "Human (female)", "Saiyan (male)", "Saiyan (female)", "Namekian", "Frieza race", "Majin (male)", "Majin (female)"];
/// The attributes, in the order of the save.
const ATTRIBUTES: [(&str, &str); 6] = [("health", "Max health"), ("ki", "Max Ki"), ("stamina", "Max stamina"), ("basic", "Basic attacks"), ("strike", "Strike supers"), ("blast", "Ki blast supers")];
/// The place of each one after the first: the save has them as HEA, KI, ATK, STR, BLA, STM.
const ORDER: [usize; 6] = [0, 1, 5, 2, 3, 4];
const BAGS: [&str; 9] = ["Tops", "Bottoms", "Gloves", "Shoes", "Accessories", "Super Souls", "Mix Items", "Important Items", "Capsules"];
const CLOTHES: [&str; 6] = ["Tops", "Bottoms", "Gloves", "Shoes", "Accessories", "Super Souls"];
const SKILLS: [(&str, usize, u32, u32); 4] = [("Skills: Super", 46_128, 0, 0), ("Skills: Ultimate", 54_320, 1, 5_000), ("Skills: Evasive", 62_512, 2, 10_000), ("Skills: Awoken", 87_088, 5, 25_000)];
/// The balls to bring to the pedestal.
const BALLS: [&str; 7] = ["One-Star Dragon Ball", "Two-Star Dragon Ball", "Three-Star Dragon Ball", "Four-Star Dragon Ball", "Five-Star Dragon Ball", "Six-Star Dragon Ball", "Seven-Star Dragon Ball"];

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name.strip_prefix("sdata").and_then(|rest| rest.strip_suffix(".dat")).is_some_and(|number| number.len() == 3 && number.bytes().all(|byte| byte.is_ascii_digit()))
}

fn names() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| table("xenoverse-2"))
}

#[derive(Clone, Copy, PartialEq)]
enum Game { One, Two }

impl Game {
    fn id(self) -> &'static str { if self == Game::One { "xenoverse" } else { "xenoverse-2" } }
    /// Where the first byte of the data is in the file.
    fn start(self) -> usize { if self == Game::One { HEAD } else { HEAD + second::HEADER } }
    /// (first character, size of one)
    fn heroes(self) -> (usize, usize) { if self == Game::One { (199_404, 880) } else { (124_976, 50_888) } }
    /// From the start of a character: (race, name, level, experience, points, first attribute)
    fn hero(self) -> [usize; 6] { if self == Game::One { [4, 36, 140, 144, 148, 152] } else { [20, 68, 172, 176, 180, 184] } }
    fn level(self) -> i64 { if self == Game::One { 99 } else { 160 } }
    /// (first line of a bag, size of a line, lines)
    fn bag(self, bag: usize) -> (usize, usize, usize) { if self == Game::One { (0x13a9c + 0x1000 * bag, 16, 256) } else { (5_136 + 4_096 * bag, 8, 512) } }
    /// The highest number of each kind the first game knows.
    fn knows(self, bag: usize, id: u32) -> bool { self == Game::Two || id <= [111, 111, 110, 111, 64, 145, 32, 12, 26][bag] }
}

/// The encryption of the second game: a header under a fixed key, that holds
/// the key of the rest and the sums of both.
mod second {
    use super::*;

    pub const HEADER: usize = 0x80;
    const KEY: &[u8; 32] = b"PR]-<Q9*WxHsV8rcW!JuH7k_ug:T5ApX";
    const START: &[u8; 16] = b"_Y7]mD1ziyH#Ar=0";

    fn counter(data: &mut [u8], key: &[u8], start: &[u8]) {
        let cipher = aes::Aes256::new_from_slice(key).expect("the key has 32 bytes");
        let mut count = u128::from_be_bytes(start.try_into().expect("the start has 16 bytes"));
        for part in data.chunks_mut(16) {
            let mut mask = count.to_be_bytes().into();
            cipher.encrypt_block(&mut mask);
            part.iter_mut().zip(mask).for_each(|(byte, mask)| *byte ^= mask);
            count = count.wrapping_add(1);
        }
    }

    fn body(data: &mut [u8]) {
        let at = HEAD + if data[HEAD + 5] & 4 != 0 { 0x4C } else { 0x1C };
        let (key, start) = (data[at..at + 32].to_vec(), data[at + 32..at + 48].to_vec());
        counter(&mut data[HEAD + HEADER..], &key, &start);
    }

    /// Some tools already open the file: it is then left as it is.
    pub fn open(data: &mut [u8]) {
        if data[HEAD..].starts_with(PART) { return }
        counter(&mut data[HEAD..HEAD + HEADER], KEY, START);
        body(data);
    }

    /// The file as the game writes it: its sums, then its encryption.
    pub fn close(data: &mut [u8]) {
        let blocks = |data: &[u8]| (5..data.len() / 0x20).fold(0u8, |sum, at| sum.wrapping_add(data[at * 0x20]));
        let sum = |data: &[u8], from: usize, count: usize, step: usize| (0..count).fold(0u8, |sum, at| sum.wrapping_add(data[HEAD + from + at * step]));
        data[HEAD + 0x1A] = blocks(data);
        body(data);
        data[HEAD + 0x15] = sum(data, 6, 14, 1);
        data[HEAD + 0x16] = sum(data, 0x1C, 8, 4);
        data[HEAD + 0x17] = sum(data, 0x4C, 8, 4);
        data[HEAD + 0x18] = sum(data, 0x3C, 4, 4);
        data[HEAD + 0x19] = sum(data, 0x6C, 4, 4);
        data[HEAD + 0x1B] = blocks(data);
        data[HEAD + 0x14] = data[HEAD + 5].wrapping_add(sum(data, 0x15, 7, 1));
        counter(&mut data[HEAD..HEAD + HEADER], KEY, START);
        let sum = Md5::digest(&data[HEAD..]);
        data[0x10..HEAD].copy_from_slice(&sum);
    }
}

/// An open save. Every place is the one of the Steam version, account included.
struct Save { game: Game, data: Vec<u8> }

impl Save {
    fn read(game: Game, mut data: Vec<u8>) -> Result<Self> {
        if data.len() < 0x4000 || !data.starts_with(MAGIC) { bail!("This is not a decrypted save of Dragon Ball Xenoverse (SDATA000.DAT)."); }
        let first = data.len() < 300_000 && data[HEAD..].starts_with(PART);
        match (first, game) {
            (true, Game::Two) => bail!("This save belongs to the first Xenoverse: open it with the editor of that game."),
            (false, Game::One) => bail!("This save belongs to Xenoverse 2: open it with the editor of that game."),
            (false, Game::Two) => {
                second::open(&mut data);
                if !data[game.start()..].starts_with(PART) { bail!("This save could not be opened: it comes from another version of the game."); }
            }
            _ => {}
        }
        let save = Save { game, data };
        let (first, size) = game.heroes();
        save.int(first + size * FACES)?;
        Ok(save)
    }

    fn close(&self) -> Vec<u8> {
        let mut data = self.data.clone();
        if self.game == Game::Two { second::close(&mut data) } else {
            let size = data.u32(8).unwrap_or(0) as usize;
            let end = (HEAD + size).min(data.len());
            let sum = Md5::digest(&data[HEAD..end]);
            data[0x10..HEAD].copy_from_slice(&sum);
        }
        data
    }

    fn place(&self, at: usize) -> usize { self.game.start() + if at < 2 * ACCOUNT { at } else { at - ACCOUNT } }
    fn int(&self, at: usize) -> Result<i64> { self.data.i32(self.place(at)).map(i64::from) }
    fn set(&mut self, at: usize, value: i64) -> Result<()> { let at = self.place(at); self.data.put32(at, value) }
    fn byte(&self, at: usize) -> Result<u8> { self.data.byte(self.place(at)) }
    fn put(&mut self, at: usize, value: &[u8]) -> Result<()> { let at = self.place(at); self.data.set(at, value) }

    fn bit(&self, at: usize, bit: usize) -> Result<bool> { Ok(self.byte(at + bit / 8)? >> (bit % 8) & 1 == 1) }
    fn light(&mut self, at: usize, bit: usize) -> Result<()> { let byte = self.byte(at + bit / 8)? | 1 << (bit % 8); self.put(at + bit / 8, &[byte]) }

    fn money(&self) -> usize { if self.game == Game::One { 16 } else { 44 } }

    fn name(&self, hero: usize) -> String {
        let at = self.place(hero + self.game.hero()[1]);
        let text: Vec<u8> = self.data[at..].iter().copied().take(64).take_while(|byte| *byte != 0).collect();
        String::from_utf8_lossy(&text).into_owned()
    }

    fn hero(&self, index: usize) -> usize { let (first, size) = self.game.heroes(); first + size * index }

    /// The number and the quantity of a line of a bag; nothing when it is free.
    fn line(&self, bag: usize, line: usize) -> Result<Option<(i64, i64)>> {
        let (first, size, _) = self.game.bag(bag);
        let at = first + size * line;
        Ok(if self.game == Game::One {
            let id = self.int(at + 4)?;
            (id >= 0 && self.int(at)? == bag as i64).then_some((id, self.int(at + 8)?))
        } else {
            let id = self.int(at)?;
            (id >= 0 && self.byte(at + 4)? == bag as u8).then_some((id, self.byte(at + 5)?.into()))
        })
    }

    fn put_line(&mut self, bag: usize, line: usize, what: Option<(i64, i64)>, new: bool) -> Result<()> {
        let (first, size, _) = self.game.bag(bag);
        let at = first + size * line;
        if self.game == Game::One {
            let values = match what { Some((id, quantity)) => [bag as i64, id, quantity, if new { 1 } else { self.int(at + 12)? }], None => [-1, -1, 0, 0] };
            return values.iter().enumerate().try_for_each(|(index, value)| self.set(at + index * 4, *value));
        }
        match what {
            Some((id, quantity)) => {
                self.set(at, id)?;
                self.put(at + 4, &[bag as u8, quantity.clamp(0, 255) as u8])?;
                if new {
                    self.put(at + 6, &[0, 0])?;
                    // Found once: the shop and the collection know it.
                    if (id as usize) < 512 { self.light(848 + 64 * bag, id as usize)?; }
                }
                Ok(())
            }
            None => self.put(at, &[255, 255, 255, 255, 255, 0, 0, 0]),
        }
    }
}

const SKILL_LINES: usize = 1024;
/// (first line, how many) of the Parallel Quests of a character, in lines of 24 bytes.
const QUESTS: (usize, usize) = (100_912, 192);
const DONE: i64 = 3;
const RANK_Z: i64 = 6;
/// (panel, title, first bit, category of the table)
const LOBBY: [(&str, &str, usize, usize); 2] = [("mascots", "Every mascot", 204, 56), ("artwork", "Every artwork of the gallery", 506_228, 1024)];
/// The friendship of the masters of the first game: a number, then its flags.
const MASTERS: (usize, i64) = (0x32684, 1000);
const MASTER_NAMES: [&str; 12] = ["Goku", "Piccolo", "Krillin", "Vegeta", "Gohan and Videl", "Captain Ginyu", "Frieza", "Android 18", "Cell", "Hercule", "Gotenks", "Beerus"];

fn quests(save: &Save, hero: usize) -> Result<(usize, usize)> {
    let (mut all, mut best) = (0, 0);
    for line in 0..QUESTS.1 {
        let at = hero + QUESTS.0 - QUESTS_FROM + line * 24;
        if save.int(at)? != 1 { continue }
        all += 1;
        if save.int(at + 8)? == DONE && save.int(at + 12)? >= RANK_Z { best += 1 }
    }
    Ok((all, best))
}
/// The quests are before the character in the file: both move by the same size.
const QUESTS_FROM: usize = 124_976;

fn sheet(save: &Save, index: usize, file: &str) -> Result<Sheet> {
    let (game, hero) = (save.game, save.hero(index));
    let [race, _, level, experience, points, first] = game.hero();
    let mut sheet = Sheet { id: index.to_string(), file: file.into(), name: save.name(hero), place: format!("Slot {}", index + 1), panels_name: "Quests and gallery", ..Sheet::default() };
    let mut show = |key: &str, label: &str, group: &str, at: usize, low: i64, high: i64, note: &str| -> Result<()> {
        let value = save.int(at)?;
        let shown = labeled(field(key, value, group, low.min(value), high.max(value)), label);
        sheet.fields.push(if note.is_empty() { shown } else { noted(shown, note) });
        Ok(())
    };
    show("zeni", "Zeni", "Money (shared by every character)", save.money(), 0, RICH, "")?;
    if game == Game::Two { show("medals", "TP Medals", "Money (shared by every character)", 48, 0, 9_999, "")?; }
    show("level", "Level", "Character", hero + level, 1, game.level(), "The game keeps its own limit: finish the quests that raise it to go further.")?;
    show("experience", "Experience", "Character", hero + experience, 0, RICH, "")?;
    show("points", "Attribute points to spend", "Character", hero + points, 0, 999, "")?;
    for ((key, label), place) in ATTRIBUTES.iter().zip(ORDER) { show(key, label, "Attributes", hero + first + place * 4, 0, BEST, "")?; }
    if game == Game::One {
        for (at, name) in MASTER_NAMES.iter().enumerate() { show(&format!("master{at}"), name, "Friendship of the masters", MASTERS.0 + at * 8, 0, MASTERS.1, "")?; }
    }
    let table = names();
    for (bag, category) in BAGS.iter().enumerate() {
        for line in 0..game.bag(bag).2 {
            let Some((id, quantity)) = save.line(bag, line)? else { continue };
            let name = name_in(table, category, id).unwrap_or_else(|| format!("{category} {id}"));
            sheet.items.push(stack(format!("{bag}:{line}"), id, &name, category, quantity, EVERY));
        }
    }
    sheet.add = BAGS.to_vec();
    if game == Game::Two {
        for (category, first, ..) in SKILLS {
            sheet.add.push(category);
            for line in 0..SKILL_LINES {
                if save.int(first + line * 8)? == -1 { continue }
                let id = save.int(first + line * 8 + 4)? >> 16;
                let mut skill = single(format!("{category}:{line}"), id, &name_in(table, category, id).unwrap_or_else(|| format!("Skill {id}")), category);
                // A preset of the character can still use it.
                skill["removable"] = false.into();
                sheet.items.push(skill);
            }
        }
        let (all, best) = quests(save, hero)?;
        if all > 0 { sheet.panels.push(panel("quests", "Parallel Quests", vec![noted(toggle("all", "Every Parallel Quest finished with a Z rank", best == all), &format!("{best} of {all} for this character."))], "The rewards of the quests are not given: add them in the items.")); }
        let mut lobby = Vec::new();
        for (id, title, first, count) in LOBBY {
            let mut lit = 0;
            for bit in 0..count { lit += usize::from(save.bit(first, bit)?); }
            lobby.push(noted(toggle(id, title, lit == count), &format!("{lit} of {count}.")));
        }
        sheet.panels.push(panel("lobby", "Conton City", lobby, ""));
    }
    presets(save, &mut sheet)?;
    if game == Game::One { sheet.warnings.push("The names of the items are those of Xenoverse 2, which kept the numbers of this game: a few can differ.".into()) }
    // The version is written in the save: 30 and more for the last updates.
    else if save.byte(5)? < 30 { sheet.warnings.push("This save comes from an older version of the game: install the last update before you add the newest items and skills.".into()) }
    let kind = save.int(hero + race)?;
    sheet.about = vec![json!(["Race", RACES.get(kind as usize).copied().unwrap_or("Unknown")])];
    Ok(sheet)
}

fn presets(save: &Save, sheet: &mut Sheet) -> Result<()> {
    let table = names();
    let best: Vec<(&str, i64)> = ATTRIBUTES.iter().map(|(key, _)| (*key, BEST)).collect();
    let best = sheet.below(&best);
    sheet.button("god", "God mode: every attribute at 200", "shield", "Health, Ki, stamina and the three attacks at the highest value the game knows. It has no invincible mode in the save.", json!({ "fields": best }));
    let rich = sheet.below(&[("zeni", RICH), ("medals", 9_999)]);
    sheet.button("money", "Zeni and TP Medals", "coin", "999,999,999 Zeni, and 9,999 TP Medals when the game has them.", json!({ "fields": rich }));
    let stacks: Map<String, Value> = sheet.stacks().into_iter().filter(|(at, _)| at.starts_with("6:") || at.starts_with("8:")).collect();
    sheet.button("stacks", "Fill every capsule and material", "bag", "99 of each capsule and mix item you have.", json!({ "quantities": stacks }));
    let owned: std::collections::HashSet<(String, i64)> = sheet.items.iter().filter_map(|item| Some((item["category"].string(), item["id"].as_i64()?))).collect();
    let missing = |categories: &[&str], quantity: i64| -> Vec<Value> {
        table.rows().filter(|(category, _)| categories.contains(category)).flat_map(|(category, rows)| rows.iter().map(move |row| (category, row)))
            .filter(|(category, row)| !owned.contains(&(category.to_string(), row[0].as_i64().unwrap_or(0))) && BAGS.iter().position(|bag| bag == category).is_none_or(|bag| save.game.knows(bag, number(row, 0))))
            .map(|(category, row)| json!({ "id": row[0], "name": row[1], "category": category, "quantity": quantity, "copies": 1 })).collect()
    };
    let add = missing(&["Capsules", "Mix Items"], EVERY);
    sheet.button("capsules", "Every capsule and mix item", "flask", "99 of each one you do not have yet.", json!({ "add": add }));
    let add = missing(&CLOTHES, 1);
    sheet.button("clothes", "Every outfit, accessory and Super Soul", "helmet", "One of each piece of clothing the save can hold.", json!({ "add": add }));
    let balls: Vec<Value> = missing(&["Important Items"], 1).into_iter().filter(|item| BALLS.contains(&item["name"].text())).collect();
    sheet.button("balls", "The seven Dragon Balls", "star", "Bring them to the pedestal, and call Shenron.", json!({ "add": balls }));
    if save.game == Game::Two {
        let add = missing(&SKILLS.map(|skill| skill.0), 1);
        sheet.button("skills", "Every skill", "sword", "Super, Ultimate, Evasive and Awoken skills for the combos of your characters.", json!({ "add": add }));
    }
    let ticks = sheet.unticked(&["quests", "lobby"]);
    sheet.button("trophies", "Trophies: quests and gallery", "trophy", "Every Parallel Quest with a Z rank for this character, the mascots and the artwork. Finish one more quest in the game for the trophies to come.", json!({ "panels": ticks }));
    let friends: Vec<String> = (0..MASTER_NAMES.len()).map(|at| format!("master{at}")).collect();
    let friends = sheet.below(&friends.iter().map(|key| (key.as_str(), MASTERS.1)).collect::<Vec<_>>());
    sheet.button("masters", "Every master is your friend", "trophy", "The highest friendship with the twelve masters.", json!({ "fields": friends }));
    Ok(())
}

fn open(game: Game, path: &Path) -> Result<(PathBuf, Save)> {
    let file = file_of(path, &is_save, "No SDATA000.DAT here: choose the decrypted save of the game.")?;
    let data = files::read(&file)?;
    Ok((file, Save::read(game, data)?))
}

fn show(game: Game, path: &Path) -> Result {
    let (file, save) = open(game, path)?;
    let name = files::name_of(&file);
    let characters = (0..FACES).filter(|index| !save.name(save.hero(*index)).is_empty()).map(|index| sheet(&save, index, &name).map(Sheet::json)).collect::<Result<Vec<_>>>()?;
    if characters.is_empty() { bail!("This save has no character yet: create one in the game first."); }
    Ok(json!({ "editor": game.id(), "characters": characters }))
}

fn change(game: Game, path: &Path, changes: &Value) -> Result {
    let (file, mut save) = open(game, path)?;
    let index = changes.key("character").text().parse::<usize>().ok().filter(|index| *index < FACES).ok_or_else(|| Error::new("Unknown character."))?;
    let hero = save.hero(index);
    let [_, _, level, experience, points, first] = game.hero();
    let mut done = Vec::new();
    for (key, value) in each(changes, "fields") {
        let master = key.strip_prefix("master").and_then(|at| at.parse::<usize>().ok()).filter(|at| game == Game::One && *at < MASTER_NAMES.len());
        let (at, label, low, high) = match key {
            "zeni" => (save.money(), "Zeni", 0, RICH),
            "medals" if game == Game::Two => (48, "TP Medals", 0, 9_999),
            "level" => (hero + level, "Level", 1, game.level()),
            "experience" => (hero + experience, "Experience", 0, RICH),
            "points" => (hero + points, "Attribute points to spend", 0, 999),
            _ => if let Some(at) = master { (MASTERS.0 + at * 8, MASTER_NAMES[at], 0, MASTERS.1) } else {
                let Some(at) = ATTRIBUTES.iter().position(|one| one.0 == key) else { bail!("Unknown value {key}.") };
                (hero + first + ORDER[at] * 4, ATTRIBUTES[at].1, 0, BEST)
            },
        };
        let now = save.int(at)?;
        let value = clamp(value, low.min(now), high.max(now), label)?;
        save.set(at, value)?;
        if master.is_some() { let flags = save.int(at + 4)?; save.set(at + 4, flags | 1)?; }
        done.push(format!("{label} = {value}"));
    }
    change_items(&mut save, changes, &mut done)?;
    let panels = changes.key("panels");
    if each(panels, "quests").any(|(_, value)| on(value)) {
        for line in 0..QUESTS.1 {
            let at = hero + QUESTS.0 - QUESTS_FROM + line * 24;
            if save.int(at)? != 1 || game != Game::Two { continue }
            save.set(at + 8, DONE)?;
            save.set(at + 12, RANK_Z)?;
            save.set(at + 16, 3)?;
        }
        done.push("Every Parallel Quest finished with a Z rank".into());
    }
    for (id, title, first, count) in LOBBY {
        if game == Game::Two && each(panels, "lobby").any(|(key, value)| key == id && on(value)) {
            for bit in 0..count { save.light(first, bit)?; }
            done.push(title.into());
        }
    }
    let data = save.close();
    let written = keep(&file, &data, |data| if Save::read(game, data.to_vec())?.name(hero) == save.name(hero) { Ok(()) } else { bail!("different") })?;
    Ok(json!({ "written": written, "changes": done }))
}

fn change_items(save: &mut Save, changes: &Value, done: &mut Vec<String>) -> Result<()> {
    let table = names();
    let (mut lines, mut news) = (Vec::new(), Vec::new());
    let mut wanted_numbers: Map<String, Value> = changes.key("quantities").as_object().cloned().unwrap_or_default();
    for at in list(changes, "remove") { wanted_numbers.insert(at.string(), 0.into()); }
    for (at, value) in &wanted_numbers {
        let place = at.split_once(':').and_then(|(bag, line)| Some((bag.parse::<usize>().ok()?, line.parse::<usize>().ok()?)));
        let Some((bag, line)) = place.filter(|(bag, line)| *bag < BAGS.len() && *line < save.game.bag(*bag).2) else { return gone() };
        let Some((id, now)) = save.line(bag, line)? else { return gone() };
        let name = name_in(table, BAGS[bag], id).unwrap_or_else(|| "Item".into());
        let value = clamp(value, 0, EVERY.max(now), "Quantity")?;
        save.put_line(bag, line, (value > 0).then_some((id, value)), false)?;
        lines.push(if value == 0 { format!("{name} removed") } else { format!("{name} x{value}") });
    }
    for one in list(changes, "add") {
        let (id, category, name) = wanted(table, one)?;
        if let Some(bag) = BAGS.iter().position(|bag| *bag == category) {
            if !save.game.knows(bag, id) { bail!("{name} is not in the first Xenoverse."); }
            let quantity = clamp_or(one.key("quantity"), 1, 1, QUANTITY_MAX, "Quantity")?.min(EVERY);
            let (mut free, mut found) = (None, None);
            for line in 0..save.game.bag(bag).2 {
                match save.line(bag, line)? { Some((held, count)) if held == i64::from(id) => { found = Some((line, count)); break } None => { free.get_or_insert(line); } _ => {} }
            }
            let (line, held) = match (found, free) { (Some(found), _) => found, (None, Some(line)) => (line, 0), _ => bail!("There is no room left for {category}.") };
            save.put_line(bag, line, Some((id.into(), held.max((held + quantity).min(EVERY)))), found.is_none())?;
            news.push(added(&name, Some(quantity), 1));
        } else {
            let Some((_, first, kind, base)) = SKILLS.into_iter().find(|skill| skill.0 == category).filter(|_| save.game == Game::Two) else { bail!("Unknown item {id}.") };
            let (mut free, mut owned) = (None, false);
            for line in 0..SKILL_LINES {
                let at = first + line * 8;
                if save.int(at)? == -1 { free.get_or_insert(at); } else if save.int(at + 4)? >> 16 == i64::from(id) { owned = true; break }
            }
            if owned { continue }
            let at = free.ok_or_else(|| Error::new(format!("There is no room left for {category}.")))?;
            let mut skill = Vec::new();
            for value in [1, base + id, kind, id] { skill.extend((value as u16).to_le_bytes()); }
            save.put(at, &skill)?;
            news.push(added(&name, None, 1));
        }
    }
    counted(done, "Items", lines);
    counted(done, "New items", news);
    Ok(())
}

pub mod one {
    use super::*;
    pub fn inspect(path: &Path) -> Result { show(Game::One, path) }
    pub fn apply(path: &Path, changes: &Value) -> Result { change(Game::One, path, changes) }
    pub fn catalog() -> Value {
        let mut all = offers(names(), &BAGS);
        for (bag, category) in BAGS.iter().enumerate() {
            if let Some(rows) = all[*category].as_array_mut() { rows.retain(|row| Game::One.knows(bag, row["id"].as_u64().unwrap_or(0) as u32)) }
        }
        all
    }
}

pub mod two {
    use super::*;
    pub fn inspect(path: &Path) -> Result { show(Game::Two, path) }
    pub fn apply(path: &Path, changes: &Value) -> Result { change(Game::Two, path, changes) }
    pub fn catalog() -> Value { offers(names(), &BAGS.into_iter().chain(SKILLS.map(|skill| skill.0)).collect::<Vec<_>>()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A save made from nothing: one character, empty bags.
    fn made(game: Game) -> Vec<u8> {
        let size = if game == Game::One { 210_848 } else { 722_976 };
        let mut data = vec![0u8; size];
        data[..4].copy_from_slice(MAGIC);
        data.put32(8, (size - 0x28) as i64).unwrap();
        data[HEAD..HEAD + 4].copy_from_slice(PART);
        for at in 0x1C..0x7C { data[HEAD + at] = at as u8 }
        data[game.start()..game.start() + 4].copy_from_slice(PART);
        let mut save = Save { game, data };
        for bag in 0..BAGS.len() { for line in 0..game.bag(bag).2 { save.put_line(bag, line, None, false).unwrap(); } }
        if game == Game::Two { for (_, first, ..) in SKILLS { for line in 0..SKILL_LINES { save.put(first + line * 8, &[255; 8]).unwrap(); } } }
        let hero = save.hero(0);
        save.put(hero + game.hero()[1], b"Trunks").unwrap();
        save.set(hero + game.hero()[2], 20).unwrap();
        save.put_line(8, 0, Some((0, 5)), true).unwrap();
        if game == Game::Two { save.set(QUESTS.0, 1).unwrap(); }
        save.close()
    }

    #[test]
    fn both_games_open_and_change() {
        for (game, inspect, apply) in [(Game::One, one::inspect as fn(&Path) -> Result, one::apply as fn(&Path, &Value) -> Result), (Game::Two, two::inspect, two::apply)] {
            let folder = tests_folder(game.id());
            let made = made(game);
            std::fs::write(folder.join("SDATA000.DAT"), &made).unwrap();
            assert_eq!(made[HEAD..HEAD + 4] == *PART, game == Game::One, "the second game is encrypted");
            let hero = inspect(&folder).unwrap()["characters"][0].clone();
            assert_eq!((hero["name"].as_str(), hero["inventory"][0]["quantity"].as_i64()), (Some("Trunks"), Some(5)));
            let mut changes = json!({ "character": "0", "fields": { "zeni": 500, "health": BEST }, "quantities": { "8:0": 99 }, "add": [{ "id": 0, "category": "Tops" }] });
            if game == Game::Two {
                changes["add"].as_array_mut().unwrap().push(json!({ "id": 3, "category": "Skills: Super" }));
                changes["panels"] = json!({ "quests": { "all": 1 }, "lobby": { "mascots": 1 } });
            }
            apply(&folder, &changes).unwrap();
            let hero = inspect(&folder).unwrap()["characters"][0].clone();
            let bag: Vec<i64> = crate::js::list(&hero["inventory"]).iter().map(|item| item["quantity"].as_i64().unwrap()).collect();
            assert_eq!(bag, if game == Game::One { vec![1, 99] } else { vec![1, 99, 1] });
            assert_eq!(hero["fields"][0]["value"], 500);
            assert!(crate::js::list(&hero["panels"]).iter().flat_map(|panel| crate::js::list(&panel["entries"])).filter(|entry| entry["key"] != "artwork").all(|entry| entry["value"] == 1));
            assert!(apply(&folder, &json!({ "character": "0", "fields": { "health": 201 } })).is_err());
        }
        let folder = tests_folder("xenoverse-mixed");
        std::fs::write(folder.join("SDATA000.DAT"), made(Game::One)).unwrap();
        assert!(two::inspect(&folder).unwrap_err().message.contains("first Xenoverse"));
    }
}
