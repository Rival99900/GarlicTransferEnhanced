//! Solo Leveling: ARISE OVERDRIVE.
//!
//! What each table holds, what can be given and the highest values come from
//! Solark by GlitchedAdi (GPL-3.0); the password of the saves was explained by
//! alfizari. A PC save (LocalSave_….db) opens with the SteamID of its player,
//! which the game writes in the path of the save. A PS5 takes a save closed
//! with a password that is the same for everybody; aliend2 explained how it
//! stretches it, and gave the names of everything the game has. The place of the
//! difficulty and of the relics comes from SaveGameEditor (MIT).
mod cipher;

use super::common::*;
use super::simple::*;
use crate::error::{Error, Result};
use crate::js::Js;
use crate::{bail, files};
use cipher::{password, Lock, PC};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

const EVERYBODY: &str = "1234";
const CONSOLE: &str = "SaveData";
const GOLD: i64 = 99_999_999;
const STACK: i64 = 99_999;
const STAT: i64 = 999;
/// The levels of the shadows, and the one a hunter needs for the last step.
const SHADOW: (i64, i64) = (50, 3);
const STEPS: i64 = 9;
const STEP_LEVEL: i64 = 50;

/// The tables, by what they hold.
mod tables {
    pub const WALLET: &str = "tb_e973c32e29";
    pub const LOADOUT: &str = "tb_957a223c9b";
    pub const CHARACTERS: &str = "tb_13c52bbaa8";
    pub const PROMOTIONS: &str = "tb_f31af2db6c";
    pub const SKILLS: &str = "tb_4a8ea3fd02";
    pub const ARTIFACTS: &str = "tb_adfb9b0bf5";
    pub const PACK: &str = "tb_d40f87183c";
    pub const WEAPONS: &str = "tb_bc88081733";
    pub const OUTFITS: &str = "tb_166244fbb0";
    pub const EMOTES: &str = "tb_b2bf39bbc2";
    pub const PROFILE: &str = "tb_31beea0a18";
    pub const TITLES: &str = "tb_cc2254ea5d";
    pub const RELICS: &str = "tb_16b100425f";
    pub const STONES: &str = "tb_ab102d50ba";
    pub const RULES: &str = "tb_bf41c3a26c";
    pub const OPENED: &str = "tb_5728192105";
}
use tables::*;

const OWNER: &str = "c_3536de9619";
const GOLD_AT: &str = "c_d1f333420b";
const ACTIVE: &str = "c_bc37480bfc";
const PRESET: &str = "c_1692f32794";
const CHARACTER: &str = "c_d4f6740b9b";
const KIND: &str = "c_d79538c3b8";
const NUMBER: &str = "c_9398111a4b";
const STEP: &str = "c_6873e027d2";
const LEVEL: &str = "c_e3aa3bf474";
const PROMOTION: &str = "c_50d240c183";
const SKILL: &str = "c_bb428f8ca1";
const SKILL_LEVEL: &str = "c_00b83fab96";
const SKILL_PRESET: &str = "c_a2eedee461";
const THING: &str = "c_4ec2cde1a1";
const COUNT: &str = "c_8eb30bb564";
const WEAPON: &str = "c_f24809310e";
const BAG_KIND: &str = "c_29b96fe9bd";
const MATERIAL: i64 = 15;
const NEVER: i64 = 642_815_136_000_000_000;

/// (column, label, its points in the table of the skills): the points left to spend.
const POINTS: [(&str, &str, &str); 5] = [("c_c982c144a0", "Stat points", ""), ("c_418025e253", "Combat skill points", "SkillPoint"), ("c_ac7e41767f", "Weapon skill points", "WeaponPoint"), ("c_a9d19edb77", "Monarch skill points", "SpecialPoint"), ("c_8ecb8b7c8e", "[Identity] Skill Scroll", "IdentityPoint")];
/// (column, label): the game shows one more than the save.
const STATS: [(&str, &str); 5] = [("c_7e92e023a5", "Strength"), ("c_1c77e26632", "Vitality"), ("c_b91b1c4561", "Agility"), ("c_3cd914b873", "Intelligence"), ("c_795582f14f", "Sense")];

/// (category, table, column of the thing)
const OWNED: [(&str, &str, &str); 5] = [("Weapons", WEAPONS, WEAPON), ("Outfits", OUTFITS, "c_7c18adadfa"), ("Emotes", EMOTES, "c_cf6c6441e3"), ("Profile", PROFILE, THING), ("Titles", TITLES, THING)];
const MATERIALS: &str = "Materials";
const OTHER: &str = "Other items";
const DIFFICULTY: &str = "c_8401e00524";
const DIFFICULTIES: [&str; 3] = ["Normal", "Hard", "New Game Plus"];
const ADDED: [&str; 6] = [MATERIALS, "Weapons", "Outfits", "Emotes", "Profile", "Titles"];

fn data() -> &'static Table {
    static DATA: OnceLock<Table> = OnceLock::new();
    DATA.get_or_init(|| table("solo-leveling"))
}

fn lines(name: &str) -> &'static [Value] { crate::js::list(&data().0[name]) }
fn line(name: &str, id: i64) -> Option<&'static Value> { lines(name).iter().find(|line| line[0] == id) }
/// The name of anything of the game.
fn name_of(id: i64) -> String {
    static NAMES: OnceLock<HashMap<i64, &'static str>> = OnceLock::new();
    let names = NAMES.get_or_init(|| lines("names").iter().flat_map(|line| { let all = crate::js::list(line); all[1..].iter().filter_map(|id| Some((id.as_i64()?, all[0].text()))) }).collect());
    names.get(&id).map_or_else(|| format!("Object {id}"), |name| (*name).into())
}
fn odd() -> Error { Error::new("This save has a value this editor does not know: nothing can be changed safely.") }

fn best_of() -> &'static HashMap<i64, i64> {
    static BEST: OnceLock<HashMap<i64, i64>> = OnceLock::new();
    BEST.get_or_init(|| lines("skills").iter().flat_map(|line| { let all = crate::js::list(line); let best = all[0].as_i64().unwrap_or(1); all[1..].iter().filter_map(move |id| Some((id.as_i64()?, best))) }).collect())
}

pub fn is_save(name: &str) -> bool {
    let name = name.to_lowercase();
    name == "savedata" || name.starts_with("localsave_") && name.ends_with(".db")
}

// ---- The save ----

/// The SteamIDs written in the path of a save.
fn players(path: &Path) -> Vec<String> {
    static ID: OnceLock<regex::Regex> = OnceLock::new();
    let id = ID.get_or_init(|| regex::Regex::new(r"7656\d{13}").expect("a valid pattern"));
    let path = path.to_string_lossy();
    id.find_iter(&path).map(|found| found.as_str().to_string()).collect::<Vec<_>>().into_iter().rev().collect()
}

struct Save { file: std::path::PathBuf, lock: Lock, base: Connection, journal: [u8; 2] }

/// Where the database says how it writes its journal; in memory it needs none.
const JOURNAL: usize = 18;

fn opened(lock: &Lock, data: &[u8]) -> Result<(Connection, [u8; 2])> {
    let mut plain = lock.open(data)?;
    let journal = plain.as_slice().at(JOURNAL)?;
    plain.set(JOURNAL, &[1, 1])?;
    let mut base = Connection::open_in_memory()?;
    base.deserialize_read_exact("main", plain.as_slice(), plain.len(), false)?;
    let sound: String = base.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if sound != "ok" { bail!("This save is damaged: its database does not pass its own check."); }
    Ok((base, journal))
}

fn read(path: &Path) -> Result<Save> {
    let file = file_of(path, &is_save, "No LocalSave_….db here: choose the save of the game.")?;
    let data = files::read(&file)?;
    let mut passwords = vec![EVERYBODY.to_string()];
    passwords.extend(players(&file).iter().map(|id| password(id)));
    passwords.extend(["DefaultUser", "0", ""].map(password));
    let Some(lock) = Lock::find(&data, &passwords) else { bail!("This save is locked with the SteamID of its player. Put it in a folder that has this number as its name (17 digits, it starts with 7656), then open it again. If a PS5 made it, send it to the author of the app: its password is another one."); };
    let (base, journal) = opened(&lock, &data)?;
    let save = Save { file, lock, base, journal };
    if save.whole(&format!("SELECT COUNT(*) FROM {WALLET}"))? != 1 { return Err(odd()) }
    Ok(save)
}

/// A skill of a tree that is not at its top: (id, its line if it has one, active, top, points it takes)
type Missing = (i64, Option<i64>, i64, i64, i64);

impl Save {
    fn whole(&self, sql: &str) -> Result<i64> { Ok(self.base.query_row(sql, [], |row| row.get(0))?) }

    fn rows<const N: usize>(&self, sql: &str) -> Result<Vec<[i64; N]>> {
        let mut found = self.base.prepare(sql)?;
        let rows = found.query_map([], |row| { let mut out = [0; N]; for (at, value) in out.iter_mut().enumerate() { *value = row.get::<_, Option<i64>>(at)?.unwrap_or(0); } Ok(out) })?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    fn active(&self, column: &str) -> Result<i64> { self.whole(&format!("SELECT {column} FROM {LOADOUT} WHERE {ACTIVE} = 1")) }

    /// The highest levels each shadow, hunter, skill and artifact still has to reach, as orders for the database.
    fn upgrades(&self) -> Result<[(usize, Vec<String>); 4]> {
        let mut out = [(0, Vec::new()), (0, Vec::new()), (0, Vec::new()), (0, Vec::new())];
        let characters = self.rows::<5>(&format!("SELECT {CHARACTER}, {KIND}, {NUMBER}, {STEP}, {LEVEL} FROM {CHARACTERS}"))?;
        let promotions: HashMap<i64, i64> = self.rows::<2>(&format!("SELECT {CHARACTER}, {PROMOTION} FROM {PROMOTIONS}"))?.into_iter().map(|[id, value]| (id, value)).collect();
        let mut hunters = HashSet::new();
        for [id, kind, number, step, level] in characters {
            if kind == 2 && line("shadows", number).is_some() {
                let Some(promotion) = promotions.get(&id) else { continue };
                out[0].0 += 1;
                if level < SHADOW.0 || step < STEPS { out[0].1.push(format!("UPDATE {CHARACTERS} SET {LEVEL} = MAX({LEVEL}, {}), {STEP} = MAX({STEP}, {STEPS}) WHERE {CHARACTER} = {id}", SHADOW.0)); }
                if *promotion < SHADOW.1 { out[0].1.push(format!("UPDATE {PROMOTIONS} SET {PROMOTION} = {} WHERE {CHARACTER} = {id}", SHADOW.1)); }
            } else if kind == 1 && level >= STEP_LEVEL {
                out[1].0 += 1;
                hunters.insert(id);
                if step < STEPS { out[1].1.push(format!("UPDATE {CHARACTERS} SET {STEP} = {STEPS} WHERE {CHARACTER} = {id}")); }
            }
        }
        for [row, id, skill, level] in self.rows::<4>(&format!("SELECT c_547aa5d61c, {CHARACTER}, {SKILL}, {SKILL_LEVEL} FROM {SKILLS}"))? {
            let Some(best) = best_of().get(&skill).filter(|best| **best > 1 && hunters.contains(&id)) else { continue };
            out[2].0 += 1;
            if level < *best { out[2].1.push(format!("UPDATE {SKILLS} SET {SKILL_LEVEL} = {best} WHERE c_547aa5d61c = {row}")); }
        }
        self.artifacts(&mut out[3])?;
        Ok(out)
    }

    /// An artifact whose values are the ones the game gives gets its last level and its best rolls.
    fn artifacts(&self, out: &mut (usize, Vec<String>)) -> Result<()> {
        // The columns, in the order of the table: id 0, thing 3, level 6, main 8 and 9, rolls 10 and 14.
        let columns: Vec<String> = { let mut found = self.base.prepare(&format!("SELECT name FROM pragma_table_info('{ARTIFACTS}') ORDER BY cid"))?; let names = found.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?; names };
        const LAST: usize = 15;
        if columns.len() <= LAST { return Ok(()) }
        let mut found = self.base.prepare(&format!("SELECT {} FROM {ARTIFACTS}", columns.join(", ")))?;
        let mut rows = found.query([])?;
        while let Some(row) = rows.next()? {
            let (id, thing, level, main): (i64, i64, i64, i64) = (row.get(0)?, row.get(3)?, row.get(6)?, row.get(8)?);
            let real = |at: usize| row.get::<_, f64>(at).or_else(|_| row.get::<_, i64>(at).map(|value| value as f64));
            let Some(known) = line("artifacts", thing) else { continue };
            let (values, top) = (crate::js::list(&known[4]), crate::js::list(&known[4]).len() as i64 - 1);
            let mut set = Vec::new();
            if line("main", main).is_some_and(|main| main[1] == known[3]) && (0..=top).contains(&level) && values[level as usize].as_f64() == real(9).ok() && level < top {
                set.push(format!("{} = {top}, {} = CAST({} AS REAL)", columns[6], columns[9], values[top as usize]));
            }
            let mut fair = true;
            for (rolls, at) in crate::js::list(&known[2]).iter().zip([10, 14]) {
                let (kind, value) = (row.get::<_, i64>(at)?, real(at + 1)?);
                let Some(range) = crate::js::list(rolls).iter().find(|range| range[0] == kind) else { fair = false; break };
                let (low, high) = (range[1].as_f64().unwrap_or(0.0), range[2].as_f64().unwrap_or(0.0));
                if !(low..=high).contains(&value) { fair = false; break }
                if value < high { set.push(format!("{} = CAST({high} AS REAL)", columns[at + 1])); }
            }
            if !fair { continue }
            out.0 += 1;
            if !set.is_empty() { out.1.push(format!("UPDATE {ARTIFACTS} SET {} WHERE {} = {id}", set.join(", "), columns[0])); }
        }
        Ok(())
    }

    /// (name, open in the story, how many skills, the ones to learn) of each tree.
    fn trees(&self) -> Result<Vec<(&'static str, bool, usize, Vec<Missing>)>> {
        let opened: HashSet<i64> = self.rows::<1>(&format!("SELECT c_a50dcb42a2 FROM {OPENED}"))?.into_iter().map(|row| row[0]).collect();
        let held: BTreeMap<i64, (i64, i64)> = self.rows::<3>(&format!("SELECT {SKILL}, c_547aa5d61c, {SKILL_LEVEL} FROM {SKILLS} WHERE {CHARACTER} = {} AND {SKILL_PRESET} = {}", self.active(CHARACTER)?, self.active(PRESET)?))?.into_iter().map(|[skill, row, level]| (skill, (row, level))).collect();
        Ok(lines("trees").iter().map(|tree| {
            let skills = crate::js::list(&tree[2]);
            let missing = skills.iter().filter_map(|skill| {
                let (id, top, active) = (skill[0].as_i64()?, skill[1].as_i64()?, skill[2].as_i64()?);
                let level = held.get(&id).map_or(0, |held| held.1);
                let costs = crate::js::list(line("costs", id)?);
                (level < top).then(|| (id, held.get(&id).map(|held| held.0), active, top, costs[2..].iter().skip(level as usize).take((top - level) as usize).filter_map(Value::as_i64).sum()))
            }).collect();
            (tree[0].text(), crate::js::list(&tree[1]).iter().all(|need| need.as_i64().is_some_and(|need| opened.contains(&need))), skills.len(), missing)
        }).collect())
    }

    /// Points for every loadout, as the game gives them.
    fn give_points(&self, column: &str, count: i64) -> Result<()> {
        self.base.execute(&format!("UPDATE {LOADOUT} SET {column} = {column} + ?1"), [count])?;
        if POINTS.iter().any(|one| one.0 == column && !one.2.is_empty()) { self.base.execute(&format!("UPDATE {WALLET} SET {column} = {column} + ?1"), [count])?; }
        Ok(())
    }

    /// Spends points of the loadout in use, after giving the ones it lacks.
    fn spend(&self, column: &str, cost: i64) -> Result<()> {
        let left = self.active(column)?;
        if cost > left { self.give_points(column, cost - left)?; }
        self.base.execute(&format!("UPDATE {LOADOUT} SET {column} = {column} - ?1 WHERE {ACTIVE} = 1"), [cost])?;
        Ok(())
    }

    fn hunters(&self) -> Result<HashSet<i64>> { Ok(self.rows::<1>(&format!("SELECT {NUMBER} FROM {CHARACTERS} WHERE {KIND} = 1"))?.into_iter().map(|row| row[0]).chain([1]).collect()) }
}

/// The time as the game writes it, and the start of the identities it makes.
fn moment() -> (i64, i64) {
    let now = chrono::Local::now();
    const TICKS: i64 = 621_355_968_000_000_000;
    const START: i64 = 1_577_836_800_000;
    (now.naive_local().and_utc().timestamp_micros() * 10 + TICKS, (now.timestamp_millis() - START) << 22 | 16_384)
}

// ---- The page ----

const UPGRADES: [(&str, &str); 4] = [("shadows", "Shadows: level 50, promotion 3, advancement 9"), ("hunters", "Hunters of level 50: advancement 9"), ("skills", "Skills of these hunters at their highest level"), ("artifacts", "Artifacts: last level and best rolls")];

pub fn inspect(path: &Path) -> Result {
    let save = read(path)?;
    let file = files::name_of(&save.file);
    let mut sheet = Sheet { id: file.clone(), file, name: "Sung Jinwoo".into(), panels_name: "Upgrades and skills", add: ADDED.to_vec(), ..Sheet::default() };
    let level = save.whole(&format!("SELECT COALESCE(MAX({LEVEL}), 0) FROM {CHARACTERS} WHERE {KIND} = 0"))?;
    sheet.place = format!("Level {level}");
    let gold = save.whole(&format!("SELECT {GOLD_AT} FROM {WALLET}"))?;
    sheet.fields.push(labeled(field("gold", gold, "Wallet", 0, GOLD.max(gold)), "Gold"));
    for (column, label) in STATS { let value = save.active(column)? + 1; sheet.fields.push(labeled(field(column, value, "Stats", value.min(STAT), STAT.max(value)), label)); }
    for (column, label, _) in POINTS { let value = save.active(column)?; sheet.fields.push(labeled(field(column, value, "Points", value, STAT.max(value)), label)); }
    for [row, id, count, kind] in save.rows::<4>(&format!("SELECT c_20bfd7b86b, {THING}, {COUNT}, {BAG_KIND} FROM {PACK}"))? {
        let (name, category) = match line(MATERIALS, id) { Some(known) if kind == MATERIAL => (known[1].string(), MATERIALS), _ => (name_of(id), OTHER) };
        sheet.items.push(crate::js::merge(&stack(row, id, &name, category, count, STACK), json!({ "removable": false })));
    }
    // What is only shown: nobody knows yet what each of their columns says.
    for (category, name, column) in [("Relic weapons", RELICS, "c_9e0be258cc"), ("Blessing stones", STONES, THING)] {
        for (at, [id]) in save.rows::<1>(&format!("SELECT {column} FROM {name}")).unwrap_or_default().into_iter().enumerate() {
            sheet.items.push(crate::js::merge(&single(format!("{category}:{at}"), id, &name_of(id), category), json!({ "removable": false })));
        }
    }
    let mut held: HashMap<&str, HashSet<i64>> = HashMap::new();
    for (category, name, column) in OWNED {
        for [id] in save.rows::<1>(&format!("SELECT {column} FROM {name}"))? {
            held.entry(category).or_default().insert(id);
            let title = line(category, id).map_or_else(|| name_of(id), |known| known[1].string());
            sheet.items.push(crate::js::merge(&single(format!("{category}:{id}"), id, &title, category), json!({ "removable": false })));
        }
    }
    let ups = save.upgrades()?;
    let entries: Vec<Value> = UPGRADES.iter().zip(&ups).filter(|one| one.1 .0 > 0).map(|((id, title), (all, orders))| noted(toggle(id, title, orders.is_empty()), &format!("{all} in this save, {} changes to make", orders.len()))).collect();
    if !entries.is_empty() { sheet.panels.push(panel("upgrades", "Upgrades", entries, "The limits of the game: nothing goes above them.")) }
    let trees: Vec<Value> = save.trees()?.iter().filter(|tree| tree.1).map(|(name, _, all, missing)| noted(toggle(name, name, missing.is_empty()), &format!("{} of {all} skills at their top", all - missing.len()))).collect();
    if !trees.is_empty() { sheet.panels.push(panel("trees", "Skill trees", trees, "For the loadout you are using. The points it takes are given and spent, as the game does.")) }
    if let Ok(now) = save.whole(&format!("SELECT {DIFFICULTY} FROM {RULES}")) {
        sheet.panels.push(panel("rules", "Difficulty", vec![choice("difficulty", "Difficulty of the story", usize::try_from(now).ok().filter(|now| *now < DIFFICULTIES.len()), &DIFFICULTIES)], "Not tried in the game yet."));
    }
    sheet.panels.push(panel("ps5", "For the PS5", vec![toggle("copy", "Also write a copy for the PS5 (SaveData)", false)], "It goes beside your save: put it in GameSlot1 of a PS5 save of the game. The PC save stays as it is."));

    let full: BTreeMap<&str, i64> = STATS.iter().map(|one| (one.0, STAT)).collect();
    let stats = sheet.below(&full.into_iter().collect::<Vec<_>>());
    sheet.button("strong", "Every stat at 999", "star", "Strength, vitality, agility, intelligence and sense.", json!({ "fields": stats }));
    let rich = sheet.below(&[("gold", GOLD)]);
    let stacks: serde_json::Map<String, Value> = sheet.stacks().into_iter().filter(|(key, _)| sheet.items.iter().any(|item| item["ref"].text() == key && item["category"] == MATERIALS)).collect();
    let have: HashSet<i64> = sheet.items.iter().filter(|item| item["category"] == MATERIALS).filter_map(|item| item["id"].as_i64()).collect();
    let more: Vec<Value> = lines(MATERIALS).iter().filter(|line| !line[0].as_i64().is_some_and(|id| have.contains(&id))).map(|line| json!({ "id": line[0], "category": MATERIALS, "quantity": STACK })).collect();
    sheet.button("money", "Gold and every material", "coin", "99,999,999 gold and 99,999 of each material.", json!({ "fields": rich, "quantities": stacks, "add": more }));
    let mut best: BTreeMap<i64, &Value> = BTreeMap::new();
    for weapon in lines("Weapons") { let one = best.entry(weapon[2].as_i64().unwrap_or(0)).or_insert(weapon); if weapon[3].as_i64() > one[3].as_i64() { *one = weapon; } }
    let none = HashSet::new();
    let lacks = |category: &str, id: &Value| !id.as_i64().is_some_and(|id| held.get(category).unwrap_or(&none).contains(&id));
    let weapons: Vec<Value> = best.values().filter(|weapon| lacks("Weapons", &weapon[0])).map(|weapon| json!({ "id": weapon[0], "category": "Weapons" })).collect();
    sheet.button("weapons", "Every weapon, in its best version", "sword", "The weapons the game gives, none of the paid ones.", json!({ "add": weapons }));
    let hunters = save.hunters()?;
    let looks: Vec<Value> = OWNED[1..].iter().flat_map(|(category, _, _)| lines(category).iter().filter(|look| lacks(category, &look[0]) && (*category != "Outfits" || look[2].as_i64().is_some_and(|owner| hunters.contains(&owner)))).map(|look| json!({ "id": look[0], "category": category })).collect::<Vec<_>>()).collect();
    sheet.button("outfits", "Outfits, emotes, titles and profile", "head", "The rewards of the game for the hunters you have, none of the paid ones.", json!({ "add": looks }));
    let most = sheet.unticked(&["upgrades", "trees"]);
    sheet.button("upgrades", "Shadows, hunters, artifacts and skills at the top", "trophy", "Everything the game lets you raise, up to its own limits.", json!({ "panels": most }));
    sheet.warnings.push("Not tried in the game yet: keep the backup the editor makes. The game keeps no health in its saves, so there is no god mode: 999 in every stat is the nearest.".into());
    Ok(json!({ "editor": "solo-leveling-arise-overdrive", "characters": [sheet.json()] }))
}

pub fn catalog() -> Value { offers(data(), &ADDED) }

/// One more line in the table of a kind of thing.
fn give(save: &Save, category: &str, id: i64, count: i64, row: i64, now: i64) -> Result<()> {
    let owner = save.rows::<1>(&format!("SELECT {OWNER} FROM {WALLET}"))?[0][0];
    let more = line(category, id).map_or(0, |line| line[2].as_i64().unwrap_or(0));
    let base = &save.base;
    match category {
        MATERIALS => base.execute(&format!("INSERT INTO {PACK} (c_20bfd7b86b, {OWNER}, {BAG_KIND}, {THING}, {COUNT}, c_9e5c145cd6, c_e3a43fc510, c_0f31ae5404) VALUES (?1, ?2, {MATERIAL}, ?3, ?4, 0, ?5, ?5)"), params![row, owner, id, count, now])?,
        "Weapons" => base.execute(&format!("INSERT INTO {WEAPONS} (c_9940549f1a, {OWNER}, {WEAPON}, c_2ccba582ff, c_4f4d96ecc9, c_46ca2c192a, {PROMOTION}, c_f52973030c, c_57e1533978, {SKILL_LEVEL}, c_99fd752abe, c_e3a43fc510, c_0f31ae5404) VALUES (?1, ?2, ?3, 1, 0, 0, 0, 1, 1, 1, 0, ?4, ?4)"), params![row, owner, id, now])?,
        "Outfits" => {
            if !save.hunters()?.contains(&more) { bail!("You do not have the hunter who wears this outfit."); }
            base.execute(&format!("INSERT INTO {OUTFITS} (c_ecf8212224, {OWNER}, {NUMBER}, c_7c18adadfa, c_646f788f95, c_e3a43fc510, c_0f31ae5404) VALUES (?1, ?2, ?3, ?4, 1, ?5, ?5)"), params![row, owner, more, id, now])?
        }
        "Emotes" => base.execute(&format!("INSERT INTO {EMOTES} (c_20bfd7b86b, {OWNER}, c_cf6c6441e3, c_e3a43fc510, c_0f31ae5404) VALUES (?1, ?2, ?3, ?4, ?4)"), params![row, owner, id, now])?,
        "Profile" => base.execute(&format!("INSERT INTO {PROFILE} (c_20bfd7b86b, {OWNER}, {THING}, {BAG_KIND}, c_e3a43fc510, c_0f31ae5404) VALUES (?1, ?2, ?3, ?4, ?5, ?5)"), params![row, owner, id, more, now])?,
        "Titles" => base.execute(&format!("INSERT INTO {TITLES} (c_20bfd7b86b, {OWNER}, {THING}, c_f80b15c453, c_ea247d8f96, c_e3a43fc510, c_0f31ae5404) VALUES (?1, ?2, ?3, 0, {NEVER}, ?4, ?4)"), params![row, owner, id, now])?,
        _ => bail!("Unknown item {id}."),
    };
    Ok(())
}

fn change(save: &Save, changes: &Value) -> Result<Vec<String>> {
    let (mut done, base) = (Vec::new(), &save.base);
    let (now, mut row) = moment();
    for (key, value) in each(changes, "fields") {
        if key == "gold" {
            let gold = clamp(value, 0, GOLD.max(save.whole(&format!("SELECT {GOLD_AT} FROM {WALLET}"))?), "Gold")?;
            base.execute(&format!("UPDATE {WALLET} SET {GOLD_AT} = ?1"), [gold])?;
            done.push(format!("Gold = {gold}"));
        } else if let Some((column, label)) = STATS.iter().find(|one| one.0 == key) {
            let held = save.active(column)? + 1;
            let stat = clamp(value, held.min(STAT), STAT.max(held), label)?;
            // A stat is bought with points, as in the game.
            save.spend(POINTS[0].0, stat - held)?;
            base.execute(&format!("UPDATE {LOADOUT} SET {column} = ?1 WHERE {ACTIVE} = 1"), [stat - 1])?;
            done.push(format!("{label} = {stat}"));
        } else if let Some((column, label, _)) = POINTS.iter().find(|one| one.0 == key) {
            let held = save.active(column)?;
            let points = clamp(value, held, STAT.max(held), label)?;
            save.give_points(column, points - held)?;
            done.push(format!("{label} = {points}"));
        } else { bail!("Unknown value {key}.") }
    }
    let mut quantities = Vec::new();
    for (key, value) in each(changes, "quantities") {
        let held: Option<(i64, i64)> = base.query_row(&format!("SELECT {THING}, {COUNT} FROM {PACK} WHERE c_20bfd7b86b = ?1"), [key.parse::<i64>().unwrap_or(0)], |row| Ok((row.get(0)?, row.get(1)?))).optional()?;
        let Some((id, count)) = held else { return gone() };
        let name = line(MATERIALS, id).map_or_else(|| name_of(id), |line| line[1].string());
        let count = clamp(value, 1, STACK.max(count), &name)?;
        base.execute(&format!("UPDATE {PACK} SET {COUNT} = ?1 WHERE c_20bfd7b86b = ?2"), [count, key.parse().unwrap_or(0)])?;
        quantities.push(format!("{name}: {count}"));
    }
    counted(&mut done, "Materials", quantities);
    let mut new = Vec::new();
    for one in list(changes, "add") {
        let (id, category, name) = wanted(data(), one)?;
        let id = i64::from(id);
        let count = if category == MATERIALS { clamp_or(one.key("quantity"), 1, 1, STACK, &name)? } else { 1 };
        let (table, column) = OWNED.iter().find(|owned| owned.0 == category).map_or((PACK, THING), |owned| (owned.1, owned.2));
        if save.whole(&format!("SELECT COUNT(*) FROM {table} WHERE {column} = {id}"))? > 0 {
            if category != MATERIALS { continue }
            base.execute(&format!("UPDATE {PACK} SET {COUNT} = MIN({COUNT} + ?1, {STACK}) WHERE {THING} = ?2 AND {BAG_KIND} = {MATERIAL}"), [count, id])?;
        } else {
            give(save, category, id, count, row, now)?;
            row += 1;
        }
        new.push(added(&name, (category == MATERIALS).then_some(count), 1));
    }
    counted(&mut done, "Added", new);
    let panels = changes.key("panels");
    for (key, value) in each(panels, "upgrades") {
        let Some(at) = UPGRADES.iter().position(|one| one.0 == key) else { bail!("Unknown value {key}.") };
        if !on(value) { bail!("What is raised stays raised."); }
        let orders = &save.upgrades()?[at].1;
        for order in orders { base.execute(order, [])?; }
        done.push(format!("{}: {} changes", UPGRADES[at].1, orders.len()));
    }
    for (key, value) in each(panels, "rules") {
        if key != "difficulty" { bail!("Unknown value {key}.") }
        let value = clamp(value, 0, DIFFICULTIES.len() as i64 - 1, "Difficulty")?;
        base.execute(&format!("UPDATE {RULES} SET {DIFFICULTY} = ?1"), [value])?;
        done.push(format!("Difficulty: {}", DIFFICULTIES[value as usize]));
    }
    for (key, value) in each(panels, "trees") {
        let trees = save.trees()?;
        let Some((name, open, _, missing)) = trees.iter().find(|tree| tree.0 == key) else { bail!("Unknown skill tree {key}.") };
        if !open { bail!("{name} opens later in the story."); }
        if !on(value) { bail!("What is learned stays learned."); }
        let (who, preset) = (save.active(CHARACTER)?, save.active(PRESET)?);
        for (skill, held, active, top, cost) in missing {
            let points = line("costs", *skill).map_or("", |line| line[1].text());
            let column = POINTS.iter().find(|one| !one.2.is_empty() && one.2 == points).ok_or_else(odd)?.0;
            save.spend(column, *cost)?;
            if let Some(held) = held {
                base.execute(&format!("UPDATE {SKILLS} SET {SKILL_LEVEL} = ?1, c_e3a43fc510 = ?2, c_0f31ae5404 = ?2 WHERE c_547aa5d61c = ?3"), [*top, now, *held])?;
            } else {
                base.execute(&format!("INSERT INTO {SKILLS} (c_547aa5d61c, {CHARACTER}, {SKILL_PRESET}, {SKILL}, c_8a8c363d84, {SKILL_LEVEL}, c_e3a43fc510, c_0f31ae5404) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)"), [row, who, preset, *skill, *active, *top, now])?;
                row += 1;
            }
        }
        done.push(format!("{name}: {} skills learned", missing.len()));
    }
    Ok(done)
}

pub fn apply(path: &Path, changes: &Value) -> Result {
    let save = read(path)?;
    let mut done = change(&save, changes)?;
    let mut plain = save.base.serialize("main")?.to_vec();
    plain.set(JOURNAL, &save.journal)?;
    let data = save.lock.close(&plain)?;
    let mut written = keep(&save.file, &data, |data| opened(&save.lock, data).map(|_| ()))?;
    if each(changes.key("panels"), "ps5").any(|one| one.0 == "copy" && on(one.1)) && files::name_of(&save.file) != CONSOLE {
        let mut salt = [0; 16];
        getrandom::fill(&mut salt).map_err(|_| Error::new("This device gives no random numbers."))?;
        write(&save.file.with_file_name(CONSOLE), &Lock::new(EVERYBODY, salt, PC).close(&plain)?)?;
        if let Value::Array(names) = &mut written { names.push(CONSOLE.into()); }
        done.push(format!("{CONSOLE}: a copy for the PS5"));
    }
    Ok(json!({ "written": written, "changes": done }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty database that keeps room at the end of its pages, as the saves do.
    fn empty() -> Connection {
        let base = Connection::open_in_memory().unwrap();
        base.execute_batch("PRAGMA page_size = 4096; CREATE TABLE one (a); DROP TABLE one; VACUUM;").unwrap();
        let mut plain = base.serialize("main").unwrap().to_vec();
        plain.truncate(4096);
        plain.put32(28, i64::from(1u32.swap_bytes())).unwrap();
        plain.set(20, &[80]).unwrap();
        plain.set(105, &4016u16.to_be_bytes()).unwrap();
        let mut base = Connection::open_in_memory().unwrap();
        base.deserialize_read_exact("main", plain.as_slice(), plain.len(), false).unwrap();
        base
    }

    fn made(folder: &Path, password: &str) {
        let base = empty();
        let stats = STATS.map(|one| one.0).join(", ");
        let points = POINTS.map(|one| one.0).join(", ");
        base.execute_batch(&format!("
            CREATE TABLE {WALLET} ({OWNER} INT, {GOLD_AT} INT, c_418025e253 INT, c_ac7e41767f INT, c_a9d19edb77 INT, c_8ecb8b7c8e INT);
            INSERT INTO {WALLET} VALUES (77, 500, 0, 0, 0, 0);
            CREATE TABLE {LOADOUT} ({PRESET} INT, {ACTIVE} INT, {CHARACTER} INT, {stats}, {points});
            INSERT INTO {LOADOUT} VALUES (0, 1, 1000, 8, 3, 24, 5, 14, 20, 0, 0, 0, 0), (1, 0, 1000, 0, 0, 0, 0, 0, 74, 0, 0, 0, 0);
            CREATE TABLE {CHARACTERS} ({CHARACTER} INT, {KIND} INT, {NUMBER} INT, {STEP} INT, {LEVEL} INT);
            INSERT INTO {CHARACTERS} VALUES (1000, 0, 1, 0, 30), (1001, 2, 100004, 1, 7), (1002, 1, 11, 2, 50);
            CREATE TABLE {PROMOTIONS} ({CHARACTER} INT, {PROMOTION} INT);
            INSERT INTO {PROMOTIONS} VALUES (1001, 1);
            CREATE TABLE {SKILLS} (c_547aa5d61c INT, {CHARACTER} INT, {SKILL_PRESET} INT, {SKILL} INT, c_8a8c363d84 INT, {SKILL_LEVEL} INT, c_e3a43fc510 INT, c_0f31ae5404 INT);
            INSERT INTO {SKILLS} VALUES (5, 1002, -1, 2011001000000, 1, 2, 0, 0);
            CREATE TABLE {ARTIFACTS} (a0 INT, a1, a2, {THING} INT, a4, a5, a6 INT, a7, a8 INT, a9 REAL, a10 INT, a11 REAL, a12, a13, a14 INT, a15 REAL);
            INSERT INTO {ARTIFACTS} VALUES (9, 77, 0, 410101111, 0, 0, 0, 0, 10, 381.0, 2, 6.0, 0, 0, 7, 5.0);
            CREATE TABLE {PACK} (c_20bfd7b86b INT, {OWNER} INT, {BAG_KIND} INT, {THING} INT, {COUNT} INT, c_9e5c145cd6 INT, c_e3a43fc510 INT, c_0f31ae5404 INT);
            INSERT INTO {PACK} VALUES (20, 77, 15, 11100001, 3, 0, 0, 0);
            CREATE TABLE {WEAPONS} (c_9940549f1a INT, {OWNER} INT, {WEAPON} INT, c_2ccba582ff INT, c_4f4d96ecc9 INT, c_46ca2c192a INT, {PROMOTION} INT, c_f52973030c INT, c_57e1533978 INT, {SKILL_LEVEL} INT, c_99fd752abe INT, c_e3a43fc510 INT, c_0f31ae5404 INT);
            CREATE TABLE {OUTFITS} (c_ecf8212224 INT, {OWNER} INT, {NUMBER} INT, c_7c18adadfa INT, c_646f788f95 INT, c_e3a43fc510 INT, c_0f31ae5404 INT);
            CREATE TABLE {EMOTES} (c_20bfd7b86b INT, {OWNER} INT, c_cf6c6441e3 INT, c_e3a43fc510 INT, c_0f31ae5404 INT);
            CREATE TABLE {PROFILE} (c_20bfd7b86b INT, {OWNER} INT, {THING} INT, {BAG_KIND} INT, c_e3a43fc510 INT, c_0f31ae5404 INT);
            CREATE TABLE {TITLES} (c_20bfd7b86b INT, {OWNER} INT, {THING} INT, c_f80b15c453 INT, c_ea247d8f96 INT, c_e3a43fc510 INT, c_0f31ae5404 INT);
            CREATE TABLE {OPENED} (c_a50dcb42a2 INT);")).unwrap();
        let mut plain = base.serialize("main").unwrap().to_vec();
        plain.set(JOURNAL, &[2, 2]).unwrap();
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join("LocalSave_1.db"), Lock::new(password, [3; 16], PC).close(&plain).unwrap()).unwrap();
    }

    #[test]
    fn everything_the_game_allows_is_given() {
        let folder = tests_folder("solo-leveling").join("76561190000000000");
        made(&folder, &password("76561190000000000"));
        let sheet = || inspect(&folder).unwrap()["characters"][0].clone();
        let first = sheet();
        assert_eq!((first["place"].as_str(), first["fields"][0]["value"].as_i64(), first["fields"][1]["value"].as_i64(), first["inventory"][0]["name"].as_str()), (Some("Level 30"), Some(500), Some(9), Some("Hardened Spider Legs")));
        for preset in first["presets"].as_array().unwrap() { apply(&folder, &preset["changes"]).unwrap(); }
        let last = sheet();
        assert!(last["presets"].as_array().unwrap().is_empty(), "{}", last["presets"]);
        assert_eq!((last["fields"][0]["value"].as_i64(), last["fields"][1]["value"].as_i64()), (Some(GOLD), Some(STAT)));
        let save = read(&folder).unwrap();
        // What was given and what was spent stay the same in the two loadouts.
        let total = |preset: i64| save.whole(&format!("SELECT {} + {} FROM {LOADOUT} WHERE {PRESET} = {preset}", STATS.map(|one| one.0).join(" + "), POINTS[0].0)).unwrap();
        assert_eq!((total(0), save.journal), (total(1), [2, 2]));
        assert_eq!(save.rows::<2>(&format!("SELECT {STEP}, {LEVEL} FROM {CHARACTERS} WHERE {CHARACTER} = 1001")).unwrap(), [[STEPS, SHADOW.0]]);
        assert_eq!(save.whole(&format!("SELECT a6 FROM {ARTIFACTS}")).unwrap(), 1);
        apply(&folder, &json!({ "panels": { "ps5": { "copy": 1 } } })).unwrap();
        let copy = std::fs::read(folder.join(CONSOLE)).unwrap();
        assert!(Lock::find(&copy, &[EVERYBODY.into()]).is_some());
    }

    #[test]
    fn a_save_without_its_number_says_what_to_do() {
        let folder = tests_folder("solo-leveling-locked");
        made(&folder, &password("76561190000000001"));
        assert!(inspect(&folder).unwrap_err().to_string().contains("17 digits"));
    }
}
